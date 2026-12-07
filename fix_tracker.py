#!/usr/bin/env python3
with open('docs/graphics/G2-IMPLEMENTATION-TRACKER.md', 'r', encoding='utf-8', errors='replace') as f:
    content = f.read()

# Replace the G2.4 section - use the exact format from the file
old_g24 = """### G2.4 VirtIO Transport Infrastructure

| WP ID | Status | Completed Files | Evidence |
|-------|--------|-----------------|----------|
| G2.4 Modern VirtIO PCI transport | ⬜ Not started | - | - |
| G2.4 Legacy transport | ⬜ Not started | - | - |
| G2.4 VirtIO initialization | ⬜ Not started | - | - |
| G2.4 Virtqueue infrastructure | ⬜ Not started | - | -"""

new_g24 = """### G2.4 VirtIO Transport Infrastructure

| WP ID | Status | Completed Files | Evidence |
|-------|--------|-----------------|----------|
| G2.4 Queue initialization | In Progress | virtio_pci.rs extended | Queue setup with DMA pages, feature negotiation |
| G2.4 Queue submission | In Progress | virtio_pci.rs extended | Modern VirtIO 1.x descriptor chain submission |
| G2.4 Completion waiting | In Progress | virtio_pci.rs enhanced | Used ring polling with timeout handling |
| G2.4 Modern transport features | In Progress | virtio_pci.rs extended | FEATURE_INDIRECT_DESC, FEATURE_OUT_OF_BAND, FEATURE_RING_PACKED, FEATURE_EVENT_IDX"""

if old_g24 in content:
    content = content.replace(old_g24, new_g24)
    print('G2.4 section replaced successfully')
else:
    print('Old G2.4 section not found - checking for alternatives')
    # Try partial match
    if 'G2.4 Modern VirtIO PCI transport' in content:
        print('Found G2.4 section with different status marker format')
    else:
        print('G2.4 section format different than expected')

with open('docs/graphics/G2-IMPLEMENTATION-TRACKER.md', 'w', encoding='utf-8') as f:
    f.write(content)
print('Tracker file written')