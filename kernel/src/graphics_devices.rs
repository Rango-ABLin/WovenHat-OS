//! Bounded graphics device/driver registry (G1 foundation).
//!
//! In-kernel registry only. Tracks known graphics backends/devices and owning
//! drivers. Fixed-capacity, no allocation in query paths. Userspace can register
//! dynamic driver descriptors (metadata only, no code/DMA/MMIO) when authorized.

use crate::irq_lock::PreemptMutex as Mutex;

pub const MAX_DRIVERS: usize = 16;
pub const MAX_DEVICES: usize = 16;
pub const MAX_NAME: usize = 32;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum DriverKind {
    Framebuffer = 1,
    VirtioGpu2d = 2,
    SoftwareRenderer = 3,
    Userspace = 100,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum DeviceKind {
    Framebuffer = 1,
    VirtioGpuPci = 2,
    SoftwareHeadless = 3,
    Userspace = 100,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum DeviceState {
    Discovered = 1,
    Ready = 2,
    Active = 3,
    Failed = 4,
    Lost = 5,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DriverCaps(pub u32);
impl DriverCaps {
    pub const NONE: Self = Self(0);
    pub const SCANOUT: Self = Self(1 << 0);
    pub const PRESENT: Self = Self(1 << 1);
    pub const CURSOR: Self = Self(1 << 2);
    pub const HOTPLUG: Self = Self(1 << 3);
    pub const SOFTWARE: Self = Self(1 << 4);
    pub const MODES: Self = Self(1 << 5);
    pub const USERSPACE: Self = Self(1 << 16);
    pub fn bits(self) -> u32 { self.0 }
    pub fn from_bits_truncate(bits: u32) -> Self { Self(bits & 0x0001_007f) }
}

#[derive(Clone, Copy, Debug)]
pub struct DriverInfo {
    pub id: u16,
    pub kind: DriverKind,
    pub caps: DriverCaps,
    pub name: [u8; MAX_NAME],
    pub owner_pid: u64, // 0 = kernel builtin
    pub module_handle: u64, // 0 = none/builtin, else runtime module handle
}

#[derive(Clone, Copy, Debug)]
pub struct DeviceInfo {
    pub id: u16,
    pub kind: DeviceKind,
    pub state: DeviceState,
    pub driver_id: u16,
    pub width: u32,
    pub height: u32,
    pub name: [u8; MAX_NAME],
    pub present: bool,
    pub owner_pid: u64, // 0 = kernel builtin
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RegistryStats {
    pub drivers_registered: u32,
    pub devices_registered: u32,
    pub devices_ready: u32,
    pub devices_active: u32,
    pub active_device_id: u32,
    pub active_driver_id: u32,
}

/// Fixed-size userspace-visible driver record (no pointers).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DriverRecord {
    pub abi_version: u16,
    pub id: u16,
    pub kind: u16,
    pub reserved: u16,
    pub caps: u32,
    pub owner_pid: u64,
    pub name: [u8; 32],
}

/// Fixed-size userspace-visible device record (no pointers).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DeviceRecord {
    pub abi_version: u16,
    pub id: u16,
    pub kind: u16,
    pub state: u16,
    pub driver_id: u16,
    pub reserved: u16,
    pub width: u32,
    pub height: u32,
    pub owner_pid: u64,
    pub name: [u8; 32],
}

fn name_bytes(name: &[u8]) -> [u8; MAX_NAME] {
    let mut out = [0u8; MAX_NAME];
    let n = name.len().min(MAX_NAME);
    out[..n].copy_from_slice(&name[..n]);
    out
}

fn name_eq(a: &[u8; MAX_NAME], b: &[u8; MAX_NAME]) -> bool { a == b }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RegisterError {
    InvalidName,
    InvalidKind,
    NameExists,
    NoSpace,
    NotFound,
    NotOwner,
    Busy,
    InvalidModule,
    InvalidState,
}

struct Registry {
    drivers: [Option<DriverInfo>; MAX_DRIVERS],
    devices: [Option<DeviceInfo>; MAX_DEVICES],
    next_driver_id: u16,
    next_device_id: u16,
}

impl Registry {
    const fn new() -> Self {
        Self {
            drivers: [None; MAX_DRIVERS],
            devices: [None; MAX_DEVICES],
            next_driver_id: 1,
            next_device_id: 1,
        }
    }

    fn register_driver_inner(&mut self, kind: DriverKind, caps: DriverCaps, name: [u8; MAX_NAME], owner_pid: u64, module_handle: u64) -> Result<u16, RegisterError> {
        if name[0] == 0 { return Err(RegisterError::InvalidName); }
        if let Some(existing) = self.drivers.iter_mut().flatten().find(|d| name_eq(&d.name, &name)) {
            if existing.owner_pid == owner_pid && existing.kind == kind {
                existing.caps = caps;
                if module_handle != 0 { existing.module_handle = module_handle; }
                return Ok(existing.id);
            }
            return Err(RegisterError::NameExists);
        }
        let slot = self.drivers.iter_mut().find(|s| s.is_none()).ok_or(RegisterError::NoSpace)?;
        let id = self.next_driver_id;
        self.next_driver_id = self.next_driver_id.saturating_add(1).max(1);
        *slot = Some(DriverInfo { id, kind, caps, name, owner_pid, module_handle });
        Ok(id)
    }

    fn register_device_inner(&mut self, kind: DeviceKind, name: [u8; MAX_NAME], width: u32, height: u32, owner_pid: u64) -> Result<u16, RegisterError> {
        if name[0] == 0 { return Err(RegisterError::InvalidName); }
        if let Some(existing) = self.devices.iter_mut().flatten().find(|d| name_eq(&d.name, &name)) {
            if existing.owner_pid != owner_pid { return Err(RegisterError::NameExists); }
            existing.width = width;
            existing.height = height;
            existing.present = true;
            if existing.state == DeviceState::Lost { existing.state = DeviceState::Discovered; }
            return Ok(existing.id);
        }
        let slot = self.devices.iter_mut().find(|s| s.is_none()).ok_or(RegisterError::NoSpace)?;
        let id = self.next_device_id;
        self.next_device_id = self.next_device_id.saturating_add(1).max(1);
        *slot = Some(DeviceInfo {
            id, kind, state: DeviceState::Discovered, driver_id: 0,
            width, height, name, present: true, owner_pid,
        });
        Ok(id)
    }

    fn bind(&mut self, device_id: u16, driver_id: u16) -> bool {
        let driver_ok = self.drivers.iter().flatten().any(|d| d.id == driver_id);
        if !driver_ok { return false; }
        let Some(dev) = self.devices.iter_mut().flatten().find(|d| d.id == device_id) else { return false; };
        dev.driver_id = driver_id;
        if dev.state == DeviceState::Discovered { dev.state = DeviceState::Ready; }
        true
    }

    fn set_active(&mut self, device_id: u16) -> bool {
        let mut found = false;
        for dev in self.devices.iter_mut().flatten() {
            if dev.id == device_id {
                dev.state = DeviceState::Active;
                found = true;
            } else if dev.state == DeviceState::Active {
                dev.state = DeviceState::Ready;
            }
        }
        found
    }

    fn unregister_driver(&mut self, id: u16, owner_pid: u64) -> Result<(), RegisterError> {
        let Some(slot) = self.drivers.iter_mut().find(|s| s.as_ref().map(|d| d.id == id).unwrap_or(false)) else {
            return Err(RegisterError::NotFound);
        };
        let Some(driver) = slot.as_ref() else { return Err(RegisterError::NotFound); };
        if driver.owner_pid == 0 || driver.owner_pid != owner_pid { return Err(RegisterError::NotOwner); }
        // Do not remove if any device is actively bound.
        if self.devices.iter().flatten().any(|d| d.driver_id == id && matches!(d.state, DeviceState::Active)) {
            return Err(RegisterError::Busy);
        }
        for dev in self.devices.iter_mut().flatten() {
            if dev.driver_id == id { dev.driver_id = 0; if dev.state == DeviceState::Ready { dev.state = DeviceState::Discovered; } }
        }
        *slot = None;
        Ok(())
    }

    fn unregister_device(&mut self, id: u16, owner_pid: u64) -> Result<(), RegisterError> {
        let Some(slot) = self.devices.iter_mut().find(|s| s.as_ref().map(|d| d.id == id).unwrap_or(false)) else {
            return Err(RegisterError::NotFound);
        };
        let Some(dev) = slot.as_ref() else { return Err(RegisterError::NotFound); };
        if dev.owner_pid == 0 || dev.owner_pid != owner_pid { return Err(RegisterError::NotOwner); }
        if dev.state == DeviceState::Active { return Err(RegisterError::Busy); }
        *slot = None;
        Ok(())
    }

    fn release_owner(&mut self, owner_pid: u64) {
        for dev in self.devices.iter_mut() {
            if dev.as_ref().map(|d| d.owner_pid == owner_pid).unwrap_or(false) {
                *dev = None;
            }
        }
        for drv in self.drivers.iter_mut() {
            if drv.as_ref().map(|d| d.owner_pid == owner_pid).unwrap_or(false) {
                *drv = None;
            }
        }
        for dev in self.devices.iter_mut().flatten() {
            if dev.driver_id != 0 && !self.drivers.iter().flatten().any(|d| d.id == dev.driver_id) {
                dev.driver_id = 0;
                if matches!(dev.state, DeviceState::Ready | DeviceState::Active) { dev.state = DeviceState::Discovered; }
            }
            if dev.state == DeviceState::Active && !self.drivers.iter().flatten().any(|d| d.id == dev.driver_id) {
                dev.state = DeviceState::Discovered;
            }
        }
    }

    fn stats(&self) -> RegistryStats {
        let mut out = RegistryStats::default();
        for _d in self.drivers.iter().flatten() { out.drivers_registered += 1; }
        for d in self.devices.iter().flatten() {
            out.devices_registered += 1;
            if matches!(d.state, DeviceState::Ready | DeviceState::Active) { out.devices_ready += 1; }
            if d.state == DeviceState::Active {
                out.devices_active += 1;
                out.active_device_id = d.id as u32;
                out.active_driver_id = d.driver_id as u32;
            }
        }
        out
    }
}

static REGISTRY: Mutex<Registry> = Mutex::with_rank(Registry::new(), 11);
static BOOTSTRAPPED: Mutex<bool> = Mutex::with_rank(false, 11);

fn register_builtin_drivers_locked(reg: &mut Registry) {
    let _ = reg.register_driver_inner(DriverKind::Framebuffer, DriverCaps(DriverCaps::SCANOUT.0 | DriverCaps::PRESENT.0 | DriverCaps::MODES.0), name_bytes(b"framebuffer"), 0, 0);
    let _ = reg.register_driver_inner(DriverKind::VirtioGpu2d, DriverCaps(DriverCaps::SCANOUT.0 | DriverCaps::PRESENT.0 | DriverCaps::HOTPLUG.0 | DriverCaps::MODES.0), name_bytes(b"virtio-gpu-2d"), 0, 0);
    let _ = reg.register_driver_inner(DriverKind::SoftwareRenderer, DriverCaps(DriverCaps::SOFTWARE.0 | DriverCaps::PRESENT.0), name_bytes(b"software-renderer"), 0, 0);
}

pub fn register_builtin_drivers() {
    let mut reg = REGISTRY.lock();
    register_builtin_drivers_locked(&mut reg);
}

pub fn bootstrap_from_runtime() {
    let (w, h) = crate::compositor::dimensions().unwrap_or((0, 0));
    #[cfg(any(not(feature = "qemu-test"), feature = "stage20-14-test", feature = "stage20-14b-test"))]
    let virtio_present = crate::virtio_gpu::Gpu::device_present();
    #[cfg(not(any(not(feature = "qemu-test"), feature = "stage20-14-test", feature = "stage20-14b-test")))]
    let virtio_present = false;

    let mut reg = REGISTRY.lock();
    register_builtin_drivers_locked(&mut reg);
    if w > 0 && h > 0 {
        if let Ok(dev_id) = reg.register_device_inner(DeviceKind::Framebuffer, name_bytes(b"boot-framebuffer"), w, h, 0) {
            let driver_id = reg.drivers.iter().flatten().find(|d| d.kind == DriverKind::Framebuffer).map(|d| d.id).unwrap_or(0);
            if driver_id != 0 {
                let _ = reg.bind(dev_id, driver_id);
                let _ = reg.set_active(dev_id);
            }
        }
    }
    if virtio_present {
        if let Ok(dev_id) = reg.register_device_inner(DeviceKind::VirtioGpuPci, name_bytes(b"virtio-gpu0"), w, h, 0) {
            let driver_id = reg.drivers.iter().flatten().find(|d| d.kind == DriverKind::VirtioGpu2d).map(|d| d.id).unwrap_or(0);
            if driver_id != 0 { let _ = reg.bind(dev_id, driver_id); }
        }
    }
}

pub fn ensure_bootstrapped() {
    let mut boot = BOOTSTRAPPED.lock();
    if *boot { return; }
    *boot = true;
    drop(boot);
    bootstrap_from_runtime();
}

pub fn stats() -> RegistryStats { ensure_bootstrapped(); REGISTRY.lock().stats() }
pub fn device_count() -> usize { ensure_bootstrapped(); REGISTRY.lock().devices.iter().flatten().count() }
pub fn driver_count() -> usize { ensure_bootstrapped(); REGISTRY.lock().drivers.iter().flatten().count() }

pub fn snapshot_drivers(out: &mut [DriverRecord]) -> usize {
    ensure_bootstrapped();
    let reg = REGISTRY.lock();
    let mut n = 0usize;
    for d in reg.drivers.iter().flatten() {
        if n >= out.len() { break; }
        out[n] = DriverRecord {
            abi_version: 1, id: d.id, kind: d.kind as u16, reserved: 0,
            caps: d.caps.bits(), owner_pid: d.owner_pid, name: d.name,
        };
        n += 1;
    }
    n
}

pub fn snapshot_devices(out: &mut [DeviceRecord]) -> usize {
    ensure_bootstrapped();
    let reg = REGISTRY.lock();
    let mut n = 0usize;
    for d in reg.devices.iter().flatten() {
        if n >= out.len() { break; }
        out[n] = DeviceRecord {
            abi_version: 1, id: d.id, kind: d.kind as u16, state: d.state as u16,
            driver_id: d.driver_id, reserved: 0, width: d.width, height: d.height,
            owner_pid: d.owner_pid, name: d.name,
        };
        n += 1;
    }
    n
}

pub fn register_driver_userspace(owner_pid: u64, kind: u16, caps: u32, name: &[u8], module_handle: u64) -> Result<u16, RegisterError> {
    ensure_bootstrapped();
    let kind = match kind {
        x if x == DriverKind::Userspace as u16 => DriverKind::Userspace,
        x if x == DriverKind::SoftwareRenderer as u16 => DriverKind::SoftwareRenderer,
        _ => return Err(RegisterError::InvalidKind),
    };
    let mut reg = REGISTRY.lock();
    reg.register_driver_inner(kind, DriverCaps::from_bits_truncate(caps), name_bytes(name), owner_pid, module_handle)
}

pub fn register_device_userspace(owner_pid: u64, kind: u16, name: &[u8], width: u32, height: u32) -> Result<u16, RegisterError> {
    ensure_bootstrapped();
    let kind = match kind {
        x if x == DeviceKind::Userspace as u16 => DeviceKind::Userspace,
        x if x == DeviceKind::SoftwareHeadless as u16 => DeviceKind::SoftwareHeadless,
        _ => return Err(RegisterError::InvalidKind),
    };
    let mut reg = REGISTRY.lock();
    reg.register_device_inner(kind, name_bytes(name), width, height, owner_pid)
}

pub fn bind_device_userspace(owner_pid: u64, device_id: u16, driver_id: u16) -> Result<(), RegisterError> {
    ensure_bootstrapped();
    let mut reg = REGISTRY.lock();
    // Only allow binding userspace-owned device to userspace-owned driver (or builtin driver only if device is kernel-owned? no).
    let Some(driver_owner) = reg.drivers.iter().flatten().find(|d| d.id == driver_id).map(|d| d.owner_pid) else { return Err(RegisterError::NotFound); };
    let Some((dev_owner, dev_state)) = reg.devices.iter().flatten().find(|d| d.id == device_id).map(|d| (d.owner_pid, d.state)) else { return Err(RegisterError::NotFound); };
    if driver_owner != owner_pid || dev_owner != owner_pid { return Err(RegisterError::NotOwner); }
    if matches!(dev_state, DeviceState::Active) { return Err(RegisterError::Busy); }
    if !reg.bind(device_id, driver_id) { return Err(RegisterError::InvalidState); }
    Ok(())
}

pub fn unregister_driver_userspace(owner_pid: u64, id: u16) -> Result<(), RegisterError> {
    ensure_bootstrapped();
    REGISTRY.lock().unregister_driver(id, owner_pid)
}

pub fn unregister_device_userspace(owner_pid: u64, id: u16) -> Result<(), RegisterError> {
    ensure_bootstrapped();
    REGISTRY.lock().unregister_device(id, owner_pid)
}

pub fn driver_module_handle(id: u16) -> Option<u64> {
    ensure_bootstrapped();
    REGISTRY.lock().drivers.iter().flatten().find(|d| d.id == id).map(|d| d.module_handle)
}

pub fn is_runtime_module_live_for_current(owner_pid: u64, module_handle: u64) -> bool {
    if module_handle == 0 { return false; }
    let Some((index, generation)) = decode_runtime_module_handle_local(module_handle) else { return false; };
    // module handle is valid only for current process; owner check is done by caller.
    let _ = owner_pid;
    crate::task::dynamic_module_live_current(index, generation)
}

fn decode_runtime_module_handle_local(handle: u64) -> Option<(usize, u32)> {
    let generation = u32::try_from(handle >> 32).ok().filter(|g| *g != 0)?;
    let slot = u32::try_from(handle & 0xffff_ffff).ok()?;
    let index = usize::try_from(slot.checked_sub(1)?).ok()?;
    (index < crate::userspace::MAX_DYNAMIC_MODULES).then_some((index, generation))
}


pub fn release_owner(owner_pid: u64) {
    if owner_pid == 0 { return; }
    ensure_bootstrapped();
    REGISTRY.lock().release_owner(owner_pid);
}

pub fn release_runtime_module(owner_pid: u64, module_handle: u64) {
    if owner_pid == 0 || module_handle == 0 { return; }
    ensure_bootstrapped();
    let mut reg = REGISTRY.lock();
    // Unbind/drop userspace drivers/devices tied to this module handle.
    let mut removed_driver_ids = [0u16; MAX_DRIVERS];
    let mut n = 0usize;
    for slot in reg.drivers.iter_mut() {
        if let Some(d) = slot.as_ref() {
            if d.owner_pid == owner_pid && d.module_handle == module_handle {
                removed_driver_ids[n] = d.id;
                n += 1;
                *slot = None;
            }
        }
    }
    for dev in reg.devices.iter_mut().flatten() {
        if dev.owner_pid == owner_pid && removed_driver_ids[..n].contains(&dev.driver_id) {
            dev.driver_id = 0;
            if matches!(dev.state, DeviceState::Active | DeviceState::Ready) {
                dev.state = DeviceState::Discovered;
            }
        }
    }
}

