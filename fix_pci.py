with open('kernel/src/hal/pci.rs', 'r', encoding='utf-8', errors='replace') as f:
    content = f.read()

# Fix 1: Line 3041 - shift operator precedence issue
content = content.replace(
    'code if code == (PCI_CLASS_DISPLAY as u32 << 8) | PCI_CLASS_VGA as u32 => {',
    'code if code == ((PCI_CLASS_DISPLAY as u32) << 8) | PCI_CLASS_VGA as u32 => {'
)

# Fix 2: Replace the enumerate_graphics_devices function 
# that uses Vec with one that uses fixed-size arrays
old_func = """/// Enumerate graphics devices on the PCI bus
/// \\returns vector of graphics device information
pub fn enumerate_graphics_devices() -> Vec<GraphicsDeviceInfo> {
    let published = crate::hal::pci::PUBLISHED.lock();
    let inventory = &published.inventory;
    let mut graphics_devices = Vec::new();
    
    for device in inventory.devices.iter().flatten() {
        let base_class = device.class as u32;
        let sub_class = device.subclass as u32;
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
            
            let info = GraphicsDeviceInfo {
                device_type,
                vendor_id: device.vendor_id,
                device_id: device.device_id,
                class_code,
                revision_id: device.revision,
                pci_location: (bus, dev, func),
                bar_count,
                supports_msi: device.command & 0x04 != 0,
            };
            
            graphics_devices.push(info);
        }
    }
    
    graphics_devices
}"""

new_func = """/// Enumerate graphics devices on the PCI bus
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
}"""

if old_func in content:
    content = content.replace(old_func, new_func)
    print('Fixed enumerate_graphics_devices function')
else:
    print('Could not find the exact function to replace')
    if 'pub fn enumerate_graphics_devices() -> Vec' in content:
        print('Found Vec version of function')
    else:
        print('Function format different than expected')

with open('kernel/src/hal/pci.rs', 'w', encoding='utf-8') as f:
    f.write(content)
print('PCI module fixes applied')