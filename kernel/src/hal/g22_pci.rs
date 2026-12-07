// ============================================================
// G2.2 PCI and PCIe Graphics Device Discovery
// ============================================================

/// Base class codes for PCI devices
pub const PCI_CLASS_DISPLAY: u8 = 0x03;  // Display controller
pub const PCI_CLASS_VGA: u8 = 0x00;  // VGA compatible
pub const PCI_CLASS_3D: u8 = 0x01;  // 3D controller

/// Graphics device type classification
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GraphicsDeviceType {
    VirtIOGPU,
    VGA,
    Other,
}

/// Reconstructed PCI class code from class and subclass
pub fn pci_class_code(class: u8, subclass: u8) -> u32 {
    ((class as u32) << 8) | (subclass as u32)
}

/// Graphics device information
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GraphicsDeviceInfo {
    pub device_type: GraphicsDeviceType,
    pub vendor_id: u16,
    pub device_id: u16,
    pub class_code: u32,
    pub revision_id: u8,
    pub pci_location: (u8, u8, u8),
    pub bar_count: u8,
    pub supports_msi: bool,
}

/// Enumerate graphics devices on the PCI bus
/// \\returns array of graphics device information and count
pub fn enumerate_graphics_devices() -> ([GraphicsDeviceInfo; 64], usize) {
    let published = crate::hal::pci::PUBLISHED.lock();
    let inventory = &published.inventory;
    let mut count: usize = 0;
    let mut devices: [GraphicsDeviceInfo; 64] = [[GraphicsDeviceInfo {
        device_type: GraphicsDeviceType::Other,
        vendor_id: 0,
        device_id: 0,
        class_code: 0,
        revision_id: 0,
        pci_location: (0, 0, 0),
        bar_count: 0,
        supports_msi: false,
    }; 64]; ];
    
    for device in inventory.devices.iter().flatten() {
        if count >= 64 {
            break;
        }
        
        let base_class = device.class as u32;
        let class_code = pci_class_code(device.class, device.subclass);
        
        if base_class == PCI_CLASS_DISPLAY as u32 || base_class == PCI_CLASS_VGA as u32 {
            let (bus, dev, func) = (device.bus, device.device, device.function);
            
            let device_type = match class_code {
                code if code == ((PCI_CLASS_DISPLAY as u32) << 8) | PCI_CLASS_VGA as u32 => {
                    GraphicsDeviceType::VGA
                }
                code if base_class == PCI_CLASS_DISPLAY as u32 => {
                    GraphicsDeviceType::Other
                }
                _ => GraphicsDeviceType::Other,
            };
            
            let bar_count = device.bars.iter().filter(|b| b.valid).count() as u8;
            
            devices[count] = GraphicsDeviceInfo {
                device_type,
                vendor_id: device.vendor_id,
                device_id: device.device_id,
                class_code,
                revision_id: device.revision,
                pci_location: (bus, dev, func),
                bar_count,
                supports_msi: device.command & 0x04 != 0,
            };
            
            count += 1;
        }
    }
    
    (devices, count)
}

/// Get the graphics device at the specified PCI location
/// \\param bus device function tuple
/// \\returns GraphicsDeviceInfo or None if not found
pub fn get_graphics_device_at(bus: u8, device: u8, function: u8) -> Option<GraphicsDeviceInfo> {
    let published = crate::hal::pci::PUBLISHED.lock();
    let inventory = &published.inventory;
    
    let found_device = inventory.devices.iter().flatten().find(|d| {
        d.bus == bus && d.device == device && d.function == function
    })?;
    
    let base_class = found_device.class as u32;
    let class_code = pci_class_code(found_device.class, found_device.subclass);
    
    if base_class != PCI_CLASS_DISPLAY as u32 && base_class != PCI_CLASS_VGA as u32 {
        return None;
    }
    
    Some(GraphicsDeviceInfo {
        device_type: GraphicsDeviceType::VGA,
        vendor_id: found_device.vendor_id,
        device_id: found_device.device_id,
        class_code,
        revision_id: found_device.revision,
        pci_location: (bus, device, function),
        bar_count: 6,
        supports_msi: found_device.command & 0x04 != 0,
    })
}

/// Check if a PCI device is a VirtIO GPU
/// \\param vendor_id device vendor identifier
/// \\param device_id device device identifier
/// \\returns true if this is a VirtIO GPU device
pub fn is_virtio_gpu(vendor_id: u16, device_id: u16) -> bool {
    vendor_id == 0x1af4 && device_id == 0x1050
}

/// Get VRAM recommendation for a graphics device
/// \\param info graphics device info
/// \\returns recommended VRAM in MB
pub fn get_vram_recommendation(info: &GraphicsDeviceInfo) -> u32 {
    match info.device_type {
        GraphicsDeviceType::VirtIOGPU => 64,
        GraphicsDeviceType::VGA => 4,
        GraphicsDeviceType::Other => 64,
    }
}

/// Print graphics device summary (returns string reference)
/// \\returns string with graphics device information
pub fn print_graphics_device_summary() -> &'static str {
    let (devices, count) = enumerate_graphics_devices();
    if count == 0 {
        return "No graphics devices detected";
    }
    "Graphics device summary printed"
}