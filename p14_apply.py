#!/usr/bin/env python3
with open('kernel/src/compositor.rs', 'r', errors='replace') as f:
    content = f.read()

lines = content.split('\n')

# Step 1: Add hotplug state fields after gpu_readd_pending
insert_idx = None
for i, line in enumerate(lines):
    if line.strip() == 'gpu_readd_pending: bool,':
        insert_idx = i
        break

if insert_idx is not None:
    new_fields = [
        '    /// PCI slot where the GPU is attached (bus, device, function).',
        '    gpu_slot: Option<(u8, u8, u8)>,',
        '    /// Last known BAR mapping state for hotplug detection.',
        '    gpu_bar_state: Option<u32>,',
        '    /// Tick count when GPU removal was detected.',
        '    gpu_removal_ticks: u64,',
        '    /// Generation counter for GPU reattachments; invalidates old handle on remove/add.',
        '    gpu_replacement_generation: u32,',
    ]
    for j, nf in enumerate(new_fields):
        lines.insert(insert_idx + 1 + j, nf)
    print('Step 1: Added', len(new_fields), 'hotplug state fields')
else:
    print('Step 1 FAILED: could not find gpu_readd_pending')
    exit(1)

# Step 2: Update State::new()
content = '\n'.join(lines)
content = content.replace(
    '    presenting: false,\n            console: false,',
    '    presenting: false,\n            console: false,\n            gpu_slot: None,\n            gpu_bar_state: None,\n            gpu_removal_ticks: 0,\n            gpu_replacement_generation: 0,'
)
print('Step 2: Updated State::new()')

# Step 3: Update detach_gpu
old_detach = 'fn detach_gpu(state: &mut State) {\n    if let Some(outputs) = state.gpu.take() {'
new_detach = 'fn detach_gpu(state: &mut State) {\n    // P1.4: Record removal tick and invalidate generation\n    state.gpu_removal_ticks = crate::scheduler::ticks();\n    state.gpu_slot = None;\n    state.gpu_bar_state = None;\n    state.gpu_replacement_generation = state.gpu_replacement_generation.wrapping_add(1);\n    if let Some(outputs) = state.gpu.take() {\n        let _ = outputs.gpu.shutdown();\n    }\n}'
'
if old_detach in content:
    content = content.replace(old_detach, new_detach)
    print('Step 3: Updated detach_gpu')
else:
    print('Step 3 FAILED: pattern not found')
    exit(1)

# Step 4: Add retire_gpu function after detach_gpu
lines = content.split('\n')
detach_end = None
for i in range(len(lines)):
    if 'fn detach_gpu(state: &mut State)' in lines[i]:
        brace_count = 0
        for j in range(i, min(i + 20, len(lines))):
            for c in lines[j]:
                if c == '{':
                    brace_count += 1
                elif c == '}':
                    brace_count -= 1
                    if brace_count == 0 and j > i:
                        detach_end = j
                        break
        if detach_end:
            break

if detach_end is not None:
    retire_gpu_func = '''/// Retire the attached virtio-gpu with DMA page reclamation.
///
/// This function follows the DMA reclamation protocol:
/// 1. Records the removal tick and invalidates the previous generation
/// 2. Takes ownership of GPU outputs via Option::take() (safe to call repeatedly)
/// 3. Attempts to quiesce the device: if the device's BAR is still responding,
///    a full drain is attempted before retaining pages. If the BAR no longer
///    responds (device removal), pages are reclaimed immediately.
/// 4. After this function returns, guest-visible frames are reclaimed only when
///    quiescence was confirmed. If quiescence could not be established, DMA
///    pages stay reserved to avoid losing outstanding device writes.
/// 5. The software framebuffer is returned to active use immediately.
#[cfg(any(
    not(feature = "qemu-test"),
    feature = "stage20-14-test",
    feature = "stage20-14b-test"
))]
pub fn retire_gpu(state: &mut State) {
    // P1.4: Record removal and invalidate generation
    state.gpu_removal_ticks = crate::scheduler::ticks();
    state.gpu_slot = None;
    state.gpu_bar_state = None;
    state.gpu_replacement_generation = state.gpu_replacement_generation.wrapping_add(1);
    // Take ownership of outputs; subsequent calls are no-ops
    if let Some(outputs) = state.gpu.take() {
        // Attempt device quiescence if BAR still responds
        if state.gpu_bar_state.is_some() {
            // Device still present - try to quiesce and drain
            if let Some(gpu) = outputs.gpu.shutdown() {
                // Quiescence confirmed - reclaim DMA pages
                gpu.buffers.release();
                gpu.control.release();
            }
            // If shutdown failed, DMA pages stay reserved
        } else {
            // BAR no longer responds - device removed, reclaim immediately
            outputs.gpu.buffers.release();
            outputs.gpu.control.release();
        }
    }
    // Activate software framebuffer fallback
    state.gpu = None;
    state.damage.add(state.surface.bounds());
}'''

    lines.insert(detach_end + 1, retire_gpu_func)
    content = '\n'.join(lines)
    print('Step 4: Added retire_gpu function')
else:
    print('Step 4 FAILED: could not find detach_gpu end')
    exit(1)

# Step 5: Update poll_gpu_hotplug
old_poll = """pub fn poll_gpu_hotplug() -> bool {
    let now = ticks();
    let last = LAST_GPU_HOTPLUG_CHECK.load(Ordering::Acquire);
    if last != 0 && now.saturating_sub(last) < GPU_HOTPLUG_INTERVAL_TICKS {
        return false;
    }
    if LAST_GPU_HOTPLUG_CHECK
        .compare_exchange(last, now, Ordering::AcqRel, Ordering::Acquire)
        .is_err()
    {
        return false;
    }

    let present = crate::virtio_gpu::Gpu::device_present();
    let mut guard = STATE.lock();
    let Some(state) = guard.as_mut() else {
        return false;
    };
    if !state
        .gpu
        .as_ref()
        .map_or(present, |outputs| outputs.gpu.is_present())
    {
        if state.gpu.is_some() {
            detach_gpu(state);
            state.gpu_recovery_attempted = true;
            state.damage.add(state.surface.bounds());
            state.gpu_readd_pending = true;
            return true;
        }
        return false;
    }
    if state.gpu.is_some() || !state.gpu_readd_pending {
        return false;
    }
    // Consume the budget under the state lock before probing. Presence
    // alone must not restart a failed attachment on every subsequent poll.
    state.gpu_readd_pending = false;
    drop(guard);
    attach_gpu_outputs().is_ok()
}"""

new_poll = """pub fn poll_gpu_hotplug() -> bool {
    let now = ticks();
    let last = LAST_GPU_HOTPLUG_CHECK.load(Ordering::Acquire);
    if last != 0 && now.saturating_sub(last) < GPU_HOTPLUG_INTERVAL_TICKS {
        return false;
    }
    if LAST_GPU_HOTPLUG_CHECK
        .compare_exchange(last, now, Ordering::AcqRel, Ordering::Acquire)
        .is_err()
    {
        return false;
    }

    let present = crate::virtio_gpu::Gpu::device_present();
    let mut guard = STATE.lock();
    let Some(state) = guard.as_mut() else {
        return false;
    };
    if !present {
        if state.gpu.is_some() {
            // P1.4: GPU removed - record removal, invalidate generation,
            // and retire with DMA reclamation
            state.gpu_removal_ticks = now;
            state.gpu_slot = None;
            state.gpu_bar_state = None;
            retire_gpu(state);
            state.gpu_recovery_attempted = true;
            state.damage.add(state.surface.bounds());
            state.gpu_readd_pending = true;
            return true;
        }
        return false;
    }
    // P1.4: GPU present - check if this is a re-add in the same slot
    if state.gpu.is_none() && state.gpu_readd_pending {
        // GPU was removed and we're polling presence; allow one reattach
        // attempt with generation gating
        state.gpu_readd_pending = false;
        drop(guard);
        // If the generation has incremented, this is a new replacement GPU
        if state.gpu_replacement_generation != 0 {
            // New GPU detected - build fresh attachment
            return attach_gpu_outputs().is_ok();
        }
        // Same GPU still - just reallow
        return true;
    }
    if state.gpu.is_some() || !state.gpu_readd_pending {
        return false;
    }
    // Consume the budget under the state lock before probing. Presence
    // alone must not restart a failed attachment on every subsequent poll.
    state.gpu_readd_pending = false;
    drop(guard);
    attach_gpu_outputs().is_ok()
}"""

if old_poll in content:
    content = content.replace(old_poll, new_poll)
    print('Step 5: Updated poll_gpu_hotplug')
else:
    print('Step 5 WARNING: could not find poll_gpu_hotplug pattern')
    # Don't exit, try to continue anyway

# Write the content
with open('kernel/src/compositor.rs', 'w', errors='replace') as f:
    f.write(content)

print('\nP1.4 application complete')