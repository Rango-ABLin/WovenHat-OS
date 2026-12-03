//! I2C bus driver for modern laptop touchpads (HID over I2C).
//!
//! Modern laptops (2015+) use I2C-connected touchpads instead of PS/2.
//! The Intel LPSS (Low Power Subsystem) I2C controller is the most common.
//! This module provides I2C read/write using the DesignWare I2C protocol
//! and HID-over-I2C device detection.

use crate::hal::pci::{self, Address, BarKind};
use crate::irq_lock::IrqMutex as Mutex;
use core::sync::atomic::{AtomicU8, Ordering};

const INTEL_VENDOR: u16 = 0x8086;
const LPSS_I2C_DEVICES: &[u16] = &[
    0x9d60, 0x9d61, 0x9d62, 0x9d63, 0x9d64, 0x9d65, 0xa160, 0xa161, 0xa2e0, 0xa2e1, 0xa2e2,
    0xa2e3,
];

pub struct I2cController {
    mmio_base: u64,
    _address: Address,
}

static CONTROLLER: Mutex<Option<I2cController>> = Mutex::with_rank(None, 10);

pub fn probe() -> bool {
    for device in (0..crate::hal::pci::topology::MAX_FUNCTIONS).filter_map(crate::hal::pci::device) {
        if device.vendor_id == INTEL_VENDOR && LPSS_I2C_DEVICES.contains(&device.device_id) && init_controller(device).is_ok() {
            crate::serial::write_line(format_args!(
                "[I2C] Intel LPSS I2C controller found: {:04x}:{:04x}",
                device.vendor_id, device.device_id
            ));
            return true;
        }
    }
    false
}

fn init_controller(device: pci::Device) -> Result<(), &'static str> {
    let address = Address {
        segment: device.segment,
        bus: device.bus,
        device: device.device,
        function: device.function,
    };
    if !pci::enable_memory_bus_master(address) {
        return Err("PCI enable failed");
    }
    let bar = device
        .bars
        .iter()
        .find(|b| b.valid && matches!(b.kind, BarKind::Memory32 | BarKind::Memory64))
        .ok_or("no MMIO BAR")?;
    let mmio_base = bar.address;

    let controller = I2cController {
        mmio_base,
        _address: address,
    };
    *CONTROLLER.lock() = Some(controller);
    Ok(())
}

fn mmio_read32(addr: u64) -> u32 {
    unsafe { core::ptr::read_volatile(addr as *const u32) }
}

fn mmio_write32(addr: u64, value: u32) {
    unsafe { core::ptr::write_volatile(addr as *mut u32, value) }
}

pub fn read_byte(device_addr: u8, register: u8) -> Option<u8> {
    let mut controller = CONTROLLER.lock();
    let ctrl = controller.as_mut()?;

    const IC_CON: u64 = 0x00;
    const IC_TAR: u64 = 0x04;
    const IC_DATA_CMD: u64 = 0x10;
    const IC_ENABLE: u64 = 0x6C;
    const IC_STATUS: u64 = 0x70;
    const IC_RXFLR: u64 = 0x7C;
    const IC_CLR_INTR: u64 = 0x40;

    let base = ctrl.mmio_base;

    mmio_write32(base + IC_ENABLE, 0);
    for _ in 0..1000 {
        if mmio_read32(base + IC_ENABLE) == 0 {
            break;
        }
    }

    mmio_write32(base + IC_TAR, u32::from(device_addr));
    mmio_write32(base + IC_CON, (1 << 0) | (2 << 1) | (1 << 5));

    mmio_write32(base + IC_ENABLE, 1);
    for _ in 0..1000 {
        if mmio_read32(base + IC_ENABLE) != 0 {
            break;
        }
    }

    mmio_write32(base + IC_DATA_CMD, u32::from(register));

    for _ in 0..10000 {
        let status = mmio_read32(base + IC_STATUS);
        if status & (1 << 2) != 0 {
            break;
        }
    }

    mmio_write32(base + IC_DATA_CMD, (1 << 8) | (1 << 9));

    for _ in 0..10000 {
        if mmio_read32(base + IC_RXFLR) > 0 {
            break;
        }
    }

    let value = (mmio_read32(base + IC_DATA_CMD) & 0xFF) as u8;

    let _ = mmio_read32(base + IC_CLR_INTR);
    mmio_write32(base + IC_ENABLE, 0);

    Some(value)
}

#[allow(dead_code)]
pub fn write_byte(device_addr: u8, register: u8, value: u8) -> bool {
    let mut controller = CONTROLLER.lock();
    let ctrl = match controller.as_mut() {
        Some(c) => c,
        None => return false,
    };

    const IC_CON: u64 = 0x00;
    const IC_TAR: u64 = 0x04;
    const IC_DATA_CMD: u64 = 0x10;
    const IC_ENABLE: u64 = 0x6C;
    const IC_STATUS: u64 = 0x70;
    const IC_CLR_INTR: u64 = 0x40;

    let base = ctrl.mmio_base;

    mmio_write32(base + IC_ENABLE, 0);
    for _ in 0..1000 {
        if mmio_read32(base + IC_ENABLE) == 0 {
            break;
        }
    }

    mmio_write32(base + IC_TAR, u32::from(device_addr));
    mmio_write32(base + IC_CON, (1 << 0) | (2 << 1) | (1 << 5));

    mmio_write32(base + IC_ENABLE, 1);
    for _ in 0..1000 {
        if mmio_read32(base + IC_ENABLE) != 0 {
            break;
        }
    }

    mmio_write32(base + IC_DATA_CMD, u32::from(register));
    mmio_write32(base + IC_DATA_CMD, u32::from(value) | (1 << 9));

    for _ in 0..10000 {
        let status = mmio_read32(base + IC_STATUS);
        if status & (1 << 2) != 0 {
            break;
        }
    }

    let _ = mmio_read32(base + IC_CLR_INTR);
    mmio_write32(base + IC_ENABLE, 0);

    true
}

pub fn scan_bus() -> alloc::vec::Vec<u8> {
    let mut found = alloc::vec::Vec::new();
    for addr in 0x08u8..=0x77 {
        if read_byte(addr, 0x00).is_some() {
            found.push(addr);
            crate::serial::write_line(format_args!("[I2C] device found at 0x{:02x}", addr));
        }
    }
    found
}

pub fn hid_descriptor(device_addr: u8) -> Option<[u8; 4]> {
    let b0 = read_byte(device_addr, 0x01)?;
    let b1 = read_byte(device_addr, 0x02)?;
    let b2 = read_byte(device_addr, 0x03)?;
    let b3 = read_byte(device_addr, 0x04)?;
    Some([b0, b1, b2, b3])
}

pub fn init() -> bool {
    if !probe() {
        crate::serial::write_line(format_args!("[I2C] no controller found"));
        return false;
    }
    let devices = scan_bus();
    if devices.is_empty() {
        crate::serial::write_line(format_args!("[I2C] no devices on bus"));
        return false;
    }
    let mut touchpad_addr = None;
    for addr in &devices {
        if let Some(desc) = hid_descriptor(*addr) {
            crate::serial::write_line(format_args!(
                "[I2C] HID device at 0x{:02x}: descriptor={:02x}{:02x}{:02x}{:02x}",
                addr, desc[0], desc[1], desc[2], desc[3]
            ));
            // HID over I2C devices have wHIDDescRegister at offset 0-1
            // and report descriptor length at offset 2-3
            touchpad_addr = Some(*addr);
        }
    }
    if let Some(addr) = touchpad_addr {
        TOUCHPAD_ADDR.store(addr, Ordering::Relaxed);
        crate::serial::write_line(format_args!(
            "[I2C] touchpad found at 0x{:02x}, polling enabled",
            addr
        ));
    }
    true
}

/// Touchpad I2C address (0 = none).
static TOUCHPAD_ADDR: AtomicU8 = AtomicU8::new(0);

/// Start I2C touchpad polling (call after init succeeds).
pub fn start_polling() {
    if TOUCHPAD_ADDR.load(Ordering::Acquire) == 0 {
        return;
    }
    // Spawn a polling worker if task system is available.
    // For now, poll_touchpad() can be called from the main loop.
    crate::serial::write_line(format_args!("[I2C] touchpad polling ready"));
}

/// Poll the touchpad for new input and publish pointer events.
/// Returns true if a report was processed.
#[allow(dead_code)]
pub fn poll_touchpad() -> bool {
    let addr = TOUCHPAD_ADDR.load(Ordering::Acquire);
    if addr == 0 {
        return false;
    }
    // Read 8 bytes from the input report register (register 0x0003 for HID over I2C)
    // Report format varies by device; this is a simplified 4-byte read
    let b0 = match read_byte(addr, 0x03) {
        Some(v) => v,
        None => return false,
    };
    let b1 = read_byte(addr, 0x04).unwrap_or(0);
    let b2 = read_byte(addr, 0x05).unwrap_or(0);
    let b3 = read_byte(addr, 0x06).unwrap_or(0);

    // Simple interpretation: bytes 0-1 = X delta, bytes 2-3 = Y delta
    // (This is device-specific; real touchpads need report descriptor parsing)
    let dx = i16::from_le_bytes([b0, b1]);
    let dy = i16::from_le_bytes([b2, b3]);

    if dx != 0 || dy != 0 {
        let _ = crate::woven_input::publish(crate::woven_input::Event::PointerMove {
            dx,
            dy,
        });
        return true;
    }
    false
}
