//! Modern (virtio 1.x) PCI transport, Stage 20.14.
//!
//! virtio-net in this kernel uses the legacy I/O-port transport. Devices that
//! exist only as modern virtio, such as virtio-gpu, are configured through
//! vendor-specific PCI capabilities that point into memory BARs:
//! - common configuration: features, status, and queue setup;
//! - notification: where to write to kick a queue;
//! - ISR status;
//! - device-specific configuration.
//!
//! This module finds those regions, negotiates `VIRTIO_F_VERSION_1`, and sets
//! up split virtqueues. Schedulable task owners can wait for MSI-X; other
//! callers use the bounded polling path.

use core::{
    ptr,
    sync::atomic::{fence, Ordering},
};

use crate::{hal::pci, memory, paging};

const PAGE_SIZE: usize = 4096;
const CAP_VENDOR: u8 = 0x09;
const CFG_COMMON: u8 = 1;
const CFG_NOTIFY: u8 = 2;
const CFG_ISR: u8 = 3;
const CFG_DEVICE: u8 = 4;

const STATUS_ACKNOWLEDGE: u8 = 1;
const STATUS_DRIVER: u8 = 2;
const STATUS_DRIVER_OK: u8 = 4;
const STATUS_FEATURES_OK: u8 = 8;
const STATUS_FAILED: u8 = 128;

/// Feature bit 32: the device follows virtio 1.x.
const FEATURE_VERSION_1: u64 = 1 << 32;
#[cfg(feature = "stage20-14-iommu-test")]
const FEATURE_ACCESS_PLATFORM: u64 = 1 << 33;

/// Descriptors per queue: enough for a request and its response, with room.
pub const QUEUE_SIZE: u16 = 16;
const DESC_F_NEXT: u16 = 1;
const DESC_F_WRITE: u16 = 2;
const POLL_LIMIT: usize = 20_000_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    MissingCapability,
    MmioUnavailable,
    DmaUnavailable,
    FeaturesRejected,
    QueueUnavailable,
    Timeout,
    InvalidCompletion,
}

/// A page of memory the device may read or write, owned by the driver.
///
/// Deliberately not `Copy` or `Clone`: exactly one owner may release the
/// frames, and only after the device has confirmed quiescence. Duplicating a
/// handle would make double-free possible at a device-reset boundary.
pub struct DmaPages {
    #[cfg(not(feature = "stage20-14-iommu-test"))]
    physical: u64,
    device_address: u64,
    pub virtual_address: u64,
    pub pages: usize,
}

impl DmaPages {
    pub fn allocate(pages: usize) -> Result<Self, Error> {
        #[cfg(feature = "stage20-14-iommu-test")]
        let (physical, device_address) =
            crate::hal::vtd::allocate(pages).ok_or(Error::DmaUnavailable)?;
        #[cfg(not(feature = "stage20-14-iommu-test"))]
        let (physical, device_address) = {
            let frame = memory::allocate_contiguous_frames(pages).ok_or(Error::DmaUnavailable)?;
            let physical = frame.start_address().as_u64();
            (physical, physical)
        };
        let virtual_address = paging::physical_memory_offset()
            .and_then(|offset| offset.checked_add(physical))
            .ok_or(Error::DmaUnavailable)?;
        // SAFETY: the frames were just allocated to this object.
        unsafe { ptr::write_bytes(virtual_address as *mut u8, 0, pages * PAGE_SIZE) };
        Ok(Self {
            #[cfg(not(feature = "stage20-14-iommu-test"))]
            physical,
            device_address,
            virtual_address,
            pages,
        })
    }

    /// Return the backing frames to the allocator.
    ///
    /// Once published, the pages require an acknowledged device reset
    /// before release. Handing these frames to another owner while a queued
    /// descriptor can still reference them would let the device write into
    /// memory it no longer owns.
    pub fn device_address(&self) -> u64 {
        self.device_address
    }

    pub fn release(self) {
        #[cfg(feature = "stage20-14-iommu-test")]
        crate::hal::vtd::release(self.device_address, self.pages);
        #[cfg(not(feature = "stage20-14-iommu-test"))]
        for index in 0..self.pages {
            if let Ok(frame) = x86_64::structures::paging::PhysFrame::from_start_address(
                x86_64::PhysAddr::new(self.physical + (index as u64 * PAGE_SIZE as u64)),
            ) {
                let _ = memory::deallocate_frame(frame);
            }
        }
    }

    pub fn bytes_mut(&mut self) -> &mut [u8] {
        // SAFETY: owned, mapped through the physical-memory window, and
        // exclusively borrowed.
        unsafe {
            core::slice::from_raw_parts_mut(self.virtual_address as *mut u8, self.pages * PAGE_SIZE)
        }
    }

    pub fn bytes(&self) -> &[u8] {
        // SAFETY: as above, shared.
        unsafe {
            core::slice::from_raw_parts(self.virtual_address as *const u8, self.pages * PAGE_SIZE)
        }
    }
}

/// A capability's region: BAR address plus offset, mapped page by page.
#[derive(Clone, Copy)]
struct Region {
    physical: u64,
    length: u64,
}

impl Region {
    fn address(&self, offset: u64, width: u64) -> Result<u64, Error> {
        let physical = self.physical.checked_add(offset).ok_or(Error::MmioUnavailable)?;
        if offset.checked_add(width).is_none_or(|end| end > self.length)
            || !physical.is_multiple_of(width)
        {
            return Err(Error::MmioUnavailable);
        }
        let page = paging::map_mmio(physical & !0xfff).map_err(|_| Error::MmioUnavailable)?;
        Ok(page + (physical & 0xfff))
    }

    fn read8(&self, offset: u64) -> Result<u8, Error> {
        // SAFETY: a mapped device register.
        Ok(unsafe { ptr::read_volatile(self.address(offset, 1)? as *const u8) })
    }
    fn read16(&self, offset: u64) -> Result<u16, Error> {
        // SAFETY: a mapped, aligned device register.
        Ok(unsafe { ptr::read_volatile(self.address(offset, 2)? as *const u16) })
    }
    fn read32(&self, offset: u64) -> Result<u32, Error> {
        // SAFETY: a mapped, aligned device register.
        Ok(unsafe { ptr::read_volatile(self.address(offset, 4)? as *const u32) })
    }
    fn write8(&self, offset: u64, value: u8) -> Result<(), Error> {
        // SAFETY: a mapped device register.
        unsafe { ptr::write_volatile(self.address(offset, 1)? as *mut u8, value) };
        Ok(())
    }
    fn write16(&self, offset: u64, value: u16) -> Result<(), Error> {
        // SAFETY: a mapped, aligned device register.
        unsafe { ptr::write_volatile(self.address(offset, 2)? as *mut u16, value) };
        Ok(())
    }
    fn write32(&self, offset: u64, value: u32) -> Result<(), Error> {
        // SAFETY: a mapped, aligned device register.
        unsafe { ptr::write_volatile(self.address(offset, 4)? as *mut u32, value) };
        Ok(())
    }
    fn write64(&self, offset: u64, value: u64) -> Result<(), Error> {
        self.write32(offset, value as u32)?;
        self.write32(offset + 4, (value >> 32) as u32)
    }
}

/// A split virtqueue in one DMA page: descriptors, available ring, used ring.
pub struct Queue {
    index: u16,
    notify: u64,
    memory: DmaPages,
    next_avail: u16,
    last_used: u16,
    #[cfg(feature = "stage20-14-recovery-test")]
    pub(crate) completion_fault: Option<CompletionFault>,
}

#[cfg(feature = "stage20-14-recovery-test")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum CompletionFault {
    Missing,
    WrongDescriptor,
    ShortReply,
    StaleFence,
}

const DESC_OFFSET: usize = 0;
const AVAIL_OFFSET: usize = 256;
const USED_OFFSET: usize = 512;

impl Queue {
    fn write_desc(&mut self, index: u16, address: u64, length: u32, flags: u16, next: u16) {
        let offset = DESC_OFFSET + usize::from(index) * 16;
        let bytes = &mut self.memory.bytes_mut()[offset..offset + 16];
        bytes[0..8].copy_from_slice(&address.to_le_bytes());
        bytes[8..12].copy_from_slice(&length.to_le_bytes());
        bytes[12..14].copy_from_slice(&flags.to_le_bytes());
        bytes[14..16].copy_from_slice(&next.to_le_bytes());
    }

    /// Release the queue's descriptor/ring page. Requires confirmed device
    /// quiescence: the device must not be able to read or write the queue.
    pub fn release(self) {
        self.memory.release();
    }
}

pub(crate) const GPU_IRQ_OWNER: u32 = u32::from_le_bytes(*b"VGPU");

pub struct Transport {
    completion_irq: Option<pci::msix::MsixLease>,
    irq_wait_enabled: bool,
    irq_setup_attempted: bool,
    common: Region,
    notify: Region,
    notify_multiplier: u32,
    _isr: Region,
    pub device: Region2,
    negotiated_features: u64,
}

/// The device-specific configuration region, for the device driver.
#[derive(Clone, Copy)]
pub struct Region2(Region);

impl Region2 {
    pub fn read32(&self, offset: u64) -> Result<u32, Error> {
        self.0.read32(offset)
    }
}

impl Transport {
    /// Find the device's virtio capabilities, reset it and negotiate
    /// virtio 1.x with `wanted` device features (only those the device
    /// offers are accepted).
    pub fn new(device: pci::Device, wanted: u64, bar_sizes: Option<[u64; 6]>) -> Result<Self, Error> {
        let address = pci::Address {
            segment: device.segment,
            bus: device.bus,
            device: device.device,
            function: device.function,
        };
        let read = |offset: u16| pci::read_config(address, offset).ok_or(Error::MmioUnavailable);
        let (mut common, mut notify, mut isr, mut config) = (None, None, None, None);
        let mut multiplier = 0;
        // Capability list from the status register's capabilities bit.
        let mut pointer = (read(0x34)? & 0xfc) as u16;
        let mut steps = 0;
        while (0x40..=0xfc).contains(&pointer) && steps < 48 {
            steps += 1;
            let header = read(pointer)?;
            let (id, next) = (header as u8, (header >> 8) as u8);
            if id == CAP_VENDOR {
                let cfg_type = (header >> 24) as u8;
                let minimum = match cfg_type {
                    CFG_COMMON => 56,
                    CFG_NOTIFY => 2,
                    CFG_ISR => 1,
                    CFG_DEVICE => 16,
                    _ => { pointer = u16::from(next & 0xfc); continue; }
                };
                let cap_length = if cfg_type == CFG_NOTIFY { 20 } else { 16 };
                if (header >> 16) & 0xff < u32::from(cap_length) || pointer + cap_length > 0x100 {
                    return Err(Error::MissingCapability);
                }
                let bar_index = (read(pointer + 4)? as u8) as usize;
                let offset = u64::from(read(pointer + 8)?);
                let length = u64::from(read(pointer + 12)?);
                if let Some(bar) = device.bars.get(bar_index).filter(|bar| bar.valid && bar.kind != pci::BarKind::Io && bar.address != 0) {
                    let end = offset.checked_add(length).ok_or(Error::MmioUnavailable)?;
                    if length < minimum || bar_sizes.is_some_and(|sizes| end > sizes[bar_index]) {
                        return Err(Error::MmioUnavailable);
                    }
                    let region = Some(Region {
                        physical: bar.address.checked_add(offset).ok_or(Error::MmioUnavailable)?,
                        length,
                    });
                    match cfg_type {
                        CFG_COMMON if common.is_none() => common = region,
                        CFG_NOTIFY if notify.is_none() => {
                            notify = region;
                            multiplier = read(pointer + 16)?;
                        }
                        CFG_ISR if isr.is_none() => isr = region,
                        CFG_DEVICE if config.is_none() => config = region,
                        _ => {}
                    }
                }
            }
            pointer = u16::from(next & 0xfc);
        }
        let transport = Self {
            completion_irq: None,
            irq_wait_enabled: false,
            irq_setup_attempted: false,
            common: common.ok_or(Error::MissingCapability)?,
            notify: notify.ok_or(Error::MissingCapability)?,
            notify_multiplier: multiplier,
            _isr: isr.ok_or(Error::MissingCapability)?,
            device: Region2(config.ok_or(Error::MissingCapability)?),
            negotiated_features: 0,
        };
        if !pci::enable_memory_bus_master(address) {
            return Err(Error::MmioUnavailable);
        }
        let common = transport.common;
        // Reset, then acknowledge.
        transport.quiesce()?;
        common.write8(0x14, STATUS_ACKNOWLEDGE)?;
        common.write8(0x14, STATUS_ACKNOWLEDGE | STATUS_DRIVER)?;
        let offered = {
            common.write32(0x00, 0)?;
            let low = u64::from(common.read32(0x04)?);
            common.write32(0x00, 1)?;
            low | (u64::from(common.read32(0x04)?) << 32)
        };
        #[cfg(feature = "stage20-14-iommu-test")]
        let required = FEATURE_VERSION_1 | FEATURE_ACCESS_PLATFORM;
        #[cfg(not(feature = "stage20-14-iommu-test"))]
        let required = FEATURE_VERSION_1;
        if offered & required != required {
            common.write8(0x14, STATUS_FAILED)?;
            return Err(Error::FeaturesRejected);
        }
        let accepted = offered & (wanted | required);
        common.write32(0x08, 0)?;
        common.write32(0x0c, accepted as u32)?;
        common.write32(0x08, 1)?;
        common.write32(0x0c, (accepted >> 32) as u32)?;
        let status = STATUS_ACKNOWLEDGE | STATUS_DRIVER | STATUS_FEATURES_OK;
        common.write8(0x14, status)?;
        if common.read8(0x14)? & STATUS_FEATURES_OK == 0 {
            common.write8(0x14, STATUS_FAILED)?;
            return Err(Error::FeaturesRejected);
        }
        Ok(Self {
            negotiated_features: accepted,
            ..transport
        })
    }

    /// Set up queue `index` with [`QUEUE_SIZE`] descriptors.
    pub fn queue(&mut self, index: u16) -> Result<Queue, Error> {
        let common = self.common;
        common.write16(0x16, index)?;
        let maximum = common.read16(0x18)?;
        if maximum == 0 {
            return Err(Error::QueueUnavailable);
        }
        let size = QUEUE_SIZE.min(maximum);
        if size != QUEUE_SIZE {
            return Err(Error::QueueUnavailable);
        }
        let notify_off = u64::from(common.read16(0x1e)?) * u64::from(self.notify_multiplier);
        self.notify.address(notify_off, 2)?;
        let notify = self.notify.physical.checked_add(notify_off).ok_or(Error::MmioUnavailable)?;
        let memory = DmaPages::allocate(1)?;
        let setup = (|| {
            common.write16(0x18, size)?;
            common.write64(0x20, memory.device_address() + DESC_OFFSET as u64)?;
            common.write64(0x28, memory.device_address() + AVAIL_OFFSET as u64)?;
            common.write64(0x30, memory.device_address() + USED_OFFSET as u64)?;
            common.write16(0x1c, 1)?;
            Ok(())
        })();
        match setup {
            Ok(()) => {},
            Err(error) => {
                if self.quiesce().is_ok() {
                    memory.release();
                }
                return Err(error);
            }
        };
        Ok(Queue {
            index,
            notify,
            memory,
            next_avail: 0,
            last_used: 0,
            #[cfg(feature = "stage20-14-recovery-test")]
            completion_fault: None,
        })
    }

    /// Install a single MSI-X vector for the already-configured control queue.
    pub fn install_completion_irq(&mut self, device: pci::Device, queue: &Queue) {
        use pci::msix::{self, LifecycleError};
        if core::mem::replace(&mut self.irq_setup_attempted, true) {
            return;
        }
        let Some(function) = pci::topology_handle(pci::device_address(device)) else {
            return;
        };
        let Ok(capability) = msix::capability(device) else {
            return;
        };
        if pci::claim_function(function, GPU_IRQ_OWNER).is_err() {
            return;
        }
        let Ok(bar) = pci::lease_bar(function, GPU_IRQ_OWNER, capability.table.bir) else {
            let _ = pci::release_function(function, GPU_IRQ_OWNER);
            return;
        };
        let lease = match msix::enable_owned(function, bar, GPU_IRQ_OWNER, crate::smp::bsp_apic_id(), 0) {
            Ok(lease) => lease,
            Err(LifecycleError::ActivationRetained { lease, .. }) => {
                self.completion_irq = Some(lease);
                return;
            }
            Err(_) => {
                let _ = pci::release_bar_lease(bar, GPU_IRQ_OWNER);
                let _ = pci::release_function(function, GPU_IRQ_OWNER);
                return;
            }
        };
        self.completion_irq = Some(lease);
        self.irq_wait_enabled = (|| {
            self.common.write16(0x16, queue.index)?;
            self.common.write16(0x1a, lease.entry)?;
            self.common.read16(0x1a)
        })() == Ok(lease.entry);
    }

    pub(crate) fn uses_completion_irq(&self) -> bool {
        self.irq_wait_enabled
    }

    /// Called only after a successful reset of the same live PCI function.
    pub fn release_completion_irq(&self) {
        let Some(lease) = self.completion_irq else {
            return;
        };
        if pci::msix::disable_owned(lease, GPU_IRQ_OWNER).is_ok()
            && pci::release_bar_lease(lease.bar, GPU_IRQ_OWNER).is_ok()
        {
            let _ = pci::release_function(lease.function, GPU_IRQ_OWNER);
        }
    }

    /// Tell the device the driver is ready.
    pub fn ready(&self) -> Result<(), Error> {
        let status = STATUS_ACKNOWLEDGE | STATUS_DRIVER | STATUS_FEATURES_OK | STATUS_DRIVER_OK;
        self.common.write8(0x14, status)
    }

    /// Confirm device quiescence before DMA pages are reclaimed.
    ///
    /// Writing a zero device status is the virtio reset handshake: a device
    /// that reads back zero has stopped consuming its queues and must not
    /// issue further DMA. The poll is bounded and does not sleep, so it is
    /// safe from a task context but never from an IRQ lock.
    pub fn quiesce(&self) -> Result<(), Error> {
        self.common.write8(0x14, 0)?;
        for _ in 0..POLL_LIMIT {
            if self.common.read8(0x14)? == 0 {
                return Ok(());
            }
            core::hint::spin_loop();
        }
        Err(Error::Timeout)
    }

    /// Features accepted during device negotiation. Drivers use this to
    /// select optional protocol paths without guessing from device identity.
    pub const fn negotiated_features(&self) -> u64 {
        self.negotiated_features
    }

    /// Send a device-readable request and wait for the device-writable
    /// response; returns the bytes the device wrote.
    pub fn exchange(
        &self,
        queue: &mut Queue,
        request: (u64, u32),
        response: (u64, u32),
    ) -> Result<u32, Error> {
        if self.irq_wait_enabled {
            if let (Some(lease), Some(waiter)) = (self.completion_irq, crate::task::device_event_waiter()) {
                let vector = lease.vector.vector;
                if crate::interrupts::set_pci_vector_waiter(vector, waiter) {
                    let result = self.exchange_with_irq(queue, request, response, vector);
                    let _ = crate::interrupts::clear_pci_vector_waiter(vector, waiter);
                    return result;
                }
            }
        }
        self.submit(queue, request, response)?;
        for _ in 0..POLL_LIMIT {
            if let Some(written) = Self::try_complete(queue)? {
                return Ok(written);
            }
            core::hint::spin_loop();
        }
        Err(Error::Timeout)
    }

    #[cfg(feature = "stage20-14-test")]
    pub(crate) fn completion_irq_count(&self) -> Option<u64> {
        self.completion_irq
            .filter(|_| self.irq_wait_enabled)
            .map(|lease| crate::interrupts::pci_device_irq_count(lease.vector.vector))
    }

    fn exchange_with_irq(
        &self,
        queue: &mut Queue,
        request: (u64, u32),
        response: (u64, u32),
        vector: u8,
    ) -> Result<u32, Error> {
        let deadline = crate::timer::ticks().saturating_add(100);
        let mut observed = crate::interrupts::pci_device_irq_count(vector);
        self.submit(queue, request, response)?;
        loop {
            let delivered = crate::interrupts::pci_device_irq_count(vector);
            if delivered != observed {
                observed = delivered;
                if let Some(written) = Self::try_complete(queue)? {
                    return Ok(written);
                }
            }
            if crate::timer::ticks() >= deadline {
                return Err(Error::Timeout);
            }
            // The waiter was registered before the kick. The scheduler
            // latches a signal that arrives between the check and the wait.
            crate::task::wait_for_event_until(deadline);
        }
    }

    fn submit(
        &self,
        queue: &mut Queue,
        request: (u64, u32),
        response: (u64, u32),
    ) -> Result<(), Error> {
        // This queue shares one descriptor chain and one response buffer.
        // A timed-out request still owns both until reset.
        if queue.next_avail != queue.last_used {
            return Err(Error::InvalidCompletion);
        }
        let page = paging::map_mmio(queue.notify & !0xfff).map_err(|_| Error::MmioUnavailable)?;
        queue.write_desc(0, request.0, request.1, DESC_F_NEXT, 1);
        queue.write_desc(1, response.0, response.1, DESC_F_WRITE, 0);
        let slot = usize::from(queue.next_avail % QUEUE_SIZE);
        {
            let bytes = queue.memory.bytes_mut();
            let entry = AVAIL_OFFSET + 4 + slot * 2;
            bytes[entry..entry + 2].copy_from_slice(&0u16.to_le_bytes());
            fence(Ordering::Release);
            let next = queue.next_avail.wrapping_add(1);
            bytes[AVAIL_OFFSET + 2..AVAIL_OFFSET + 4].copy_from_slice(&next.to_le_bytes());
        }
        queue.next_avail = queue.next_avail.wrapping_add(1);
        fence(Ordering::SeqCst);
        // SAFETY: the queue's mapped notification register.
        unsafe { ptr::write_volatile((page + (queue.notify & 0xfff)) as *mut u16, queue.index) };
        Ok(())
    }

    fn try_complete(queue: &mut Queue) -> Result<Option<u32>, Error> {
        #[cfg(feature = "stage20-14-recovery-test")]
        if queue.completion_fault == Some(CompletionFault::Missing) {
            return Ok(None);
        }
        let used_ring = (queue.memory.virtual_address as usize + USED_OFFSET) as *const u8;
        // SAFETY: the used ring is mapped DMA memory and the index is aligned.
        let used = u16::from_le(unsafe { used_ring.add(2).cast::<u16>().read_volatile() });
        if used == queue.last_used {
            return Ok(None);
        }
        if used != queue.last_used.wrapping_add(1) || used != queue.next_avail {
            return Err(Error::InvalidCompletion);
        }

        fence(Ordering::Acquire);
        let slot = usize::from(queue.last_used % QUEUE_SIZE);
        let entry = 4 + slot * 8;
        // SAFETY: this entry is within the mapped ring and the device published
        // it before advancing the used index.
        let descriptor = u32::from_le(unsafe {
            used_ring.add(entry).cast::<u32>().read_volatile()
        });
        #[cfg(feature = "stage20-14-recovery-test")]
        let descriptor = if queue.completion_fault == Some(CompletionFault::WrongDescriptor) {
            1
        } else {
            descriptor
        };
        if descriptor != 0 {
            return Err(Error::InvalidCompletion);
        }
        // SAFETY: this is the aligned length field in the same used entry.
        let written = u32::from_le(unsafe {
            used_ring.add(entry + 4).cast::<u32>().read_volatile()
        });
        #[cfg(feature = "stage20-14-recovery-test")]
        let written = if queue.completion_fault == Some(CompletionFault::ShortReply) {
            0
        } else {
            written
        };
        queue.last_used = used;
        Ok(Some(written))
    }
}
