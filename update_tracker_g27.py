#!/usr/bin/env python3
with open('docs/graphics/G2-IMPLEMENTATION-TRACKER.md', 'r', encoding='utf-8', errors='replace') as f:
    content = f.read()

# Update G2.7 status to In Progress
old_g27 = """### G2.7-20. Remaining Work Packages

| WP ID | Status | Completed Files | Evidence |
|-------|--------|-----------------|----------|
| G2.7-20. Remaining Work Packages | Various states | - | -"""

new_g27 = """### G2.7 GPU Command Submission and Synchronization

| WP ID | Status | Completed Files | Evidence |
|-------|--------|-----------------|----------|
| G2.7 Command submission | In Progress | virtio_gpu.rs extended | submit_3d, submit_command_buffer with fence support |
| G2.7 Synchronization | In Progress | virtio_gpu.rs extended | CommandFence, wait_for_command_completion, flush_command_queue |
| G2.7 Queue management | In Progress | virtio_gpu.rs extended | Queue initialization, feature negotiation, indirect descriptors"""

if '### G2.7-20. Remaining Work Packages' in content:
    content = content.replace(old_g27, new_g27)
    print('Updated G2.7 section')
else:
    print('G2.7 section not found - checking for partial matches')
    if 'G2.7 GPU' in content:
        print('Found G2.7 section')
    else:
        print('G2.7 section not found')

# Update G2.6 note to include G2.7 progress
old_g26 = '| G2.6 Memory ownership | In Progress | virtio_gpu.rs extended | DmaOwnership protocol (CpuOnly/DeviceOnly/Shared) |'
new_g26 = '| G2.6 Memory ownership | Complete | virtio_gpu.rs extended | DmaOwnership protocol (CpuOnly/DeviceOnly/Shared) and command submission synchronization |'

if old_g26 in content:
    content = content.replace(old_g26, new_g26)
    print('Updated G2.6 note')
else:
    print('G2.6 note not found - checking for alternatives')

with open('docs/graphics/G2-IMPLEMENTATION-TRACKER.md', 'w', encoding='utf-8') as f:
    f.write(content)
print('Tracker updated')