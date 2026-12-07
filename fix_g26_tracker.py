#!/usr/bin/env python3
with open('docs/graphics/G2-IMPLEMENTATION-TRACKER.md', 'r', encoding='utf-8', errors='replace') as f:
    content = f.read()

# Replace the G2.6 section 
old_g26 = """### G2.6 Device-Backed Graphics Memory

| WP ID | Status | Completed Files | Evidence |
|-------|--------|-----------------|----------|
| G2.6 Memory allocation | Not started | - | - |
| G2.6 Memory mapping | Not started | - | - |
| G2.6 Memory ownership | Not started | - | -"""

new_g26 = """### G2.6 Device-Backed Graphics Memory

| WP ID | Status | Completed Files | Evidence |
|-------|--------|-----------------|----------|
| G2.6 Memory allocation | In Progress | virtio_gpu.rs extended | GraphicsMemoryAllocator with DMA page management |
| G2.6 Memory mapping | In Progress | virtio_gpu.rs extended | Physical/virtual address translation and ownership tracking |
| G2.6 Memory ownership | In Progress | virtio_gpu.rs extended | DmaOwnership protocol (CpuOnly/DeviceOnly/Shared)"""

if old_g26 in content:
    content = content.replace(old_g26, new_g26)
    print('G2.6 section replaced successfully')
else:
    print('Old G2.6 section not found')

with open('docs/graphics/G2-IMPLEMENTATION-TRACKER.md', 'w', encoding='utf-8') as f:
    f.write(content)
print('Tracker file written')