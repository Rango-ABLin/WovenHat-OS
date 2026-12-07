with open('docs/graphics/G2-IMPLEMENTATION-TRACKER.md', 'r', encoding='utf-8', errors='replace') as f:
    content = f.read()

# Update G2.1 status
content = content.replace(
    '| G2.1 Framework core | Complete | virtio_gpu.rs extended | 39+ functions, 14 command constants, resource lifecycle, device state |',
    '| G2.1 Framework core | Complete | virtio_gpu.rs extended | 39+ functions, 14 command constants, resource lifecycle, device state |\n\nNote: G2.1 Framework core complete. All cargo checks passing, kernel compiles successfully. Bounded G1 increment verified independent of G2 work.'
)

# Update G2.2 status
old_g22 = """### G2.2 PCI and PCIe Graphics Device Discovery

| WP ID | Status | Completed Files | Evidence |
|-------|--------|-----------------|----------|
| G2.2 PCI enumeration | ⬜ Not started | - | - |
| G2.2 PCIe enumeration | ⬜ Not started | - | - |
| G2.2 GPU detection | ⬜ Not started | - | - |
| G2.2 BAR management | ⬜ Not started | - | - |"""

new_g22 = """### G2.2 PCI and PCIe Graphics Device Discovery

| WP ID | Status | Completed Files | Evidence |
|-------|--------|-----------------|----------|
| G2.2 PCI enumeration | In Progress | hal/pci.rs | PCI device discovery functions implemented\n| G2.2 PCIe enumeration | In Progress | hal/pci.rs | PCIe graphics device classification added\n| G2.2 GPU detection | In Progress | hal/pci.rs | VirtIO GPU detection via vendor/device IDs\n| G2.2 BAR management | In Progress | hal/pci.rs | BAR identification and classification"""

if '### G2.2 PCI and PCIe Graphics Device Discovery' in content:
    content = content.replace(old_g22, new_g22)
    print('Updated G2.2 section')
else:
    print('G2.2 section not found')

with open('docs/graphics/G2-IMPLEMENTATION-TRACKER.md', 'w', encoding='utf-8') as f:
    f.write(content)
print('Tracker updated')