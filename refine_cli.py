import sys
with open('apps/woven-wh/src/main.rs', 'r', encoding='utf-8', errors='replace') as f:
    content = f.read()

# The graphics help text is in print_help() at line 44-62
# Currently line 50 has: "  graphics  Graphics subsystem status (status|drivers|devices|register-driver|register-device|bind|unregister-driver|unregister-device)\n"
# We want to enhance the help to show subcommand examples

# Replace the graphics help line with more detailed info
old_graphics_line = '    let _ = libwoven::print("  graphics  Graphics subsystem status (status|drivers|devices|register-driver|register-device|bind|unregister-driver|unregister-device)\\n");'
new_graphics_line = '    let _ = libwoven::print("  graphics  Graphics subsystem status (status|drivers|devices|register-driver|register-device|bind|unregister-driver|unregister-device)\\n");'

# Actually, let's add a more detailed help by modifying the print_help function
# to include subcommand descriptions. But we need to be careful - the help is printed
# statically. Let me instead enhance the graphics subcommand usage messages.

# The current usage messages when wrong args are given are on lines 180, 189, 194, 204, 208
# These could be enhanced. Let me check and improve them.

# Current lines around the subcommand usage:
# Line 180: "wh graphics: register-driver <name> [module_handle]\n"
# Line 189: "wh graphics: bind <driver_id> <device_id>\n"
# Line 194: "wh graphics: register-device <name> [w] [h]\n"
# Line 204: "wh graphics: unregister-driver <id>\n"
# Line 208: "wh graphics: unregister-device <id>\n"

# Let me also add a graphics subcommand help by modifying the print_help or adding
# a graphics-specific help section

# Actually, the simplest refinement is to enhance the existing usage strings
# to be more descriptive. Let me do that.

# First, let's enhance the usage strings in handle_graphics function
# Find and replace the usage messages

# Replace line 180 usage
old1 = 'let Some(name) = args.get(3) else { let _ = libwoven::print("wh graphics: register-driver <name> [module_handle]\\n"); return 1; };'
new1 = 'let Some(name) = args.get(3) else { let _ = libwoven::print("wh graphics: register-driver <name> [module_handle] - Register a userspace driver. module_handle is optional (0 for kernel-builtin).\\n"); return 1; };'

# Replace line 189 usage  
old2 = 'let Some(driver_id) = args.get(3).and_then(parse_u16) else { let _ = libwoven::print("wh graphics: bind <driver_id> <device_id>\\n"); return 1; };'
new2 = 'let Some(driver_id) = args.get(3).and_then(parse_u16) else { let _ = libwoven::print("wh graphics: bind <driver_id> <device_id> - Bind a driver to a device. Both IDs must be registered.\\n"); return 1; };'

# Replace line 194 usage
old3 = 'let Some(name) = args.get(3) else { let _ = libwoven::print("wh graphics: register-device <name> [w] [h]\\n"); return 1; };'
new3 = 'let Some(name) = args.get(3) else { let _ = libwoven::print("wh graphics: register-device <name> [w] [h] - Register a userspace device. w/h are optional dimensions.\\n"); return 1; };'

# Replace line 204 usage
old4 = 'let Some(id) = args.get(3).and_then(parse_u16) else { let _ = libwoven::print("wh graphics: unregister-driver <id>\\n"); return 1; };'
new4 = 'let Some(id) = args.get(3).and_then(parse_u16) else { let _ = libwoven::print("wh graphics: unregister-driver <id> - Unregister a driver. Must own the driver.\\n"); return 1; };'

# Replace line 208 usage
old5 = 'let Some(id) = args.get(3).and_then(parse_u16) else { let _ = libwoven::print("wh graphics: unregister-device <id>\\n"); return 1; };'
new5 = 'let Some(id) = args.get(3).and_then(parse_u16) else { let _ = libwoven::print("wh graphics: unregister-device <id> - Unregister a device. Must own the device.\\n"); return 1; };'

# Perform replacements
content = content.replace(old1, new1)
content = content.replace(old2, new2)
content = content.replace(old3, new3)
content = content.replace(old4, new4)
content = content.replace(old5, new5)

with open('apps/woven-wh/src/main.rs', 'w', encoding='utf-8') as f:
    f.write(content)

print('CLI help text refinements applied successfully')
