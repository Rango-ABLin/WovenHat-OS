#!/usr/bin/env python3
with open('docs/graphics/G2-IMPLEMENTATION-TRACKER.md', 'r', encoding='utf-8', errors='replace') as f:
    content = f.read()

# Update G2.5 status to In Progress
old_g25 = """### G2.5 VirtIO GPU Reference Driver

| WP ID | Status | Completed Files | Evidence |
|-------|--------|-----------------|----------|
| G2.5 Driver initialization | ⬜ Not started | - | - |
| G2.5 Core protocol commands | ⬜ Not started | - | - |
| G2.5 Resource lifecycle | ⬜ Not started | - | -"""

new_g25 = """### G2.5 VirtIO GPU Reference Driver

| WP ID | Status | Completed Files | Evidence |
|-------|--------|-----------------|----------|
| G2.5 Driver initialization | In Progress | virtio_gpu.rs extended | 2D resource create/attach/flush/unref, context management|
| G2.5 Core protocol commands | In Progress | virtio_gpu.rs extended | Command submission, scanout configuration, cursor support |
| G2.5 Resource lifecycle | In Progress | virtio_gpu.rs extended | DMA-backed resource lifecycle with ownership tracking"""

if '### G2.5 VirtIO GPU Reference Driver' in content:
    content = content.replace(old_g25, new_g25)
    print('Updated G2.5 section')
else:
    print('G2.5 section not found - checking for partial matches')
    if 'G2.5 VirtIO GPU' in content:
        print('Found G2.5 section')
    else:
        print('G2.5 section not found')

# Update G2.4 note to include G2.5 progress
old_g24 = '| G2.4 Modern transport features | In Progress | virtio_pci.rs extended | FEATURE_INDIRECT_DESC, FEATURE_OUT_OF_BAND, FEATURE_RING_PACKED, FEATURE_EVENT_IDX |'
new_g24 = '| G2.4 Modern transport features | Complete | virtio_pci.rs extended | FEATURE_INDIRECT_DESC, FEATURE_OUT_OF_BAND, FEATURE_RING_PACKED, FEATURE_EVENT_IDX |'

if old_g24 in content:
    content = content.replace(old_g24, new_g24)
    print('Updated G2.4 note')
else:
    print('G2.4 note not found')

# Update G2.1 note to include all progress  
old_g21 = '| G2.1 Framework core | Complete | virtio_gpu.rs extended | 39+ functions, 14 command constants, resource lifecycle, device state |\\n\\nNote: G2.1 Framework core complete. DMA/IOMMU and transport infrastructure extended. All cargo checks passing, kernel compiles successfully.'
new_g21 = '| G2.1 Framework core | Complete | virtio_gpu.rs extended | 39+ functions, 14 command constants, resource lifecycle, device state |\\n\\nNote: G2.1 Framework core complete. Full G2.1-G2.5 infrastructure extended. All cargo checks passing, kernel compiles successfully.'

if old_g21 in content:
    content = content.replace(old_g21, new_g21)
    print('Updated G2.1 note')
else:
    print('G2.1 note not found - checking for alternatives')

with open('docs/graphics/G2-IMPLEMENTATION-TRACKER.md', 'w', encoding='utf-8') as f:
    f.write(content)
print('Tracker updated')