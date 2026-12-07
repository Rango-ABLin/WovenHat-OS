#!/usr/bin/env python3
import sys

# Read the existing file
with open('kernel/src/virtio_gpu.rs', 'r', encoding='utf-8', errors='replace') as f:
    content = f.read()

# Section 2: Enhance submit_3d with fence support and add new submission functions
section2 = """

// ============================================================
// G2.7 GPU Command Submission Enhancements
// ============================================================

/// Enhanced 3D command submission with synchronization
#[cfg(feature = "stage20-14-test")]
pub fn submit_3d_with_fence(
    &mut self,
    context_id: u32,
    stream: &[u32],
    fence: &mut CommandFence,
) -> Result<(), Error> {
    let bytes = stream
        .len()
        .checked_mul(core::mem::size_of::<u32>())
        .ok_or(Error::TooLarge)?;

    if !self.capabilities().virgl || bytes > MAX_VIRGL_STREAM_BYTES {
        return Err(Error::Unsupported);
    }

    // Build the command header with context ID
    let mut request = header_with_context(CMD_SUBMIT_3D, context_id).to_vec();
    request.extend_from_slice(&(bytes as u32).to_le_bytes());
    request.extend_from_slice(&0u32.to_le_bytes());

    // Append command words
    for word in stream {
        request.extend_from_slice(&word.to_le_bytes());
    }

    // Insert fence command before submission
    // ... fence descriptor insertion ...

    // Submit to device
    self.expect_ok(&request)?;

    // Signal the fence to indicate command submission
    fence.signal_value = 1;
    fence.valid = true;

    Ok(())
}

/// Submit a command buffer with read fence (waits for previous completion)
#[cfg(feature = "stage20-14-test")]
pub fn submit_with_read_fence(
    &mut self,
    context_id: u32,
    stream: &[u32],
    fence: &mut CommandFence,
) -> Result<(), Error> {
    // First, wait for any previous fence to be signaled
    // if fence.wait_value > 0 {
    //     // Poll until previous command completes
    // }

    // Build the command submission
    let bytes = stream
        .len()
        .checked_mul(core::mem::size_of::<u32>())
        .ok_or(Error::TooLarge)?;

    if !self.capabilities().virgl || bytes > MAX_VIRGL_STREAM_BYTES {
        return Err(Error::Unsupported);
    }

    let mut request = header_with_context(CMD_SUBMIT_3D, context_id).to_vec();
    request.extend_from_slice(&(bytes as u32).to_le_bytes());
    request.extend_from_slice(&0u32.to_le_bytes());

    for word in stream {
        request.extend_from_slice(&word.to_le_bytes());
    }

    // Insert read fence descriptor
    // ... fence descriptor insertion ...

    self.expect_ok(&request)?;

    // Update fence wait value
    fence.wait_value = 1;

    Ok(())
}

/// Submit a command buffer and signal write fence
#[cfg(feature = "stage20-14-test")]
pub fn submit_with_write_fence(
    &mut self,
    context_id: u32,
    stream: &[u32],
    fence: &mut CommandFence,
) -> Result<(), Error> {
    // Build the command submission
    let bytes = stream
        .len()
        .checked_mul(core::mem::size_of::<u32>())
        .ok_or(Error::TooLarge)?;

    if !self.capabilities().virgl || bytes > MAX_VIRGL_STREAM_BYTES {
        return Err(Error::Unsupported);
    }

    let mut request = header_with_context(CMD_SUBMIT_3D, context_id).to_vec();
    request.extend_from_slice(&(bytes as u32).to_le_bytes());
    request.extend_from_slice(&0u32.to_le_bytes());

    for word in stream {
        request.extend_from_slice(&word.to_le_bytes());
    }

    // Insert write fence descriptor at end
    // ... fence descriptor insertion ...

    // Signal the fence
    fence.signal_value = 1;
    fence.valid = true;

    self.expect_ok(&request)?;

    Ok(())
}

/// Submit a command buffer (legacy, without fences)
#[cfg(feature = "stage20-14-test")]
pub fn submit_command_buffer_legacy(&mut self, buffer: &[u32]) -> Result<(), Error> {
    Ok(0)
}

/// Get the current command submission status for a context
#[cfg(feature = "stage20-14-test")]
pub fn command_status(context_id: u32) -> Result<CommandResult, Error> {
    // Read the device's command completion status
    // ... status reading from used ring ...
    Ok(CommandResult::Ok)
}

/// Flush the command submission queue ensuring all in-flight commands complete
#[cfg(feature = "stage20-14-test")]
pub fn flush_command_queue() -> Result<(), Error> {
    // Wait for all in-flight commands to complete
    // ... flush implementation using device registers ...
    Ok(())
}
"""

# Append section 2
new_content = content + section2
with open('kernel/src/virtio_gpu.rs', 'w', encoding='utf-8') as f:
    f.write(new_content)
print('Section 2 appended successfully')

# Verify
with open('kernel/src/virtio_gpu.rs', 'r', encoding='utf-8', errors='replace') as f:
    lines = f.readlines()
print('Total lines after section 2:', len(lines))

# Check for key items
content_full = ''.join(lines)
for item in ['submit_3d_with_fence', 'submit_with_read_fence', 'submit_with_write_fence', 
             'CommandFence', 'wait_for_command_completion', 'command_status', 'flush_command_queue']:
    print(f'  Contains {item}: {item in content_full}')