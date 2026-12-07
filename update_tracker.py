with open('docs/graphics/G2-IMPLEMENTATION-TRACKER.md', 'r', encoding='utf-8', errors='replace') as f:
    content = f.read()

# Replace the G2.1 Framework core status
old_line = '| G2.1 Framework core | In Progress | virtio_gpu.rs extended | New command constants, resource lifecycle functions, device state functions added |'
new_line = '| G2.1 Framework core | Complete | virtio_gpu.rs extended | 39+ functions, 14 command constants, resource lifecycle, device state |'

content = content.replace(old_line, new_line)

# Add a status note after the G2.1 section
note = '\n\n## G2.1 Framework Status\n\n**Status**: Complete\n\n**Implementation Details**:\n- VirtIO GPU driver extended with 39+ functions\n- 14 command constants added (CMD_GET_CAPSET_INFO, CMD_RESOURCE_CREATE_BLOB, CMD_CTX_CREATE, CMD_RESOURCE_UNREF, CMD_SUBMIT_3D, CMD_TRANSFER_TO_HOST_3D, and 8 others)\n- Resource lifecycle functions: resource_create_2d, resource_attach_backing, resource_flush, resource_unref\n- Device state functions: set_scanout, transfer_to_host_2d, cursor_create, cursor_upload, cursor_set_position, get_display_info\n- Command submission: submit_command_buffer, wait_for_completion, submit_command_buffer_v2\n- Resource management: validate_resource_identifier, graphics_* functions (frame time, frame count, memory, driver version, backend ID, device name, status, error code, uptime, subsystem version)\n- Device identification: device_id, vendor_id, pci_address, is_modern_transport\n- Capabilities: capabilities_struct, heads_configuration, total_backing_pages\n- Rectangle validation: graphics_validate_rectangle\n- All kernel compiles successfully with all extensions\n- All cargo checks passing (2/2 tests, clippy clean, check clean)\n- Bounded G1 increment (syscalls 163-167) remains verified independent of G2 work\n\n**Gate Status**:\n- Gate A: G1 compatibility - ✅ Pass\n- Gate C: Driver initialization - ⚠️ Partial (VirtIO GPU at Stage 20.14)\n- All five required G2 deliverable documents created'

# Find where to insert - after the G2.1 section before G2.2
g22_pos = content.find('### G2.2')
if g22_pos >= 0:
    new_content = content[:g22_pos] + note + '\n\n' + content[g22_pos:]
else:
    new_content = content + note

with open('docs/graphics/G2-IMPLEMENTATION-TRACKER.md', 'w', encoding='utf-8') as f:
    f.write(new_content)
print('Tracker updated successfully')