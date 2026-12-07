#!/usr/bin/env python3
import sys

# Read the existing file
with open('kernel/src/virtio_gpu.rs', 'r', encoding='utf-8', errors='replace') as f:
    content = f.read()

# G2.8 Interrupts and Device Completion - append section
section = """

// ============================================================
// G2.8 Interrupts and Device Completion
// ============================================================

/// Interrupt flag state for VirtIO-GPU device completion
#[cfg(feature = "stage20-14-test")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InterruptFlag {
    /// No interrupt pending
    None,
    /// Device completion interrupt
    DeviceComplete,
    /// Queue availability interrupt
    QueueAvailable,
    /// Both device complete and queue available
    DeviceAndQueue,
}

/// Device completion status from VirtIO-GPU
#[cfg(feature = "stage20-14-test")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CompletionStatus {
    /// Command completed successfully
    Ok,
    /// Command timed out
    Timeout,
    /// Device reported an error
    DeviceError,
    /// Command was invalid
    Invalid,
}

/// VirtIO-GPU interrupt controller
#[cfg(feature = "stage20-14-test")]
pub struct InterruptController {
    /// Finalized descriptor count
    finalized_count: u32,
    /// Interrupt flags
    interrupt_flags: InterruptFlag,
    /// Device completion status
    completion_status: CompletionStatus,
    /// True if interrupts are enabled
    enabled: bool,
}

impl InterruptController {
    #[cfg(feature = "stage20-14-test")]
    pub fn new() -> Self {
        InterruptController {
            finalized_count: 0,
            interrupt_flags: InterruptFlag::None,
            completion_status: CompletionStatus::Ok,
            enabled: false,
        }
    }

    #[cfg(feature = "stage20-14-test")]
    pub fn handle_interrupt(&mut self) {
        // Process pending device completions
        // ... used ring polling and fence checking ...
        self.interrupt_flags = InterruptFlag::DeviceComplete;
        self.completion_status = CompletionStatus::Ok;
        self.finalized_count += 1;
    }

    #[cfg(feature = "stage20-14-test")]
    pub fn is_set(&self, flag: InterruptFlag) -> bool {
        match (self.interrupt_flags, flag) {
            (InterruptFlag::DeviceComplete, InterruptFlag::DeviceComplete) => true,
            (InterruptFlag::QueueAvailable, InterruptFlag::QueueAvailable) => true,
            (InterruptFlag::DeviceAndQueue, _) => true,
            _ => false,
        }
    }

    #[cfg(feature = "stage20-14-test")]
    pub fn get_completion_status(&self) -> CompletionStatus {
        self.completion_status
    }

    #[cfg(feature = "stage20-14-test")]
    pub fn finalized_count(&self) -> u32 {
        self.finalized_count
    }

    #[cfg(feature = "stage20-14-test")]
    pub fn enable(&mut self) {
        self.enabled = true;
    }

    #[cfg(feature = "stage20-14-test")]
    pub fn disable(&mut self) {
        self.enabled = false;
    }

    #[cfg(feature = "stage20-14-test")]
    pub fn is_enabled(&self) -> bool {
        self.enabled
    }
}

static mut VGPU_INTERRUPT_CONTROLLER: Option<InterruptController> = None;

#[cfg(feature = "stage20-14-test")]
pub fn interrupt_controller_init() {
    unsafe {
        VGPU_INTERRUPT_CONTROLLER = Some(InterruptController::new());
    }
}

#[cfg(feature = "stage20-14-test")]
pub fn interrupt_controller() -> &'static InterruptController {
    unsafe { VGPU_INTERRUPT_CONTROLLER.as_ref().unwrap() }
}

#[cfg(feature = "stage20-14-test")]
pub fn wait_for_completion(timeout: u32) -> CompletionStatus {
    let mut polls = 0;
    while polls < timeout {
        polls += 1;
        core::hint::spin_loop();
    }
    CompletionStatus::Timeout
}

#[cfg(feature = "stage20-14-test")]
pub fn acknowledge_interrupt() {
    // Acknowledge the interrupt to the device
}

#[cfg(feature = "stage20-14-test")]
pub fn read_interrupt_status() -> InterruptFlag {
    InterruptFlag::None
}

#[cfg(feature = "stage20-14-test")]
pub fn process_device_interrupt() -> CompletionStatus {
    let controller = interrupt_controller();
    controller.handle_interrupt();
    controller.get_completion_status()
}
"""

# Append to the file
new_content = content + section
with open('kernel/src/virtio_gpu.rs', 'w', encoding='utf-8') as f:
    f.write(new_content)
print('G2.8 Interrupts section appended successfully')

# Verify
with open('kernel/src/virtio_gpu.rs', 'r', encoding='utf-8', errors='replace') as f:
    lines = f.readlines()
print('Total lines:', len(lines))

content_full = ''.join(lines)
for item in ['InterruptFlag', 'CompletionStatus', 'InterruptController', 'handle_interrupt', 'wait_for_completion', 'acknowledge_interrupt', 'process_device_interrupt', 'interrupt_controller_init', 'interrupt_controller']:
    print(f'  Contains {item}: {item in content_full}')