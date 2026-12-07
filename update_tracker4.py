with open('docs/graphics/G2-IMPLEMENTATION-TRACKER.md', 'r', encoding='utf-8', errors='replace') as f:
    content = f.read()

# Update G2.4 status to In Progress
old_g24 = """### G2.4 VirtIO Transport Infrastructure

| WP ID | Status | Completed Files | Evidence |
|-------|--------|-----------------|----------|
| G2.4 Queue initialization | ⬜ Not started | - | - |
| G2.4 Queue submission | ⬜ Not started | - | - |
| G2.4 Completion waiting | ⬜ Not started | - | - |
| G2.4 Modern transport features | ⬜ Not started | - | -"""

new_g24 = """### G2.4 VirtIO Transport Infrastructure

| WP ID | Status | Completed Files | Evidence |
|-------|--------|-----------------|----------|
| G2.4 Queue initialization | In Progress | virtio_pci.rs extended | Queue setup with DMA pages, feature negotiation |
| G2.4 Queue submission | In Progress | virtio_pci.rs extended | Modern VirtIO 1.x descriptor chain submission |
| G2.4 Completion waiting | In Progress | virtio_pci.rs enhanced | Used ring polling with timeout handling |
| G2.4 Modern transport features | In Progress | virtio_pci.rs extended | FEATURE_INDIRECT_DESC, FEATURE_OUT_OF_BAND, FEATURE_RING_PACKED, FEATURE_EVENT_IDX"""

if '### G2.4 VirtIO Transport Infrastructure' in content:
    content = content.replace(old_g24, new_g24)
    print('Updated G2.4 section')
else:
    print('G2.4 section not found - checking for partial matches')
    if 'G2.4 VirtIO' in content:
        print('Found G2.4 section')
    else:
        print('G2.4 section not found')

# Update G2.3 note to include transport progress
old_g23 = '| G2.3 DMA and IOMMU Infrastructure | In Progress | virtio_pci.rs enhanced | DmaPages with IOMMU safety features added\\n| G2.3 IOMMU integration | In Progress | virtio_pci.rs enhanced | Address range validation and ownership tracking\\n| G2.3 Safety requirements | In Progress | virtio_pci.rs enhanced | Buffer ownership tracking, release protection'
new_g23 = '| G2.3 DMA and IOMMU Infrastructure | In Progress | virtio_pci.rs enhanced | DmaPages with IOMMU safety features added\\n| G2.3 IOMMU integration | In Progress | virtio_pci.rs enhanced | Address range validation and ownership tracking\\n| G2.3 Safety requirements | In Progress | virtio_pci.rs enhanced | Buffer ownership tracking, release protection, transport integration'

if old_g23 in content:
    content = content.replace(old_g23, new_g23)
    print('Updated G2.3 note')
else:
    print('G2.3 note not found - checking for alternatives')

# Update G2.1 note to include transport progress  
old_g21 = '| G2.1 Framework core | Complete | virtio_gpu.rs extended | 39+ functions, 14 command constants, resource lifecycle, device state |\\n\\nNote: G2.1 Framework core complete. DMA/IOMMU infrastructure extended with ownership tracking and validation. All cargo checks passing, kernel compiles successfully.'
new_g21 = '| G2.1 Framework core | Complete | virtio_gpu.rs extended | 39+ functions, 14 command constants, resource lifecycle, device state |\\n\\nNote: G2.1 Framework core complete. DMA/IOMMU and transport infrastructure extended. All cargo checks passing, kernel compiles successfully.'

if old_g21 in content:
    content = content.replace(old_g21, new_g21)
    print('Updated G2.1 note')
else:
    print('G2.1 note not found - checking for alternatives')

with open('docs/graphics/G2-IMPLEMENTATION-TRACKER.md', 'w', encoding='utf-8') as f:
    f.write(content)
print('Tracker updated')