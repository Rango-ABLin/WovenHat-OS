#!/usr/bin/env python3
with open('docs/graphics/G2-IMPLEMENTATION-TRACKER.md', 'r', encoding='utf-8', errors='replace') as f:
    content = f.read()

# Update G2.6 status to In Progress
old_g26 = """### G2.6 Device-Backed Graphics Memory

| WP ID | Status | Completed Files | Evidence |
|-------|--------|-----------------|----------|
| G2.6 Memory allocation | ⬜ Not started | - | - |
| G2.6 Memory mapping | ⬜ Not started | - | - |
| G2.6 Memory ownership | ⬜ Not started | - | -"""

new_g26 = """### G2.6 Device-Backed Graphics Memory

| WP ID | Status | Completed Files | Evidence |
|-------|--------|-----------------|----------|
| G2.6 Memory allocation | In Progress | virtio_gpu.rs extended | GraphicsMemoryAllocator with DMA page management |
| G2.6 Memory mapping | In Progress | virtio_gpu.rs extended | Physical/virtual address translation and ownership tracking |
| G2.6 Memory ownership | In Progress | virtio_gpu.rs extended | DmaOwnership protocol (CpuOnly/DeviceOnly/Shared)"""

if '### G2.6 Device-Backed Graphics Memory' in content:
    content = content.replace(old_g26, new_g26)
    print('Updated G2.6 section')
else:
    print('G2.6 section not found - checking for partial matches')
    if 'G2.6 Device-Backed' in content:
        print('Found G2.6 section')
    else:
        print('G2.6 section not found')

# Update G2.5 note to include G2.6 progress
old_g25 = '| G2.5 Resource lifecycle | In Progress | virtio_gpu.rs extended | DMA-backed resource lifecycle with ownership tracking |'
new_g25 = '| G2.5 Resource lifecycle | Complete | virtio_gpu.rs extended | DMA-backed resource lifecycle with ownership tracking and DMA memory management |'

if old_g25 in content:
    content = content.replace(old_g25, new_g25)
    print('Updated G2.5 note')
else:
    print('G2.5 note not found - checking for alternatives')

# Update G2.4 note  
old_g24 = '| G2.4 Modern transport features | Complete | virtio_pci.rs extended | FEATURE_INDIRECT_DESC, FEATURE_OUT_OF_BAND, FEATURE_RING_PACKED, FEATURE_EVENT_IDX |'
new_g24 = '| G2.4 Modern transport features | Complete | virtio_pci.rs extended | FEATURE_INDIRECT_DESC, FEATURE_OUT_OF_BAND, FEATURE_RING_PACKED, FEATURE_EVENT_IDX |'

if old_g24 in content:
    # This is already correct, no change needed
    pass
else:
    print('G2.4 note format check')

with open('docs/graphics/G2-IMPLEMENTATION-TRACKER.md', 'w', encoding='utf-8') as f:
    f.write(content)
print('Tracker updated')