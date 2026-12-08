//! Opt-in legacy VT-d domain for the single-bus Stage 20.14 QEMU fixture.
//! The GPU can reach only a permanently private DMA arena. Enumerated
//! non-GPU requesters retain pass-through so the boot disk keeps working.
use core::{
    ptr,
    sync::atomic::{fence, Ordering},
};

use crate::{irq_lock::IrqMutex, memory, paging};

const PAGE: usize = 4096;
const LEAVES: usize = 4;
const ARENA_PAGES: usize = LEAVES * 512;
const TABLE_PAGES: usize = 4 + LEAVES;
const ARENA_IOVA: u64 = 0x4000_0000;
pub(crate) const UNMAPPED_TEST_IOVA: u64 = ARENA_IOVA - PAGE as u64;
const TE: u32 = 1 << 31;
const SRTP: u32 = 1 << 30;
const BUSY: u64 = 1 << 63;
const READ_WRITE: u64 = 3;
const PRESENT: u64 = 1;
const AW_39: u64 = 1;

struct Arena {
    physical: u64,
    registers: u64,
    source_id: u16,
    capability: u64,
    allocated: [bool; ARENA_PAGES],
}

static ARENA: IrqMutex<Option<Arena>> = IrqMutex::with_rank(None, 20);

struct Registers(u64);

impl Registers {
    fn read32(&self, offset: u64) -> u32 {
        // SAFETY: the validated VT-d page is mapped as MMIO and offsets are aligned.
        unsafe { ptr::read_volatile((self.0 + offset) as *const u32) }
    }

    fn read64(&self, offset: u64) -> u64 {
        // SAFETY: the validated VT-d page is mapped as MMIO and offsets are aligned.
        unsafe { ptr::read_volatile((self.0 + offset) as *const u64) }
    }

    fn write32(&self, offset: u64, value: u32) {
        // SAFETY: this fixture owns the validated VT-d register page.
        unsafe { ptr::write_volatile((self.0 + offset) as *mut u32, value) };
    }

    fn write64(&self, offset: u64, value: u64) {
        // SAFETY: this fixture owns the validated VT-d register page.
        unsafe { ptr::write_volatile((self.0 + offset) as *mut u64, value) };
    }
}

fn poll(mut ready: impl FnMut() -> bool) -> bool {
    (0..1_000_000).any(|_| {
        core::hint::spin_loop();
        ready()
    })
}

pub fn initialize(
    dmar: &super::acpi::Dmar,
    route: &super::acpi::DmarRoute,
    gpu: super::pci::Device,
    inventory: super::pci::Summary,
) -> Result<(), &'static str> {
    let hypervisor = core::arch::x86_64::__cpuid(0x4000_0000);
    if [hypervisor.ebx, hypervisor.ecx, hypervisor.edx]
        != [0x5447_4354, 0x4354_4743, 0x4743_5447]
    {
        return Err("the isolation fixture requires QEMU TCG");
    }
    if gpu.segment != 0 || gpu.bus != 0 || inventory.truncated
        || route.reserved_count != 0 || dmar.reserved.iter().any(Option::is_some)
        || dmar.units.iter().flatten().count() != 1 || dmar.other_records != 0
        || dmar.address_bits < 39 || route.unit_base != 0xfed9_0000
    {
        return Err("unsupported VT-d fixture topology");
    }
    let mut requesters = [false; 256];
    for index in 0..usize::from(inventory.recorded) {
        let device = super::pci::device(index).ok_or("incomplete PCI inventory")?;
        if device.segment != 0 || device.bus != 0 {
            return Err("additional PCI buses require their own contexts");
        }
        requesters[usize::from(device.device) * 8 + usize::from(device.function)] = true;
    }
    if (0..usize::from(inventory.recorded))
        .filter_map(super::pci::device)
        .filter(|device| device.vendor_id == 0x1af4 && device.device_id == 0x1050)
        .count() != 1
    {
        return Err("exactly one VirtIO GPU is required");
    }
    let source_id = (u16::from(gpu.device) << 3) | u16::from(gpu.function);
    let registers = Registers(paging::map_mmio(route.unit_base).map_err(|_| "VT-d MMIO unavailable")?);
    let capability = registers.read64(0x08);
    let extended = registers.read64(0x10);
    let iotlb = ((extended >> 8) & 0x3ff) * 16 + 8;
    let fault_record = ((capability >> 24) & 0x3ff) * 16;
    if registers.read32(0x00) & 0xff == 0
        || capability & (1 << 9) == 0 // 39-bit adjusted guest width.
        || extended & (1 << 6) == 0 // Legacy pass-through context support.
        || !(0xf8..=0xff8).contains(&iotlb)
        || !(0x100..=0xff0).contains(&fault_record)
        || registers.read32(0x1c) & (TE | (1 << 26) | (1 << 25)) != 0
    {
        return Err("unsupported or active VT-d unit");
    }
    let offset = paging::physical_memory_offset().ok_or("no physical direct map")?;
    let tables = memory::allocate_contiguous_frames(TABLE_PAGES).ok_or("no VT-d table frames")?
        .start_address().as_u64();
    let arena = memory::allocate_contiguous_frames(ARENA_PAGES).ok_or("no private GPU DMA arena")?
        .start_address().as_u64();
    let table_va = offset.checked_add(tables).ok_or("VT-d table address overflow")?;
    let phys = |page: usize| tables + (page * PAGE) as u64;
    // SAFETY: these contiguous pages remain permanently owned by the fixture.
    let entries = unsafe { core::slice::from_raw_parts_mut(table_va as *mut u64, TABLE_PAGES * PAGE / 8) };
    entries.fill(0);
    let entry = |page: usize, index: usize| page * PAGE / 8 + index;
    entries[entry(0, 0)] = phys(1) | PRESENT;
    for (sid, _) in requesters.into_iter().enumerate().filter(|(_, present)| *present) {
        let (low, high) = if sid == usize::from(source_id) {
            (phys(2) | PRESENT, (1 << 8) | AW_39)
        } else {
            ((2 << 2) | PRESENT, AW_39)
        };
        entries[entry(1, sid * 2)] = low;
        entries[entry(1, sid * 2 + 1)] = high;
    }
    entries[entry(2, 1)] = phys(3) | READ_WRITE;
    for leaf in 0..LEAVES {
        entries[entry(3, leaf)] = phys(4 + leaf) | READ_WRITE;
        for index in 0..512 {
            entries[entry(4 + leaf, index)] = (arena + ((leaf * 512 + index) * PAGE) as u64) | READ_WRITE;
        }
    }
    fence(Ordering::SeqCst);
    registers.write32(0x38, 1 << 31); // Keep expected fault reports in the record.
    registers.write64(0x20, tables);
    registers.write32(0x18, SRTP);
    if !poll(|| registers.read32(0x1c) & SRTP != 0) {
        return Err("VT-d root pointer was not accepted");
    }
    registers.write64(0x28, BUSY | (1 << 61));
    if !poll(|| registers.read64(0x28) & BUSY == 0) {
        return Err("VT-d context invalidation timed out");
    }
    registers.write64(iotlb, BUSY | (1 << 60));
    if !poll(|| registers.read64(iotlb) & BUSY == 0) {
        return Err("VT-d IOTLB invalidation timed out");
    }
    registers.write32(0x18, TE);
    if !poll(|| registers.read32(0x1c) & TE != 0) {
        return Err("VT-d translation did not enable");
    }
    *ARENA.lock() = Some(Arena {
        physical: arena, registers: registers.0, source_id, capability,
        allocated: [false; ARENA_PAGES],
    });
    crate::serial::write_line(format_args!("[IOMMU] GPU translation active sid={source_id:#06x}"));
    Ok(())
}

pub(crate) fn allocate(pages: usize) -> Option<(u64, u64)> {
    if pages == 0 || pages > ARENA_PAGES {
        return None;
    }
    let mut guard = ARENA.lock();
    let arena = guard.as_mut()?;
    let start = arena.allocated.windows(pages).position(|run| run.iter().all(|page| !page))?;
    arena.allocated[start..start + pages].fill(true);
    let offset = (start * PAGE) as u64;
    Some((arena.physical + offset, ARENA_IOVA + offset))
}

pub(crate) fn release(iova: u64, pages: usize) {
    let mut guard = ARENA.lock();
    let arena = guard.as_mut().expect("DMA arena is initialized");
    let start = ((iova - ARENA_IOVA) / PAGE as u64) as usize;
    // Callers own the run until acknowledged completion or reset. Arena
    // frames never return to the system allocator, including on timeout.
    arena.allocated[start..start + pages].fill(false);
}

pub(crate) fn observed_test_fault() -> bool {
    let guard = ARENA.lock();
    let Some(arena) = guard.as_ref() else { return false; };
    let registers = Registers(arena.registers);
    let offset = ((arena.capability >> 24) & 0x3ff) * 16;
    let high = registers.read64(offset + 8);
    high & BUSY != 0
        && high as u16 == arena.source_id
        && registers.read64(offset) & !0xfff == UNMAPPED_TEST_IOVA
}
