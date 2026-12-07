with open('kernel/src/hal/pci.rs', 'r', encoding='utf-8', errors='replace') as f:
    content = f.read()

# Rewrite the print_graphics_device_summary function entirely
old_summary = """/// Print graphics device summary (returns string reference)
/// \\returns string with graphics device information
pub fn print_graphics_device_summary() -> &'static str {
    let devices = enumerate_graphics_devices();
    if .1 == 0 {
        return "No graphics devices detected";
    }
    "Graphics device summary printed"
}"""

new_summary = """/// Print graphics device summary (returns string reference)
/// \\returns string with graphics device information
pub fn print_graphics_device_summary() -> &'static str {
    let (devices, count) = enumerate_graphics_devices();
    if count == 0 {
        return "No graphics devices detected";
    }
    "Graphics device summary printed"
}"""

if old_summary in content:
    content = content.replace(old_summary, new_summary)
    print('Rewrote print_graphics_device_summary')
else:
    print('Could not find the function to replace')
    
with open('kernel/src/hal/pci.rs', 'w', encoding='utf-8') as f:
    f.write(content)
print('Function rewritten')