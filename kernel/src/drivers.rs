//! Boot-time driver bring-up (Stage 13.12).
//!
//! Every boot registers the storage, USB and audio drivers with the WovenDriver
//! manager, matches them against the discovered PCI functions, binds the first
//! function each driver accepts (claiming it and its MMIO BARs for the driver's
//! owner token), and only then initializes the controller at that address. A
//! driver whose controller fails to initialize is unbound again, so a failed
//! device never keeps PCI ownership. A missing device or failed driver is
//! reported and never stops the boot.
//!
//! One function per driver: a second controller of the same class stays
//! unbound.
use crate::{
    device::DeviceKind,
    driver::{self, PciMatch},
    hal::pci,
};
#[cfg(feature = "stage31-driver-restart-test")]
use core::sync::atomic::{AtomicU32, Ordering};

/// On-screen bring-up diagnostics for headless real-hardware debugging. The
/// serial lines are always present; only the terminal-visible copy is gated.
#[cfg(feature = "hardware-diagnostics")]
macro_rules! hw_diag {
    ($bytes:expr) => {
        crate::terminal::write_bytes($bytes)
    };
}
#[cfg(not(feature = "hardware-diagnostics"))]
macro_rules! hw_diag {
    ($bytes:expr) => {};
}

/// Owner token for boot-bound drivers ("WD" for WovenDriver, then 13.12).
const OWNER: u32 = 0x5744_0d0c;
#[cfg(feature = "stage31-driver-restart-test")]
static NEXT_OWNER: AtomicU32 = AtomicU32::new(OWNER.wrapping_add(1));

/// What happened to one driver.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// No PCI function matched.
    Absent,
    /// Bound and initialized; the value is driver-specific (sectors for
    /// storage, port count for USB, codec address for audio).
    Ready(u64),
    /// Bound by an earlier bring-up; left as it is.
    AlreadyBound,
    /// A function matched but binding failed; nothing is owned.
    BindFailed,
    /// Bound, but the controller failed to initialize; the binding was
    /// rolled back.
    InitFailed,
}

/// Why a controller restart did not complete. A failed restart never silently
/// rebinds a device with an unquiesced DMA owner.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg(feature = "stage31-driver-restart-test")]
pub enum RestartError {
    UnknownDriver,
    NotBound,
    Unsupported,
    Shutdown,
    Unbind,
    Bind,
    Init,
}

/// One driver's bring-up result and the function it matched.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Driver {
    pub name: &'static str,
    pub address: Option<pci::Address>,
    pub outcome: Outcome,
}

/// The drivers bring-up knows, in the order they are tried.
pub const COUNT: usize = 4;

pub struct Report {
    pub drivers: [Driver; COUNT],
}

struct Spec {
    name: &'static str,
    kind: DeviceKind,
    matcher: PciMatch,
    init: fn(pci::Device) -> Result<u64, ()>,
    #[cfg(feature = "stage31-driver-restart-test")]
    shutdown: fn() -> Result<(), ()>,
}

const fn class(class: u8, subclass: u8, prog_if: Option<u8>) -> PciMatch {
    PciMatch {
        vendor_id: None,
        device_id: None,
        class: Some(class),
        subclass: Some(subclass),
        prog_if,
    }
}

const SPECS: [Spec; COUNT] = [
    Spec {
        name: "nvme0",
        kind: DeviceKind::Block,
        matcher: class(0x01, 0x08, Some(0x02)),
        init: |device| crate::nvme::init_at(device).map_err(|error| init_error("nvme0", error)),
        #[cfg(feature = "stage31-driver-restart-test")]
        shutdown: || crate::nvme::shutdown().map_err(|_| ()),
    },
    Spec {
        name: "ahci0",
        kind: DeviceKind::Block,
        matcher: class(0x01, 0x06, Some(0x01)),
        init: |device| crate::ahci::init_at(device).map_err(|error| init_error("ahci0", error)),
        #[cfg(feature = "stage31-driver-restart-test")]
        shutdown: || crate::ahci::shutdown().map_err(|_| ()),
    },
    Spec {
        name: "xhci0",
        kind: DeviceKind::UsbHost,
        matcher: class(0x0c, 0x03, Some(0x30)),
        init: |device| {
            let (_, ports, _, _) =
                crate::xhci::init_at(device).map_err(|error| init_error("xhci0", error))?;
            // Keyboards and mice into WovenInput. Input is optional: a
            // controller whose input cannot start still serves the bus.
            #[cfg(not(feature = "qemu-test"))]
            match crate::xhci::start_input_deferred("xhci0") {
                Ok(()) => crate::serial::write_line(format_args!(
                    "[DRIVERS] xhci0 input/storage enumeration queued"
                )),
                Err(error) => crate::serial::write_line(format_args!(
                    "[DRIVERS] xhci0 input/storage enumeration unavailable: {:?}",
                    error
                )),
            }
            #[cfg(feature = "qemu-test")]
            match crate::xhci::start_input("xhci0") {
                Ok(input) => {
                    if input.keyboards == 0 && input.mice == 0 {
                        crate::serial::write_line(format_args!(
                            "[DRIVERS] xhci0: no keyboard or mouse found; USB input unavailable (try a USB mouse)"
                        ));
                    } else {
                        crate::serial::write_line(format_args!(
                            "[DRIVERS] xhci0 input: keyboards={} mice={} vector={:#x}",
                            input.keyboards, input.mice, input.vector
                        ));
                    }
                }
                Err(error) => crate::serial::write_line(format_args!(
                    "[DRIVERS] xhci0 input unavailable: {:?}",
                    error
                )),
            }
            Ok(u64::from(ports))
        },
        #[cfg(feature = "stage31-driver-restart-test")]
        shutdown: || crate::xhci::shutdown().map_err(|_| ()),
    },
    Spec {
        name: "hda0",
        kind: DeviceKind::Audio,
        matcher: class(0x04, 0x03, None),
        init: |device| {
            let summary = crate::hda::init_at(device).map_err(|error| init_error("hda0", error))?;
            // WovenAudio playback. Optional: a controller whose output path
            // cannot start is still bound.
            match crate::hda::start_output("hda0") {
                Ok(info) => crate::serial::write_line(format_args!(
                    "[DRIVERS] hda0 audio: playback streams={} vector={:#x}",
                    info.playback_streams, info.vector
                )),
                Err(error) => crate::serial::write_line(format_args!(
                    "[DRIVERS] hda0 audio unavailable: {:?}",
                    error
                )),
            }
            Ok(u64::from(summary.output_streams))
        },
        #[cfg(feature = "stage31-driver-restart-test")]
        shutdown: || crate::hda::shutdown().map_err(|_| ()),
    },
];

/// Log why a driver failed to initialize: the outcome alone says only
/// that it did, which on real hardware leaves nothing to act on.
fn init_error(name: &str, error: impl core::fmt::Debug) {
    crate::serial::write_line(format_args!("[DRIVERS] {} init error: {:?}", name, error));
    hw_diag!(b"[DRIVERS] init error: ");
    hw_diag!(name.as_bytes());
    hw_diag!(b"\n");
}

fn address_of(device: &pci::Device) -> pci::Address {
    pci::Address {
        segment: device.segment,
        bus: device.bus,
        device: device.device,
        function: device.function,
    }
}

/// The discovered function at `address`, read again after binding: admission
/// may have moved its BARs.
fn device_at(address: pci::Address) -> Option<pci::Device> {
    (0..pci::topology::MAX_FUNCTIONS)
        .filter_map(pci::device)
        .find(|device| address_of(device) == address)
}

fn bring_up_one(spec: &Spec) -> Driver {
    let absent = Driver {
        name: spec.name,
        address: None,
        outcome: Outcome::Absent,
    };
    // Registration is idempotent across calls: a name already registered
    // keeps its matcher.
    let _ = driver::register_pci(spec.name, spec.kind, spec.matcher);
    if driver::pci_binding(spec.name).is_some() {
        return Driver {
            address: driver::pci_binding(spec.name),
            outcome: Outcome::AlreadyBound,
            ..absent
        };
    }
    let Some(address) = (0..pci::topology::MAX_FUNCTIONS)
        .filter_map(pci::device)
        .map(|device| address_of(&device))
        .find(|address| driver::matching_pci_driver(*address) == Some(spec.name))
    else {
        return absent;
    };
    let mut result = Driver {
        address: Some(address),
        ..absent
    };
    if let Err(error) = driver::bind_pci(spec.name, address, OWNER) {
        crate::serial::write_line(format_args!(
            "[DRIVERS] {} bind error: {:?} (PCI admission ready: {})",
            spec.name,
            error,
            pci::admission_ready()
        ));
        result.outcome = Outcome::BindFailed;
        return result;
    }
    crate::serial::write_line(format_args!("[DRIVERS] {} init begin", spec.name));
    hw_diag!(b"[DRIVERS] init begin: ");
    hw_diag!(spec.name.as_bytes());
    hw_diag!(b"\n");
    result.outcome = match device_at(address).ok_or(()).and_then(spec.init) {
        Ok(value) => {
            // Listed with the other devices; a name already present (an
            // earlier bring-up) is left as it is.
            let _ = crate::device::register(crate::device::Device {
                name: spec.name,
                kind: spec.kind,
                irq: None,
            });
            crate::serial::write_line(format_args!("[DRIVERS] {} init complete", spec.name));
            hw_diag!(b"[DRIVERS] init complete: ");
            hw_diag!(spec.name.as_bytes());
            hw_diag!(b"\n");
            Outcome::Ready(value)
        }
        Err(()) => {
            // The controller is quiesced by its driver's own failure path;
            // give the function back.
            let _ = driver::unbind_pci_resources(spec.name);
            hw_diag!(b"[DRIVERS] init failed: ");
            hw_diag!(spec.name.as_bytes());
            hw_diag!(b"\n");
            Outcome::InitFailed
        }
    };
    result
}

/// The first ready storage driver, as the primary block device to mount
/// when the boot has no ATA disk (Stages 13.14 and 13.18).
pub fn storage_root(report: &Report) -> Option<(crate::block_io::RootDevice, &'static str)> {
    report
        .drivers
        .iter()
        .find_map(|driver| match (driver.name, driver.outcome) {
            ("nvme0", Outcome::Ready(_)) => Some((crate::block_io::RootDevice::Nvme, driver.name)),
            ("ahci0", Outcome::Ready(_)) => Some((crate::block_io::RootDevice::Ahci, driver.name)),
            _ => None,
        })
        .or_else(|| {
            report
                .drivers
                .iter()
                .find(|driver| {
                    driver.name == "xhci0" && matches!(driver.outcome, Outcome::Ready(_))
                })
                .filter(|_| crate::xhci::usb_disk_info().is_some())
                .map(|driver| (crate::block_io::RootDevice::Usb, driver.name))
        })
}

/// Bind and initialize every known driver once. Call after PCI discovery.
pub fn bring_up() -> Report {
    let mut report = Report {
        drivers: [Driver {
            name: "",
            address: None,
            outcome: Outcome::Absent,
        }; COUNT],
    };
    for (slot, spec) in report.drivers.iter_mut().zip(SPECS.iter()) {
        *slot = bring_up_one(spec);
        log(slot);
    }
    report
}

#[cfg(feature = "stage31-driver-restart-test")]
fn next_owner() -> u32 {
    loop {
        let owner = NEXT_OWNER.fetch_add(1, Ordering::Relaxed);
        if owner != crate::hal::pci::topology::NO_OWNER {
            return owner;
        }
    }
}

/// Quiesce, detach, and reinitialize one controller through its concrete
/// driver lifecycle. The controller-specific shutdown runs before PCI BAR and
/// function release; this ordering prevents a late DMA completion from using
/// a generation that has already been recycled. xHCI deliberately returns
/// `Unsupported` until its HID worker, waiter, and rings have an equivalent
/// teardown protocol.
#[cfg(feature = "stage31-driver-restart-test")]
pub fn restart(name: &'static str) -> Result<Outcome, RestartError> {
    let spec = SPECS
        .iter()
        .find(|spec| spec.name == name)
        .ok_or(RestartError::UnknownDriver)?;
    let address = driver::pci_binding(name).ok_or(RestartError::NotBound)?;
    if (spec.shutdown)().is_err() {
        return Err(if name == "xhci0" {
            RestartError::Unsupported
        } else {
            RestartError::Shutdown
        });
    }
    driver::unbind_pci_resources(name).map_err(|_| RestartError::Unbind)?;
    let device = device_at(address).ok_or(RestartError::Bind)?;
    let owner = next_owner();
    if driver::bind_pci(name, address, owner).is_err() {
        return Err(RestartError::Bind);
    }
    match (spec.init)(device) {
        Ok(value) => {
            crate::serial::write_line(format_args!(
                "[DRIVERS] {} restarted with owner={:#x}",
                name, owner
            ));
            Ok(Outcome::Ready(value))
        }
        Err(()) => {
            let _ = (spec.shutdown)();
            let _ = driver::unbind_pci_resources(name);
            Err(RestartError::Init)
        }
    }
}

#[cfg(feature = "stage31-driver-restart-test")]
pub fn restart_self_test() -> bool {
    let mut order = ["nvme0", "ahci0", "xhci0", "hda0"];
    let mut seed = 0x51a7e_u32;
    for index in (1..order.len()).rev() {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        order.swap(index, (seed as usize) % (index + 1));
    }
    crate::serial::write_line(format_args!(
        "[S31 DRIVER] randomized restart order seed=0x51a7e: {} {} {} {}",
        order[0], order[1], order[2], order[3]
    ));
    for name in order {
        match restart(name) {
            Ok(Outcome::Ready(value)) => crate::serial::write_line(format_args!(
                "[S31 DRIVER] {} restart: PASSED value={}",
                name, value
            )),
            result => {
                crate::serial::write_line(format_args!(
                    "[S31 DRIVER] {} restart: FAILED result={:?}",
                    name, result
                ));
                return false;
            }
        }
    }
    crate::serial::write_line(format_args!(
        "[S31 DRIVER] controller-owned restart: PASSED"
    ));
    true
}

fn log(driver: &Driver) {
    match (driver.address, driver.outcome) {
        (None, _) => crate::serial::write_line(format_args!("[DRIVERS] {}: absent", driver.name)),
        (Some(at), outcome) => crate::serial::write_line(format_args!(
            "[DRIVERS] {} at {:04x}:{:02x}:{:02x}.{}: {:?}",
            driver.name, at.segment, at.bus, at.device, at.function, outcome
        )),
    }
}

/// Stage 13.12 acceptance: bring-up, checked against the driver manager and
/// the device registry rather than against bring-up's own report alone.
#[cfg(feature = "stage13-12-test")]
pub fn self_test() -> bool {
    use crate::block::BlockDevice;

    fn step(name: &str, ok: bool) -> bool {
        crate::serial::write_line(format_args!(
            "[S13.12] {} {}",
            name,
            if ok { "PASS" } else { "FAIL" }
        ));
        ok
    }
    /// Write a pattern to the last sector, read it back, restore it.
    fn round_trip(disk: &mut dyn BlockDevice) -> bool {
        let lba = disk.sector_count().saturating_sub(1);
        let mut original = [0u8; crate::block::SECTOR_SIZE];
        let mut pattern = [0u8; crate::block::SECTOR_SIZE];
        for (index, byte) in pattern.iter_mut().enumerate() {
            *byte = (index as u8) ^ 0x5a;
        }
        let mut back = [0u8; crate::block::SECTOR_SIZE];
        disk.read_sector(lba, &mut original).is_ok()
            && disk.write_sector(lba, &pattern).is_ok()
            && disk.flush().is_ok()
            && disk.read_sector(lba, &mut back).is_ok()
            && back == pattern
            && disk.write_sector(lba, &original).is_ok()
            && disk.flush().is_ok()
    }

    let first = bring_up();
    let mut ok = true;
    for (driver, spec) in first.drivers.iter().zip(SPECS.iter()) {
        let registered = crate::device::find(spec.name);
        let consistent = match driver.outcome {
            Outcome::Ready(_) => {
                let class_ok = driver
                    .address
                    .and_then(device_at)
                    .is_some_and(|device| spec.matcher.matches(device));
                class_ok
                    && driver::pci_binding(spec.name) == driver.address
                    && driver::pci_bar_leases(spec.name) >= 1
                    && registered.is_some_and(|device| device.kind == spec.kind)
            }
            // Nothing owned and nothing listed.
            Outcome::Absent | Outcome::InitFailed | Outcome::BindFailed => {
                driver::pci_binding(spec.name).is_none() && registered.is_none()
            }
            Outcome::AlreadyBound => false,
        };
        let label = alloc::format!(
            "{} {:?} matches the driver manager and registry",
            spec.name,
            driver.outcome
        );
        ok &= step(&label, consistent);
    }
    if first.drivers[0].outcome != Outcome::Absent {
        let io = matches!(first.drivers[0].outcome, Outcome::Ready(_))
            && crate::nvme::with_controller(|disk| round_trip(disk)) == Some(true);
        ok &= step("nvme0 block I/O through the bound controller", io);
    }
    if matches!(first.drivers[1].outcome, Outcome::Ready(_)) {
        let io = crate::ahci::with_controller(|disk| round_trip(disk)) == Some(true);
        ok &= step("ahci0 block I/O through the bound controller", io);
    }
    // A second bring-up claims nothing twice.
    let second = bring_up();
    let idempotent = first
        .drivers
        .iter()
        .zip(second.drivers.iter())
        .all(|(a, b)| match a.outcome {
            Outcome::Ready(_) => b.outcome == Outcome::AlreadyBound && b.address == a.address,
            other => b.outcome == other,
        });
    ok &= step("a second bring-up binds nothing twice", idempotent);
    ok
}

/// Stage 13.14 acceptance: storage on NVMe or AHCI. The machine has no ATA
/// disk; its only data disk is a blank FAT32 image on NVMe or on the chipset
/// AHCI controller. The volume must mount at /mnt, take a persisted file,
/// and still hold it, read straight from the disk, after a remount. The
/// harness then finds the file's bytes in the image on the host.
#[cfg(feature = "stage13-14-test")]
pub fn storage_self_test() -> bool {
    fn step(name: &str, ok: bool) -> bool {
        crate::serial::write_line(format_args!(
            "[S13.14] {} {}",
            name,
            if ok { "PASS" } else { "FAIL" }
        ));
        ok
    }
    const PATH: &str = "/mnt/WOVEN.TXT";
    const MARKER: &[u8] = b"WovenHat 13.14: persisted through the bound storage driver\n";

    if !step(
        "no ATA disk",
        crate::ata::with_primary_master(|_| ()).is_none(),
    ) {
        return false;
    }
    let report = bring_up();
    let Some((root, name)) = storage_root(&report) else {
        return step("a storage driver is ready", false);
    };
    crate::serial::write_line(format_args!("[S13.14] root device {} ({:?})", name, root));
    crate::block_io::select_root(root);
    let mounted = matches!(
        crate::storage::mount_ata_root(),
        crate::storage::MountStatus::Mounted(_)
    ) && crate::storage::mnt_mounted();
    if !step(
        "the FAT32 volume mounts at /mnt from the selected device",
        mounted,
    ) {
        return false;
    }
    let persisted =
        crate::vfs::write_file(PATH, MARKER).is_ok() && crate::storage::persist_path(PATH).is_ok();
    if !step("a file is written and persisted", persisted) {
        return false;
    }
    let remounted = matches!(
        crate::storage::remount_mnt(),
        crate::storage::MountStatus::Mounted(_)
    );
    let mut back = [0u8; 128];
    let read = crate::storage::read_disk_file(PATH, 0, &mut back[..MARKER.len()]);
    let durable = remounted && read == Ok(MARKER.len()) && &back[..MARKER.len()] == MARKER;
    step("after a remount the file reads back from the disk", durable)
}

/// Stage 13.17 acceptance: a disk WovenHat does not own is never written.
///
/// The data disk is an NVMe namespace holding a FAT32 volume labelled
/// `NO NAME` with one file, as another operating system's EFI system
/// partition would be. The volume must mount and its file must read; then
/// every kind of write is attempted and must be refused: changing the file,
/// creating one, a raw sector write and a flush. The harness requires the
/// disk image to be byte-for-byte unchanged afterwards.
#[cfg(feature = "stage13-17-test")]
pub fn foreign_disk_self_test() -> bool {
    use crate::block::BlockDevice;

    fn step(name: &str, ok: bool) -> bool {
        crate::serial::write_line(format_args!(
            "[S13.17] {} {}",
            name,
            if ok { "PASS" } else { "FAIL" }
        ));
        ok
    }
    const FILE: &str = "/mnt/HELLO.TXT";
    const CONTENT: &[u8] = b"Another system's file
";

    let report = bring_up();
    let Some((root, _)) = storage_root(&report) else {
        return step("a storage driver is ready", false);
    };
    crate::block_io::select_root(root);
    let mounted = matches!(
        crate::storage::mount_ata_root(),
        crate::storage::MountStatus::Mounted(_)
    );
    if !step("the foreign FAT32 volume mounts at /mnt", mounted) {
        return false;
    }
    if !step(
        "the device is not WovenHat's, so it is not writable",
        !crate::block_io::root_writable(),
    ) {
        return false;
    }
    let mut back = [0u8; 64];
    let read = crate::storage::read_disk_file(FILE, 0, &mut back[..CONTENT.len()]);
    if !step(
        "its file reads",
        read == Ok(CONTENT.len()) && &back[..CONTENT.len()] == CONTENT,
    ) {
        return false;
    }
    // Every write path is attempted; each must fail.
    let changed = crate::vfs::write_file(FILE, b"overwritten").is_ok()
        && crate::storage::persist_path(FILE).is_ok();
    let created = crate::vfs::write_file("/mnt/NEW.TXT", b"new").is_ok()
        && crate::storage::persist_path("/mnt/NEW.TXT").is_ok();
    let mut disk = crate::block_io::primary_ata();
    let raw = disk.write_sector(0, &[0u8; crate::block::SECTOR_SIZE]);
    let flushed = disk.flush();
    step("changing its file is refused", !changed)
        & step("creating a file is refused", !created)
        & step(
            "a raw sector write is refused",
            raw == Err(crate::block::Error::ReadOnly),
        )
        & step("the device reports itself read-only", disk.is_read_only())
        & step("a flush writes nothing and succeeds", flushed.is_ok())
}
