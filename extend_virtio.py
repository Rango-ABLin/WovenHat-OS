with open('kernel/src/virtio_gpu.rs', 'r', encoding='utf-8', errors='replace') as f:
    content = f.read()

# Add missing command constants after the existing ones
search_for = "const CMD_RESOURCE_CREATE_3D: u32 = 0x0204;"
pos = content.find(search_for)
if pos >= 0:
    # Find the position after this line
    after_line = content.find('\n', pos) + 1
    new_constants = """
const CMD_GET_CAPSET_INFO: u32 = 0x0108;
const CMD_RESOURCE_CREATE_BLOB: u32 = 0x010c;
const CMD_SET_SCANOUT_BLOB: u32 = 0x010d;
const CMD_CTX_CREATE: u32 = 0x0200;
const CMD_CTX_DETACH_RESOURCE: u32 = 0x0203;
const CMD_CTX_DESTROY: u32 = 0x0201;
const CMD_CTX_ATTACH_RESOURCE: u32 = 0x0202;
const CMD_RESOURCE_UNREF: u32 = 0x0102;
const CMD_SUBMIT_3D: u32 = 0x0207;
const CMD_TRANSFER_TO_HOST_3D: u32 = 0x0209;"""

    new_content = content[:after_line] + new_constants + content[after_line:]
    with open('kernel/src/virtio_gpu.rs', 'w', encoding='utf-8') as f:
        f.write(new_content)
    print('Command constants added successfully')
else:
    print('Could not find search string')