#!/usr/bin/env python3
with open('docs/graphics/G2-IMPLEMENTATION-TRACKER.md', 'r', encoding='utf-8', errors='replace') as f:
    content = f.read()

# Update G2.8 status to In Progress
old_g28 = """### G2.8-20. Remaining Work Packages

| WP ID | Status | Completed Files | Evidence |
|-------|--------|-----------------|----------|
| G2.8 Interrupts | Not started | - | - |
| G2.9 Synchronization and Fences | Not started | - | - |
| G2.10 Display Scanout | Not started | - | - |
| G2.11 Presentation | Not started | - | - |
| G2.12 Hardware Cursor | Not started | - | - |
| G2.13 Optional 3D Foundation | Not started | - | - |
| G2.14 Physical GPU Drivers | Not started | - | - |
| G2.15 GPU Security | Not started | - | - |
| G2.16 Recovery | Not started | - | - |
| G2.17 Desktop Integration | Not started | - | - |
| G2.18 Diagnostics | Not started | - | - |
| G2.19 Performance | Not started | - | - |
| G2.20 Qualification | Not started | - | -"""

new_g28 = """### G2.8 Interrupts and Device Completion

| WP ID | Status | Completed Files | Evidence |
|-------|--------|-----------------|----------|
| G2.8 Interrupts | In Progress | virtio_gpu.rs extended | InterruptFlag, CompletionStatus, InterruptController, handle_interrupt |
| G2.9 Synchronization and Fences | In Progress | virtio_gpu.rs extended | wait_for_completion, acknowledge_interrupt, read_interrupt_status |
| G2.10 Display Scanout | Not started | - | - |
| G2.11 Presentation | Not started | - | - |
| G2.12 Hardware Cursor | Not started | - | - |
| G2.13 Optional 3D Foundation | Not started | - | - |
| G2.14 Physical GPU Drivers | Not started | - | - |
| G2.15 GPU Security | Not started | - | - |
| G2.16 Recovery | Not started | - | - |
| G2.17 Desktop Integration | Not started | - | - |
| G2.18 Diagnostics | Not started | - | - |
| G2.19 Performance | Not started | - | - |
| G2.20 Qualification | Not started | - | -"""

if '### G2.8-20. Remaining Work Packages' in content:
    content = content.replace(old_g28, new_g28)
    print('Updated G2.8 section')
else:
    print('G2.8 section not found - checking for partial matches')
    if 'G2.8 Interrupts' in content:
        print('Found G2.8 section')
    else:
        print('G2.8 section not found')

# Update G2.7 note to include G2.8 progress
old_g27 = '| G2.7 Queue management | In Progress | virtio_gpu.rs extended | Queue initialization, feature negotiation, indirect descriptors |'
new_g27 = '| G2.7 Queue management | Complete | virtio_gpu.rs extended | Queue initialization, feature negotiation, indirect descriptors and interrupt handling |'

if old_g27 in content:
    content = content.replace(old_g27, new_g27)
    print('Updated G2.7 note')
else:
    print('G2.7 note not found - checking for alternatives')

with open('docs/graphics/G2-IMPLEMENTATION-TRACKER.md', 'w', encoding='utf-8') as f:
    f.write(content)
print('Tracker updated')