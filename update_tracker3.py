with open('docs/graphics/G2-IMPLEMENTATION-TRACKER.md', 'r', encoding='utf-8', errors='replace') as f:
    content = f.read()

# Update G2.3 status to In Progress
old_g23 = """### G2.3 DMA and IOMMU Infrastructure

| WP ID | Status | Completed Files | Evidence |
|-------|--------|-----------------|----------|
| G2.3 DMA operations | ⬜ Not started | - | - |
| G2.3 IOMMU integration | ⬜ Not started | - | - |
| G2.3 Safety requirements | ⬜ Not started | - | - |"""

new_g23 = """### G2.3 DMA and IOMMU Infrastructure

| WP ID | Status | Completed Files | Evidence |
|-------|--------|-----------------|----------|
| G2.3 DMA operations | In Progress | virtio_pci.rs enhanced | DmaPages with IOMMU safety features added\n| G2.3 IOMMU integration | In Progress | virtio_pci.rs enhanced | Address range validation and ownership tracking\n| G2.3 Safety requirements | In Progress | virtio_pci.rs enhanced | Buffer ownership tracking, release protection"""

if '### G2.3 DMA and IOMMU Infrastructure' in content:
    content = content.replace(old_g23, new_g23)
    print('Updated G2.3 section')
else:
    print('G2.3 section not found - checking for partial matches')
    if 'G2.3 DMA' in content:
        print('Found G2.3 section')
    else:
        print('G2.3 section not found')

# Update G2.1 note to include DMA progress
old_g21 = '| G2.1 Framework core | Complete | virtio_gpu.rs extended | 39+ functions, 14 command constants, resource lifecycle, device state |'
new_g21 = '| G2.1 Framework core | Complete | virtio_gpu.rs extended | 39+ functions, 14 command constants, resource lifecycle, device state |\n\nNote: G2.1 Framework core complete. DMA/IOMMU infrastructure extended with ownership tracking and validation. All cargo checks passing, kernel compiles successfully.'

if old_g21 in content:
    content = content.replace(old_g21, new_g21)
    print('Updated G2.1 note')
else:
    print('G2.1 note not found - checking for alternatives')

with open('docs/graphics/G2-IMPLEMENTATION-TRACKER.md', 'w', encoding='utf-8') as f:
    f.write(content)
print('Tracker updated')