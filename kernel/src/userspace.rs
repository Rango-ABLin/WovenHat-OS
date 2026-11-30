use core::arch::global_asm;

#[cfg(feature = "stage10-8-test")]
global_asm!(include_str!("stage10_8.S"));
#[cfg(feature = "stage10-9-test")]
global_asm!(include_str!("stage10_9.S"));

#[cfg(feature = "stage11-aslr-test")]
mod aslr_acceptance;
mod linker;
mod tls_layout;
#[cfg(feature = "stage11-aslr-test")]
pub fn aslr_geometry_self_test() -> bool {
    aslr_acceptance::run()
}

pub fn load_runtime_module(
    space: &mut AddressSpace,
    bytes: alloc::vec::Vec<u8>,
    slot: usize,
) -> Option<RuntimeModuleLoad> {
    linker::load_runtime_module(space, bytes, slot)
}

pub struct RuntimeModuleLoad {
    pub generation: u32,
    pub tls_initializer: alloc::vec::Vec<u8>,
    pub tls_memory_size: usize,
}
#[cfg(feature = "stage11-tls-test")]
mod tls_acceptance;

#[cfg(feature = "stage11-tls-test")]
pub fn compiler_tls_self_test() -> bool {
    tls_acceptance::run()
}

const MAX_IMAGE_MAPPINGS: usize =
    crate::config::MAX_ELF_SEGMENTS * crate::elf::MAX_SCOPE_IMAGES + 1;
pub(crate) const MAX_LAZY_BINDINGS: usize = 8;
use crate::paging;

pub use crate::config::MAX_ANONYMOUS_MAPPINGS;
pub const MAX_DYNAMIC_MODULES: usize = crate::elf::MAX_SCOPE_IMAGES;
pub const MAX_RUNTIME_SYMBOLS: usize = 32;
pub const MAX_RUNTIME_SYMBOL_NAME: usize = 64;
pub const MAX_RUNTIME_LIFECYCLE_FUNCTIONS: usize =
    crate::elf::MAX_SCOPE_IMAGES * crate::elf::MAX_LIFECYCLE_FUNCTIONS;
const MAX_RUNTIME_LIFECYCLES: usize = crate::config::MAX_PROCESSES * MAX_DYNAMIC_MODULES;
// Dynamic TLS has its own bounded arena beyond the shared-library slots.
const DYNAMIC_TLS_START: u64 = USER_REGION_START + 0x2000_0000;

const USER_REGION_START: u64 = 0x0000_4000_0000_0000;
const USER_STACK_OFFSET: u64 = 0x1f_0000;
const ASLR_PAGE: u64 = 4096;
const ASLR_IMAGE_SPAN: u64 = 0x80_000;
const ASLR_STACK_SPAN: u64 = 0x40_000;
const ASLR_MMAP_SPAN: u64 = 0x50_000;

fn aslr_pages(span: u64) -> u64 {
    #[cfg(feature = "qemu-test")]
    {
        let _ = span;
        0
    }
    #[cfg(not(feature = "qemu-test"))]
    {
        crate::entropy::random_range(0, span / ASLR_PAGE)
    }
}

fn aslr_image_delta() -> u64 {
    aslr_pages(ASLR_IMAGE_SPAN) * ASLR_PAGE
}

fn aslr_stack_base() -> Option<u64> {
    USER_REGION_START
        .checked_add(USER_STACK_OFFSET)?
        .checked_sub(aslr_pages(ASLR_STACK_SPAN) * ASLR_PAGE)
}

fn aslr_mmap_base() -> Option<u64> {
    USER_MMAP_START.checked_add(aslr_pages(ASLR_MMAP_SPAN) * ASLR_PAGE)
}
const USER_CODE_SIZE: usize = 4096;

#[cfg(feature = "stage31-process-crash-test")]
global_asm!(
    ".global wovenhat_stage31_process_crash_start",
    ".global wovenhat_stage31_process_crash_end",
    "wovenhat_stage31_process_crash_start:",
    // This address is outside the process image and stack. The user-mode
    // page-fault handler must terminate this process, not the kernel.
    "mov rax, 0x400000300000",
    "mov byte ptr [rax], 1",
    // Unreachable if fault containment is working; retain a clean fallback.
    "mov eax, 3",
    "xor edi, edi",
    "int 0x80",
    "wovenhat_stage31_process_crash_end:",
);

#[cfg(feature = "s03-process-lifecycle-test")]
global_asm!(
    ".global wovenhat_s03_fork_wait_start",
    ".global wovenhat_s03_fork_wait_end",
    "wovenhat_s03_fork_wait_start:",
    "mov eax, 16",
    "int 0x80",
    "cmp rax, -1",
    "je 3f",
    "test rax, rax",
    "jz 1f",
    "mov r12, rax",
    "0:",
    "mov eax, 5",
    "mov rdi, r12",
    "int 0x80",
    "cmp rax, -2",
    "je 0b",
    "cmp rax, 42",
    "jne 2f",
    "xor edi, edi",
    "mov eax, 3",
    "int 0x80",
    "1:",
    "mov edi, 42",
    "mov eax, 3",
    "int 0x80",
    "2:",
    "mov edi, 1",
    "mov eax, 3",
    "int 0x80",
    "wovenhat_s03_fork_wait_end:",
    ".global wovenhat_s03_group_start",
    ".global wovenhat_s03_group_end",
    "wovenhat_s03_group_start:",
    "0:",
    "mov eax, 7",
    "int 0x80",
    "jmp 0b",
    "wovenhat_s03_group_end:",
    ".global wovenhat_s03_handler_start",
    ".global wovenhat_s03_handler_end",
    "wovenhat_s03_handler_start:",
    // Round-trip the bounded termios ABI through the caller-owned stack.
    "mov eax, 33",
    "xor edi, edi",
    "mov esi, 0x5401",
    "mov rdx, 0x4000001fffe0",
    "int 0x80",
    "cmp rax, -1",
    "je 4f",
    "mov eax, 33",
    "mov esi, 0x5402",
    "int 0x80",
    "cmp rax, -1",
    "je 4f",
    "mov eax, 34",
    "mov edi, 10",
    "lea rsi, [rip + wovenhat_s03_handler]",
    "int 0x80",
    "cmp rax, -1",
    "je 4f",
    "mov eax, 4",
    "int 0x80",
    "mov r12, rax",
    "mov eax, 26",
    "mov rdi, r12",
    "mov esi, 10",
    "int 0x80",
    "mov edi, 1",
    "mov eax, 3",
    "int 0x80",
    "wovenhat_s03_handler:",
    "mov edi, 42",
    "mov eax, 3",
    "int 0x80",
    "4:",
    "mov edi, 1",
    "mov eax, 3",
    "int 0x80",
    "wovenhat_s03_handler_end:",
);

#[cfg(feature = "s03-process-lifecycle-test")]
global_asm!(
    ".global wovenhat_s03_session_start",
    ".global wovenhat_s03_session_end",
    "wovenhat_s03_session_start:",
    // setsid must create a session/process group for a non-group-leader.
    "mov eax, 245",
    "int 0x80",
    "cmp rax, -1",
    "je 2f",
    "mov r12, rax",
    "mov eax, 244",
    "xor edi, edi",
    "int 0x80",
    "cmp rax, r12",
    "jne 3f",
    "mov edi, 42",
    "mov eax, 3",
    "int 0x80",
    "2:",
    "mov edi, 11",
    "mov eax, 3",
    "int 0x80",
    "3:",
    "mov edi, 12",
    "mov eax, 3",
    "int 0x80",
    "mov edi, 1",
    "mov eax, 3",
    "int 0x80",
    "wovenhat_s03_session_end:",
);

#[cfg(feature = "s03-process-lifecycle-test")]
global_asm!(
    ".global wovenhat_s03_tostop_start",
    ".global wovenhat_s03_tostop_end",
    "wovenhat_s03_tostop_start:",
    "mov eax, 33",
    "xor edi, edi",
    "mov esi, 0x5401",
    "mov rdx, 0x4000001fffe0",
    "int 0x80",
    "cmp rax, -1",
    "je 3f",
    // Termios::local_flags is the fourth u32 in the bounded record.
    "or dword ptr [rdx + 12], 0x100",
    "mov eax, 33",
    "mov esi, 0x5402",
    "int 0x80",
    "cmp rax, -1",
    "je 4f",
    // A background write with TOSTOP enabled must receive SIGTTOU.
    "mov eax, 1",
    "mov edi, 1",
    "mov rsi, rdx",
    "mov edx, 1",
    "int 0x80",
    "cmp rax, -1",
    "je 5f",
    "mov edi, 14",
    "mov eax, 3",
    "int 0x80",
    "3:",
    "mov edi, 11",
    "mov eax, 3",
    "int 0x80",
    "4:",
    "mov edi, 12",
    "mov eax, 3",
    "int 0x80",
    "5:",
    "mov edi, 13",
    "mov eax, 3",
    "int 0x80",
    "2:",
    "mov eax, 7",
    "int 0x80",
    "jmp 2b",
    "wovenhat_s03_tostop_end:",
);

#[cfg(feature = "s03-process-lifecycle-test")]
global_asm!(
    ".global wovenhat_s03_orphan_start",
    ".global wovenhat_s03_orphan_end",
    "wovenhat_s03_orphan_start:",
    "mov eax, 16",
    "int 0x80",
    "cmp rax, -1",
    "je 3f",
    "test rax, rax",
    "jz 1f",
    // The parent exits, leaving the stopped child to the init surrogate.
    "xor edi, edi",
    "mov eax, 3",
    "int 0x80",
    "1:",
    "mov eax, 4",
    "int 0x80",
    "mov r12, rax",
    "mov eax, 36",
    "xor edi, edi",
    "xor esi, esi",
    "int 0x80",
    "mov eax, 26",
    "mov rdi, r12",
    "mov esi, 19",
    "int 0x80",
    "2:",
    "mov eax, 7",
    "int 0x80",
    "jmp 2b",
    "3:",
    "mov edi, 1",
    "mov eax, 3",
    "int 0x80",
    "wovenhat_s03_orphan_end:",
);

#[cfg(feature = "s03-process-lifecycle-test")]
global_asm!(
    ".global wovenhat_s03_vintr_start",
    ".global wovenhat_s03_vintr_end",
    "wovenhat_s03_vintr_start:",
    "1:",
    "mov eax, 0",
    "xor edi, edi",
    "mov rsi, 0x4000001fffe0",
    "mov edx, 1",
    "int 0x80",
    "cmp rax, -1",
    "je 2f",
    "test rax, rax",
    "jz 1b",
    "cmp byte ptr [rsi], 3",
    "je 2f",
    "jmp 1b",
    "2:",
    "mov edi, 1",
    "mov eax, 3",
    "int 0x80",
    "wovenhat_s03_vintr_end:",
);

global_asm!(
    ".global wovenhat_user_program_start",
    ".global wovenhat_user_program_end",
    "wovenhat_user_program_start:",
    "mov eax, 16",
    "int 0x80",
    "cmp rax, -1",
    "je wovenhat_user_failure",
    "test rax, rax",
    "jz wovenhat_fork_child",
    "mov r12, rax",
    // A parent may signal its own child (signal 0 probes without delivering).
    "mov eax, 26",
    "mov rdi, r12",
    "xor esi, esi",
    "int 0x80",
    "test rax, rax",
    "jne wovenhat_user_failure",
    "wovenhat_fork_wait:",
    "mov eax, 5",
    // `waitpid(-1)` exercises bounded wait-any selection and reaping.
    "mov rdi, -1",
    "int 0x80",
    "cmp rax, -2",
    "jne wovenhat_fork_reaped",
    "mov eax, 7",
    "int 0x80",
    "jmp wovenhat_fork_wait",
    "wovenhat_fork_reaped:",
    "cmp rax, 42",
    "jne wovenhat_user_failure",
    "jmp wovenhat_fork_parent",
    "wovenhat_fork_child:",
    // A child may not signal its parent: kill(getppid(), 0) must fail. Any
    // other result exits 1, which the parent rejects (it expects 42).
    "mov eax, 25",
    "int 0x80",
    "mov rdi, rax",
    "xor esi, esi",
    "mov eax, 26",
    "int 0x80",
    "cmp rax, -1",
    "jne wovenhat_user_failure",
    "mov edi, 42",
    "mov eax, 3",
    "int 0x80",
    "wovenhat_fork_parent:",
    "mov eax, 0",
    "xor edi, edi",
    "mov rsi, 0x4000001f0000",
    "mov edx, 1",
    "int 0x80",
    "cmp rax, 1",
    "jne wovenhat_user_failure",
    "cmp byte ptr [rsi], 97",
    "jne wovenhat_user_failure",
    "mov eax, 1",
    "mov edi, 1",
    "lea rsi, [rip + wovenhat_user_message]",
    "mov edx, 27",
    "int 0x80",
    "mov eax, 1",
    "mov edi, 2",
    "lea rsi, [rip + wovenhat_user_message]",
    "xor edx, edx",
    "int 0x80",
    "test rax, rax",
    "jne wovenhat_user_failure",
    "mov eax, 2",
    "lea rdi, [rip + wovenhat_user_path]",
    "mov esi, 9",
    "int 0x80",
    "mov r12, rax",
    "mov eax, 0",
    "mov rsi, 0x4000001f0000",
    "mov rdi, r12",
    "mov edx, 64",
    "int 0x80",
    "mov r13, rax",
    "mov eax, 1",
    "mov edi, 1",
    "mov rsi, 0x4000001f0000",
    "mov eax, 6",
    "mov rdi, r12",
    "int 0x80",
    "mov eax, 8",
    "mov edi, 4096",
    "mov esi, 1",
    "int 0x80",
    "mov r14, rax",
    "mov r15d, 0x4e484154",
    "mov ebx, 0x574f5645",
    "shl rbx, 32",
    "or r15, rbx",
    "mov qword ptr [r14], r15",
    "cmp qword ptr [r14], r15",
    "jne wovenhat_user_failure",
    "mov eax, 9",
    "mov rdi, r14",
    "mov esi, 4096",
    "int 0x80",
    "test rax, rax",
    "jne wovenhat_user_failure",
    // Pointers outside the canonical user half must fail with -1 and leave
    // the kernel running: non-canonical, kernel-half, and a range crossing
    // the top of user space, through both a buffer and a path argument.
    "mov eax, 1",
    "mov edi, 1",
    "mov rsi, 0x0001000000000000",
    "mov edx, 1",
    "int 0x80",
    "cmp rax, -1",
    "jne wovenhat_user_failure",
    "mov eax, 1",
    "mov edi, 1",
    "mov rsi, 0xffff800000000000",
    "mov edx, 1",
    "int 0x80",
    "cmp rax, -1",
    "jne wovenhat_user_failure",
    "mov eax, 1",
    "mov edi, 1",
    "mov rsi, 0x00007fffffffffff",
    "mov edx, 2",
    "int 0x80",
    "cmp rax, -1",
    "jne wovenhat_user_failure",
    "mov eax, 2",
    "mov rdi, 0x8000000000000000",
    "mov esi, 9",
    "int 0x80",
    "cmp rax, -1",
    "jne wovenhat_user_failure",
    // A signal handler must be executable user code: a non-canonical or
    // kernel-half handler is refused. Ignore (1) and default (0) still work.
    "mov eax, 34",
    "mov edi, 10",
    "mov rsi, 0x8000000000000000",
    "int 0x80",
    "cmp rax, -1",
    "jne wovenhat_user_failure",
    "mov eax, 34",
    "mov edi, 10",
    "mov rsi, 0xffff800000000000",
    "int 0x80",
    "cmp rax, -1",
    "jne wovenhat_user_failure",
    "mov eax, 34",
    "mov edi, 10",
    "mov esi, 1",
    "int 0x80",
    "test rax, rax",
    "jne wovenhat_user_failure",
    "mov eax, 34",
    "mov edi, 10",
    "xor esi, esi",
    "int 0x80",
    "cmp rax, 1",
    "jne wovenhat_user_failure",
    "mov eax, 13",
    "int 0x80",
    "cmp rax, 1000",
    "jne wovenhat_user_failure",
    "mov eax, 14",
    "int 0x80",
    "cmp rax, 1000",
    "jne wovenhat_user_failure",
    // Stage 10.3: exercise the real Ring-3 async completion ABI.
    // Use scratch space in the already-mapped userspace stack for the
    // completion record. Avoiding mmap/munmap here keeps this ABI probe
    // independent of the VM allocator and prevents a preservation stress
    // run from turning a syscall-ABI test into additional paging churn.
    "lea r14, [rsp - 32]",
    // AsyncCreate(Service=3).
    "mov eax, 64",
    "mov edi, 3",
    "int 0x80",
    "cmp rax, -1",
    "je wovenhat_user_failure",
    "mov r12, rax",
    // AsyncPoll must report pending without consuming the handle.
    "mov eax, 65",
    "mov rdi, r12",
    "mov rsi, r14",
    "int 0x80",
    "test rax, rax",
    "jne wovenhat_user_failure",
    // Owner-managed Service completion. Device/network/block producers remain kernel-only.
    "mov eax, 68",
    "mov rdi, r12",
    "mov esi, 7",
    "mov edx, 0x1234",
    "int 0x80",
    "test rax, rax",
    "jne wovenhat_user_failure",
    // Completion-before-wait must be latched and copied to Ring 3.
    "mov eax, 66",
    "mov rdi, r12",
    "mov rsi, r14",
    "int 0x80",
    "cmp rax, 1",
    "jne wovenhat_user_failure",
    "cmp dword ptr [r14], 7",
    "jne wovenhat_user_failure",
    "cmp qword ptr [r14 + 8], 0x1234",
    "jne wovenhat_user_failure",
    // The consumed generation-tagged handle must now be stale.
    "mov eax, 65",
    "mov rdi, r12",
    "mov rsi, r14",
    "int 0x80",
    "cmp rax, -1",
    "jne wovenhat_user_failure",
    // Explicit cancellation must also invalidate the handle.
    "mov eax, 64",
    "mov edi, 3",
    "int 0x80",
    "cmp rax, -1",
    "je wovenhat_user_failure",
    "mov r12, rax",
    "mov eax, 67",
    "mov rdi, r12",
    "int 0x80",
    "test rax, rax",
    "jne wovenhat_user_failure",
    "mov eax, 65",
    "mov rdi, r12",
    "mov rsi, r14",
    "int 0x80",
    "cmp rax, -1",
    "jne wovenhat_user_failure",
    // Deliberately abandon one pending Service operation. Process teardown must
    // reclaim it, proving Stage 10.3 owner cleanup rather than relying on apps.
    "mov eax, 64",
    "mov edi, 3",
    "int 0x80",
    "cmp rax, -1",
    "je wovenhat_user_failure",
    "mov eax, 4",
    "int 0x80",
    "xor edi, edi",
    "mov eax, 3",
    "int 0x80",
    "wovenhat_user_failure:",
    "mov edi, 1",
    "mov eax, 3",
    "int 0x80",
    "2:",
    "jmp 2b",
    "wovenhat_user_message:",
    ".ascii \"[USER] syscall I/O online!\\n\"",
    "wovenhat_user_path:",
    ".ascii \"/etc/motd\"",
    "wovenhat_user_program_end:",
);

global_asm!(
    ".section .rodata.wovenhat_stage10_4_stub, \"a\"",
    ".global wovenhat_stage10_4_program_start",
    ".global wovenhat_stage10_4_program_end",
    "wovenhat_stage10_4_program_start:",
    // 528-byte completion record in stack scratch space.
    "lea r13, [rsp - 640]",
    // Real asynchronous read of LBA 0.
    "mov eax, 69",
    "xor edi, edi",
    "int 0x80",
    "cmp rax, -1",
    "je wovenhat_stage10_4_failure",
    "mov r12, rax",
    "mov eax, 72",
    "mov rdi, r12",
    "mov rsi, r13",
    "int 0x80",
    "cmp rax, 1",
    "jne wovenhat_stage10_4_failure",
    // Device result can be success or a normal device/bounds error; the async
    // lifecycle itself must always complete and consume the handle.
    "cmp dword ptr [r13], 0",
    "je 31f",
    "cmp dword ptr [r13], -1",
    "jne wovenhat_stage10_4_failure",
    "31:",
    "mov eax, 71",
    "mov rdi, r12",
    "mov rsi, r13",
    "int 0x80",
    "cmp rax, -1",
    "jne wovenhat_stage10_4_failure",
    // Prove write copy-in + real queueing without modifying media: LBA -1 is
    // rejected by ATA bounds checking before any write command is issued.
    "lea r15, [rsp - 1152]",
    "mov rcx, 64",
    "xor eax, eax",
    "mov rdi, r15",
    "rep stosq",
    "mov eax, 70",
    "mov rdi, -1",
    "mov rsi, r15",
    "int 0x80",
    "cmp rax, -1",
    "je wovenhat_stage10_4_failure",
    "mov r12, rax",
    "mov eax, 72",
    "mov rdi, r12",
    "mov rsi, r13",
    "int 0x80",
    "cmp rax, 1",
    "jne wovenhat_stage10_4_failure",
    "cmp dword ptr [r13], -1",
    "jne wovenhat_stage10_4_failure",
    // Explicit block cancellation must detach the queue entry and stale the
    // generation-tagged handle even if the worker is racing the request.
    "mov eax, 69",
    "mov rdi, -1",
    "int 0x80",
    "cmp rax, -1",
    "je wovenhat_stage10_4_failure",
    "mov r12, rax",
    "mov eax, 67",
    "mov rdi, r12",
    "int 0x80",
    "test rax, rax",
    "jne wovenhat_stage10_4_failure",
    "mov eax, 71",
    "mov rdi, r12",
    "mov rsi, r13",
    "int 0x80",
    "cmp rax, -1",
    "jne wovenhat_stage10_4_failure",
    // Leave one queued read uncollected. Process exit must reclaim both the
    // block queue/bounce buffer and its generation-tagged generic handle.
    "mov eax, 69",
    "mov rdi, -1",
    "int 0x80",
    "cmp rax, -1",
    "je wovenhat_stage10_4_failure",
    "xor edi, edi",
    "mov eax, 3",
    "int 0x80",
    "wovenhat_stage10_4_failure:",
    "mov edi, 1",
    "mov eax, 3",
    "int 0x80",
    "1:",
    "jmp 1b",
    "wovenhat_stage10_4_program_end:",
    ".previous",
);

#[cfg(feature = "stage11-2-test")]
global_asm!(
    ".global wovenhat_stage11_2_program_start",
    ".global wovenhat_stage11_2_program_end",
    "wovenhat_stage11_2_program_start:",
    // Start one real scheduler-backed thread at the RX worker label.
    "lea rdi, [rip + wovenhat_stage11_2_worker]",
    "mov esi, 16384",
    "mov eax, 130",
    "int 0x80",
    "cmp rax, -1",
    "je wovenhat_stage11_2_fail",
    "mov r12, rax",
    "wovenhat_stage11_2_join:",
    "mov eax, 132",
    "mov rdi, r12",
    "int 0x80",
    "cmp rax, -2",
    "je wovenhat_stage11_2_yield",
    "cmp rax, 17",
    "jne wovenhat_stage11_2_fail",
    // Cancel a sibling before it exits itself; join must observe the
    // requested status and reclaim its stack/TLS mappings.
    "lea rdi, [rip + wovenhat_stage11_2_canceled_worker]",
    "mov esi, 16384",
    "mov eax, 130",
    "int 0x80",
    "cmp rax, -1",
    "je wovenhat_stage11_2_fail",
    "mov r12, rax",
    "mov rdi, r12",
    "mov esi, 23",
    "mov eax, 136",
    "int 0x80",
    "cmp rax, -1",
    "je wovenhat_stage11_2_fail",
    "mov eax, 132",
    "mov rdi, r12",
    "int 0x80",
    "cmp rax, 23",
    "jne wovenhat_stage11_2_fail",
    // Exit the process with an unjoined sibling. The parent wait must not
    // destroy this process address space until the sibling is retired.
    "lea rdi, [rip + wovenhat_stage11_2_cleanup_worker]",
    "mov esi, 16384",
    "mov eax, 130",
    "int 0x80",
    "cmp rax, -1",
    "je wovenhat_stage11_2_fail",
    "xor edi, edi",
    "mov eax, 3",
    "int 0x80",
    "3:",
    "pause",
    "jmp 3b",
    "xor edi, edi",
    "mov eax, 3",
    "int 0x80",
    "wovenhat_stage11_2_yield:",
    "mov eax, 7",
    "int 0x80",
    "jmp wovenhat_stage11_2_join",
    "wovenhat_stage11_2_fail:",
    "mov edi, 91",
    "mov eax, 3",
    "int 0x80",
    "wovenhat_stage11_2_worker:",
    "mov edi, 17",
    "mov eax, 131",
    "int 0x80",
    "2:",
    "hlt",
    "jmp 2b",
    "wovenhat_stage11_2_canceled_worker:",
    "4:",
    "pause",
    "jmp 4b",
    "wovenhat_stage11_2_cleanup_worker:",
    "5:",
    "pause",
    "jmp 5b",
    "wovenhat_stage11_2_program_end:",
);

global_asm!(
    ".section .rodata.wovenhat_stage10_5_stub, \"a\"",
    ".global wovenhat_stage10_5_program_start",
    ".global wovenhat_stage10_5_program_end",
    "wovenhat_stage10_5_program_start:",
    // Stack scratch: request at r13 (24 bytes), completion at r14 (16),
    // write source at r15 (16), read destination at rbx (16).
    "lea r13, [rsp - 128]",
    "lea r14, [rsp - 160]",
    "lea r15, [rsp - 192]",
    "lea rbx, [rsp - 224]",
    "mov rax, 0x5441484e45564f57", // WOVENHAT
    "mov [r15], rax",
    "mov rax, 0x2121434e5953412d", // -ASYNC!!
    "mov [r15 + 8], rax",
    // Open ordinary User-domain file.
    "mov eax, 2",
    "lea rdi, [rip + wovenhat_stage10_5_path]",
    "mov esi, 10",
    "int 0x80",
    "cmp rax, -1",
    "je wovenhat_stage10_5_failure",
    "mov r12, rax",
    // request { offset=0, buffer=r15, length=16 }
    "mov qword ptr [r13], 0",
    "mov [r13 + 8], r15",
    "mov qword ptr [r13 + 16], 16",
    "mov eax, 74",
    "mov rdi, r12",
    "mov rsi, r13",
    "int 0x80",
    "cmp rax, -1",
    "je wovenhat_stage10_5_failure",
    "mov rbp, rax",
    // Close immediately: request must survive through its pinned OpenFileId.
    "mov eax, 6",
    "mov rdi, r12",
    "int 0x80",
    "test rax, rax",
    "jne wovenhat_stage10_5_failure",
    "mov eax, 76",
    "mov rdi, rbp",
    "mov rsi, r14",
    "xor edx, edx",
    "int 0x80",
    "cmp rax, 1",
    "jne wovenhat_stage10_5_failure",
    "cmp dword ptr [r14], 0",
    "jne wovenhat_stage10_5_failure",
    "cmp qword ptr [r14 + 8], 16",
    "jne wovenhat_stage10_5_failure",
    // Consumed handles must be stale.
    "mov eax, 75",
    "mov rdi, rbp",
    "mov rsi, r14",
    "mov rdx, rbx",
    "int 0x80",
    "cmp rax, -1",
    "jne wovenhat_stage10_5_failure",
    // Reopen and positional async-read the bytes just written.
    "mov eax, 2",
    "lea rdi, [rip + wovenhat_stage10_5_path]",
    "mov esi, 10",
    "int 0x80",
    "cmp rax, -1",
    "je wovenhat_stage10_5_failure",
    "mov r12, rax",
    "mov qword ptr [r13], 0",
    "mov qword ptr [r13 + 8], 0",
    "mov qword ptr [r13 + 16], 16",
    "mov eax, 73",
    "mov rdi, r12",
    "mov rsi, r13",
    "int 0x80",
    "cmp rax, -1",
    "je wovenhat_stage10_5_failure",
    "mov rbp, rax",
    "mov eax, 6",
    "mov rdi, r12",
    "int 0x80",
    "test rax, rax",
    "jne wovenhat_stage10_5_failure",
    "mov eax, 76",
    "mov rdi, rbp",
    "mov rsi, r14",
    "mov rdx, rbx",
    "int 0x80",
    "cmp rax, 1",
    "jne wovenhat_stage10_5_failure",
    "cmp dword ptr [r14], 0",
    "jne wovenhat_stage10_5_failure",
    "cmp qword ptr [r14 + 8], 16",
    "jne wovenhat_stage10_5_failure",
    "mov rax, 0x5441484e45564f57",
    "cmp [rbx], rax",
    "jne wovenhat_stage10_5_failure",
    "mov rax, 0x2121434e5953412d",
    "cmp [rbx + 8], rax",
    "jne wovenhat_stage10_5_failure",
    // Explicit cancellation: queue object and generic handle must detach.
    "mov eax, 2",
    "lea rdi, [rip + wovenhat_stage10_5_path]",
    "mov esi, 10",
    "int 0x80",
    "cmp rax, -1",
    "je wovenhat_stage10_5_failure",
    "mov r12, rax",
    "mov eax, 73",
    "mov rdi, r12",
    "mov rsi, r13",
    "int 0x80",
    "cmp rax, -1",
    "je wovenhat_stage10_5_failure",
    "mov rbp, rax",
    "mov eax, 67",
    "mov rdi, rbp",
    "int 0x80",
    "test rax, rax",
    "jne wovenhat_stage10_5_failure",
    "mov eax, 6",
    "mov rdi, r12",
    "int 0x80",
    "mov eax, 75",
    "mov rdi, rbp",
    "mov rsi, r14",
    "mov rdx, rbx",
    "int 0x80",
    "cmp rax, -1",
    "jne wovenhat_stage10_5_failure",
    // Abandon a fourth request; process teardown owns its cleanup.
    "mov eax, 2",
    "lea rdi, [rip + wovenhat_stage10_5_path]",
    "mov esi, 10",
    "int 0x80",
    "cmp rax, -1",
    "je wovenhat_stage10_5_failure",
    "mov r12, rax",
    "mov eax, 73",
    "mov rdi, r12",
    "mov rsi, r13",
    "int 0x80",
    "cmp rax, -1",
    "je wovenhat_stage10_5_failure",
    "mov eax, 6",
    "mov rdi, r12",
    "int 0x80",
    "xor edi, edi",
    "mov eax, 3",
    "int 0x80",
    "wovenhat_stage10_5_failure:",
    "mov edi, 1",
    "mov eax, 3",
    "int 0x80",
    "1:",
    "jmp 1b",
    "wovenhat_stage10_5_path:",
    ".ascii \"/tmp/s10.5\"",
    "wovenhat_stage10_5_program_end:",
    ".previous",
);

global_asm!(
    ".section .rodata.wovenhat_stage10_6_stub, \"a\"",
    ".global wovenhat_stage10_6_program_start",
    ".global wovenhat_stage10_6_program_end",
    "wovenhat_stage10_6_program_start:",
    // Scratch: completion r14, send source r15, receive destination rbx.
    "lea r14, [rsp - 160]",
    "lea r15, [rsp - 192]",
    "lea rbx, [rsp - 224]",
    "mov rax, 0x5441484e45564f57",
    "mov [r15], rax",
    "mov rax, 0x2158522d54454e2d",
    "mov [r15 + 8], rax",
    // Async UDP send to QEMU DNS proxy 10.0.2.3:53.
    "mov eax, 37",
    "mov edi, 1",
    "int 0x80",
    "cmp rax, -1",
    "je wovenhat_stage10_6_failure",
    "mov r12, rax",
    "mov eax, 39",
    "mov rdi, r12",
    "mov rsi, 0x000000350a000203",
    "int 0x80",
    "cmp rax, -1",
    "je wovenhat_stage10_6_failure",
    "mov eax, 77",
    "mov rdi, r12",
    "mov rsi, r15",
    "mov edx, 16",
    "int 0x80",
    "cmp rax, -1",
    "je wovenhat_stage10_6_failure",
    "mov r13, rax",
    // Close immediately; the async request must pin the exact socket object.
    "mov eax, 42",
    "mov rdi, r12",
    "int 0x80",
    "test rax, rax",
    "jne wovenhat_stage10_6_failure",
    "mov eax, 80",
    "mov rdi, r13",
    "mov rsi, r14",
    "xor edx, edx",
    "int 0x80",
    "cmp rax, 1",
    "jne wovenhat_stage10_6_failure",
    "cmp dword ptr [r14], 0",
    "jne wovenhat_stage10_6_failure",
    "cmp qword ptr [r14 + 8], 16",
    "jne wovenhat_stage10_6_failure",
    // Consumed network handle must be stale.
    "mov eax, 79",
    "mov rdi, r13",
    "mov rsi, r14",
    "mov rdx, rbx",
    "int 0x80",
    "cmp rax, -1",
    "jne wovenhat_stage10_6_failure",
    // Real async receive on UDP/7001. Host harness injects WOVENHAT-NET-RX!.
    "mov eax, 37",
    "mov edi, 1",
    "int 0x80",
    "cmp rax, -1",
    "je wovenhat_stage10_6_failure",
    "mov r12, rax",
    "mov eax, 38",
    "mov rdi, r12",
    "mov esi, 7001",
    "int 0x80",
    "test rax, rax",
    "jne wovenhat_stage10_6_failure",
    "mov eax, 78",
    "mov rdi, r12",
    "mov esi, 16",
    "int 0x80",
    "cmp rax, -1",
    "je wovenhat_stage10_6_failure",
    "mov r13, rax",
    "mov eax, 42",
    "mov rdi, r12",
    "int 0x80",
    "test rax, rax",
    "jne wovenhat_stage10_6_failure",
    "mov eax, 80",
    "mov rdi, r13",
    "mov rsi, r14",
    "mov rdx, rbx",
    "int 0x80",
    "cmp rax, 1",
    "jne wovenhat_stage10_6_failure",
    "cmp dword ptr [r14], 0",
    "jne wovenhat_stage10_6_failure",
    "cmp qword ptr [r14 + 8], 16",
    "jne wovenhat_stage10_6_failure",
    "mov rax, 0x5441484e45564f57",
    "cmp [rbx], rax",
    "jne wovenhat_stage10_6_failure",
    "mov rax, 0x2158522d54454e2d",
    "cmp [rbx + 8], rax",
    "jne wovenhat_stage10_6_failure",
    // Explicit cancellation of a pending receive.
    "mov eax, 37",
    "mov edi, 1",
    "int 0x80",
    "cmp rax, -1",
    "je wovenhat_stage10_6_failure",
    "mov r12, rax",
    "mov eax, 38",
    "mov rdi, r12",
    "mov esi, 7002",
    "int 0x80",
    "test rax, rax",
    "jne wovenhat_stage10_6_failure",
    "mov eax, 78",
    "mov rdi, r12",
    "mov esi, 16",
    "int 0x80",
    "cmp rax, -1",
    "je wovenhat_stage10_6_failure",
    "mov r13, rax",
    "mov eax, 67",
    "mov rdi, r13",
    "int 0x80",
    "test rax, rax",
    "jne wovenhat_stage10_6_failure",
    "mov eax, 42",
    "mov rdi, r12",
    "int 0x80",
    "mov eax, 79",
    "mov rdi, r13",
    "mov rsi, r14",
    "mov rdx, rbx",
    "int 0x80",
    "cmp rax, -1",
    "jne wovenhat_stage10_6_failure",
    // Abandon one pinned receive; process teardown must detach it and close.
    "mov eax, 37",
    "mov edi, 1",
    "int 0x80",
    "cmp rax, -1",
    "je wovenhat_stage10_6_failure",
    "mov r12, rax",
    "mov eax, 38",
    "mov rdi, r12",
    "mov esi, 7003",
    "int 0x80",
    "test rax, rax",
    "jne wovenhat_stage10_6_failure",
    "mov eax, 78",
    "mov rdi, r12",
    "mov esi, 16",
    "int 0x80",
    "cmp rax, -1",
    "je wovenhat_stage10_6_failure",
    "mov eax, 42",
    "mov rdi, r12",
    "int 0x80",
    "xor edi, edi",
    "mov eax, 3",
    "int 0x80",
    "wovenhat_stage10_6_failure:",
    "mov edi, 1",
    "mov eax, 3",
    "int 0x80",
    "1:",
    "jmp 1b",
    "wovenhat_stage10_6_program_end:",
    ".previous",
);

global_asm!(
    ".section .rodata.wovenhat_stage10_7_stub, \"a\"",
    ".global wovenhat_stage10_7_program_start",
    ".global wovenhat_stage10_7_program_end",
    "wovenhat_stage10_7_program_start:",
    // Scratch: completion r14, TX r15, RX rbx; assertion ID at rsp-248.
    // MOV preserves flags so diagnostics do not change any branch predicate.
    // Host endpoint 10.0.2.2:18080. Failure exit codes identify assertions 1-35.
    "lea r14, [rsp - 160]",
    "lea r15, [rsp - 192]",
    "lea rbx, [rsp - 224]",
    "mov rax, 0x5441484e45564f57",
    "mov [r15], rax",
    "mov rax, 0x2158542d5043542d",
    "mov [r15 + 8], rax",
    // Connection A: async connect, then submit send and close descriptor before completion.
    "mov eax, 37",
    "mov edi, 2",
    "int 0x80",
    "cmp rax, -1",
    "mov qword ptr [rsp - 248], 1",
    "je wovenhat_stage10_7_failure",
    "mov r12, rax",
    "mov eax, 81",
    "mov rdi, r12",
    "mov rsi, 0x000046a00a000202",
    "int 0x80",
    "cmp rax, -1",
    "mov qword ptr [rsp - 248], 2",
    "je wovenhat_stage10_7_failure",
    "mov r13, rax",
    "mov eax, 80",
    "mov rdi, r13",
    "mov rsi, r14",
    "xor edx, edx",
    "int 0x80",
    "cmp rax, 1",
    "mov qword ptr [rsp - 248], 3",
    "jne wovenhat_stage10_7_failure",
    "cmp dword ptr [r14], 0",
    "mov qword ptr [rsp - 248], 4",
    "jne wovenhat_stage10_7_failure",
    "mov eax, 77",
    "mov rdi, r12",
    "mov rsi, r15",
    "mov edx, 16",
    "int 0x80",
    "cmp rax, -1",
    "mov qword ptr [rsp - 248], 5",
    "je wovenhat_stage10_7_failure",
    "mov r13, rax",
    "mov eax, 42",
    "mov rdi, r12",
    "int 0x80",
    "test rax, rax",
    "mov qword ptr [rsp - 248], 6",
    "jne wovenhat_stage10_7_failure",
    "mov eax, 80",
    "mov rdi, r13",
    "mov rsi, r14",
    "xor edx, edx",
    "int 0x80",
    "cmp rax, 1",
    "mov qword ptr [rsp - 248], 7",
    "jne wovenhat_stage10_7_failure",
    "cmp dword ptr [r14], 0",
    "mov qword ptr [rsp - 248], 8",
    "jne wovenhat_stage10_7_failure",
    "cmp qword ptr [r14 + 8], 16",
    "mov qword ptr [rsp - 248], 9",
    "jne wovenhat_stage10_7_failure",
    // Connection B: queue receive BEFORE send. The host waits for TX, so a
    // worker that retries only the first blocked slot deterministically stalls.
    "mov eax, 37",
    "mov edi, 2",
    "int 0x80",
    "cmp rax, -1",
    "mov qword ptr [rsp - 248], 10",
    "je wovenhat_stage10_7_failure",
    "mov r12, rax",
    "mov eax, 81",
    "mov rdi, r12",
    "mov rsi, 0x000046a00a000202",
    "int 0x80",
    "cmp rax, -1",
    "mov qword ptr [rsp - 248], 11",
    "je wovenhat_stage10_7_failure",
    "mov r13, rax",
    "mov eax, 80",
    "mov rdi, r13",
    "mov rsi, r14",
    "xor edx, edx",
    "int 0x80",
    "cmp rax, 1",
    "mov qword ptr [rsp - 248], 12",
    "jne wovenhat_stage10_7_failure",
    "cmp dword ptr [r14], 0",
    "mov qword ptr [rsp - 248], 13",
    "jne wovenhat_stage10_7_failure",
    "mov eax, 78",
    "mov rdi, r12",
    "mov esi, 16",
    "int 0x80",
    "cmp rax, -1",
    "mov qword ptr [rsp - 248], 14",
    "je wovenhat_stage10_7_failure",
    "mov [rsp - 240], rax",
    "mov eax, 77",
    "mov rdi, r12",
    "mov rsi, r15",
    "mov edx, 16",
    "int 0x80",
    "cmp rax, -1",
    "mov qword ptr [rsp - 248], 15",
    "je wovenhat_stage10_7_failure",
    "mov r13, rax",
    "mov eax, 80",
    "mov rdi, r13",
    "mov rsi, r14",
    "xor edx, edx",
    "int 0x80",
    "cmp rax, 1",
    "mov qword ptr [rsp - 248], 16",
    "jne wovenhat_stage10_7_failure",
    "cmp dword ptr [r14], 0",
    "mov qword ptr [rsp - 248], 17",
    "jne wovenhat_stage10_7_failure",
    "mov r13, [rsp - 240]",
    // Failed completion/data copyout must leave the receive result retrievable.
    "mov eax, 80",
    "mov rdi, r13",
    "mov rsi, -1",
    "mov rdx, rbx",
    "int 0x80",
    "cmp rax, -1",
    "mov qword ptr [rsp - 248], 18",
    "jne wovenhat_stage10_7_failure",
    "mov eax, 80",
    "mov rdi, r13",
    "mov rsi, r14",
    "mov rdx, -1",
    "int 0x80",
    "cmp rax, -1",
    "mov qword ptr [rsp - 248], 19",
    "jne wovenhat_stage10_7_failure",
    "mov eax, 80",
    "mov rdi, r13",
    "mov rsi, r14",
    "mov rdx, rbx",
    "int 0x80",
    "cmp rax, 1",
    "mov qword ptr [rsp - 248], 20",
    "jne wovenhat_stage10_7_failure",
    "cmp dword ptr [r14], 0",
    "mov qword ptr [rsp - 248], 21",
    "jne wovenhat_stage10_7_failure",
    "cmp qword ptr [r14 + 8], 16",
    "mov qword ptr [rsp - 248], 22",
    "jne wovenhat_stage10_7_failure",
    "mov rax, 0x5441484e45564f57",
    "cmp [rbx], rax",
    "mov qword ptr [rsp - 248], 23",
    "jne wovenhat_stage10_7_failure",
    "mov rax, 0x2158522d5043542d",
    "cmp [rbx + 8], rax",
    "mov qword ptr [rsp - 248], 24",
    "jne wovenhat_stage10_7_failure",
    // EOF receive remains pinned after close and must complete successfully with zero bytes.
    "mov eax, 78",
    "mov rdi, r12",
    "mov esi, 16",
    "int 0x80",
    "cmp rax, -1",
    "mov qword ptr [rsp - 248], 25",
    "je wovenhat_stage10_7_failure",
    "mov r13, rax",
    "mov eax, 42",
    "mov rdi, r12",
    "int 0x80",
    "test rax, rax",
    "mov qword ptr [rsp - 248], 26",
    "jne wovenhat_stage10_7_failure",
    "mov eax, 80",
    "mov rdi, r13",
    "mov rsi, r14",
    "mov rdx, rbx",
    "int 0x80",
    "cmp rax, 1",
    "mov qword ptr [rsp - 248], 27",
    "jne wovenhat_stage10_7_failure",
    "cmp dword ptr [r14], 0",
    "mov qword ptr [rsp - 248], 28",
    "jne wovenhat_stage10_7_failure",
    "cmp qword ptr [r14 + 8], 0",
    "mov qword ptr [rsp - 248], 29",
    "jne wovenhat_stage10_7_failure",
    // Cancellation of an async connect; stale handle must be rejected.
    "mov eax, 37",
    "mov edi, 2",
    "int 0x80",
    "cmp rax, -1",
    "mov qword ptr [rsp - 248], 30",
    "je wovenhat_stage10_7_failure",
    "mov r12, rax",
    "mov eax, 81",
    "mov rdi, r12",
    "mov rsi, 0x000046a10a0002fe",
    "int 0x80",
    "cmp rax, -1",
    "mov qword ptr [rsp - 248], 31",
    "je wovenhat_stage10_7_failure",
    "mov r13, rax",
    "mov eax, 67",
    "mov rdi, r13",
    "int 0x80",
    "test rax, rax",
    "mov qword ptr [rsp - 248], 32",
    "jne wovenhat_stage10_7_failure",
    "mov eax, 42",
    "mov rdi, r12",
    "int 0x80",
    "mov eax, 79",
    "mov rdi, r13",
    "mov rsi, r14",
    "xor edx, edx",
    "int 0x80",
    "cmp rax, -1",
    "mov qword ptr [rsp - 248], 33",
    "jne wovenhat_stage10_7_failure",
    // Abandon one connect while descriptor is closing; owner teardown must reclaim both layers.
    "mov eax, 37",
    "mov edi, 2",
    "int 0x80",
    "cmp rax, -1",
    "mov qword ptr [rsp - 248], 34",
    "je wovenhat_stage10_7_failure",
    "mov r12, rax",
    "mov eax, 81",
    "mov rdi, r12",
    "mov rsi, 0x000046a10a0002fe",
    "int 0x80",
    "cmp rax, -1",
    "mov qword ptr [rsp - 248], 35",
    "je wovenhat_stage10_7_failure",
    "mov eax, 42",
    "mov rdi, r12",
    "int 0x80",
    "xor edi, edi",
    "mov eax, 3",
    "int 0x80",
    "wovenhat_stage10_7_failure:",
    "mov rdi, [rsp - 248]",
    "mov eax, 3",
    "int 0x80",
    "1:",
    "jmp 1b",
    "wovenhat_stage10_7_program_end:",
    ".previous",
);

global_asm!(
    ".section .rodata.wovenhat_exec_stub, \"a\"",
    ".global wovenhat_exec_program_start",
    ".global wovenhat_exec_program_end",
    "wovenhat_exec_program_start:",
    "mov eax, 15",
    "lea rdi, [rip + wovenhat_exec_path]",
    "mov esi, 13",
    "int 0x80",
    "mov edi, 1",
    "mov eax, 3",
    "int 0x80",
    "1:",
    "jmp 1b",
    "wovenhat_exec_path:",
    ".ascii \"/bin/selftest\"",
    "wovenhat_exec_program_end:",
    ".previous",
);

// Userspace init: read argc/argv from the stack, print a banner, exit 0.
global_asm!(
    ".section .rodata.wovenhat_init_stub, \"a\"",
    ".global wovenhat_init_program_start",
    ".global wovenhat_init_program_end",
    "wovenhat_init_program_start:",
    // write banner
    "mov eax, 1",
    "mov edi, 1",
    "lea rsi, [rip + wovenhat_init_banner]",
    "mov edx, 28",
    "int 0x80",
    // exec("/bin/sh")
    "mov eax, 15",
    "lea rdi, [rip + wovenhat_init_sh]",
    "mov esi, 7",
    "int 0x80",
    // exec failed — exit 1
    "mov edi, 1",
    "mov eax, 3",
    "int 0x80",
    "1:",
    "jmp 1b",
    "wovenhat_init_banner:",
    ".ascii \"[INIT] userspace online\\n\"",
    "wovenhat_init_sh:",
    ".ascii \"/bin/sh\"",
    "wovenhat_init_program_end:",
    ".previous",
);

// Userspace shell (/bin/sh): interactive line editor + builtins + fork/exec.
global_asm!(
    ".section .rodata.wovenhat_sh_stub, \"a\"",
    ".global wovenhat_sh_program_start",
    ".global wovenhat_sh_program_end",
    "wovenhat_sh_program_start:",
    // Reserve a writable 4 KiB line/scratch buffer on the existing user stack.
    // This avoids making /bin/sh depend on mmap before it can print its banner.
    "sub rsp, 4096",
    "and rsp, -16",
    "mov r14, rsp",
    // banner
    "mov eax, 1",
    "mov edi, 1",
    "lea rsi, [rip + wovenhat_sh_banner]",
    "mov edx, 26",
    "int 0x80",
    "wovenhat_sh_loop:",
    // prompt
    "mov eax, 1",
    "mov edi, 1",
    "lea rsi, [rip + wovenhat_sh_prompt]",
    "mov edx, 4",
    "int 0x80",
    // read line into [r14], max 120 chars, r15 = length
    "xor r15, r15",
    "wovenhat_sh_read:",
    // use byte at [r14+200] as scratch in the writable stack buffer
    "mov eax, 0",
    "xor edi, edi",
    "lea rsi, [r14 + 200]",
    "mov edx, 1",
    "int 0x80",
    "cmp rax, -1",
    "je wovenhat_sh_read_yield",
    "test rax, rax",
    "jz wovenhat_sh_read_yield",
    "movzx eax, byte ptr [r14 + 200]",
    // newline?
    "cmp al, 10",
    "je wovenhat_sh_got_line",
    "cmp al, 13",
    "je wovenhat_sh_got_line",
    // backspace / del
    "cmp al, 8",
    "je wovenhat_sh_bksp",
    "cmp al, 127",
    "je wovenhat_sh_bksp",
    // ignore other controls
    "cmp al, 32",
    "jb wovenhat_sh_read",
    "cmp r15, 120",
    "jae wovenhat_sh_read",
    "mov byte ptr [r14 + r15], al",
    "inc r15",
    // echo
    "mov eax, 1",
    "mov edi, 1",
    "lea rsi, [r14 + 200]",
    "mov edx, 1",
    "int 0x80",
    "jmp wovenhat_sh_read",
    "wovenhat_sh_bksp:",
    "test r15, r15",
    "jz wovenhat_sh_read",
    "dec r15",
    "mov eax, 1",
    "mov edi, 1",
    "lea rsi, [rip + wovenhat_sh_bksp_seq]",
    "mov edx, 3",
    "int 0x80",
    "jmp wovenhat_sh_read",
    "wovenhat_sh_read_yield:",
    "mov eax, 7",
    "int 0x80",
    "jmp wovenhat_sh_read",
    "wovenhat_sh_got_line:",
    "mov byte ptr [r14 + 600], 0",
    // echo newline
    "mov eax, 1",
    "mov edi, 1",
    "lea rsi, [rip + wovenhat_sh_nl]",
    "mov edx, 1",
    "int 0x80",
    "mov byte ptr [r14 + r15], 0",
    "test r15, r15",
    "jz wovenhat_sh_loop",
    // builtins: exit / quit
    "lea rdi, [rip + wovenhat_sh_cmd_exit]",
    "call wovenhat_sh_eq",
    "jc wovenhat_sh_do_exit",
    "lea rdi, [rip + wovenhat_sh_cmd_quit]",
    "call wovenhat_sh_eq",
    "jc wovenhat_sh_do_exit",
    // help
    "lea rdi, [rip + wovenhat_sh_cmd_help]",
    "call wovenhat_sh_eq",
    "jc wovenhat_sh_do_help",
    // echo ...
    "lea rdi, [rip + wovenhat_sh_cmd_echo]",
    "call wovenhat_sh_prefix",
    "jc wovenhat_sh_do_echo",
    // pwd
    "lea rdi, [rip + wovenhat_sh_cmd_pwd]",
    "call wovenhat_sh_eq",
    "jc wovenhat_sh_do_pwd",
    // cd <path>
    "lea rdi, [rip + wovenhat_sh_cmd_cd]",
    "call wovenhat_sh_prefix",
    "jc wovenhat_sh_do_cd",
    // cat <path>
    "lea rdi, [rip + wovenhat_sh_cmd_cat]",
    "call wovenhat_sh_prefix",
    "jc wovenhat_sh_do_cat",
    // ls [path]
    "lea rdi, [rip + wovenhat_sh_cmd_ls]",
    "call wovenhat_sh_prefix",
    "jc wovenhat_sh_do_ls",
    // mkdir <path>
    "lea rdi, [rip + wovenhat_sh_cmd_mkdir]",
    "call wovenhat_sh_prefix",
    "jc wovenhat_sh_do_mkdir",
    // rm <path>
    "lea rdi, [rip + wovenhat_sh_cmd_rm]",
    "call wovenhat_sh_prefix",
    "jc wovenhat_sh_do_rm",
    // mv <old> <new>
    "lea rdi, [rip + wovenhat_sh_cmd_mv]",
    "call wovenhat_sh_prefix",
    "jc wovenhat_sh_do_mv",
    // getppid
    "lea rdi, [rip + wovenhat_sh_cmd_getppid]",
    "call wovenhat_sh_eq",
    "jc wovenhat_sh_do_getppid",
    // ticks
    "lea rdi, [rip + wovenhat_sh_cmd_ticks]",
    "call wovenhat_sh_eq",
    "jc wovenhat_sh_do_ticks",
    // clear
    "lea rdi, [rip + wovenhat_sh_cmd_clear]",
    "call wovenhat_sh_eq",
    "jc wovenhat_sh_do_clear",
    // yield
    "lea rdi, [rip + wovenhat_sh_cmd_yield]",
    "call wovenhat_sh_eq",
    "jc wovenhat_sh_do_yield",
    // which <name>
    "lea rdi, [rip + wovenhat_sh_cmd_which]",
    "call wovenhat_sh_prefix",
    "jc wovenhat_sh_do_which",
    // wait <pid>
    "lea rdi, [rip + wovenhat_sh_cmd_wait]",
    "call wovenhat_sh_prefix",
    "jc wovenhat_sh_do_wait",
    // test -f/-d path
    "lea rdi, [rip + wovenhat_sh_cmd_test]",
    "call wovenhat_sh_prefix",
    "jc wovenhat_sh_do_test",
    // null command
    "lea rdi, [rip + wovenhat_sh_cmd_colon]",
    "call wovenhat_sh_eq",
    "jc wovenhat_sh_loop",
    // sleep <ticks>
    "lea rdi, [rip + wovenhat_sh_cmd_sleep]",
    "call wovenhat_sh_prefix",
    "jc wovenhat_sh_do_sleep",
    // getpid
    "lea rdi, [rip + wovenhat_sh_cmd_getpid]",
    "call wovenhat_sh_eq",
    "jc wovenhat_sh_do_getpid",
    // kill <pid>
    "lea rdi, [rip + wovenhat_sh_cmd_kill]",
    "call wovenhat_sh_prefix",
    "jc wovenhat_sh_do_kill",
    // background: trailing &
    "call wovenhat_sh_find_bg",
    "jc wovenhat_sh_mark_bg",
    "wovenhat_sh_after_bg:",
    // pipeline? up to 3 stages
    "call wovenhat_sh_count_pipes",
    "cmp eax, 2",
    "jae wovenhat_sh_do_pipeline3",
    "call wovenhat_sh_find_pipe",
    "jc wovenhat_sh_do_pipeline",
    // redirect append: cmd >> file
    "call wovenhat_sh_find_append",
    "jc wovenhat_sh_do_redir_append",
    // redirect out: cmd > file
    "call wovenhat_sh_find_gt",
    "jc wovenhat_sh_do_redir_out",
    // redirect in: cmd < file
    "call wovenhat_sh_find_lt",
    "jc wovenhat_sh_do_redir_in",
    // otherwise treat line as path to exec
    "jmp wovenhat_sh_do_exec",
    "wovenhat_sh_do_exit:",
    "xor edi, edi",
    "mov eax, 3",
    "int 0x80",
    "wovenhat_sh_do_help:",
    "mov eax, 1",
    "mov edi, 1",
    "lea rsi, [rip + wovenhat_sh_help]",
    "mov edx, 112",
    "int 0x80",
    "jmp wovenhat_sh_loop",
    "wovenhat_sh_do_echo:",
    // skip "echo" and optional space
    "mov rcx, r15",
    "cmp rcx, 5",
    "jbe wovenhat_sh_echo_nl",
    "lea rsi, [r14 + 5]",
    "cmp byte ptr [rsi], 32",
    "jne 1f",
    "inc rsi",
    "1:",
    "mov rdx, r14",
    "add rdx, r15",
    "sub rdx, rsi",
    "test rdx, rdx",
    "jz wovenhat_sh_echo_nl",
    "mov eax, 1",
    "mov edi, 1",
    "int 0x80",
    "wovenhat_sh_echo_nl:",
    "mov eax, 1",
    "mov edi, 1",
    "lea rsi, [rip + wovenhat_sh_nl]",
    "mov edx, 1",
    "int 0x80",
    "jmp wovenhat_sh_loop",
    "wovenhat_sh_do_pwd:",
    "mov eax, 21",
    "mov rdi, r14",
    "mov esi, 120",
    "int 0x80",
    "cmp rax, -1",
    "je wovenhat_sh_loop",
    "mov rdx, rax",
    "mov eax, 1",
    "mov edi, 1",
    "mov rsi, r14",
    "int 0x80",
    "mov eax, 1",
    "mov edi, 1",
    "lea rsi, [rip + wovenhat_sh_nl]",
    "mov edx, 1",
    "int 0x80",
    "jmp wovenhat_sh_loop",
    "wovenhat_sh_do_cd:",
    // path starts after "cd"
    "cmp r15, 3",
    "jbe wovenhat_sh_cd_root",
    "lea rdi, [r14 + 2]",
    "cmp byte ptr [rdi], 32",
    "jne 1f",
    "inc rdi",
    "1:",
    // path length
    "mov rsi, r14",
    "add rsi, r15",
    "sub rsi, rdi",
    "mov eax, 20",
    "int 0x80",
    "cmp rax, -1",
    "jne wovenhat_sh_loop",
    "mov eax, 1",
    "mov edi, 1",
    "lea rsi, [rip + wovenhat_sh_cd_fail]",
    "mov edx, 9",
    "int 0x80",
    "jmp wovenhat_sh_loop",
    "wovenhat_sh_cd_root:",
    "mov eax, 20",
    "lea rdi, [rip + wovenhat_sh_slash]",
    "mov esi, 1",
    "int 0x80",
    "jmp wovenhat_sh_loop",
    "wovenhat_sh_do_cat:",
    // path after "cat"
    "cmp r15, 4",
    "jbe wovenhat_sh_cat_usage",
    "lea rdi, [r14 + 3]",
    "cmp byte ptr [rdi], 32",
    "jne 1f",
    "inc rdi",
    "1:",
    // rsi = path length
    "mov rsi, r14",
    "add rsi, r15",
    "sub rsi, rdi",
    "test rsi, rsi",
    "jz wovenhat_sh_cat_usage",
    // open(path)
    "mov eax, 2",
    "int 0x80",
    "cmp rax, -1",
    "je wovenhat_sh_cat_fail",
    "mov r12, rax",
    // read/write loop using scratch at r14+256
    "wovenhat_sh_cat_loop:",
    "mov eax, 0",
    "mov rdi, r12",
    "lea rsi, [r14 + 256]",
    "mov edx, 128",
    "int 0x80",
    "cmp rax, -1",
    "je wovenhat_sh_cat_close",
    "test rax, rax",
    "jz wovenhat_sh_cat_close",
    "mov rdx, rax",
    "mov eax, 1",
    "mov edi, 1",
    "lea rsi, [r14 + 256]",
    "int 0x80",
    "jmp wovenhat_sh_cat_loop",
    "wovenhat_sh_cat_close:",
    "mov eax, 6",
    "mov rdi, r12",
    "int 0x80",
    "mov eax, 1",
    "mov edi, 1",
    "lea rsi, [rip + wovenhat_sh_nl]",
    "mov edx, 1",
    "int 0x80",
    "jmp wovenhat_sh_loop",
    "wovenhat_sh_cat_usage:",
    "mov eax, 1",
    "mov edi, 1",
    "lea rsi, [rip + wovenhat_sh_cat_usage_msg]",
    "mov edx, 14",
    "int 0x80",
    "jmp wovenhat_sh_loop",
    "wovenhat_sh_cat_fail:",
    "mov eax, 1",
    "mov edi, 1",
    "lea rsi, [rip + wovenhat_sh_cat_fail_msg]",
    "mov edx, 10",
    "int 0x80",
    "jmp wovenhat_sh_loop",
    "wovenhat_sh_do_ls:",
    // default path = cwd into r14+300; or arg path
    "cmp r15, 2",
    "ja wovenhat_sh_ls_arg",
    // getcwd
    "mov eax, 21",
    "lea rdi, [r14 + 300]",
    "mov esi, 100",
    "int 0x80",
    "cmp rax, -1",
    "je wovenhat_sh_ls_fail",
    "mov r13, rax",
    "lea r12, [r14 + 300]",
    "jmp wovenhat_sh_ls_go",
    "wovenhat_sh_ls_arg:",
    "lea r12, [r14 + 2]",
    "cmp byte ptr [r12], 32",
    "jne 1f",
    "inc r12",
    "1:",
    "mov r13, r14",
    "add r13, r15",
    "sub r13, r12",
    "wovenhat_sh_ls_go:",
    "xor r15, r15",
    "wovenhat_sh_ls_loop:",
    // arg1 = path_len | (index<<16)
    "mov rsi, r13",
    "mov rax, r15",
    "shl rax, 16",
    "or rsi, rax",
    "mov eax, 18",
    "mov rdi, r12",
    "lea rdx, [r14 + 400]",
    "int 0x80",
    "cmp rax, -1",
    "je wovenhat_sh_loop",
    // print kind prefix
    "mov rbx, rax",
    "shr rax, 8",
    "and eax, 0xff",
    "cmp al, 1",
    "jne 2f",
    "mov eax, 1",
    "mov edi, 1",
    "lea rsi, [rip + wovenhat_sh_ls_d]",
    "mov edx, 2",
    "int 0x80",
    "jmp 3f",
    "2:",
    "mov eax, 1",
    "mov edi, 1",
    "lea rsi, [rip + wovenhat_sh_ls_f]",
    "mov edx, 2",
    "int 0x80",
    "3:",
    // print name (low 8 bits of return = length)
    "mov rdx, rbx",
    "and edx, 0xff",
    "mov eax, 1",
    "mov edi, 1",
    "lea rsi, [r14 + 400]",
    "int 0x80",
    "mov eax, 1",
    "mov edi, 1",
    "lea rsi, [rip + wovenhat_sh_nl]",
    "mov edx, 1",
    "int 0x80",
    "inc r15",
    "cmp r15, 64",
    "jb wovenhat_sh_ls_loop",
    "jmp wovenhat_sh_loop",
    "wovenhat_sh_ls_fail:",
    "mov eax, 1",
    "mov edi, 1",
    "lea rsi, [rip + wovenhat_sh_ls_err]",
    "mov edx, 9",
    "int 0x80",
    "jmp wovenhat_sh_loop",
    "wovenhat_sh_do_mkdir:",
    "cmp r15, 6",
    "jbe wovenhat_sh_mkdir_usage",
    "lea rdi, [r14 + 5]",
    "cmp byte ptr [rdi], 32",
    "jne 1f",
    "inc rdi",
    "1:",
    "mov rsi, r14",
    "add rsi, r15",
    "sub rsi, rdi",
    "test rsi, rsi",
    "jz wovenhat_sh_mkdir_usage",
    "mov eax, 19",
    "int 0x80",
    "cmp rax, -1",
    "je wovenhat_sh_mkdir_fail",
    "jmp wovenhat_sh_loop",
    "wovenhat_sh_mkdir_usage:",
    "mov eax, 1",
    "mov edi, 1",
    "lea rsi, [rip + wovenhat_sh_mkdir_usage_msg]",
    "mov edx, 16",
    "int 0x80",
    "jmp wovenhat_sh_loop",
    "wovenhat_sh_mkdir_fail:",
    "mov eax, 1",
    "mov edi, 1",
    "lea rsi, [rip + wovenhat_sh_mkdir_fail_msg]",
    "mov edx, 12",
    "int 0x80",
    "jmp wovenhat_sh_loop",
    // Find '|': CF set, r8 = index of '|'. Clobbers rax/rcx.
    "wovenhat_sh_do_mv:",
    // mv old new — two args
    "cmp r15, 4",
    "jbe wovenhat_sh_mv_usage",
    "lea r8, [r14 + 2]",
    "cmp byte ptr [r8], 32",
    "jne 1f",
    "inc r8",
    "1:",
    // find space between old and new
    "xor rcx, rcx",
    "2:",
    "movzx eax, byte ptr [r8 + rcx]",
    "cmp al, 0",
    "je wovenhat_sh_mv_usage",
    "cmp al, 32",
    "je 3f",
    "inc rcx",
    "jmp 2b",
    "3:",
    "mov r9, rcx",
    // new path
    "lea r10, [r8 + rcx]",
    "4:",
    "cmp byte ptr [r10], 32",
    "jne 5f",
    "inc r10",
    "jmp 4b",
    "5:",
    "mov r11, r14",
    "add r11, r15",
    "sub r11, r10",
    "test r11, r11",
    "jz wovenhat_sh_mv_usage",
    // rename: arg0=old, arg1=old_len|(new_len<<16), arg2=new
    "mov eax, 30",
    "mov rdi, r8",
    "mov rsi, r9",
    "mov rax, r11",
    "shl rax, 16",
    "or rsi, rax",
    "mov rdx, r10",
    "mov eax, 30",
    "int 0x80",
    "cmp rax, -1",
    "je wovenhat_sh_mv_fail",
    "jmp wovenhat_sh_loop",
    "wovenhat_sh_mv_usage:",
    "mov eax, 1",
    "mov edi, 1",
    "lea rsi, [rip + wovenhat_sh_mv_usage_msg]",
    "mov edx, 16",
    "int 0x80",
    "jmp wovenhat_sh_loop",
    "wovenhat_sh_mv_fail:",
    "mov eax, 1",
    "mov edi, 1",
    "lea rsi, [rip + wovenhat_sh_mv_fail_msg]",
    "mov edx, 9",
    "int 0x80",
    "jmp wovenhat_sh_loop",
    "wovenhat_sh_do_getppid:",
    "mov eax, 25",
    "int 0x80",
    "call wovenhat_sh_print_u",
    "mov eax, 1",
    "mov edi, 1",
    "lea rsi, [rip + wovenhat_sh_nl]",
    "mov edx, 1",
    "int 0x80",
    "jmp wovenhat_sh_loop",
    "wovenhat_sh_do_ticks:",
    "mov eax, 31",
    "int 0x80",
    "call wovenhat_sh_print_u",
    "mov eax, 1",
    "mov edi, 1",
    "lea rsi, [rip + wovenhat_sh_nl]",
    "mov edx, 1",
    "int 0x80",
    "jmp wovenhat_sh_loop",
    "wovenhat_sh_do_clear:",
    "mov eax, 1",
    "mov edi, 1",
    "lea rsi, [rip + wovenhat_sh_clear_seq]",
    "mov edx, 7",
    "int 0x80",
    "jmp wovenhat_sh_loop",
    "wovenhat_sh_do_yield:",
    "mov eax, 7",
    "int 0x80",
    "jmp wovenhat_sh_loop",
    "wovenhat_sh_do_which:",
    "cmp r15, 6",
    "jbe wovenhat_sh_which_usage",
    "lea r8, [r14 + 5]",
    "cmp byte ptr [r8], 32",
    "jne 1f",
    "inc r8",
    "1:",
    // build /bin/<name> at r14+300
    "lea rdi, [r14 + 300]",
    "mov byte ptr [rdi], 47",
    "mov byte ptr [rdi+1], 98",
    "mov byte ptr [rdi+2], 105",
    "mov byte ptr [rdi+3], 110",
    "mov byte ptr [rdi+4], 47",
    "lea rsi, [rdi + 5]",
    "xor rcx, rcx",
    "2:",
    "movzx eax, byte ptr [r8 + rcx]",
    "cmp al, 0",
    "je 3f",
    "cmp al, 32",
    "je 3f",
    "mov [rsi + rcx], al",
    "inc rcx",
    "cmp rcx, 64",
    "jb 2b",
    "3:",
    "mov byte ptr [rsi + rcx], 0",
    "add rcx, 5",
    // stat path
    "mov eax, 17",
    "mov rdi, rdi",
    "mov rsi, rcx",
    "int 0x80",
    "cmp rax, -1",
    "je wovenhat_sh_which_fail",
    "mov eax, 1",
    "mov edi, 1",
    "lea rsi, [r14 + 300]",
    "mov rdx, rcx",
    "int 0x80",
    "mov eax, 1",
    "mov edi, 1",
    "lea rsi, [rip + wovenhat_sh_nl]",
    "mov edx, 1",
    "int 0x80",
    "jmp wovenhat_sh_loop",
    "wovenhat_sh_which_usage:",
    "mov eax, 1",
    "mov edi, 1",
    "lea rsi, [rip + wovenhat_sh_which_usage_msg]",
    "mov edx, 16",
    "int 0x80",
    "jmp wovenhat_sh_loop",
    "wovenhat_sh_which_fail:",
    "mov eax, 1",
    "mov edi, 1",
    "lea rsi, [rip + wovenhat_sh_which_fail_msg]",
    "mov edx, 12",
    "int 0x80",
    "jmp wovenhat_sh_loop",
    "wovenhat_sh_do_wait:",
    "cmp r15, 5",
    "jbe wovenhat_sh_wait_usage",
    "lea rsi, [r14 + 4]",
    "cmp byte ptr [rsi], 32",
    "jne 1f",
    "inc rsi",
    "1:",
    "xor eax, eax",
    "xor ecx, ecx",
    "2:",
    "movzx edx, byte ptr [rsi + rcx]",
    "cmp dl, 0",
    "je 3f",
    "cmp dl, 32",
    "je 3f",
    "sub dl, 48",
    "cmp dl, 9",
    "ja wovenhat_sh_wait_usage",
    "imul eax, eax, 10",
    "add eax, edx",
    "inc rcx",
    "jmp 2b",
    "3:",
    "mov r12, rax",
    "wovenhat_sh_wait_loop:",
    "mov eax, 5",
    "mov rdi, r12",
    "int 0x80",
    "cmp rax, -2",
    "jne wovenhat_sh_loop",
    "mov eax, 7",
    "int 0x80",
    "jmp wovenhat_sh_wait_loop",
    "wovenhat_sh_wait_usage:",
    "mov eax, 1",
    "mov edi, 1",
    "lea rsi, [rip + wovenhat_sh_wait_usage_msg]",
    "mov edx, 15",
    "int 0x80",
    "jmp wovenhat_sh_loop",
    "wovenhat_sh_do_test:",
    // test -f path  or test -d path
    "cmp r15, 6",
    "jbe wovenhat_sh_test_fail",
    "lea rsi, [r14 + 4]",
    "cmp byte ptr [rsi], 32",
    "jne 1f",
    "inc rsi",
    "1:",
    "cmp byte ptr [rsi], 45",
    "jne wovenhat_sh_test_fail",
    "movzx eax, byte ptr [rsi + 1]",
    "mov r8, rax",
    // path after flag
    "lea rdi, [rsi + 2]",
    "cmp byte ptr [rdi], 32",
    "jne 2f",
    "inc rdi",
    "2:",
    "mov rsi, r14",
    "add rsi, r15",
    "sub rsi, rdi",
    "test rsi, rsi",
    "jz wovenhat_sh_test_fail",
    "mov eax, 17",
    "int 0x80",
    "cmp rax, -1",
    "je wovenhat_sh_test_fail",
    // kind in low bits of packed stat - check syscall packing
    // bits[7:0] = kind (0=file, 1=directory)
    "mov rcx, rax",
    "and ecx, 0xff",
    "cmp r8b, 102",
    "je 3f",
    "cmp r8b, 100",
    "je 4f",
    "jmp wovenhat_sh_test_fail",
    "3:",
    // -f file
    "test ecx, ecx",
    "jnz wovenhat_sh_test_fail",
    "jmp wovenhat_sh_loop",
    "4:",
    // -d dir
    "cmp ecx, 1",
    "jne wovenhat_sh_test_fail",
    "jmp wovenhat_sh_loop",
    "wovenhat_sh_test_fail:",
    "mov eax, 1",
    "mov edi, 1",
    "lea rsi, [rip + wovenhat_sh_test_fail_msg]",
    "mov edx, 8",
    "int 0x80",
    "jmp wovenhat_sh_loop",
    "wovenhat_sh_do_rm:",
    "cmp r15, 3",
    "jbe wovenhat_sh_rm_usage",
    "lea rdi, [r14 + 2]",
    "cmp byte ptr [rdi], 32",
    "jne 1f",
    "inc rdi",
    "1:",
    "mov rsi, r14",
    "add rsi, r15",
    "sub rsi, rdi",
    "mov eax, 28",
    "int 0x80",
    "cmp rax, -1",
    "je wovenhat_sh_rm_fail",
    "jmp wovenhat_sh_loop",
    "wovenhat_sh_rm_usage:",
    "mov eax, 1",
    "mov edi, 1",
    "lea rsi, [rip + wovenhat_sh_rm_usage_msg]",
    "mov edx, 13",
    "int 0x80",
    "jmp wovenhat_sh_loop",
    "wovenhat_sh_rm_fail:",
    "mov eax, 1",
    "mov edi, 1",
    "lea rsi, [rip + wovenhat_sh_rm_fail_msg]",
    "mov edx, 9",
    "int 0x80",
    "jmp wovenhat_sh_loop",
    "wovenhat_sh_do_sleep:",
    "cmp r15, 6",
    "jbe wovenhat_sh_sleep_usage",
    "lea rsi, [r14 + 5]",
    "cmp byte ptr [rsi], 32",
    "jne 1f",
    "inc rsi",
    "1:",
    "xor eax, eax",
    "xor ecx, ecx",
    "2:",
    "movzx edx, byte ptr [rsi + rcx]",
    "cmp dl, 0",
    "je 3f",
    "cmp dl, 32",
    "je 3f",
    "sub dl, 48",
    "cmp dl, 9",
    "ja wovenhat_sh_sleep_usage",
    "imul eax, eax, 10",
    "add eax, edx",
    "inc rcx",
    "jmp 2b",
    "3:",
    "mov edi, eax",
    "mov eax, 29",
    "int 0x80",
    "jmp wovenhat_sh_loop",
    "wovenhat_sh_sleep_usage:",
    "mov eax, 1",
    "mov edi, 1",
    "lea rsi, [rip + wovenhat_sh_sleep_usage_msg]",
    "mov edx, 16",
    "int 0x80",
    "jmp wovenhat_sh_loop",
    "wovenhat_sh_do_getpid:",
    "mov eax, 4",
    "int 0x80",
    "call wovenhat_sh_print_u",
    "mov eax, 1",
    "mov edi, 1",
    "lea rsi, [rip + wovenhat_sh_nl]",
    "mov edx, 1",
    "int 0x80",
    "jmp wovenhat_sh_loop",
    // print unsigned rax as decimal using buffer at r14+500
    "wovenhat_sh_print_u:",
    "push rbx",
    "push rcx",
    "push rdx",
    "lea rbx, [r14 + 520]",
    "mov byte ptr [rbx], 0",
    "mov rcx, rax",
    "mov rdi, 10",
    "1:",
    "xor edx, edx",
    "mov rax, rcx",
    "div rdi",
    "mov rcx, rax",
    "add dl, 48",
    "dec rbx",
    "mov [rbx], dl",
    "test rcx, rcx",
    "jnz 1b",
    "mov rsi, rbx",
    "lea rdx, [r14 + 520]",
    "sub rdx, rsi",
    "mov eax, 1",
    "mov edi, 1",
    "int 0x80",
    "pop rdx",
    "pop rcx",
    "pop rbx",
    "ret",
    // find ">>"
    "wovenhat_sh_find_append:",
    "xor rcx, rcx",
    "1:",
    "mov rdx, r15",
    "sub rdx, 1",
    "cmp rcx, rdx",
    "jae 2f",
    "cmp byte ptr [r14 + rcx], 62",
    "jne 3f",
    "cmp byte ptr [r14 + rcx + 1], 62",
    "jne 3f",
    "mov r8, rcx",
    "stc",
    "ret",
    "3:",
    "inc rcx",
    "jmp 1b",
    "2:",
    "clc",
    "ret",
    "wovenhat_sh_do_redir_append:",
    // like redir_out but seek to end after open
    "mov r9, r8",
    "1:",
    "test r9, r9",
    "jz wovenhat_sh_redir_fail",
    "dec r9",
    "cmp byte ptr [r14 + r9], 32",
    "je 1b",
    "inc r9",
    "test r9, r9",
    "jz wovenhat_sh_redir_fail",
    "lea r10, [r14 + r8 + 2]",
    "2:",
    "cmp byte ptr [r10], 32",
    "jne 3f",
    "inc r10",
    "jmp 2b",
    "3:",
    "mov r11, r14",
    "add r11, r15",
    "sub r11, r10",
    "test r11, r11",
    "jz wovenhat_sh_redir_fail",
    "mov eax, 16",
    "int 0x80",
    "cmp rax, -1",
    "je wovenhat_sh_redir_fail",
    "test rax, rax",
    "jnz wovenhat_sh_redir_wait",
    "mov eax, 2",
    "mov rdi, r10",
    "mov rsi, r11",
    "int 0x80",
    "cmp rax, -1",
    "je 9f",
    "mov r12, rax",
    // lseek to large offset — seek clamps to end
    "mov eax, 27",
    "mov rdi, r12",
    "mov rsi, 0x7fffffff",
    "int 0x80",
    "mov eax, 24",
    "mov rdi, r12",
    "mov esi, 1",
    "int 0x80",
    "mov eax, 6",
    "mov rdi, r12",
    "int 0x80",
    "mov byte ptr [r14 + r9], 0",
    "mov eax, 50",
    "mov rdi, r14",
    "mov rsi, r9",
    "int 0x80",
    "9:",
    "mov edi, 1",
    "mov eax, 3",
    "int 0x80",
    "wovenhat_sh_do_kill:",
    "cmp r15, 5",
    "jbe wovenhat_sh_kill_usage",
    "lea rsi, [r14 + 4]",
    "cmp byte ptr [rsi], 32",
    "jne 1f",
    "inc rsi",
    "1:",
    // parse decimal pid into rdi
    "xor eax, eax",
    "xor ecx, ecx",
    "2:",
    "movzx edx, byte ptr [rsi + rcx]",
    "cmp dl, 0",
    "je 3f",
    "cmp dl, 32",
    "je 3f",
    "sub dl, 48",
    "cmp dl, 9",
    "ja wovenhat_sh_kill_usage",
    "imul eax, eax, 10",
    "add eax, edx",
    "inc rcx",
    "jmp 2b",
    "3:",
    "mov edi, eax",
    "mov esi, 15",
    "mov eax, 26",
    "int 0x80",
    "cmp rax, -1",
    "je wovenhat_sh_kill_fail",
    "jmp wovenhat_sh_loop",
    "wovenhat_sh_kill_usage:",
    "mov eax, 1",
    "mov edi, 1",
    "lea rsi, [rip + wovenhat_sh_kill_usage_msg]",
    "mov edx, 15",
    "int 0x80",
    "jmp wovenhat_sh_loop",
    "wovenhat_sh_kill_fail:",
    "mov eax, 1",
    "mov edi, 1",
    "lea rsi, [rip + wovenhat_sh_kill_fail_msg]",
    "mov edx, 11",
    "int 0x80",
    "jmp wovenhat_sh_loop",
    // find '>'
    "wovenhat_sh_find_gt:",
    "xor rcx, rcx",
    "1:",
    "cmp rcx, r15",
    "jae 2f",
    "cmp byte ptr [r14 + rcx], 62",
    "je 3f",
    "inc rcx",
    "jmp 1b",
    "2:",
    "clc",
    "ret",
    "3:",
    "mov r8, rcx",
    "stc",
    "ret",
    // find '<'
    "wovenhat_sh_find_lt:",
    "xor rcx, rcx",
    "1:",
    "cmp rcx, r15",
    "jae 2f",
    "cmp byte ptr [r14 + rcx], 60",
    "je 3f",
    "inc rcx",
    "jmp 1b",
    "2:",
    "clc",
    "ret",
    "3:",
    "mov r8, rcx",
    "stc",
    "ret",
    "wovenhat_sh_do_redir_out:",
    // left cmd in r14/r9, file path in r10/r11
    "mov r9, r8",
    "1:",
    "test r9, r9",
    "jz wovenhat_sh_redir_fail",
    "dec r9",
    "cmp byte ptr [r14 + r9], 32",
    "je 1b",
    "inc r9",
    "test r9, r9",
    "jz wovenhat_sh_redir_fail",
    "lea r10, [r14 + r8 + 1]",
    "2:",
    "cmp byte ptr [r10], 32",
    "jne 3f",
    "inc r10",
    "jmp 2b",
    "3:",
    "mov r11, r14",
    "add r11, r15",
    "sub r11, r10",
    "test r11, r11",
    "jz wovenhat_sh_redir_fail",
    "mov eax, 16",
    "int 0x80",
    "cmp rax, -1",
    "je wovenhat_sh_redir_fail",
    "test rax, rax",
    "jnz wovenhat_sh_redir_wait",
    // child: open file, dup2 -> stdout
    "mov eax, 2",
    "mov rdi, r10",
    "mov rsi, r11",
    "int 0x80",
    "cmp rax, -1",
    "je 9f",
    "mov r12, rax",
    "mov eax, 24",
    "mov rdi, r12",
    "mov esi, 1",
    "int 0x80",
    "mov eax, 6",
    "mov rdi, r12",
    "int 0x80",
    "mov byte ptr [r14 + r9], 0",
    "mov eax, 50",
    "mov rdi, r14",
    "mov rsi, r9",
    "int 0x80",
    "9:",
    "mov edi, 1",
    "mov eax, 3",
    "int 0x80",
    "wovenhat_sh_do_redir_in:",
    "mov r9, r8",
    "1:",
    "test r9, r9",
    "jz wovenhat_sh_redir_fail",
    "dec r9",
    "cmp byte ptr [r14 + r9], 32",
    "je 1b",
    "inc r9",
    "test r9, r9",
    "jz wovenhat_sh_redir_fail",
    "lea r10, [r14 + r8 + 1]",
    "2:",
    "cmp byte ptr [r10], 32",
    "jne 3f",
    "inc r10",
    "jmp 2b",
    "3:",
    "mov r11, r14",
    "add r11, r15",
    "sub r11, r10",
    "test r11, r11",
    "jz wovenhat_sh_redir_fail",
    "mov eax, 16",
    "int 0x80",
    "cmp rax, -1",
    "je wovenhat_sh_redir_fail",
    "test rax, rax",
    "jnz wovenhat_sh_redir_wait",
    "mov eax, 2",
    "mov rdi, r10",
    "mov rsi, r11",
    "int 0x80",
    "cmp rax, -1",
    "je 9f",
    "mov r12, rax",
    "mov eax, 24",
    "mov rdi, r12",
    "xor esi, esi",
    "int 0x80",
    "mov eax, 6",
    "mov rdi, r12",
    "int 0x80",
    "mov byte ptr [r14 + r9], 0",
    "mov eax, 50",
    "mov rdi, r14",
    "mov rsi, r9",
    "int 0x80",
    "9:",
    "mov edi, 1",
    "mov eax, 3",
    "int 0x80",
    "wovenhat_sh_redir_wait:",
    "mov r12, rax",
    "1:",
    "mov eax, 5",
    "mov rdi, r12",
    "int 0x80",
    "cmp rax, -2",
    "jne wovenhat_sh_loop",
    "mov eax, 7",
    "int 0x80",
    "jmp 1b",
    "wovenhat_sh_redir_fail:",
    "mov eax, 1",
    "mov edi, 1",
    "lea rsi, [rip + wovenhat_sh_redir_err]",
    "mov edx, 13",
    "int 0x80",
    "jmp wovenhat_sh_loop",
    "wovenhat_sh_find_bg:",
    "test r15, r15",
    "jz 2f",
    "mov rcx, r15",
    "dec rcx",
    "cmp byte ptr [r14 + rcx], 38",
    "jne 2f",
    "stc",
    "ret",
    "2:",
    "clc",
    "ret",
    "wovenhat_sh_mark_bg:",
    // strip trailing & and spaces
    "dec r15",
    "1:",
    "test r15, r15",
    "jz wovenhat_sh_after_bg",
    "mov rcx, r15",
    "dec rcx",
    "cmp byte ptr [r14 + rcx], 32",
    "jne 3f",
    "dec r15",
    "jmp 1b",
    "3:",
    "mov byte ptr [r14 + 600], 1",
    "jmp wovenhat_sh_after_bg",
    "wovenhat_sh_count_pipes:",
    "xor eax, eax",
    "xor rcx, rcx",
    "1:",
    "cmp rcx, r15",
    "jae 2f",
    "cmp byte ptr [r14 + rcx], 124",
    "jne 3f",
    "inc eax",
    "3:",
    "inc rcx",
    "jmp 1b",
    "2:",
    "ret",
    "wovenhat_sh_find_pipe:",
    "xor rcx, rcx",
    "1:",
    "cmp rcx, r15",
    "jae 2f",
    "cmp byte ptr [r14 + rcx], 124",
    "je 3f",
    "inc rcx",
    "jmp 1b",
    "2:",
    "clc",
    "ret",
    "3:",
    "mov r8, rcx",
    "stc",
    "ret",
    // left|right pipeline (single stage). Paths only (no builtins on either side).
    "wovenhat_sh_do_pipeline3:",
    // find first and second |
    "call wovenhat_sh_find_pipe",
    "jnc wovenhat_sh_pipe_fail",
    "mov r9, r8",
    // second | after first
    "mov rcx, r8",
    "inc rcx",
    "1:",
    "cmp rcx, r15",
    "jae wovenhat_sh_pipe_fail",
    "cmp byte ptr [r14 + rcx], 124",
    "je 2f",
    "inc rcx",
    "jmp 1b",
    "2:",
    "mov r10, rcx",
    // stage lengths: s0=[r14,r9), s1=(r9+1,r10), s2=(r10+1,end)
    // trim handled simply: skip spaces at starts
    "mov eax, 23",
    "int 0x80",
    "cmp rax, -1",
    "je wovenhat_sh_pipe_fail",
    "mov r12d, eax",
    "mov r13, rax",
    "shr r13, 32",
    "mov eax, 23",
    "int 0x80",
    "cmp rax, -1",
    "je wovenhat_sh_pipe_fail",
    "mov ebx, eax",
    "mov r11, rax",
    "shr r11, 32",
    // fork stage 0 writer to pipe0
    "mov eax, 16",
    "int 0x80",
    "cmp rax, -1",
    "je wovenhat_sh_pipe_fail",
    "test rax, rax",
    "jnz 10f",
    "mov eax, 24",
    "mov rdi, r13",
    "mov esi, 1",
    "int 0x80",
    "mov eax, 6",
    "mov rdi, r12",
    "int 0x80",
    "mov eax, 6",
    "mov rdi, r13",
    "int 0x80",
    "mov eax, 6",
    "mov rdi, rbx",
    "int 0x80",
    "mov eax, 6",
    "mov rdi, r11",
    "int 0x80",
    "mov byte ptr [r14 + r9], 0",
    "mov eax, 50",
    "mov rdi, r14",
    "mov rsi, r9",
    "int 0x80",
    "mov edi, 1",
    "mov eax, 3",
    "int 0x80",
    "10:",
    "mov qword ptr [r14 + 608], rax",
    // fork stage 1 middle
    "mov eax, 16",
    "int 0x80",
    "cmp rax, -1",
    "je wovenhat_sh_pipe_fail",
    "test rax, rax",
    "jnz 20f",
    "mov eax, 24",
    "mov rdi, r12",
    "xor esi, esi",
    "int 0x80",
    "mov eax, 24",
    "mov rdi, r11",
    "mov esi, 1",
    "int 0x80",
    "mov eax, 6",
    "mov rdi, r12",
    "int 0x80",
    "mov eax, 6",
    "mov rdi, r13",
    "int 0x80",
    "mov eax, 6",
    "mov rdi, rbx",
    "int 0x80",
    "mov eax, 6",
    "mov rdi, r11",
    "int 0x80",
    // path starts after first |
    "lea rdi, [r14 + r9 + 1]",
    "21:",
    "cmp byte ptr [rdi], 32",
    "jne 22f",
    "inc rdi",
    "jmp 21b",
    "22:",
    "mov rsi, r10",
    "add rsi, r14",
    "sub rsi, rdi",
    "mov eax, 50",
    "int 0x80",
    "mov edi, 1",
    "mov eax, 3",
    "int 0x80",
    "20:",
    "mov qword ptr [r14 + 616], rax",
    // fork stage 2 reader
    "mov eax, 16",
    "int 0x80",
    "cmp rax, -1",
    "je wovenhat_sh_pipe_fail",
    "test rax, rax",
    "jnz 30f",
    "mov eax, 24",
    "mov rdi, rbx",
    "xor esi, esi",
    "int 0x80",
    "mov eax, 6",
    "mov rdi, r12",
    "int 0x80",
    "mov eax, 6",
    "mov rdi, r13",
    "int 0x80",
    "mov eax, 6",
    "mov rdi, rbx",
    "int 0x80",
    "mov eax, 6",
    "mov rdi, r11",
    "int 0x80",
    "lea rdi, [r14 + r10 + 1]",
    "31:",
    "cmp byte ptr [rdi], 32",
    "jne 32f",
    "inc rdi",
    "jmp 31b",
    "32:",
    "mov rsi, r14",
    "add rsi, r15",
    "sub rsi, rdi",
    "mov eax, 50",
    "int 0x80",
    "mov edi, 1",
    "mov eax, 3",
    "int 0x80",
    "30:",
    "mov r8, rax",
    // parent close all 4 ends
    "mov eax, 6",
    "mov rdi, r12",
    "int 0x80",
    "mov eax, 6",
    "mov rdi, r13",
    "int 0x80",
    "mov eax, 6",
    "mov rdi, rbx",
    "int 0x80",
    "mov eax, 6",
    "mov rdi, r11",
    "int 0x80",
    // wait three children
    "mov r12, qword ptr [r14 + 608]",
    "call wovenhat_sh_wait_one",
    "mov r12, qword ptr [r14 + 616]",
    "call wovenhat_sh_wait_one",
    "mov r12, r8",
    "call wovenhat_sh_wait_one",
    "jmp wovenhat_sh_loop",
    "wovenhat_sh_wait_one:",
    "1:",
    "mov eax, 5",
    "mov rdi, r12",
    "int 0x80",
    "cmp rax, -2",
    "jne 2f",
    "mov eax, 7",
    "int 0x80",
    "jmp 1b",
    "2:",
    "ret",
    "wovenhat_sh_do_pipeline:",
    // trim: left ends at r8, skip spaces; right starts after |
    "mov r9, r8",
    // left length in r9 (trim trailing spaces)
    "1:",
    "test r9, r9",
    "jz wovenhat_sh_pipe_fail",
    "dec r9",
    "cmp byte ptr [r14 + r9], 32",
    "je 1b",
    "inc r9",
    "test r9, r9",
    "jz wovenhat_sh_pipe_fail",
    // right start in r10
    "lea r10, [r14 + r8 + 1]",
    "2:",
    "cmp byte ptr [r10], 32",
    "jne 3f",
    "inc r10",
    "jmp 2b",
    "3:",
    // right length in r11
    "mov r11, r14",
    "add r11, r15",
    "sub r11, r10",
    "test r11, r11",
    "jz wovenhat_sh_pipe_fail",
    // pipe()
    "mov eax, 23",
    "int 0x80",
    "cmp rax, -1",
    "je wovenhat_sh_pipe_fail",
    "mov r12d, eax",
    "mov r13, rax",
    "shr r13, 32",
    // fork left (writer)
    "mov eax, 16",
    "int 0x80",
    "cmp rax, -1",
    "je wovenhat_sh_pipe_fail",
    "test rax, rax",
    "jnz wovenhat_sh_pipe_after_left",
    // left child: dup2(write, 1), close both, exec left
    "mov eax, 24",
    "mov rdi, r13",
    "mov esi, 1",
    "int 0x80",
    "mov eax, 6",
    "mov rdi, r12",
    "int 0x80",
    "mov eax, 6",
    "mov rdi, r13",
    "int 0x80",
    // NUL-terminate left in place
    "mov byte ptr [r14 + r9], 0",
    "mov eax, 50",
    "mov rdi, r14",
    "mov rsi, r9",
    "int 0x80",
    "mov edi, 1",
    "mov eax, 3",
    "int 0x80",
    "wovenhat_sh_pipe_after_left:",
    "mov rbx, rax",
    // fork right (reader)
    "mov eax, 16",
    "int 0x80",
    "cmp rax, -1",
    "je wovenhat_sh_pipe_fail",
    "test rax, rax",
    "jnz wovenhat_sh_pipe_parent",
    // right child: dup2(read, 0), close both, exec right
    "mov eax, 24",
    "mov rdi, r12",
    "xor esi, esi",
    "int 0x80",
    "mov eax, 6",
    "mov rdi, r12",
    "int 0x80",
    "mov eax, 6",
    "mov rdi, r13",
    "int 0x80",
    "mov eax, 50",
    "mov rdi, r10",
    "mov rsi, r11",
    "int 0x80",
    "mov edi, 1",
    "mov eax, 3",
    "int 0x80",
    "wovenhat_sh_pipe_parent:",
    "mov r8, rax",
    // parent closes both ends
    "mov eax, 6",
    "mov rdi, r12",
    "int 0x80",
    "mov eax, 6",
    "mov rdi, r13",
    "int 0x80",
    // wait left
    "mov r12, rbx",
    "wovenhat_sh_pipe_wait1:",
    "mov eax, 5",
    "mov rdi, r12",
    "int 0x80",
    "cmp rax, -2",
    "jne 1f",
    "mov eax, 7",
    "int 0x80",
    "jmp wovenhat_sh_pipe_wait1",
    "1:",
    // wait right
    "wovenhat_sh_pipe_wait2:",
    "mov eax, 5",
    "mov rdi, r8",
    "int 0x80",
    "cmp rax, -2",
    "jne wovenhat_sh_loop",
    "mov eax, 7",
    "int 0x80",
    "jmp wovenhat_sh_pipe_wait2",
    "wovenhat_sh_pipe_fail:",
    "mov eax, 1",
    "mov edi, 1",
    "lea rsi, [rip + wovenhat_sh_pipe_err]",
    "mov edx, 12",
    "int 0x80",
    "jmp wovenhat_sh_loop",
    "wovenhat_sh_do_exec:",
    // Reliable simple-command path: ask the kernel to parse /bin + argv and
    // spawn a fresh process directly. This avoids making every command depend
    // on fork/COW correctness. Pipelines/redirection still use fork where
    // descriptor inheritance is required.
    "mov eax, 57",
    "mov rdi, r14",
    "mov rsi, r15",
    "int 0x80",
    "cmp rax, -1",
    "je wovenhat_sh_exec_fail",
    "cmp byte ptr [r14 + 600], 1",
    "jne wovenhat_sh_fg_wait_direct",
    "mov r12, rax",
    "mov rax, r12",
    "call wovenhat_sh_print_u",
    "mov eax, 1",
    "mov edi, 1",
    "lea rsi, [rip + wovenhat_sh_nl]",
    "mov edx, 1",
    "int 0x80",
    "jmp wovenhat_sh_loop",
    "wovenhat_sh_fg_wait_direct:",
    "mov r12, rax",
    "wovenhat_sh_wait_direct:",
    "mov eax, 5",
    "mov rdi, r12",
    "int 0x80",
    "cmp rax, -2",
    "jne wovenhat_sh_loop",
    "mov eax, 7",
    "int 0x80",
    "jmp wovenhat_sh_wait_direct",
    "wovenhat_sh_exec_fail:",
    "mov eax, 1",
    "mov edi, 1",
    "lea rsi, [rip + wovenhat_sh_exec_err]",
    "mov edx, 12",
    "int 0x80",
    "jmp wovenhat_sh_loop",
    "wovenhat_sh_die:",
    "mov edi, 1",
    "mov eax, 3",
    "int 0x80",
    // strcmp-ish: ZF path — set CF if [r14] equals C string in rdi (exact)
    "wovenhat_sh_eq:",
    "xor rcx, rcx",
    "1:",
    "mov al, [rdi + rcx]",
    "mov bl, [r14 + rcx]",
    "cmp al, 0",
    "je 2f",
    "cmp al, bl",
    "jne 3f",
    "inc rcx",
    "jmp 1b",
    "2:",
    "cmp bl, 0",
    "jne 3f",
    "stc",
    "ret",
    "3:",
    "clc",
    "ret",
    // prefix: CF if line starts with C string in rdi followed by NUL or space
    "wovenhat_sh_prefix:",
    "xor rcx, rcx",
    "1:",
    "mov al, [rdi + rcx]",
    "cmp al, 0",
    "je 2f",
    "cmp al, [r14 + rcx]",
    "jne 3f",
    "inc rcx",
    "jmp 1b",
    "2:",
    "mov bl, [r14 + rcx]",
    "cmp bl, 0",
    "je 4f",
    "cmp bl, 32",
    "jne 3f",
    "4:",
    "stc",
    "ret",
    "3:",
    "clc",
    "ret",
    "wovenhat_sh_banner:",
    ".ascii \"WovenHat userspace shell\\n\\n\"",
    "wovenhat_sh_prompt:",
    ".ascii \"sh> \"",
    "wovenhat_sh_nl:",
    ".ascii \"\\n\"",
    "wovenhat_sh_bksp_seq:",
    ".ascii \"\\x08 \\x08\"",
    "wovenhat_sh_slash:",
    ".ascii \"/\"",
    "wovenhat_sh_cmd_exit:",
    ".asciz \"exit\"",
    "wovenhat_sh_cmd_quit:",
    ".asciz \"quit\"",
    "wovenhat_sh_cmd_help:",
    ".asciz \"help\"",
    "wovenhat_sh_cmd_echo:",
    ".asciz \"echo\"",
    "wovenhat_sh_cmd_pwd:",
    ".asciz \"pwd\"",
    "wovenhat_sh_cmd_cd:",
    ".asciz \"cd\"",
    "wovenhat_sh_cmd_cat:",
    ".asciz \"cat\"",
    "wovenhat_sh_cmd_ls:",
    ".asciz \"ls\"",
    "wovenhat_sh_cmd_mkdir:",
    ".asciz \"mkdir\"",
    "wovenhat_sh_cmd_kill:",
    ".asciz \"kill\"",
    "wovenhat_sh_cmd_rm:",
    ".asciz \"rm\"",
    "wovenhat_sh_cmd_sleep:",
    ".asciz \"sleep\"",
    "wovenhat_sh_cmd_getpid:",
    ".asciz \"getpid\"",
    "wovenhat_sh_cmd_mv:",
    ".asciz \"mv\"",
    "wovenhat_sh_cmd_getppid:",
    ".asciz \"getppid\"",
    "wovenhat_sh_cmd_ticks:",
    ".asciz \"ticks\"",
    "wovenhat_sh_cmd_clear:",
    ".asciz \"clear\"",
    "wovenhat_sh_cmd_yield:",
    ".asciz \"yield\"",
    "wovenhat_sh_cmd_which:",
    ".asciz \"which\"",
    "wovenhat_sh_cmd_wait:",
    ".asciz \"wait\"",
    "wovenhat_sh_cmd_test:",
    ".asciz \"test\"",
    "wovenhat_sh_cmd_colon:",
    ".asciz \":\"",
    "wovenhat_sh_help:",
    ".ascii \"cmds: help echo cat ls mkdir cd pwd kill exit; | > <\\n\"",
    "wovenhat_sh_cd_fail:",
    ".ascii \"cd: fail\\n\"",
    "wovenhat_sh_exec_err:",
    ".ascii \"exec failed\\n\"",
    "wovenhat_sh_cat_usage_msg:",
    ".ascii \"usage: cat p\\n\"",
    "wovenhat_sh_cat_fail_msg:",
    ".ascii \"cat: fail\\n\"",
    "wovenhat_sh_ls_d:",
    ".ascii \"d \"",
    "wovenhat_sh_ls_f:",
    ".ascii \"f \"",
    "wovenhat_sh_ls_err:",
    ".ascii \"ls: fail\\n\"",
    "wovenhat_sh_mkdir_usage_msg:",
    ".ascii \"usage: mkdir p\\n\"",
    "wovenhat_sh_mkdir_fail_msg:",
    ".ascii \"mkdir: fail\\n\"",
    "wovenhat_sh_pipe_err:",
    ".ascii \"pipe failed\\n\"",
    "wovenhat_sh_kill_usage_msg:",
    ".ascii \"usage: kill n\\n\"",
    "wovenhat_sh_kill_fail_msg:",
    ".ascii \"kill: fail\\n\"",
    "wovenhat_sh_redir_err:",
    ".ascii \"redir failed\\n\"",
    "wovenhat_sh_rm_usage_msg:",
    ".ascii \"usage: rm p\\n\"",
    "wovenhat_sh_rm_fail_msg:",
    ".ascii \"rm: fail\\n\"",
    "wovenhat_sh_sleep_usage_msg:",
    ".ascii \"usage: sleep n\\n\"",
    "wovenhat_sh_mv_usage_msg:",
    ".ascii \"usage: mv a b\\n\"",
    "wovenhat_sh_mv_fail_msg:",
    ".ascii \"mv: fail\\n\"",
    "wovenhat_sh_clear_seq:",
    ".byte 0x1b, 0x5b, 0x32, 0x4a, 0x1b, 0x5b, 0x48",
    "wovenhat_sh_which_usage_msg:",
    ".ascii \"usage: which n\\n\"",
    "wovenhat_sh_which_fail_msg:",
    ".ascii \"not found\\n\"",
    "wovenhat_sh_wait_usage_msg:",
    ".ascii \"usage: wait n\\n\"",
    "wovenhat_sh_test_fail_msg:",
    ".ascii \"false\\n\"",
    "wovenhat_sh_program_end:",
    ".previous",
);

// Minimal freestanding "libc" — C-callable syscall stubs for userspace.
//
// Calling convention: System V AMD64 (args in rdi, rsi, rdx…).
// These symbols are embedded for documentation and future static linking;
// the interactive shell uses the same syscall numbers directly.
global_asm!(
    ".section .rodata.wovenhat_libc, \"a\"",
    ".global wovenhat_libc_start",
    ".global wovenhat_libc_end",
    "wovenhat_libc_start:",
    ".global wovenhat_sys_read",
    "wovenhat_sys_read:",
    "mov eax, 0",
    "int 0x80",
    "ret",
    ".global wovenhat_sys_write",
    "wovenhat_sys_write:",
    "mov eax, 1",
    "int 0x80",
    "ret",
    ".global wovenhat_sys_open",
    "wovenhat_sys_open:",
    "mov eax, 2",
    "int 0x80",
    "ret",
    ".global wovenhat_sys_exit",
    "wovenhat_sys_exit:",
    "mov eax, 3",
    "int 0x80",
    "ret",
    ".global wovenhat_sys_getpid",
    "wovenhat_sys_getpid:",
    "mov eax, 4",
    "int 0x80",
    "ret",
    ".global wovenhat_sys_waitpid",
    "wovenhat_sys_waitpid:",
    "mov eax, 5",
    "int 0x80",
    "ret",
    ".global wovenhat_sys_close",
    "wovenhat_sys_close:",
    "mov eax, 6",
    "int 0x80",
    "ret",
    ".global wovenhat_sys_yield",
    "wovenhat_sys_yield:",
    "mov eax, 7",
    "int 0x80",
    "ret",
    ".global wovenhat_sys_async_create",
    "wovenhat_sys_async_create:",
    "mov eax, 64",
    "int 0x80",
    "ret",
    ".global wovenhat_sys_async_poll",
    "wovenhat_sys_async_poll:",
    "mov eax, 65",
    "int 0x80",
    "ret",
    ".global wovenhat_sys_async_wait",
    "wovenhat_sys_async_wait:",
    "mov eax, 66",
    "int 0x80",
    "ret",
    ".global wovenhat_sys_async_cancel",
    "wovenhat_sys_async_cancel:",
    "mov eax, 67",
    "int 0x80",
    "ret",
    ".global wovenhat_sys_async_complete",
    "wovenhat_sys_async_complete:",
    "mov eax, 68",
    "int 0x80",
    "ret",
    ".global wovenhat_sys_async_block_read",
    "wovenhat_sys_async_block_read:",
    "mov eax, 69",
    "int 0x80",
    "ret",
    ".global wovenhat_sys_async_block_write",
    "wovenhat_sys_async_block_write:",
    "mov eax, 70",
    "int 0x80",
    "ret",
    ".global wovenhat_sys_async_block_poll",
    "wovenhat_sys_async_block_poll:",
    "mov eax, 71",
    "int 0x80",
    "ret",
    ".global wovenhat_sys_async_block_wait",
    "wovenhat_sys_async_block_wait:",
    "mov eax, 72",
    "int 0x80",
    "ret",
    ".global wovenhat_sys_fork",
    "wovenhat_sys_fork:",
    "mov eax, 16",
    "int 0x80",
    "ret",
    ".global wovenhat_sys_exec",
    "wovenhat_sys_exec:",
    "mov eax, 15",
    "int 0x80",
    "ret",
    ".global wovenhat_sys_exec_command",
    "wovenhat_sys_exec_command:",
    "mov eax, 50",
    "int 0x80",
    "ret",
    ".global wovenhat_sys_pipe",
    "wovenhat_sys_pipe:",
    // C ABI: int pipe(int fds[2]); we return packed and let caller split,
    // or: rdi = pointer to int[2]
    "push rdi",
    "mov eax, 23",
    "int 0x80",
    "pop rdi",
    "cmp rax, -1",
    "je 1f",
    "mov ecx, eax",
    "mov dword ptr [rdi], ecx",
    "shr rax, 32",
    "mov dword ptr [rdi + 4], eax",
    "xor eax, eax",
    "ret",
    "1:",
    "mov eax, -1",
    "ret",
    ".global wovenhat_sys_dup2",
    "wovenhat_sys_dup2:",
    "mov eax, 24",
    "int 0x80",
    "ret",
    ".global wovenhat_sys_getppid",
    "wovenhat_sys_getppid:",
    "mov eax, 25",
    "int 0x80",
    "ret",
    ".global wovenhat_sys_kill",
    "wovenhat_sys_kill:",
    "mov eax, 26",
    "int 0x80",
    "ret",
    ".global wovenhat_sys_lseek",
    "wovenhat_sys_lseek:",
    "mov eax, 27",
    "int 0x80",
    "ret",
    ".global wovenhat_sys_unlink",
    "wovenhat_sys_unlink:",
    "mov eax, 28",
    "int 0x80",
    "ret",
    ".global wovenhat_sys_sleep",
    "wovenhat_sys_sleep:",
    "mov eax, 29",
    "int 0x80",
    "ret",
    ".global wovenhat_sys_rename",
    "wovenhat_sys_rename:",
    "mov eax, 30",
    "int 0x80",
    "ret",
    ".global wovenhat_sys_getticks",
    "wovenhat_sys_getticks:",
    "mov eax, 31",
    "int 0x80",
    "ret",
    ".global wovenhat_sys_sync",
    "wovenhat_sys_sync:",
    "mov eax, 32",
    "int 0x80",
    "ret",
    ".global wovenhat_sys_sigaction",
    "wovenhat_sys_sigaction:",
    "mov eax, 34",
    "int 0x80",
    "ret",
    ".global wovenhat_sys_getpgrp",
    "wovenhat_sys_getpgrp:",
    "mov eax, 35",
    "int 0x80",
    "ret",
    ".global wovenhat_sys_setpgid",
    "wovenhat_sys_setpgid:",
    "mov eax, 36",
    "int 0x80",
    "ret",
    ".global wovenhat_memcpy",
    "wovenhat_memcpy:",
    "mov rax, rdi",
    "mov rcx, rdx",
    "rep movsb",
    "ret",
    ".global wovenhat_memset",
    "wovenhat_memset:",
    "mov r8, rdi",
    "mov rax, rsi",
    "mov rcx, rdx",
    "rep stosb",
    "mov rax, r8",
    "ret",
    ".global wovenhat_strcmp",
    "wovenhat_strcmp:",
    "1:",
    "movzx eax, byte ptr [rdi]",
    "movzx ecx, byte ptr [rsi]",
    "cmp eax, ecx",
    "jne 2f",
    "test eax, eax",
    "je 3f",
    "inc rdi",
    "inc rsi",
    "jmp 1b",
    "2:",
    "sub eax, ecx",
    "ret",
    "3:",
    "xor eax, eax",
    "ret",
    // --- minimal heap (bump allocator over one mmap region) ---
    // layout of heap page: [0]=base, [8]=curr, [16]=end  (all u64)
    ".global wovenhat_heap_init",
    "wovenhat_heap_init:",
    // mmap 64KiB writable
    "mov eax, 8",
    "mov edi, 65536",
    "mov esi, 1",
    "int 0x80",
    "cmp rax, -1",
    "je 1f",
    "mov r12, rax",
    "lea rax, [r12 + 24]",
    "mov qword ptr [r12], rax",
    "mov qword ptr [r12 + 8], rax",
    "lea rax, [r12 + 65536]",
    "mov qword ptr [r12 + 16], rax",
    "mov qword ptr [r12 + 24], 0",
    "mov rax, r12",
    "ret",
    "1:",
    "xor eax, eax",
    "ret",
    ".global wovenhat_malloc",
    "wovenhat_malloc:",
    // rdi = size, rsi = heap handle from heap_init
    "test rsi, rsi",
    "jz 2f",
    "mov rax, [rsi + 8]",
    "add rdi, 7",
    "and rdi, 0xfffffffffffffff8",
    "mov rcx, rax",
    "add rcx, rdi",
    "cmp rcx, [rsi + 16]",
    "ja 2f",
    "mov [rsi + 8], rcx",
    "ret",
    "2:",
    "xor eax, eax",
    "ret",
    ".global wovenhat_puts",
    "wovenhat_puts:",
    "mov rsi, rdi",
    "xor edx, edx",
    "1:",
    "cmp byte ptr [rsi + rdx], 0",
    "je 2f",
    "inc rdx",
    "jmp 1b",
    "2:",
    "mov eax, 1",
    "mov edi, 1",
    "int 0x80",
    "ret",
    ".global wovenhat_free",
    "wovenhat_free:",
    // freelist: [ptr]=next, store size at [ptr+8]; rsi=heap handle, rdi=ptr
    "test rdi, rdi",
    "jz 1f",
    "test rsi, rsi",
    "jz 1f",
    "mov rax, [rsi + 24]",
    "mov [rdi], rax",
    "mov qword ptr [rdi + 8], 0",
    "mov [rsi + 24], rdi",
    "1:",
    "xor eax, eax",
    "ret",
    ".global wovenhat_strlen",
    "wovenhat_strlen:",
    "xor eax, eax",
    "1:",
    "cmp byte ptr [rdi + rax], 0",
    "je 2f",
    "inc rax",
    "jmp 1b",
    "2:",
    "ret",
    // wovenhat_printf(fmt, ...): supports %s %d %c %%  (max 3 args in rsi,rdx,rcx)
    ".global wovenhat_printf",
    "wovenhat_printf:",
    "push rbx",
    "push r12",
    "push r13",
    "push r14",
    "push r15",
    "mov r12, rdi",
    "mov r13, rsi",
    "mov r14, rdx",
    "mov r15, rcx",
    "xor ebx, ebx",
    "wovenhat_printf_loop:",
    "movzx eax, byte ptr [r12]",
    "test al, al",
    "jz wovenhat_printf_done",
    "cmp al, 37",
    "je wovenhat_printf_pct",
    "lea rsi, [r12]",
    "mov edx, 1",
    "mov eax, 1",
    "mov edi, 1",
    "int 0x80",
    "inc r12",
    "jmp wovenhat_printf_loop",
    "wovenhat_printf_pct:",
    "inc r12",
    "movzx eax, byte ptr [r12]",
    "cmp al, 37",
    "je wovenhat_printf_pctpct",
    "cmp al, 115",
    "je wovenhat_printf_s",
    "cmp al, 100",
    "je wovenhat_printf_d",
    "cmp al, 99",
    "je wovenhat_printf_c",
    "cmp al, 120",
    "je wovenhat_printf_x",
    "inc r12",
    "jmp wovenhat_printf_loop",
    "wovenhat_printf_pctpct:",
    "lea rsi, [rip + wovenhat_printf_pctch]",
    "mov edx, 1",
    "mov eax, 1",
    "mov edi, 1",
    "int 0x80",
    "inc r12",
    "jmp wovenhat_printf_loop",
    "wovenhat_printf_s:",
    "inc r12",
    "cmp ebx, 0",
    "jne 1f",
    "mov rdi, r13",
    "inc ebx",
    "jmp 2f",
    "1:",
    "cmp ebx, 1",
    "jne 3f",
    "mov rdi, r14",
    "inc ebx",
    "jmp 2f",
    "3:",
    "mov rdi, r15",
    "inc ebx",
    "2:",
    "call wovenhat_puts",
    "jmp wovenhat_printf_loop",
    "wovenhat_printf_c:",
    "inc r12",
    "cmp ebx, 0",
    "jne 1f",
    "mov rax, r13",
    "inc ebx",
    "jmp 2f",
    "1:",
    "cmp ebx, 1",
    "jne 3f",
    "mov rax, r14",
    "inc ebx",
    "jmp 2f",
    "3:",
    "mov rax, r15",
    "inc ebx",
    "2:",
    "mov byte ptr [rip + wovenhat_printf_ch], al",
    "lea rsi, [rip + wovenhat_printf_ch]",
    "mov edx, 1",
    "mov eax, 1",
    "mov edi, 1",
    "int 0x80",
    "jmp wovenhat_printf_loop",
    "wovenhat_printf_d:",
    "inc r12",
    "cmp ebx, 0",
    "jne 1f",
    "mov rax, r13",
    "inc ebx",
    "jmp 2f",
    "1:",
    "cmp ebx, 1",
    "jne 3f",
    "mov rax, r14",
    "inc ebx",
    "jmp 2f",
    "3:",
    "mov rax, r15",
    "inc ebx",
    "2:",
    "call wovenhat_print_int",
    "jmp wovenhat_printf_loop",
    "wovenhat_printf_x:",
    "inc r12",
    "cmp ebx, 0",
    "jne 1f",
    "mov rax, r13",
    "inc ebx",
    "jmp 2f",
    "1:",
    "cmp ebx, 1",
    "jne 3f",
    "mov rax, r14",
    "inc ebx",
    "jmp 2f",
    "3:",
    "mov rax, r15",
    "inc ebx",
    "2:",
    "call wovenhat_print_hex",
    "jmp wovenhat_printf_loop",
    "wovenhat_print_hex:",
    "push rbx",
    "push rcx",
    "push rdx",
    "lea rbx, [rip + wovenhat_printf_numbuf + 20]",
    "mov byte ptr [rbx], 0",
    "mov rcx, rax",
    "mov rdi, 16",
    "1:",
    "mov rax, rcx",
    "xor edx, edx",
    "div rdi",
    "mov rcx, rax",
    "cmp dl, 10",
    "jb 2f",
    "add dl, 87",
    "jmp 3f",
    "2:",
    "add dl, 48",
    "3:",
    "dec rbx",
    "mov [rbx], dl",
    "test rcx, rcx",
    "jnz 1b",
    "mov rsi, rbx",
    "lea rdx, [rip + wovenhat_printf_numbuf + 20]",
    "sub rdx, rsi",
    "mov eax, 1",
    "mov edi, 1",
    "int 0x80",
    "pop rdx",
    "pop rcx",
    "pop rbx",
    "ret",
    "wovenhat_printf_done:",
    "pop r15",
    "pop r14",
    "pop r13",
    "pop r12",
    "pop rbx",
    "xor eax, eax",
    "ret",
    "wovenhat_print_int:",
    // print signed 64-bit in rax
    "push rbx",
    "push rcx",
    "push rdx",
    "mov rcx, rax",
    "test rcx, rcx",
    "jns 1f",
    "neg rcx",
    "lea rsi, [rip + wovenhat_printf_minus]",
    "mov edx, 1",
    "mov eax, 1",
    "mov edi, 1",
    "int 0x80",
    "1:",
    "lea rbx, [rip + wovenhat_printf_numbuf + 20]",
    "mov byte ptr [rbx], 0",
    "mov rax, rcx",
    "mov rdi, 10",
    "2:",
    "xor edx, edx",
    "div rdi",
    "add dl, 48",
    "dec rbx",
    "mov [rbx], dl",
    "test rax, rax",
    "jnz 2b",
    "mov rsi, rbx",
    "lea rdx, [rip + wovenhat_printf_numbuf + 20]",
    "sub rdx, rsi",
    "mov eax, 1",
    "mov edi, 1",
    "int 0x80",
    "pop rdx",
    "pop rcx",
    "pop rbx",
    "ret",
    "wovenhat_printf_pctch:",
    ".byte 37",
    "wovenhat_printf_minus:",
    ".byte 45",
    "wovenhat_printf_ch:",
    ".byte 0",
    "wovenhat_printf_numbuf:",
    ".space 24",
    "wovenhat_libc_end:",
    ".previous",
);

// /bin/echo — print argv[1..] separated by spaces
global_asm!(
    ".section .rodata.wovenhat_echo_stub, \"a\"",
    ".global wovenhat_echo_program_start",
    ".global wovenhat_echo_program_end",
    "wovenhat_echo_program_start:",
    "mov r12, [rsp]",
    "lea r13, [rsp + 8]",
    "cmp r12, 2",
    "jb wovenhat_echo_nl",
    "mov r14, 1",
    "wovenhat_echo_arg:",
    "cmp r14, r12",
    "jae wovenhat_echo_nl",
    "mov rsi, [r13 + r14 * 8]",
    "xor edx, edx",
    "1:",
    "cmp byte ptr [rsi + rdx], 0",
    "je 2f",
    "inc rdx",
    "jmp 1b",
    "2:",
    "mov eax, 1",
    "mov edi, 1",
    "int 0x80",
    "inc r14",
    "cmp r14, r12",
    "jae wovenhat_echo_nl",
    "mov eax, 1",
    "mov edi, 1",
    "lea rsi, [rip + wovenhat_echo_sp]",
    "mov edx, 1",
    "int 0x80",
    "jmp wovenhat_echo_arg",
    "wovenhat_echo_nl:",
    "mov eax, 1",
    "mov edi, 1",
    "lea rsi, [rip + wovenhat_echo_nlc]",
    "mov edx, 1",
    "int 0x80",
    "xor edi, edi",
    "mov eax, 3",
    "int 0x80",
    "wovenhat_echo_sp:",
    ".ascii \" \"",
    "wovenhat_echo_nlc:",
    ".ascii \"\\n\"",
    "wovenhat_echo_program_end:",
    ".previous",
);

global_asm!(
    ".section .rodata.wovenhat_true_stub, \"a\"",
    ".global wovenhat_true_program_start",
    ".global wovenhat_true_program_end",
    "wovenhat_true_program_start:",
    "xor edi, edi",
    "mov eax, 3",
    "int 0x80",
    "wovenhat_true_program_end:",
    ".previous",
);

global_asm!(
    ".section .rodata.wovenhat_false_stub, \"a\"",
    ".global wovenhat_false_program_start",
    ".global wovenhat_false_program_end",
    "wovenhat_false_program_start:",
    "mov edi, 1",
    "mov eax, 3",
    "int 0x80",
    "wovenhat_false_program_end:",
    ".previous",
);

// /bin/cat — open argv[1], copy to stdout
global_asm!(
    ".section .rodata.wovenhat_cat_stub, \"a\"",
    ".global wovenhat_cat_program_start",
    ".global wovenhat_cat_program_end",
    "wovenhat_cat_program_start:",
    "mov r12, [rsp]",
    "cmp r12, 2",
    "jb wovenhat_cat_usage",
    "mov rdi, [rsp + 16]",
    // strlen
    "xor esi, esi",
    "1:",
    "cmp byte ptr [rdi + rsi], 0",
    "je 2f",
    "inc rsi",
    "jmp 1b",
    "2:",
    "mov eax, 2",
    "int 0x80",
    "cmp rax, -1",
    "je wovenhat_cat_fail",
    "mov r13, rax",
    "sub rsp, 128",
    "wovenhat_cat_loop:",
    "mov eax, 0",
    "mov rdi, r13",
    "mov rsi, rsp",
    "mov edx, 128",
    "int 0x80",
    "cmp rax, -1",
    "je wovenhat_cat_done",
    "test rax, rax",
    "jz wovenhat_cat_done",
    "mov rdx, rax",
    "mov eax, 1",
    "mov edi, 1",
    "mov rsi, rsp",
    "int 0x80",
    "jmp wovenhat_cat_loop",
    "wovenhat_cat_done:",
    "mov eax, 6",
    "mov rdi, r13",
    "int 0x80",
    "xor edi, edi",
    "mov eax, 3",
    "int 0x80",
    "wovenhat_cat_usage:",
    "wovenhat_cat_fail:",
    "mov edi, 1",
    "mov eax, 3",
    "int 0x80",
    "wovenhat_cat_program_end:",
    ".previous",
);

// /bin/ls — list directory (argv[1] or cwd). All mutable buffers live on
// the writable user stack; generated ELF code pages remain RX.
global_asm!(
    ".section .rodata.wovenhat_ls_stub, \"a\"",
    ".global wovenhat_ls_program_start",
    ".global wovenhat_ls_program_end",
    "wovenhat_ls_program_start:",
    "sub rsp, 512",
    "mov r12, qword ptr [rsp + 512]",
    "cmp r12, 2",
    "jb wovenhat_ls_cwd",
    "mov r13, qword ptr [rsp + 528]",
    "xor r14, r14",
    "1:",
    "cmp byte ptr [r13 + r14], 0",
    "je wovenhat_ls_go",
    "inc r14",
    "cmp r14, 511",
    "jb 1b",
    "jmp wovenhat_ls_fail",
    "wovenhat_ls_cwd:",
    "lea r13, [rsp]",
    "mov eax, 21",
    "mov rdi, r13",
    "mov esi, 504",
    "int 0x80",
    "cmp rax, -1",
    "je wovenhat_ls_fail",
    "mov r14, rax",
    "wovenhat_ls_go:",
    "xor r15, r15",
    "wovenhat_ls_loop:",
    "mov rsi, r14",
    "mov rax, r15",
    "shl rax, 16",
    "or rsi, rax",
    "mov eax, 18",
    "mov rdi, r13",
    "lea rdx, [rsp + 256]",
    "int 0x80",
    "cmp rax, -1",
    "je wovenhat_ls_done",
    "mov rbx, rax",
    "mov rdx, rbx",
    "and edx, 0xff",
    "mov eax, 1",
    "mov edi, 1",
    "lea rsi, [rsp + 256]",
    "int 0x80",
    "mov eax, 1",
    "mov edi, 1",
    "lea rsi, [rip + wovenhat_ls_nl]",
    "mov edx, 1",
    "int 0x80",
    "inc r15",
    "cmp r15, 64",
    "jb wovenhat_ls_loop",
    "wovenhat_ls_done:",
    "add rsp, 512",
    "xor edi, edi",
    "mov eax, 3",
    "int 0x80",
    "wovenhat_ls_fail:",
    "add rsp, 256",
    "mov edi, 1",
    "mov eax, 3",
    "int 0x80",
    "wovenhat_ls_nl:",
    ".ascii \"\\n\"",
    "wovenhat_ls_program_end:",
    ".previous",
);

// /bin/sleep — sleep argv[1] ticks
global_asm!(
    ".section .rodata.wovenhat_sleepbin_stub, \"a\"",
    ".global wovenhat_sleepbin_program_start",
    ".global wovenhat_sleepbin_program_end",
    "wovenhat_sleepbin_program_start:",
    "mov r12, [rsp]",
    "cmp r12, 2",
    "jb wovenhat_sleepbin_def",
    "mov rsi, [rsp + 16]",
    "xor eax, eax",
    "xor ecx, ecx",
    "1:",
    "movzx edx, byte ptr [rsi + rcx]",
    "cmp dl, 0",
    "je 2f",
    "sub dl, 48",
    "cmp dl, 9",
    "ja 2f",
    "imul eax, eax, 10",
    "add eax, edx",
    "inc rcx",
    "jmp 1b",
    "2:",
    "mov edi, eax",
    "jmp wovenhat_sleepbin_go",
    "wovenhat_sleepbin_def:",
    "mov edi, 10",
    "wovenhat_sleepbin_go:",
    "mov eax, 29",
    "int 0x80",
    "xor edi, edi",
    "mov eax, 3",
    "int 0x80",
    "wovenhat_sleepbin_program_end:",
    ".previous",
);

// /bin/pwd — print current working directory.
global_asm!(
    ".section .rodata.wovenhat_pwd_stub, \"a\"",
    ".global wovenhat_pwd_program_start",
    ".global wovenhat_pwd_program_end",
    "wovenhat_pwd_program_start:",
    "sub rsp, 136",
    "mov eax, 21",
    "mov rdi, rsp",
    "mov esi, 128",
    "int 0x80",
    "cmp rax, -1",
    "je 1f",
    "mov rdx, rax",
    "mov eax, 1",
    "mov edi, 1",
    "mov rsi, rsp",
    "int 0x80",
    "mov byte ptr [rsp + 128], 10",
    "mov eax, 1",
    "mov edi, 1",
    "lea rsi, [rsp + 128]",
    "mov edx, 1",
    "int 0x80",
    "xor edi, edi",
    "jmp 2f",
    "1:",
    "mov edi, 1",
    "2:",
    "mov eax, 3",
    "int 0x80",
    "wovenhat_pwd_program_end:",
    ".previous",
);

// /bin/mkdir — mkdir argv[1].
global_asm!(
    ".section .rodata.wovenhat_mkdir_stub, \"a\"",
    ".global wovenhat_mkdir_program_start",
    ".global wovenhat_mkdir_program_end",
    "wovenhat_mkdir_program_start:",
    "cmp qword ptr [rsp], 2",
    "jb 3f",
    "mov rdi, [rsp + 16]",
    "xor esi, esi",
    "1:",
    "cmp byte ptr [rdi + rsi], 0",
    "je 2f",
    "inc rsi",
    "jmp 1b",
    "2:",
    "mov eax, 19",
    "int 0x80",
    "cmp rax, -1",
    "sete dil",
    "movzx edi, dil",
    "jmp 4f",
    "3:",
    "mov edi, 1",
    "4:",
    "mov eax, 3",
    "int 0x80",
    "wovenhat_mkdir_program_end:",
    ".previous",
);

// /bin/rm — unlink argv[1].
global_asm!(
    ".section .rodata.wovenhat_rm_stub, \"a\"",
    ".global wovenhat_rm_program_start",
    ".global wovenhat_rm_program_end",
    "wovenhat_rm_program_start:",
    "cmp qword ptr [rsp], 2",
    "jb 3f",
    "mov rdi, [rsp + 16]",
    "xor esi, esi",
    "1:",
    "cmp byte ptr [rdi + rsi], 0",
    "je 2f",
    "inc rsi",
    "jmp 1b",
    "2:",
    "mov eax, 28",
    "int 0x80",
    "cmp rax, -1",
    "sete dil",
    "movzx edi, dil",
    "jmp 4f",
    "3:",
    "mov edi, 1",
    "4:",
    "mov eax, 3",
    "int 0x80",
    "wovenhat_rm_program_end:",
    ".previous",
);

// Stage 6 userspace utilities. These tiny freestanding programs exercise the
// Ring-3 networking ABI directly; they intentionally avoid linking a C runtime.
global_asm!(
    ".section .rodata.wovenhat_ip_stub, \"a\"",
    ".global wovenhat_ip_program_start",
    ".global wovenhat_ip_program_end",
    "wovenhat_ip_program_start:",
    "sub rsp, 32",
    "mov eax, 43", // NetInfo
    "mov rdi, rsp",
    "int 0x80",
    "cmp rax, -1",
    "je 1f",
    "mov eax, 1",
    "mov edi, 1",
    "lea rsi, [rip + 2f]",
    "mov edx, 61",
    "int 0x80",
    "xor edi, edi",
    "mov eax, 3",
    "int 0x80",
    "1:",
    "mov edi, 1",
    "mov eax, 3",
    "int 0x80",
    "2:",
    ".ascii \"WovenHat IPv4 interface online (use kernel 'net' for detail)\\n\"",
    "wovenhat_ip_program_end:",
    ".previous",
);

global_asm!(
    ".section .rodata.wovenhat_netstat_stub, \"a\"",
    ".global wovenhat_netstat_program_start",
    ".global wovenhat_netstat_program_end",
    "wovenhat_netstat_program_start:",
    "mov eax, 1",
    "mov edi, 1",
    "lea rsi, [rip + 1f]",
    "mov edx, 49",
    "int 0x80",
    "xor edi, edi",
    "mov eax, 3",
    "int 0x80",
    "1:",
    ".ascii \"userspace socket ABI: UDP/TCP/DNS/DHCP available\\n\"",
    "wovenhat_netstat_program_end:",
    ".previous",
);

global_asm!(
    ".section .rodata.wovenhat_dns_stub, \"a\"",
    ".global wovenhat_dns_program_start",
    ".global wovenhat_dns_program_end",
    "wovenhat_dns_program_start:",
    // Stage 6 receives a real argc/argv stack. Resolve argv[1] when present,
    // otherwise keep example.com as a deterministic default.
    "cmp qword ptr [rsp], 2",
    "jb 1f",
    "mov rdi, qword ptr [rsp + 16]",
    "xor esi, esi",
    "0:",
    "cmp byte ptr [rdi + rsi], 0",
    "je 2f",
    "inc rsi",
    "cmp esi, 253",
    "jb 0b",
    "jmp 8f",
    "1:",
    "lea rdi, [rip + 6f]",
    "mov esi, 11", // strlen("example.com")
    "2:",
    "mov eax, 44", // DnsStart
    "int 0x80",
    "cmp rax, -1",
    "je 8f",
    "mov r12, rax",
    "mov eax, 31",
    "int 0x80",
    "mov r13, rax",
    "sub rsp, 16",
    "3:",
    "mov eax, 45", // DnsPoll
    "mov rdi, r12",
    "mov rsi, rsp",
    "int 0x80",
    "cmp rax, -1",
    "je 8f",
    "cmp rax, 1",
    "je 4f",
    "mov eax, 31",
    "int 0x80",
    "sub rax, r13",
    "cmp rax, 500", // 5 seconds at 100 Hz
    "jae 8f",
    "mov eax, 7", // Yield while DNS progresses
    "int 0x80",
    "jmp 3b",
    "4:",
    "mov eax, 1",
    "mov edi, 1",
    "lea rsi, [rip + 5f]",
    "mov edx, 36",
    "int 0x80",
    "xor edi, edi",
    "mov eax, 3",
    "int 0x80",
    "5:",
    ".ascii \"dns: A record resolved successfully\\n\"",
    "6:",
    ".ascii \"example.com\"",
    "8:",
    "mov eax, 1",
    "mov edi, 2",
    "lea rsi, [rip + 9f]",
    "mov edx, 12",
    "int 0x80",
    "mov edi, 1",
    "mov eax, 3",
    "int 0x80",
    "9:",
    ".ascii \"dns: failed\\n\"",
    "wovenhat_dns_program_end:",
    ".previous",
);

global_asm!(
    ".section .rodata.wovenhat_udp_stub, \"a\"",
    ".global wovenhat_udp_program_start",
    ".global wovenhat_udp_program_end",
    "wovenhat_udp_program_start:",
    // socket(AF_INET, SOCK_DGRAM) equivalent
    "mov eax, 37",
    "mov edi, 1",
    "int 0x80",
    "cmp rax, -1",
    "je 8f",
    "mov r12, rax",
    // Connect UDP peer to QEMU gateway 10.0.2.2:7. Endpoint packing uses
    // low32 IPv4 BE and bits 32..47 port.
    "mov eax, 39",
    "mov rdi, r12",
    "mov rsi, 0x000000070a000202",
    "int 0x80",
    "cmp rax, -1",
    "je 7f",
    "mov eax, 40",
    "mov rdi, r12",
    "lea rsi, [rip + 1f]",
    "mov edx, 18",
    "int 0x80",
    "cmp rax, -1",
    "je 7f",
    "mov eax, 1",
    "mov edi, 1",
    "lea rsi, [rip + 2f]",
    "mov edx, 29",
    "int 0x80",
    "mov eax, 42",
    "mov rdi, r12",
    "int 0x80",
    "xor edi, edi",
    "mov eax, 3",
    "int 0x80",
    "1:",
    ".ascii \"wovenhat-udp-probe\"",
    "2:",
    ".ascii \"udp: datagram queued via ABI\\n\"",
    "7:",
    "mov eax, 42",
    "mov rdi, r12",
    "int 0x80",
    "8:",
    "mov edi, 1",
    "mov eax, 3",
    "int 0x80",
    "wovenhat_udp_program_end:",
    ".previous",
);

global_asm!(
    ".section .rodata.wovenhat_nc_stub, \"a\"",
    ".global wovenhat_nc_program_start",
    ".global wovenhat_nc_program_end",
    "wovenhat_nc_program_start:",
    // Demonstrate a real TCP socket object and asynchronous connect. QEMU's
    // gateway address is used as a deterministic network target.
    "mov eax, 37",
    "mov edi, 2",
    "int 0x80",
    "cmp rax, -1",
    "je 8f",
    "mov r12, rax",
    "mov eax, 39",
    "mov rdi, r12",
    "mov rsi, 0x000000500a000202", // 10.0.2.2:80
    "int 0x80",
    "cmp rax, -1",
    "je 7f",
    "mov eax, 1",
    "mov edi, 1",
    "lea rsi, [rip + 1f]",
    "mov edx, 34",
    "int 0x80",
    "mov eax, 42",
    "mov rdi, r12",
    "int 0x80",
    "xor edi, edi",
    "mov eax, 3",
    "int 0x80",
    "1:",
    ".ascii \"nc: TCP connect initiated via ABI\\n\"",
    "7:",
    "mov eax, 42",
    "mov rdi, r12",
    "int 0x80",
    "8:",
    "mov edi, 1",
    "mov eax, 3",
    "int 0x80",
    "wovenhat_nc_program_end:",
    ".previous",
);

global_asm!(
    ".section .rodata.wovenhat_ping_stub, \"a\"",
    ".global wovenhat_ping_program_start",
    ".global wovenhat_ping_program_end",
    "wovenhat_ping_program_start:",
    "mov eax, 48",         // PingStart
    "mov edi, 0x0a000202", // QEMU gateway 10.0.2.2
    "int 0x80",
    "cmp rax, -1",
    "je 8f",
    "mov eax, 31",
    "int 0x80",
    "mov r12, rax",
    "1:",
    "mov eax, 49", // PingPoll
    "int 0x80",
    "cmp rax, -1",
    "je 8f",
    "test rax, rax",
    "jnz 2f",
    "mov eax, 31",
    "int 0x80",
    "sub rax, r12",
    "cmp rax, 600",
    "jae 8f",
    "mov eax, 7",
    "int 0x80",
    "jmp 1b",
    "2:",
    "mov eax, 1",
    "mov edi, 1",
    "lea rsi, [rip + 3f]",
    "mov edx, 29",
    "int 0x80",
    "xor edi, edi",
    "mov eax, 3",
    "int 0x80",
    "3:",
    ".ascii \"ping: reply from 10.0.2.2 OK\\n\"",
    "8:",
    "mov eax, 1",
    "mov edi, 2",
    "lea rsi, [rip + 9f]",
    "mov edx, 13",
    "int 0x80",
    "mov edi, 1",
    "mov eax, 3",
    "int 0x80",
    "9:",
    ".ascii \"ping: failed\\n\"",
    "wovenhat_ping_program_end:",
    ".previous",
);

global_asm!(
    ".section .rodata.wovenhat_bin_stub, \"a\"",
    ".global wovenhat_bin_program_start",
    ".global wovenhat_bin_program_end",
    "wovenhat_bin_program_start:",
    "mov eax, 1",
    "mov edi, 1",
    "lea rsi, [rip + 1f]",
    "mov edx, 112",
    "int 0x80",
    "xor edi, edi",
    "mov eax, 3",
    "int 0x80",
    "1:",
    ".ascii \"selftest init sh echo true false cat ls sleep pwd mkdir rm ip netstat dns udp nc ping env en ps uptime tcpd bin\\n\"",
    "wovenhat_bin_program_end:",
    ".previous",
);

global_asm!(
    ".section .rodata.wovenhat_env_stub, \"a\"",
    ".global wovenhat_env_program_start",
    ".global wovenhat_env_program_end",
    "wovenhat_env_program_start:",
    "sub rsp, 128",
    "mov eax, 53",
    "int 0x80",
    "mov r12, rax",
    "xor r13d, r13d",
    "1:",
    "cmp r13, r12",
    "jae 3f",
    "mov eax, 54",
    "mov rdi, r13",
    "mov rsi, rsp",
    "mov edx, 96",
    "int 0x80",
    "cmp rax, -1",
    "je 2f",
    "mov rdx, rax",
    "mov eax, 1",
    "mov edi, 1",
    "mov rsi, rsp",
    "int 0x80",
    "mov eax, 1",
    "mov edi, 1",
    "lea rsi, [rip + 4f]",
    "mov edx, 1",
    "int 0x80",
    "2:",
    "inc r13",
    "jmp 1b",
    "3:",
    "add rsp, 128",
    "xor edi, edi",
    "mov eax, 3",
    "int 0x80",
    "4:",
    ".ascii \"\\n\"",
    "wovenhat_env_program_end:",
    ".previous",
);

global_asm!(
    ".section .rodata.wovenhat_ps_stub, \"a\"",
    ".global wovenhat_ps_program_start",
    ".global wovenhat_ps_program_end",
    "wovenhat_ps_program_start:",
    "sub rsp, 128",
    "mov eax, 1",
    "mov edi, 1",
    "lea rsi, [rip + 8f]",
    "mov edx, 15",
    "int 0x80",
    "mov eax, 55",
    "int 0x80",
    "mov r12, rax",
    "xor r13d, r13d",
    "1:",
    "cmp r13, r12",
    "jae 7f",
    "mov eax, 56",
    "mov rdi, r13",
    "mov rsi, rsp",
    "int 0x80",
    "cmp rax, -1",
    "je 6f",
    "mov rax, qword ptr [rsp]",
    "call wovenhat_ps_print_u",
    "mov eax, 1",
    "mov edi, 1",
    "lea rsi, [rip + 9f]",
    "mov edx, 1",
    "int 0x80",
    "mov rax, qword ptr [rsp + 8]",
    "call wovenhat_ps_print_u",
    "mov eax, 1",
    "mov edi, 1",
    "lea rsi, [rip + 9f]",
    "mov edx, 1",
    "int 0x80",
    "mov rax, qword ptr [rsp + 24]",
    "call wovenhat_ps_print_u",
    "mov eax, 1",
    "mov edi, 1",
    "lea rsi, [rip + 10f]",
    "mov edx, 1",
    "int 0x80",
    "6:",
    "inc r13",
    "jmp 1b",
    "7:",
    "add rsp, 128",
    "xor edi, edi",
    "mov eax, 3",
    "int 0x80",
    "wovenhat_ps_print_u:",
    "push rbx",
    "push rcx",
    "push rdx",
    "push rsi",
    "push rdi",
    "lea rsi, [rsp - 32]",
    "sub rsp, 32",
    "lea rdi, [rsp + 31]",
    "mov byte ptr [rdi], 0",
    "mov ebx, 10",
    "xor ecx, ecx",
    "2:",
    "xor edx, edx",
    "div rbx",
    "add dl, 48",
    "dec rdi",
    "mov [rdi], dl",
    "inc ecx",
    "test rax, rax",
    "jnz 2b",
    "mov eax, 1",
    "mov edx, ecx",
    "mov rsi, rdi",
    "mov edi, 1",
    "int 0x80",
    "add rsp, 32",
    "pop rdi",
    "pop rsi",
    "pop rdx",
    "pop rcx",
    "pop rbx",
    "ret",
    "8:",
    ".ascii \"PID PPID STATE\\n\"",
    "9:",
    ".ascii \" \"",
    "10:",
    ".ascii \"\\n\"",
    "wovenhat_ps_program_end:",
    ".previous",
);

global_asm!(
    ".section .rodata.wovenhat_uptime_stub, \"a\"",
    ".global wovenhat_uptime_program_start",
    ".global wovenhat_uptime_program_end",
    "wovenhat_uptime_program_start:",
    "mov eax, 31",
    "int 0x80",
    "mov r12, rax",
    "mov eax, 1",
    "mov edi, 1",
    "lea rsi, [rip + 4f]",
    "mov edx, 13",
    "int 0x80",
    "mov rax, r12",
    "call wovenhat_uptime_print_u",
    "mov eax, 1",
    "mov edi, 1",
    "lea rsi, [rip + 5f]",
    "mov edx, 1",
    "int 0x80",
    "xor edi, edi",
    "mov eax, 3",
    "int 0x80",
    "wovenhat_uptime_print_u:",
    "push rbx",
    "push rcx",
    "push rdx",
    "push rsi",
    "push rdi",
    "sub rsp, 32",
    "lea rdi, [rsp + 31]",
    "mov ebx, 10",
    "xor ecx, ecx",
    "2:",
    "xor edx, edx",
    "div rbx",
    "add dl, 48",
    "dec rdi",
    "mov [rdi], dl",
    "inc ecx",
    "test rax, rax",
    "jnz 2b",
    "mov eax, 1",
    "mov edx, ecx",
    "mov rsi, rdi",
    "mov edi, 1",
    "int 0x80",
    "add rsp, 32",
    "pop rdi",
    "pop rsi",
    "pop rdx",
    "pop rcx",
    "pop rbx",
    "ret",
    "4:",
    ".ascii \"uptime ticks=\"",
    "5:",
    ".ascii \"\\n\"",
    "wovenhat_uptime_program_end:",
    ".previous",
);

global_asm!(
    ".section .rodata.wovenhat_tcpd_stub, \"a\"",
    ".global wovenhat_tcpd_program_start",
    ".global wovenhat_tcpd_program_end",
    "wovenhat_tcpd_program_start:",
    "mov r12, 8080",
    "mov rax, [rsp]",
    "cmp rax, 2",
    "jb 2f",
    "mov rsi, [rsp + 16]",
    "xor r12d, r12d",
    "1:",
    "movzx eax, byte ptr [rsi]",
    "test al, al",
    "jz 2f",
    "cmp al, 48",
    "jb 9f",
    "cmp al, 57",
    "ja 9f",
    "imul r12, r12, 10",
    "sub eax, 48",
    "add r12, rax",
    "inc rsi",
    "cmp r12, 65535",
    "ja 9f",
    "jmp 1b",
    "2:",
    "mov eax, 37",
    "mov edi, 2",
    "int 0x80",
    "cmp rax, -1",
    "je 9f",
    "mov r13, rax",
    "mov eax, 38",
    "mov rdi, r13",
    "mov rsi, r12",
    "int 0x80",
    "cmp rax, -1",
    "je 8f",
    "mov eax, 1",
    "mov edi, 1",
    "lea rsi, [rip + 6f]",
    "mov edx, 23",
    "int 0x80",
    "sub rsp, 544",
    "3:",
    "mov eax, 41",
    "mov rdi, r13",
    "mov rsi, rsp",
    "mov edx, 512",
    "int 0x80",
    "cmp rax, -1",
    "je 5f",
    "test rax, rax",
    "jz 5f",
    "mov r14, rax",
    "mov eax, 40",
    "mov rdi, r13",
    "mov rsi, rsp",
    "mov rdx, r14",
    "int 0x80",
    "mov eax, 1",
    "mov edi, 1",
    "mov rsi, rsp",
    "mov rdx, r14",
    "int 0x80",
    "jmp 3b",
    "5:",
    "mov eax, 7",
    "int 0x80",
    "jmp 3b",
    "6:",
    ".ascii \"tcpd: listening (echo)\\n\"",
    "8:",
    "mov eax, 42",
    "mov rdi, r13",
    "int 0x80",
    "9:",
    "mov eax, 1",
    "mov edi, 2",
    "lea rsi, [rip + 10f]",
    "mov edx, 29",
    "int 0x80",
    "mov edi, 1",
    "mov eax, 3",
    "int 0x80",
    "10:",
    ".ascii \"usage: tcpd [1-65535] failed\\n\"",
    "wovenhat_tcpd_program_end:",
    ".previous",
);

unsafe extern "C" {
    static wovenhat_user_program_start: u8;
    static wovenhat_user_program_end: u8;
    #[cfg(feature = "stage10-4-test")]
    static wovenhat_stage10_4_program_start: u8;
    #[cfg(feature = "stage10-4-test")]
    static wovenhat_stage10_4_program_end: u8;
    #[cfg(feature = "stage10-5-test")]
    static wovenhat_stage10_5_program_start: u8;
    #[cfg(feature = "stage10-5-test")]
    static wovenhat_stage10_5_program_end: u8;
    #[cfg(feature = "stage10-6-test")]
    static wovenhat_stage10_6_program_start: u8;
    #[cfg(feature = "stage10-6-test")]
    static wovenhat_stage10_6_program_end: u8;
    #[cfg(feature = "stage10-7-test")]
    static wovenhat_stage10_7_program_start: u8;
    #[cfg(feature = "stage10-7-test")]
    static wovenhat_stage10_7_program_end: u8;
    #[cfg(feature = "stage11-2-test")]
    static wovenhat_stage11_2_program_start: u8;
    #[cfg(feature = "stage11-2-test")]
    static wovenhat_stage11_2_program_end: u8;
    static wovenhat_exec_program_start: u8;
    static wovenhat_exec_program_end: u8;
    static wovenhat_init_program_start: u8;
    static wovenhat_init_program_end: u8;
    static wovenhat_sh_program_start: u8;
    static wovenhat_sh_program_end: u8;
    static wovenhat_echo_program_start: u8;
    static wovenhat_echo_program_end: u8;
    static wovenhat_true_program_start: u8;
    static wovenhat_true_program_end: u8;
    static wovenhat_false_program_start: u8;
    static wovenhat_false_program_end: u8;
    static wovenhat_cat_program_start: u8;
    static wovenhat_cat_program_end: u8;
    static wovenhat_ls_program_start: u8;
    static wovenhat_ls_program_end: u8;
    static wovenhat_sleepbin_program_start: u8;
    static wovenhat_sleepbin_program_end: u8;
    static wovenhat_pwd_program_start: u8;
    static wovenhat_pwd_program_end: u8;
    static wovenhat_mkdir_program_start: u8;
    static wovenhat_mkdir_program_end: u8;
    static wovenhat_rm_program_start: u8;
    static wovenhat_rm_program_end: u8;
    static wovenhat_ip_program_start: u8;
    static wovenhat_ip_program_end: u8;
    static wovenhat_netstat_program_start: u8;
    static wovenhat_netstat_program_end: u8;
    static wovenhat_dns_program_start: u8;
    static wovenhat_dns_program_end: u8;
    static wovenhat_udp_program_start: u8;
    static wovenhat_udp_program_end: u8;
    static wovenhat_nc_program_start: u8;
    static wovenhat_nc_program_end: u8;
    static wovenhat_ping_program_start: u8;
    static wovenhat_ping_program_end: u8;
    static wovenhat_bin_program_start: u8;
    static wovenhat_bin_program_end: u8;
    static wovenhat_env_program_start: u8;
    static wovenhat_env_program_end: u8;
    static wovenhat_ps_program_start: u8;
    static wovenhat_ps_program_end: u8;
    static wovenhat_uptime_program_start: u8;
    static wovenhat_uptime_program_end: u8;
    static wovenhat_tcpd_program_start: u8;
    static wovenhat_tcpd_program_end: u8;
}
#[derive(Clone, Copy, Debug)]
pub struct UserImage {
    pub entry: u64,
    pub stack_top: u64,
    pub image_size: u64,
    pub load_segments: usize,
}

impl UserImage {
    pub fn is_valid(self) -> bool {
        self.entry >= USER_REGION_START
            && self.stack_top != 0
            && self.stack_top.is_multiple_of(16)
            && self.image_size != 0
            && self.load_segments != 0
    }
}

#[derive(Clone, Copy, Debug)]
pub struct UserStack {
    pub guard_base: u64,
    pub base: u64,
    pub top: u64,
    pub size: usize,
}

impl UserStack {
    pub const GUARD_SIZE: usize = 4096;
    /// The desktop and system applications keep large render/input frames
    /// outside this stack. Sixteen pages retain the guard page while giving
    /// codec, browser, and compositor call paths room for bounded nested work.
    pub const SIZE: usize = 4096 * 16;

    pub fn new(base: u64) -> Self {
        Self {
            guard_base: base - Self::GUARD_SIZE as u64,
            base,
            top: base + Self::SIZE as u64,
            size: Self::SIZE,
        }
    }

    pub fn is_aligned(self) -> bool {
        self.guard_base.is_multiple_of(4096)
            && self.base == self.guard_base + Self::GUARD_SIZE as u64
            && self.base.is_multiple_of(16)
            && self.top.is_multiple_of(16)
    }
}

/// Maximum number of argv strings placed on the initial user stack.
pub const MAX_ARGV: usize = 16;
/// Maximum total bytes for all argv string data (including NULs).
pub const MAX_ARGV_BYTES: usize = 1024;
/// Maximum number of environment strings placed on an initial user stack.
pub const MAX_ENV: usize = 8;

/// Minimal crt0 contract expected by the kernel stack layout:
///
/// ```asm
/// _start:
///     mov rdi, [rsp]       ; argc
///     lea rsi, [rsp+8]     ; argv
///     call main
///     mov eax, 3           ; exit
///     mov rdi, rax
///     int 0x80
/// ```
///
/// Build a System V-style initial stack for a new user process.
///
/// Layout (high → low addresses):
/// ```text
///   [ string area: argv[0]\0 argv[1]\0 ... ]
///   [ padding to 16-byte alignment ]
///   NULL          (envp terminator — empty environment for now)
///   NULL          (argv terminator)
///   argv[n-1]
///   ...
///   argv[0]
///   argc
///   ← rsp (16-byte aligned)
/// ```
///
/// On entry the process may read argc from `[rsp]` and argv from `[rsp+8]`.
/// `envp` starts after the argv NULL. Registers are not set.
///
/// Returns the new stack pointer (value to place in RSP), or `None` on failure.
pub fn setup_argv_stack(
    address_space: paging::AddressSpace,
    stack: UserStack,
    args: &[&str],
) -> Option<u64> {
    setup_argv_env_stack(address_space, stack, args, &[])
}

/// Build a System V-style initial stack with bounded argv and envp vectors.
///
/// This is a loader primitive only. Existing process and syscall entry points
/// continue to call [`setup_argv_stack`] and therefore receive an empty envp.
/// Callers that opt into `env` must supply complete `KEY=VALUE` strings; this
/// routine neither inherits the parent's environment nor interprets names.
pub fn setup_argv_env_stack(
    address_space: paging::AddressSpace,
    stack: UserStack,
    args: &[&str],
    env: &[&str],
) -> Option<u64> {
    if args.len() > MAX_ARGV || env.len() > MAX_ENV {
        return None;
    }
    let mut string_bytes = 0usize;
    for arg in args.iter().chain(env.iter()) {
        if !arg.is_ascii() || arg.as_bytes().contains(&0) {
            return None;
        }
        string_bytes = string_bytes.checked_add(arg.len().checked_add(1)?)?;
    }
    if string_bytes > MAX_ARGV_BYTES {
        return None;
    }

    let strings_start = stack.top.checked_sub(string_bytes as u64)?;
    if strings_start < stack.base {
        return None;
    }
    let random_start = strings_start.checked_sub(16)?;
    if random_start < stack.base {
        return None;
    }
    let random_a = crate::entropy::random_u64().to_le_bytes();
    let random_b = crate::entropy::random_u64().to_le_bytes();
    paging::write_user_bytes(address_space, random_start, &random_a).ok()?;
    paging::write_user_bytes(address_space, random_start + 8, &random_b).ok()?;

    let mut cursor = strings_start;
    let mut pointers = [0u64; MAX_ARGV + MAX_ENV];
    for (index, arg) in args.iter().chain(env.iter()).enumerate() {
        pointers[index] = cursor;
        let mut buf = [0u8; 256];
        if arg.len() >= buf.len() {
            return None;
        }
        buf[..arg.len()].copy_from_slice(arg.as_bytes());
        paging::write_user_bytes(address_space, cursor, &buf[..arg.len() + 1]).ok()?;
        cursor = cursor.checked_add(arg.len() as u64 + 1)?;
    }

    // argc + argv... + NULL + envp NULL + a bounded aux-vector.  The
    // bootstrap runtime consumes only these stable process facts; keeping the
    // vector explicit avoids pretending this is a complete Linux ABI.
    let argc = args.len() as u64;
    const AT_NULL: u64 = 0;
    const AT_PAGESZ: u64 = 6;
    const AT_UID: u64 = 11;
    const AT_GID: u64 = 12;
    const AT_RANDOM: u64 = 25;
    let auxv = [
        AT_PAGESZ,
        4096,
        AT_UID,
        1000,
        AT_GID,
        1000,
        AT_RANDOM,
        random_start,
        AT_NULL,
        0,
    ];
    let pointer_words = 1 + args.len() + 1 + env.len() + 1 + auxv.len();
    let pointer_bytes = pointer_words * 8;
    let mut rsp = strings_start.checked_sub(pointer_bytes as u64)?;
    rsp &= !0xfu64;
    if rsp < stack.base {
        return None;
    }

    paging::write_user_bytes(address_space, rsp, &argc.to_le_bytes()).ok()?;
    for (i, pointer) in pointers.iter().enumerate().take(args.len()) {
        let addr = rsp + 8 + (i as u64) * 8;
        paging::write_user_bytes(address_space, addr, &pointer.to_le_bytes()).ok()?;
    }
    let argv_null = rsp + 8 + (args.len() as u64) * 8;
    paging::write_user_bytes(address_space, argv_null, &0u64.to_le_bytes()).ok()?;
    let envp = argv_null + 8;
    for (index, pointer) in pointers.iter().skip(args.len()).take(env.len()).enumerate() {
        let addr = envp + (index as u64) * 8;
        paging::write_user_bytes(address_space, addr, &pointer.to_le_bytes()).ok()?;
    }
    let envp_null = envp + (env.len() as u64) * 8;
    paging::write_user_bytes(address_space, envp_null, &0u64.to_le_bytes()).ok()?;
    for (index, value) in auxv.iter().enumerate() {
        let address = envp_null + 8 + (index as u64) * 8;
        paging::write_user_bytes(address_space, address, &value.to_le_bytes()).ok()?;
    }

    Some(rsp)
}

const USER_MMAP_START: u64 = USER_REGION_START + 0x0e_0000;
const USER_MMAP_STRIDE: u64 = 0x10_000;
pub(crate) const USER_MMAP_MAX_SIZE: usize = USER_MMAP_STRIDE as usize;
const USER_MMAP_ARENA_SIZE: u64 = MAX_ANONYMOUS_MAPPINGS as u64 * USER_MMAP_STRIDE;

/// The dynamic-TLS arena starts at `DYNAMIC_TLS_START` and uses one 64 KiB
/// cell per `(task slot, module slot)`, plus the mmap ASLR displacement. Keep
/// the large-asset window strictly above its largest possible address; both
/// may be live in the same process (a GUI app can load the font and adopt a
/// runtime TLS module).
const DYNAMIC_TLS_ARENA_SIZE: u64 = (crate::config::MAX_TASKS as u64 * MAX_DYNAMIC_MODULES as u64)
    * USER_MMAP_STRIDE
    + ASLR_MMAP_SPAN;
/// A single read-only window for staged assets that are larger than one mmap
/// slot (the bundled NotoSans TTF is 621,572 bytes). It sits above both the
/// stack ceiling and the whole dynamic-TLS arena, so no ASLR draw or runtime
/// TLS module can overlap it.
const USER_LARGE_MAP_START: u64 = DYNAMIC_TLS_START + DYNAMIC_TLS_ARENA_SIZE;
/// Hard bound on the one large mapping a process may install. Chosen to cover
/// the staged font with headroom while keeping the copy and teardown bounded.
pub const LARGE_MAP_MAX_SIZE: usize = 1024 * 1024;
const _: () = assert!(USER_LARGE_MAP_START > DYNAMIC_TLS_START);
const _: () = assert!(
    DYNAMIC_TLS_START
        + ASLR_MMAP_SPAN
        + (crate::config::MAX_TASKS as u64 * MAX_DYNAMIC_MODULES as u64) * USER_MMAP_STRIDE
        <= USER_LARGE_MAP_START
);
const _: () =
    assert!(USER_LARGE_MAP_START + LARGE_MAP_MAX_SIZE as u64 <= USER_REGION_START + 0x4000_0000);

/// Keep the mmap arena, optional TLS reservation, guard page and stack
/// disjoint. Independent ASLR draws must not be allowed to overlap.
fn plan_stack_base(requested: u64, mmap_base: u64, tls_size: u64) -> Option<u64> {
    if !requested.is_multiple_of(ASLR_PAGE)
        || !mmap_base.is_multiple_of(ASLR_PAGE)
        || !tls_size.is_multiple_of(ASLR_PAGE)
    {
        return None;
    }
    let mmap_end = mmap_base.checked_add(USER_MMAP_ARENA_SIZE)?;
    let floor = mmap_end
        .checked_add(tls_size)?
        .checked_add(UserStack::GUARD_SIZE as u64)?;
    let stack_base = requested.max(floor);
    let stack_top = stack_base.checked_add(UserStack::SIZE as u64)?;
    (stack_top <= USER_REGION_START + 0x1000_0000).then_some(stack_base)
}

const USER_MMAP_PAGES: usize = USER_MMAP_MAX_SIZE / 4096;
const _: () = assert!(
    USER_MMAP_START + MAX_ANONYMOUS_MAPPINGS as u64 * USER_MMAP_STRIDE
        <= USER_REGION_START + USER_STACK_OFFSET - 4096
);

fn share_mapping_swap_slots(mapping: AnonymousMapping) -> bool {
    for (index, slot) in mapping.swap_slots.iter().flatten().copied().enumerate() {
        if crate::swap::share_page(slot) {
            continue;
        }
        for prior in mapping.swap_slots.iter().flatten().take(index).copied() {
            let _ = crate::swap::release_page(prior);
        }
        return false;
    }
    true
}

fn release_mapping_swap_slots(mapping: AnonymousMapping) {
    for slot in mapping.swap_slots.iter().flatten().copied() {
        let _ = crate::swap::release_page(slot);
    }
}
static MAPPING_LIFETIMES: crate::vm_generation::Issuer = crate::vm_generation::Issuer::new();

#[derive(Clone, Copy)]
pub struct AnonymousMapping {
    lifetime: core::num::NonZeroU64,
    pub address: u64,
    pub size: usize,
    pub writable: bool,
    lazy: Option<LazyFile>,
    resident: u16,
    dirty: u16,
    swap_slots: [Option<crate::swap::Handle>; USER_MMAP_PAGES],
}

impl AnonymousMapping {
    /// Lifetime lineage plus immutable file binding; owner/root are checked
    /// by the caller. This tag does not reserve or pin an active mapping.
    pub(crate) fn same_file_binding(&self, other: &Self) -> bool {
        self.lazy.is_some()
            && self.lifetime == other.lifetime
            && self.address == other.address
            && self.size == other.size
            && self.writable == other.writable
            && self.lazy == other.lazy
    }
    fn file_page_index(&self, address: u64, write: bool) -> Option<usize> {
        self.lazy?;
        if write && !self.writable {
            return None;
        }
        let offset = address.checked_sub(self.address)?;
        if offset >= self.size as u64 {
            return None;
        }
        let index = (offset / 4096) as usize;
        (index < USER_MMAP_PAGES).then_some(index)
    }
    pub(crate) fn file_page_resident(&self, address: u64, write: bool) -> bool {
        self.file_page_index(address, write)
            .is_some_and(|index| self.resident & (1 << index) != 0)
    }
    /// Publish only the completed page. Never overwrite another page's newer
    /// metadata with an admission-time snapshot. Caller holds PROCESS_TABLE.
    pub(crate) fn publish_file_page(&mut self, before: Self, after: Self, address: u64) -> bool {
        if !self.same_file_binding(&before) || !after.same_file_binding(&before) {
            return false;
        }
        let Some(index) = before.file_page_index(address, false) else {
            return false;
        };
        let bit = 1 << index;
        if (self.resident ^ before.resident) & bit != 0
            || (self.dirty ^ before.dirty) & bit != 0
            || self.swap_slots[index] != before.swap_slots[index]
        {
            return false;
        }
        self.resident = (self.resident & !bit) | (after.resident & bit);
        self.dirty = (self.dirty & !bit) | (after.dirty & bit);
        self.swap_slots[index] = after.swap_slots[index];
        true
    }
}

#[cfg(feature = "wovenweb-vm-test")]
impl AnonymousMapping {
    pub(crate) fn lifetime_id(&self) -> u64 {
        self.lifetime.get()
    }
    pub(crate) fn file_resident_pages(&self) -> u32 {
        if self.lazy.is_some() {
            self.resident.count_ones()
        } else {
            0
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct LazyFile {
    shared: bool,
    file: crate::vfs::OpenFileId,
    generation: u64,
    offset: usize,
    length: usize,
}
#[cfg(feature = "wovenweb-vm-test")]
pub(crate) fn file_page_delta_self_test(mapping: AnonymousMapping) -> bool {
    if mapping.lazy.is_none() || mapping.size < 8192 {
        return false;
    }
    let mut before = mapping;
    before.resident = 0;
    before.dirty = 0;
    before.swap_slots = [None; USER_MMAP_PAGES];
    let mut after = before;
    after.resident = 1;
    after.dirty = 1;
    let mut canonical = before;
    canonical.resident = 2;
    canonical.dirty = 2;
    if !canonical.publish_file_page(before, after, before.address)
        || canonical.resident != 3
        || canonical.dirty != 3
    {
        return false;
    }
    let unchanged = canonical;
    if canonical.publish_file_page(before, after, before.address)
        || canonical.resident != unchanged.resident
        || canonical.dirty != unchanged.dirty
    {
        return false;
    }
    let mut wrong = before;
    let Some(backing) = wrong.lazy.as_mut() else {
        return false;
    };
    let Some(offset) = backing.offset.checked_add(4096) else {
        return false;
    };
    backing.offset = offset;
    if canonical.publish_file_page(wrong, after, before.address)
        || canonical.resident != 3
        || canonical.dirty != 3
    {
        return false;
    }
    !canonical.file_page_resident(u64::MAX, false)
        && !canonical.file_page_resident(before.address.wrapping_sub(1), false)
        && (mapping.writable || !canonical.file_page_resident(before.address, true))
}

#[derive(Clone, Copy)]
struct UserMapping {
    // Image windows are page-aligned and bounded by the loader. Store page
    // offsets/counts instead of repeating full 64-bit addresses in every copy
    // of process metadata (notably the unoptimized fork syscall path).
    start_page: u32,
    page_count: u16,
    writable: bool,
    executable: bool,
}

impl UserMapping {
    const EMPTY: Self = Self {
        start_page: 0,
        page_count: 0,
        writable: false,
        executable: false,
    };

    fn new(start: u64, size: usize, writable: bool, executable: bool) -> Option<Self> {
        if !start.is_multiple_of(4096) || size == 0 || !size.is_multiple_of(4096) {
            return None;
        }
        Some(Self {
            start_page: u32::try_from(start.checked_sub(USER_REGION_START)? / 4096).ok()?,
            page_count: u16::try_from(size / 4096).ok()?,
            writable,
            executable,
        })
    }

    fn start(self) -> u64 {
        USER_REGION_START + u64::from(self.start_page) * 4096
    }
    fn size(self) -> usize {
        usize::from(self.page_count) * 4096
    }
}

const _: () = assert!(core::mem::size_of::<UserMapping>() == 8);

#[derive(Clone, Copy)]
struct InitialTls {
    start: u64,
    layout: tls_layout::Layout,
    template: Option<(u64, usize)>,
    template_size: usize,
    module_tpoff: [i64; crate::elf::MAX_SCOPE_IMAGES],
    module_valid: [bool; crate::elf::MAX_SCOPE_IMAGES],
}

#[derive(Clone, Copy)]
pub(crate) struct LazyBinding {
    pub(crate) slot: u64,
    pub(crate) target: u64,
}

impl LazyBinding {
    pub(crate) const EMPTY: Self = Self { slot: 0, target: 0 };
}

impl InitialTls {
    fn range(self) -> (u64, usize) {
        (self.start, self.layout.mapping_size)
    }

    fn address(self, module: u64, offset: u64, tls_base: u64) -> Option<u64> {
        let index = usize::try_from(module.checked_sub(1)?).ok()?;
        if !self.module_valid.get(index).copied().unwrap_or(false) {
            return None;
        }
        let address = tls_base
            .checked_add_signed(self.module_tpoff[index])?
            .checked_add(offset)?;
        (address >= self.start
            && address.checked_add(1)? <= self.start + self.layout.mapping_size as u64)
            .then_some(address)
    }
}

#[derive(Clone, Copy)]
pub struct DynamicModule {
    pub generation: u32,
    pub live: bool,
    pub references: u16,
    pub mapping_start: u64,
    pub mapping_size: usize,
    // Static TLS descriptors borrow bytes from InitialTls's owned allocation.
    pub owns_mapping: bool,
    pub runtime_image: bool,
    pub image_mapping_start: u64,
    pub image_mapping_size: usize,
}

impl DynamicModule {
    pub const EMPTY: Self = Self {
        generation: 1,
        live: false,
        references: 0,
        mapping_start: 0,
        mapping_size: 0,
        owns_mapping: false,
        runtime_image: false,
        image_mapping_start: 0,
        image_mapping_size: 0,
    };
}

#[derive(Clone, Copy)]
struct RuntimeLifecycle {
    root: u64,
    module: usize,
    generation: u32,
    init: [u64; MAX_RUNTIME_LIFECYCLE_FUNCTIONS],
    init_count: u8,
    init_cursor: u8,
    initialized: bool,
    fini: [u64; MAX_RUNTIME_LIFECYCLE_FUNCTIONS],
    fini_count: u8,
    fini_cursor: u8,
}

impl RuntimeLifecycle {
    const EMPTY: Self = Self {
        root: 0,
        module: 0,
        generation: 0,
        init: [0; MAX_RUNTIME_LIFECYCLE_FUNCTIONS],
        init_count: 0,
        init_cursor: 0,
        initialized: false,
        fini: [0; MAX_RUNTIME_LIFECYCLE_FUNCTIONS],
        fini_count: 0,
        fini_cursor: 0,
    };
}

static RUNTIME_LIFECYCLES: spin::Mutex<[RuntimeLifecycle; MAX_RUNTIME_LIFECYCLES]> =
    spin::Mutex::new([RuntimeLifecycle::EMPTY; MAX_RUNTIME_LIFECYCLES]);

#[derive(Clone, Copy)]
pub struct RuntimeSymbol {
    pub module: usize,
    pub generation: u32,
    pub name_len: u8,
    pub name: [u8; MAX_RUNTIME_SYMBOL_NAME],
    pub address: u64,
}

/// The dedicated read-only large-asset window installed in an address space.
#[derive(Clone, Copy)]
pub struct LargeFileMapping {
    pub address: u64,
    pub size: usize,
}

#[derive(Clone, Copy)]
pub struct AddressSpace {
    paging: paging::AddressSpace,
    pub(crate) stack_base: u64,
    mmap_base: u64,
    mappings: [UserMapping; MAX_IMAGE_MAPPINGS],
    mapping_count: usize,
    relro: Option<(u64, usize)>,
    library_relro: [Option<(u64, usize)>; crate::elf::MAX_NEEDED_LIBRARIES],
    tls: Option<InitialTls>,
    dynamic_modules: [DynamicModule; MAX_DYNAMIC_MODULES],
    runtime_symbols: [Option<RuntimeSymbol>; MAX_RUNTIME_SYMBOLS],
    pub(crate) destructors:
        [u64; crate::elf::MAX_SCOPE_IMAGES * crate::elf::MAX_LIFECYCLE_FUNCTIONS],
    pub(crate) destructor_count: usize,
    pub(crate) destructor_pending: bool,
    pub(crate) lifecycle_trampoline: u64,
    pub(crate) lazy_bindings: [LazyBinding; MAX_LAZY_BINDINGS],
    pub(crate) lazy_binding_count: usize,
    large_mapping: Option<LargeFileMapping>,
}

impl AddressSpace {
    pub fn mmap_base(self) -> u64 {
        self.mmap_base
    }
    pub fn large_mapping(self) -> Option<LargeFileMapping> {
        self.large_mapping
    }
    pub fn set_large_mapping(&mut self, mapping: Option<LargeFileMapping>) {
        self.large_mapping = mapping;
    }
    pub fn dynamic_tls_module_range(self, module: u64, _tls_base: u64) -> Option<(u64, usize)> {
        let index = usize::try_from(module.checked_sub(1)?).ok()?;
        let descriptor = self.dynamic_modules.get(index)?;
        (descriptor.live && descriptor.references != 0)
            .then_some((descriptor.mapping_start, descriptor.mapping_size))
    }

    pub fn dynamic_module_live(self, index: usize, generation: u32) -> bool {
        self.dynamic_modules.get(index).is_some_and(|descriptor| {
            descriptor.live && descriptor.generation == generation && descriptor.references != 0
        })
    }

    pub fn dynamic_module_next_generation(self, index: usize) -> Option<u32> {
        let descriptor = self.dynamic_modules.get(index)?;
        (!descriptor.live && descriptor.generation != 0).then_some(descriptor.generation)
    }

    pub fn dynamic_module_final_reference(self, index: usize, generation: u32) -> bool {
        self.dynamic_modules.get(index).is_some_and(|descriptor| {
            descriptor.live && descriptor.generation == generation && descriptor.references == 1
        })
    }

    pub fn dynamic_module_mapping(self, index: usize, generation: u32) -> Option<(u64, usize)> {
        let descriptor = self.dynamic_modules.get(index)?;
        (descriptor.live && descriptor.generation == generation && descriptor.references != 0)
            .then_some((descriptor.mapping_start, descriptor.mapping_size))
    }

    pub fn publish_dynamic_module(
        &mut self,
        index: usize,
        mapping_start: u64,
        mapping_size: usize,
    ) -> Option<u32> {
        let descriptor = self.dynamic_modules.get_mut(index)?;
        if descriptor.live || mapping_size == 0 {
            return None;
        }
        descriptor.live = true;
        descriptor.references = 1;
        descriptor.mapping_start = mapping_start;
        descriptor.mapping_size = mapping_size;
        descriptor.owns_mapping = true;
        descriptor.runtime_image = true;
        descriptor.image_mapping_start = mapping_start;
        descriptor.image_mapping_size = mapping_size;
        Some(descriptor.generation)
    }

    pub fn publish_runtime_lifecycle(
        &mut self,
        index: usize,
        generation: u32,
        init: &[u64],
        fini: &[u64],
    ) -> bool {
        if init.len() > MAX_RUNTIME_LIFECYCLE_FUNCTIONS
            || fini.len() > MAX_RUNTIME_LIFECYCLE_FUNCTIONS
        {
            return false;
        }
        let Some(descriptor) = self.dynamic_modules.get(index) else {
            return false;
        };
        if !descriptor.live || descriptor.generation != generation || !descriptor.runtime_image {
            return false;
        }
        let root = self.root_address();
        let mut lifecycles = RUNTIME_LIFECYCLES.lock();
        if lifecycles.iter().any(|lifecycle| {
            lifecycle.root == root
                && lifecycle.module == index
                && lifecycle.generation == generation
        }) {
            return false;
        }
        let Some(lifecycle) = lifecycles.iter_mut().find(|lifecycle| lifecycle.root == 0) else {
            return false;
        };
        lifecycle.root = root;
        lifecycle.module = index;
        lifecycle.generation = generation;
        lifecycle.init[..init.len()].copy_from_slice(init);
        lifecycle.init_count = init.len() as u8;
        lifecycle.initialized = init.is_empty();
        lifecycle.fini[..fini.len()].copy_from_slice(fini);
        lifecycle.fini_count = fini.len() as u8;
        true
    }

    pub fn next_runtime_lifecycle(
        &mut self,
        index: usize,
        generation: u32,
        fini: bool,
    ) -> Option<u64> {
        let descriptor = self.dynamic_modules.get(index)?;
        if !descriptor.live || descriptor.generation != generation || !descriptor.runtime_image {
            return None;
        }
        let root = self.root_address();
        let mut lifecycles = RUNTIME_LIFECYCLES.lock();
        let lifecycle = lifecycles.iter_mut().find(|lifecycle| {
            lifecycle.root == root
                && lifecycle.module == index
                && lifecycle.generation == generation
        })?;
        if fini {
            if !lifecycle.initialized || descriptor.references != 1 {
                return None;
            }
            if lifecycle.fini_cursor == lifecycle.fini_count {
                return Some(0);
            }
            let callback = lifecycle.fini[lifecycle.fini_cursor as usize];
            lifecycle.fini_cursor += 1;
            Some(callback)
        } else {
            if lifecycle.initialized || lifecycle.fini_cursor != 0 {
                return None;
            }
            if lifecycle.init_cursor == lifecycle.init_count {
                lifecycle.initialized = true;
                return Some(0);
            }
            let callback = lifecycle.init[lifecycle.init_cursor as usize];
            lifecycle.init_cursor += 1;
            Some(callback)
        }
    }

    pub fn runtime_lifecycle_release_ready(self, index: usize, generation: u32) -> bool {
        let Some(descriptor) = self.dynamic_modules.get(index) else {
            return false;
        };
        if !descriptor.live || descriptor.generation != generation || !descriptor.runtime_image {
            return false;
        }
        let root = self.root_address();
        let lifecycles = RUNTIME_LIFECYCLES.lock();
        lifecycles
            .iter()
            .find(|lifecycle| {
                lifecycle.root == root
                    && lifecycle.module == index
                    && lifecycle.generation == generation
            })
            .is_some_and(|lifecycle| {
                lifecycle.init_cursor == 0
                    || (lifecycle.initialized && lifecycle.fini_cursor == lifecycle.fini_count)
            })
    }

    pub fn publish_dynamic_tls_module(
        &mut self,
        index: usize,
        mapping_start: u64,
        mapping_size: usize,
    ) -> Option<u32> {
        let generation = self.publish_dynamic_module(index, mapping_start, mapping_size)?;
        self.dynamic_modules[index].runtime_image = false;
        Some(generation)
    }

    pub fn dynamic_module_is_runtime_image(self, index: usize, generation: u32) -> bool {
        self.dynamic_modules.get(index).is_some_and(|descriptor| {
            descriptor.live && descriptor.generation == generation && descriptor.runtime_image
        })
    }

    pub fn dynamic_module_image_mapping(
        self,
        index: usize,
        generation: u32,
    ) -> Option<(u64, usize)> {
        let descriptor = self.dynamic_modules.get(index)?;
        (descriptor.live
            && descriptor.generation == generation
            && descriptor.runtime_image
            && descriptor.image_mapping_size != 0)
            .then_some((
                descriptor.image_mapping_start,
                descriptor.image_mapping_size,
            ))
    }

    pub fn attach_runtime_tls_mapping(
        &mut self,
        index: usize,
        generation: u32,
        mapping_start: u64,
        mapping_size: usize,
    ) -> bool {
        let Some(descriptor) = self.dynamic_modules.get_mut(index) else {
            return false;
        };
        if !descriptor.live
            || descriptor.generation != generation
            || !descriptor.runtime_image
            || mapping_size == 0
        {
            return false;
        }
        descriptor.mapping_start = mapping_start;
        descriptor.mapping_size = mapping_size;
        true
    }

    pub fn publish_runtime_symbols(
        &mut self,
        module: usize,
        generation: u32,
        symbols: &[RuntimeSymbol],
    ) -> bool {
        if !self.can_publish_runtime_symbols(symbols) {
            return false;
        }
        for symbol in symbols {
            let Some(slot) = self
                .runtime_symbols
                .iter_mut()
                .find(|entry| entry.is_none())
            else {
                return false;
            };
            let mut published = *symbol;
            published.module = module;
            published.generation = generation;
            *slot = Some(published);
        }
        true
    }

    pub fn can_publish_runtime_symbols(self, symbols: &[RuntimeSymbol]) -> bool {
        symbols.len()
            <= self
                .runtime_symbols
                .iter()
                .filter(|entry| entry.is_none())
                .count()
            && symbols.iter().enumerate().all(|(index, symbol)| {
                let name = &symbol.name[..symbol.name_len as usize];
                !name.is_empty()
                    && !symbols[..index]
                        .iter()
                        .any(|prior| prior.name[..prior.name_len as usize] == *name)
                    && !self
                        .runtime_symbols
                        .iter()
                        .flatten()
                        .any(|published| published.name[..published.name_len as usize] == *name)
            })
    }

    pub fn lookup_runtime_symbol(self, name: &[u8]) -> Option<u64> {
        self.runtime_symbols.iter().flatten().find_map(|symbol| {
            let live = self.dynamic_module_live(symbol.module, symbol.generation);
            (live && symbol.name[..symbol.name_len as usize] == *name).then_some(symbol.address)
        })
    }

    pub fn remove_runtime_symbols(&mut self, module: usize, generation: u32) {
        for symbol in &mut self.runtime_symbols {
            if symbol
                .is_some_and(|symbol| symbol.module == module && symbol.generation == generation)
            {
                *symbol = None;
            }
        }
    }

    pub fn retain_dynamic_module(&mut self, index: usize, generation: u32) -> bool {
        let Some(descriptor) = self.dynamic_modules.get_mut(index) else {
            return false;
        };
        if !descriptor.live || descriptor.generation != generation {
            return false;
        }
        let Some(references) = descriptor.references.checked_add(1) else {
            return false;
        };
        descriptor.references = references;
        true
    }

    pub fn release_dynamic_module(&mut self, index: usize, generation: u32) -> Option<bool> {
        let root = self.root_address();
        let descriptor = self.dynamic_modules.get_mut(index)?;
        if !descriptor.live || descriptor.generation != generation || descriptor.references == 0 {
            return None;
        }
        descriptor.references -= 1;
        if descriptor.references != 0 {
            return Some(false);
        }
        let runtime_image = descriptor.runtime_image;
        descriptor.live = false;
        descriptor.mapping_start = 0;
        descriptor.mapping_size = 0;
        descriptor.owns_mapping = false;
        descriptor.runtime_image = false;
        descriptor.image_mapping_start = 0;
        descriptor.image_mapping_size = 0;
        descriptor.generation = descriptor.generation.saturating_add(1).max(1);
        if runtime_image {
            let mut lifecycles = RUNTIME_LIFECYCLES.lock();
            if let Some(lifecycle) = lifecycles.iter_mut().find(|lifecycle| {
                lifecycle.root == root
                    && lifecycle.module == index
                    && lifecycle.generation == generation
            }) {
                *lifecycle = RuntimeLifecycle::EMPTY;
            }
        }
        Some(true)
    }

    pub fn paging(self) -> paging::AddressSpace {
        self.paging
    }

    pub fn root_address(self) -> u64 {
        self.paging.root_address()
    }

    /// Return whether `address` belongs to an executable image segment.
    ///
    /// Thread entry points are accepted only inside an already loaded RX
    /// segment.  The check is deliberately against the loader's immutable
    /// segment table rather than merely checking that the page is mapped.
    pub fn contains_executable(self, address: u64) -> bool {
        self.mappings[..self.mapping_count].iter().any(|mapping| {
            mapping.executable
                && address >= mapping.start()
                && address < mapping.start().saturating_add(mapping.size() as u64)
        })
    }

    /// Return the static initial-exec TLS image range, if this image has one.
    pub fn tls_range(self) -> Option<(u64, usize)> {
        self.tls.map(InitialTls::range)
    }

    /// Return the virtual bytes reserved by this process image and its
    /// bounded anonymous mappings. This is diagnostic accounting, not a
    /// physical-resident or shared-page measurement.
    pub fn mapped_bytes(
        self,
        anonymous: &[Option<AnonymousMapping>; MAX_ANONYMOUS_MAPPINGS],
    ) -> usize {
        let image_bytes = self.mappings[..self.mapping_count]
            .iter()
            .map(|mapping| mapping.size())
            .fold(0usize, usize::saturating_add);
        let stack_bytes = UserStack::SIZE;
        let tls_bytes = self.tls.map_or(0, |tls| tls.layout.mapping_size);
        let anonymous_bytes = anonymous
            .iter()
            .flatten()
            .map(|mapping| mapping.size)
            .fold(0usize, usize::saturating_add);
        let large_bytes = self.large_mapping.map_or(0, |mapping| mapping.size);
        image_bytes
            .saturating_add(stack_bytes)
            .saturating_add(tls_bytes)
            .saturating_add(anonymous_bytes)
            .saturating_add(large_bytes)
    }

    pub fn dynamic_tls_address(self, module: u64, offset: u64, tls_base: u64) -> Option<u64> {
        self.tls?.address(module, offset, tls_base)
    }

    /// Returns whether `address` falls in a logically writable mapping
    /// (ELF segment, user stack, or anonymous region tracked by the process).
    pub fn is_logically_writable(
        self,
        address: u64,
        anonymous: &[Option<AnonymousMapping>; MAX_ANONYMOUS_MAPPINGS],
    ) -> bool {
        if address >= self.stack_base && address < self.stack_base + UserStack::SIZE as u64 {
            return true;
        }
        for mapping in &self.mappings[..self.mapping_count] {
            if mapping.writable
                && address >= mapping.start()
                && address < mapping.start() + mapping.size() as u64
            {
                if self
                    .relro
                    .into_iter()
                    .chain(self.library_relro.into_iter().flatten())
                    .any(|(start, size)| address >= start && address < start + size as u64)
                {
                    return false;
                }
                return true;
            }
        }
        if self.tls.is_some_and(|tls| {
            address >= tls.start && address < tls.start + tls.layout.mapping_size as u64
        }) {
            return true;
        }
        for mapping in anonymous.iter().flatten() {
            if mapping.writable
                && address >= mapping.address
                && address < mapping.address + mapping.size as u64
            {
                return true;
            }
        }
        self.dynamic_modules.iter().any(|module| {
            module.live
                && module.owns_mapping
                && address >= module.mapping_start
                && address - module.mapping_start < module.mapping_size as u64
        })
    }
}

pub fn map_dynamic_anonymous(
    address_space: paging::AddressSpace,
    mmap_base: u64,
    module: usize,
    task_slot: usize,
    size: usize,
) -> Option<AnonymousMapping> {
    if module >= MAX_DYNAMIC_MODULES
        || task_slot >= crate::config::MAX_TASKS
        || size == 0
        || size > USER_MMAP_MAX_SIZE
        || !size.is_multiple_of(4096)
    {
        return None;
    }
    let displacement = mmap_base.checked_sub(USER_MMAP_START)?;
    let address = DYNAMIC_TLS_START.checked_add(displacement)?.checked_add(
        (task_slot as u64)
            .checked_mul(MAX_DYNAMIC_MODULES as u64)?
            .checked_add(module as u64)?
            .checked_mul(USER_MMAP_STRIDE)?,
    )?;
    // Fail closed instead of mapping over an existing range (for example a
    // large read-only asset window) if the layout invariant is ever broken.
    if !paging::user_range_is_unmapped_in(address_space, address, size) {
        return None;
    }
    // Issue the lifetime lineage before any page/backing side effects.
    let lifetime = MAPPING_LIFETIMES.issue()?;
    paging::map_user_range_in(address_space, address, size, true, false).ok()?;
    if paging::zero_user_range_in(address_space, address, size).is_err() {
        let _ = paging::unmap_user_range_in(address_space, address, size);
        return None;
    }
    Some(AnonymousMapping {
        lifetime,
        address,
        size,
        writable: true,
        lazy: None,
        resident: 0,
        dirty: 0,
        swap_slots: [None; USER_MMAP_PAGES],
    })
}

pub fn unmap_dynamic_anonymous(
    address_space: paging::AddressSpace,
    mapping: AnonymousMapping,
) -> bool {
    paging::unmap_user_range_in(address_space, mapping.address, mapping.size).is_ok()
}

pub fn dynamic_mapping_descriptor(address: u64, size: usize) -> Option<AnonymousMapping> {
    if size == 0 || size > USER_MMAP_MAX_SIZE || !size.is_multiple_of(4096) {
        return None;
    }
    Some(AnonymousMapping {
        lifetime: MAPPING_LIFETIMES.issue()?,
        address,
        size,
        writable: true,
        lazy: None,
        resident: 0,
        dirty: 0,
        swap_slots: [None; USER_MMAP_PAGES],
    })
}

#[derive(Clone, Copy)]
pub struct UserProgram {
    pub image: UserImage,
    pub initial_entry: u64,
    pub stack: UserStack,
    pub address_space: AddressSpace,
    pub tls_base: u64,
}

pub fn elf_loader_self_test() -> bool {
    const PROGRAM_HEADER_OFFSET: usize = 64;
    const PROGRAM_HEADER_SIZE: usize = 56;
    const PT_DYNAMIC: u32 = 2;
    const PT_INTERP: u32 = 3;
    const PT_TLS: u32 = 7;
    const PT_GNU_RELRO: u32 = 0x6474_e552;

    // SAFETY: `wovenhat_*_start`/`_end` are linker symbols bounding an
    // immutable byte blob embedded in the kernel image (`end >= start`),
    // so the slice covers exactly that in-image region and lives for `'static`.
    let stub = unsafe {
        let start = &wovenhat_user_program_start as *const u8;
        let end = &wovenhat_user_program_end as *const u8;
        core::slice::from_raw_parts(start, end.offset_from(start) as usize)
    };
    let Some(valid) = build_stub_elf(stub) else {
        return false;
    };
    let Ok(image) = crate::elf::parse(&valid) else {
        return false;
    };
    let valid_segment = image.segment_count() == 1
        && image.entry == USER_REGION_START
        && image
            .segments()
            .next()
            .is_some_and(|segment| segment.memory_size == USER_CODE_SIZE && segment.executable);

    let mut bad_magic = valid.clone();
    bad_magic[0] = 0;
    let mut writable_executable = valid;
    writable_executable[68] = 7;

    let unsupported_program_header_rejected =
        [PT_INTERP, PT_DYNAMIC].into_iter().all(|program_type| {
            let Some(mut elf) = build_stub_elf(stub) else {
                return false;
            };
            let second_header = PROGRAM_HEADER_OFFSET + PROGRAM_HEADER_SIZE;
            if write_u16(&mut elf, 56, 2).is_none()
                || write_u32(&mut elf, second_header, program_type).is_none()
            {
                return false;
            }
            match crate::elf::parse(&elf) {
                Err(crate::elf::Error::Unsupported) if program_type == PT_INTERP => true,
                Err(crate::elf::Error::Unsupported | crate::elf::Error::InvalidSegment)
                    if program_type == PT_DYNAMIC =>
                {
                    true
                }
                _ => false,
            }
        });

    let invalid_tls_rejected = build_stub_elf(stub).is_some_and(|mut elf| {
        let second_header = PROGRAM_HEADER_OFFSET + PROGRAM_HEADER_SIZE;
        write_u16(&mut elf, 56, 2).is_some()
            && write_u32(&mut elf, second_header, PT_TLS).is_some()
            && write_u64(&mut elf, second_header + 32, 8).is_some()
            && write_u64(&mut elf, second_header + 40, 4).is_some()
            && matches!(
                crate::elf::parse(&elf),
                Err(crate::elf::Error::InvalidSegment)
            )
    });

    let relro_requires_writable_data = build_stub_elf(stub).is_some_and(|mut elf| {
        let second_header = PROGRAM_HEADER_OFFSET + PROGRAM_HEADER_SIZE;
        write_u16(&mut elf, 56, 2).is_some()
            && write_u32(&mut elf, second_header, PT_GNU_RELRO).is_some()
            && write_u64(&mut elf, second_header + 16, USER_REGION_START).is_some()
            && write_u64(&mut elf, second_header + 40, USER_CODE_SIZE as u64).is_some()
            && matches!(
                crate::elf::parse(&elf),
                Err(crate::elf::Error::InvalidSegment)
            )
    });

    let valid_relro = build_stub_elf(stub)
        .and_then(|mut elf| {
            let data_address = USER_REGION_START + USER_CODE_SIZE as u64;
            let data_header = PROGRAM_HEADER_OFFSET + PROGRAM_HEADER_SIZE;
            let relro_header = data_header + PROGRAM_HEADER_SIZE;
            if write_u16(&mut elf, 56, 3).is_none()
                || write_u32(&mut elf, data_header, 1).is_none()
                || write_u32(&mut elf, data_header + 4, 6).is_none()
                || write_u64(&mut elf, data_header + 16, data_address).is_none()
                || write_u64(&mut elf, data_header + 40, 4096).is_none()
                || write_u64(&mut elf, data_header + 48, 4096).is_none()
                || write_u32(&mut elf, relro_header, PT_GNU_RELRO).is_none()
                || write_u64(&mut elf, relro_header + 16, data_address).is_none()
                || write_u64(&mut elf, relro_header + 40, 4096).is_none()
            {
                return None;
            }
            Some(elf)
        })
        .and_then(|elf| crate::elf::parse(&elf).ok())
        .is_some_and(|image| {
            image.relro() == Some((USER_REGION_START + USER_CODE_SIZE as u64, 4096))
        });

    let valid_dynamic_relative = build_stub_elf(stub)
        .and_then(|mut elf| {
            const FIXTURE_PAYLOAD_SIZE: usize = 640;
            const DYNAMIC_OFFSET: usize = 4096 + 256;
            const HASH_OFFSET: usize = 4096 + 448;
            const SYMTAB_OFFSET: usize = 4096 + 464;
            const STRTAB_OFFSET: usize = 4096 + 512;
            const RELA_OFFSET: usize = 4096 + 528;
            if elf.len() < 4096 + FIXTURE_PAYLOAD_SIZE {
                elf.resize(4096 + FIXTURE_PAYLOAD_SIZE, 0);
            }
            write_u64(
                &mut elf,
                PROGRAM_HEADER_OFFSET + 32,
                FIXTURE_PAYLOAD_SIZE as u64,
            )?;
            write_u64(&mut elf, PROGRAM_HEADER_OFFSET + 40, 4096)?;
            let strtab = elf.get_mut(STRTAB_OFFSET..STRTAB_OFFSET + 7)?;
            strtab.copy_from_slice(b"\0local\0");
            // This region initially contains copied machine code. Initialize both
            // complete ELF symbol records, including type/visibility/size, before
            // populating the fields below.
            elf.get_mut(SYMTAB_OFFSET..SYMTAB_OFFSET + 48)?.fill(0);
            let data_address = USER_REGION_START + USER_CODE_SIZE as u64;
            let dynamic_header = PROGRAM_HEADER_OFFSET + PROGRAM_HEADER_SIZE;
            let data_header = dynamic_header + PROGRAM_HEADER_SIZE;
            if write_u16(&mut elf, 56, 3).is_none()
            || write_u16(&mut elf, 16, 3).is_none()
            || write_u32(&mut elf, dynamic_header, PT_DYNAMIC).is_none()
            || write_u64(&mut elf, dynamic_header + 8, DYNAMIC_OFFSET as u64).is_none()
            || write_u64(
                &mut elf,
                dynamic_header + 16,
                USER_REGION_START + 256,
            )
            .is_none()
            || write_u64(&mut elf, dynamic_header + 32, 160).is_none()
            || write_u64(&mut elf, dynamic_header + 40, 160).is_none()
            || write_u32(&mut elf, data_header, 1).is_none()
            || write_u32(&mut elf, data_header + 4, 6).is_none()
            || write_u64(&mut elf, data_header + 8, 0).is_none()
            || write_u64(&mut elf, data_header + 16, data_address).is_none()
            || write_u64(&mut elf, data_header + 32, 0).is_none()
            || write_u64(&mut elf, data_header + 40, 4096).is_none()
            || write_u64(&mut elf, data_header + 48, 4096).is_none()
            // DT_HASH, DT_STRTAB, DT_STRSZ, DT_SYMTAB, DT_SYMENT,
            // DT_RELA, DT_RELASZ, DT_RELAENT, DT_NULL.
            || write_u64(&mut elf, DYNAMIC_OFFSET, 4).is_none()
            || write_u64(&mut elf, DYNAMIC_OFFSET + 8, USER_REGION_START + 448).is_none()
            || write_u64(&mut elf, DYNAMIC_OFFSET + 16, 5).is_none()
            || write_u64(&mut elf, DYNAMIC_OFFSET + 24, USER_REGION_START + 512).is_none()
            || write_u64(&mut elf, DYNAMIC_OFFSET + 32, 10).is_none()
            || write_u64(&mut elf, DYNAMIC_OFFSET + 40, 7).is_none()
            || write_u64(&mut elf, DYNAMIC_OFFSET + 48, 6).is_none()
            || write_u64(&mut elf, DYNAMIC_OFFSET + 56, USER_REGION_START + 464).is_none()
            || write_u64(&mut elf, DYNAMIC_OFFSET + 64, 11).is_none()
            || write_u64(&mut elf, DYNAMIC_OFFSET + 72, 24).is_none()
            || write_u64(&mut elf, DYNAMIC_OFFSET + 80, 7).is_none()
            || write_u64(&mut elf, DYNAMIC_OFFSET + 88, USER_REGION_START + 528).is_none()
            || write_u64(&mut elf, DYNAMIC_OFFSET + 96, 8).is_none()
            || write_u64(&mut elf, DYNAMIC_OFFSET + 104, 48).is_none()
            || write_u64(&mut elf, DYNAMIC_OFFSET + 112, 9).is_none()
            || write_u64(&mut elf, DYNAMIC_OFFSET + 120, 24).is_none()
            || write_u64(&mut elf, DYNAMIC_OFFSET + 128, 0).is_none()
            || write_u64(&mut elf, DYNAMIC_OFFSET + 136, 0).is_none()
            // SysV hash header: one bucket and two symbols (null + local).
            || write_u32(&mut elf, HASH_OFFSET, 1).is_none()
            || write_u32(&mut elf, HASH_OFFSET + 4, 2).is_none()
            // Symbol 1 is defined in the executable.
            || write_u32(&mut elf, SYMTAB_OFFSET + 24, 1).is_none()
            || write_u16(&mut elf, SYMTAB_OFFSET + 24 + 6, 1).is_none()
            || write_u64(&mut elf, SYMTAB_OFFSET + 24 + 8, USER_REGION_START + 32).is_none()
            // One R_X86_64_RELATIVE and one local R_X86_64_64 relocation.
            || write_u64(&mut elf, RELA_OFFSET, data_address).is_none()
            || write_u64(&mut elf, RELA_OFFSET + 8, 8).is_none()
            || write_u64(&mut elf, RELA_OFFSET + 16, 0x20).is_none()
            || write_u64(&mut elf, RELA_OFFSET + 24, data_address + 8).is_none()
            || write_u64(&mut elf, RELA_OFFSET + 32, (1_u64 << 32) | 1).is_none()
            || write_u64(&mut elf, RELA_OFFSET + 40, 0).is_none()
            {
                return None;
            }
            let image = match crate::elf::parse(&elf) {
                Ok(image) => image,
                Err(_) => return None,
            };
            let dynamic = image.dynamic()?;
            if dynamic.symbol_count != 2 || dynamic.rela_size != 48 {
                return None;
            }
            let dependency_fixture = {
                let mut dependency_elf = elf.clone();
                *dependency_elf.get_mut(SYMTAB_OFFSET + 24 + 4)? = 0x10;
                write_u64(&mut dependency_elf, DYNAMIC_OFFSET + 128, 1)?;
                write_u64(&mut dependency_elf, DYNAMIC_OFFSET + 136, 1)?;
                write_u64(&mut dependency_elf, DYNAMIC_OFFSET + 144, 0)?;
                dependency_elf
            };
            let dependency_metadata = crate::elf::parse(&dependency_fixture)
                .ok()
                .and_then(|image| image.dynamic())
                .is_some_and(|dynamic| dynamic.needed_count == 1 && dynamic.needed_offsets[0] == 1);
            let cross_image_scope = (|| -> Option<bool> {
                let mut main_bytes = dependency_fixture.clone();
                // The main image imports `local`; the dependency fixture above
                // exports it as a global symbol at USER_REGION_START + 32.
                write_u16(&mut main_bytes, SYMTAB_OFFSET + 24 + 6, 0)?;
                let main_image = crate::elf::parse(&main_bytes).ok()?;
                let mut dependency_export = elf.clone();
                *dependency_export.get_mut(SYMTAB_OFFSET + 24 + 4)? = 0x10;
                let dependency_image = crate::elf::parse(&dependency_export)
                    .ok()?
                    .relocated(4096)?;
                let mut scope =
                    alloc::boxed::Box::new(crate::elf::SymbolScope::new(&main_image, &main_bytes));
                scope
                    .add_dependency(b"local", &dependency_image, &dependency_export)
                    .ok()?;
                scope.validate_dependencies().ok()?;
                let exact_resolution = scope.resolve(b"local")
                    == Some(USER_REGION_START + 4096 + 32)
                    && scope.resolve(b"local-extra").is_none();
                let duplicate_rejected = scope
                    .add_dependency(b"local", &dependency_image, &dependency_export)
                    .is_err();
                let empty_name_rejected = scope
                    .add_dependency(b"", &dependency_image, &dependency_export)
                    .is_err();
                let capacity_rejected = scope
                    .add_dependency(b"a", &dependency_image, &dependency_export)
                    .is_ok()
                    && scope
                        .add_dependency(b"b", &dependency_image, &dependency_export)
                        .is_ok()
                    && scope
                        .add_dependency(b"c", &dependency_image, &dependency_export)
                        .is_ok()
                    && scope
                        .add_dependency(b"d", &dependency_image, &dependency_export)
                        .is_err();
                Some(
                    exact_resolution
                        && duplicate_rejected
                        && empty_name_rejected
                        && capacity_rejected,
                )
            })()
            .unwrap_or(false);
            let dependency_fail_closed = load_elf(&dependency_fixture).is_none();
            let program = load_elf(&elf)?;
            let mut relocated = [0u8; 16];
            // Observe this loaded image's actual bias. Drawing fresh entropy here
            // would compare the relocation against a different random placement
            // on a production boot (qemu-test fixes every draw at zero).
            let load_bias = program.image.entry.checked_sub(image.entry)?;
            let expected = load_bias.checked_add(0x20)?;
            let applied = paging::read_user_bytes_in(
                program.address_space.paging(),
                data_address.checked_add(load_bias)?,
                &mut relocated,
            )
            .is_ok()
                && u64::from_le_bytes(relocated[..8].try_into().ok()?) == expected
                && u64::from_le_bytes(relocated[8..].try_into().ok()?)
                    == load_bias + USER_REGION_START + 32;
            let destroyed = destroy(program.address_space);
            Some(
                dynamic.rela_size == 48
                    && dynamic.rela_entry_size == 24
                    && dynamic.symbol_count == 2
                    && dependency_metadata
                    && cross_image_scope
                    && dependency_fail_closed
                    && applied
                    && destroyed,
            )
        })
        .unwrap_or(false);

    let valid_tls = build_stub_elf(stub)
        .and_then(|mut elf| {
            let tls_header = PROGRAM_HEADER_OFFSET + PROGRAM_HEADER_SIZE;
            if write_u16(&mut elf, 56, 2).is_none()
                || write_u32(&mut elf, tls_header, PT_TLS).is_none()
                || write_u64(&mut elf, tls_header + 8, 4096).is_none()
                || write_u64(&mut elf, tls_header + 16, USER_REGION_START).is_none()
                || write_u64(&mut elf, tls_header + 32, 4).is_none()
                || write_u64(&mut elf, tls_header + 40, 4096).is_none()
                || write_u64(&mut elf, tls_header + 48, 4096).is_none()
            {
                return None;
            }
            Some(elf)
        })
        .and_then(|elf| crate::elf::parse(&elf).ok())
        .is_some_and(|image| {
            image.tls().is_some_and(|tls| {
                tls.file_offset == 4096
                    && tls.file_size == 4
                    && tls.memory_size == 4096
                    && tls.alignment == 4096
            })
        });

    // Keep every hardening assertion, but report the individual result so
    // the first failing acceptance gate can be diagnosed from QEMU serial.
    let checks = [
        ("valid segment", valid_segment),
        (
            "bad ELF magic rejected",
            crate::elf::parse(&bad_magic).is_err(),
        ),
        (
            "writable executable rejected",
            crate::elf::parse(&writable_executable).is_err(),
        ),
        (
            "unsupported headers rejected",
            unsupported_program_header_rejected,
        ),
        ("invalid TLS rejected", invalid_tls_rejected),
        ("RELRO requires writable data", relro_requires_writable_data),
        ("valid RELRO accepted", valid_relro),
        ("dynamic relative relocations", valid_dynamic_relative),
        ("valid TLS accepted", valid_tls),
    ];
    for (name, passed) in checks {
        if !passed {
            crate::serial::write_line(format_args!("[S11.5] ELF loader subcheck {name}: FAILED"));
            return false;
        }
    }
    true
}
/// Regression test for the mmap W^X invariant.
///
/// `map_anonymous` already hard-codes the executable flag to `false` for
/// every anonymous mapping, regardless of the caller-requested `writable`
/// flag — a process can never get a writable+executable page through
/// `sys_mmap`. That invariant was previously enforced only by inspection
/// (see `docs/AUDIT-2026-09-04.md`); this pins it down as a boot self-test
/// so a future change to `map_anonymous` (for example, adding a real
/// executable parameter for JIT support) cannot silently reintroduce a
/// writable+executable user mapping without a self-test catching it.
///
/// Takes an already-created `address_space` so callers can reuse one of
/// the address spaces boot-time self-tests already set up (see `main.rs`)
/// rather than creating and tearing down a dedicated one. Uses the last
/// valid mmap slot so it cannot collide with mappings a real process
/// creates later in the same address space, and leaves the address space
/// exactly as it found it (the test mapping is unmapped before returning).
pub fn mmap_w_xor_x_self_test(address_space: AddressSpace) -> bool {
    const TEST_SIZE: usize = 4096;
    let test_slot = MAX_ANONYMOUS_MAPPINGS - 1;

    let Some(mapping) = map_anonymous(address_space, test_slot, TEST_SIZE, true) else {
        return false;
    };

    let protected_correctly = paging::user_range_has_protection_in(
        address_space.paging(),
        mapping.address,
        TEST_SIZE,
        true,  // writable: this test specifically requests a writable mapping
        false, // executable: must be false — this is the W^X invariant under test
    );

    // Always attempt cleanup, even if the assertion above failed, so a
    // failing self-test doesn't also leak a stale mapping into an address
    // space the caller is about to hand to a real process.
    let unmapped = unmap_anonymous(address_space, mapping);

    protected_correctly && unmapped
}

pub fn create_stub_process() -> Option<UserProgram> {
    // SAFETY: `wovenhat_*_start`/`_end` are linker symbols bounding an
    // immutable byte blob embedded in the kernel image (`end >= start`),
    // so the slice covers exactly that in-image region and lives for `'static`.
    let stub = unsafe {
        let start = &wovenhat_user_program_start as *const u8;
        let end = &wovenhat_user_program_end as *const u8;
        core::slice::from_raw_parts(start, end.offset_from(start) as usize)
    };
    let elf = build_stub_elf(stub)?;
    load_elf(&elf)
}

/// Build the deterministic Stage 31 process-fault probe. It intentionally
/// writes to an unmapped user address and must be reaped with `-11`.
#[cfg(feature = "stage31-process-crash-test")]
pub fn create_stage31_process_crash_process() -> Option<UserProgram> {
    unsafe extern "C" {
        static wovenhat_stage31_process_crash_start: u8;
        static wovenhat_stage31_process_crash_end: u8;
    }
    // SAFETY: linker-delimited immutable bytes in the kernel image.
    let stub = unsafe {
        let start = &wovenhat_stage31_process_crash_start as *const u8;
        let end = &wovenhat_stage31_process_crash_end as *const u8;
        core::slice::from_raw_parts(start, end.offset_from(start) as usize)
    };
    load_elf(&build_stub_elf(stub)?)
}

#[cfg(feature = "s03-process-lifecycle-test")]
pub fn create_s03_fork_wait_process() -> Option<UserProgram> {
    unsafe extern "C" {
        static wovenhat_s03_fork_wait_start: u8;
        static wovenhat_s03_fork_wait_end: u8;
    }
    // SAFETY: linker-delimited immutable bytes in the kernel image.
    let stub = unsafe {
        let start = &wovenhat_s03_fork_wait_start as *const u8;
        let end = &wovenhat_s03_fork_wait_end as *const u8;
        core::slice::from_raw_parts(start, end.offset_from(start) as usize)
    };
    load_elf(&build_stub_elf(stub)?)
}

#[cfg(feature = "s03-process-lifecycle-test")]
pub fn create_s03_group_process() -> Option<UserProgram> {
    unsafe extern "C" {
        static wovenhat_s03_group_start: u8;
        static wovenhat_s03_group_end: u8;
    }
    // SAFETY: linker-delimited immutable bytes in the kernel image.
    let stub = unsafe {
        let start = &wovenhat_s03_group_start as *const u8;
        let end = &wovenhat_s03_group_end as *const u8;
        core::slice::from_raw_parts(start, end.offset_from(start) as usize)
    };
    load_elf(&build_stub_elf(stub)?)
}

#[cfg(feature = "s03-process-lifecycle-test")]
pub fn create_s03_handler_process() -> Option<UserProgram> {
    unsafe extern "C" {
        static wovenhat_s03_handler_start: u8;
        static wovenhat_s03_handler_end: u8;
    }
    // SAFETY: linker-delimited immutable bytes in the kernel image.
    let stub = unsafe {
        let start = &wovenhat_s03_handler_start as *const u8;
        let end = &wovenhat_s03_handler_end as *const u8;
        core::slice::from_raw_parts(start, end.offset_from(start) as usize)
    };
    load_elf(&build_stub_elf(stub)?)
}

#[cfg(feature = "s03-process-lifecycle-test")]
pub fn create_s03_session_process() -> Option<UserProgram> {
    unsafe extern "C" {
        static wovenhat_s03_session_start: u8;
        static wovenhat_s03_session_end: u8;
    }
    // SAFETY: linker-delimited immutable bytes in the kernel image.
    let stub = unsafe {
        let start = &wovenhat_s03_session_start as *const u8;
        let end = &wovenhat_s03_session_end as *const u8;
        core::slice::from_raw_parts(start, end.offset_from(start) as usize)
    };
    load_elf(&build_stub_elf(stub)?)
}

#[cfg(feature = "s03-process-lifecycle-test")]
pub fn create_s03_tostop_process() -> Option<UserProgram> {
    unsafe extern "C" {
        static wovenhat_s03_tostop_start: u8;
        static wovenhat_s03_tostop_end: u8;
    }
    // SAFETY: linker-delimited immutable bytes in the kernel image.
    let stub = unsafe {
        let start = &wovenhat_s03_tostop_start as *const u8;
        let end = &wovenhat_s03_tostop_end as *const u8;
        core::slice::from_raw_parts(start, end.offset_from(start) as usize)
    };
    load_elf(&build_stub_elf(stub)?)
}

#[cfg(feature = "s03-process-lifecycle-test")]
pub fn create_s03_orphan_process() -> Option<UserProgram> {
    unsafe extern "C" {
        static wovenhat_s03_orphan_start: u8;
        static wovenhat_s03_orphan_end: u8;
    }
    // SAFETY: linker-delimited immutable bytes in the kernel image.
    let stub = unsafe {
        let start = &wovenhat_s03_orphan_start as *const u8;
        let end = &wovenhat_s03_orphan_end as *const u8;
        core::slice::from_raw_parts(start, end.offset_from(start) as usize)
    };
    load_elf(&build_stub_elf(stub)?)
}

#[cfg(feature = "s03-process-lifecycle-test")]
pub fn create_s03_vintr_process() -> Option<UserProgram> {
    unsafe extern "C" {
        static wovenhat_s03_vintr_start: u8;
        static wovenhat_s03_vintr_end: u8;
    }
    // SAFETY: linker-delimited immutable bytes in the kernel image.
    let stub = unsafe {
        let start = &wovenhat_s03_vintr_start as *const u8;
        let end = &wovenhat_s03_vintr_end as *const u8;
        core::slice::from_raw_parts(start, end.offset_from(start) as usize)
    };
    load_elf(&build_stub_elf(stub)?)
}

#[cfg(feature = "stage10-8-test")]
pub fn create_stage10_8_process() -> Option<UserProgram> {
    unsafe extern "C" {
        static wovenhat_stage10_8_start: u8;
        static wovenhat_stage10_8_end: u8;
    }
    // SAFETY: Linker-delimited immutable bytes, copied into a validated ELF.
    let stub = unsafe {
        let start = &wovenhat_stage10_8_start as *const u8;
        let end = &wovenhat_stage10_8_end as *const u8;
        core::slice::from_raw_parts(start, end.offset_from(start) as usize)
    };
    load_elf(&build_stub_elf(stub)?)
}

#[cfg(feature = "stage10-9-test")]
pub fn create_stage10_9_process() -> Option<UserProgram> {
    unsafe extern "C" {
        static wovenhat_stage10_9_start: u8;
        static wovenhat_stage10_9_end: u8;
    }
    // SAFETY: `wovenhat_*_start`/`_end` are linker symbols bounding an
    // immutable byte blob embedded in the kernel image (`end >= start`),
    // so the slice covers exactly that in-image region and lives for `'static`.
    let stub = unsafe {
        let start = &wovenhat_stage10_9_start as *const u8;
        let end = &wovenhat_stage10_9_end as *const u8;
        core::slice::from_raw_parts(start, end.offset_from(start) as usize)
    };
    load_elf(&build_stub_elf(stub)?)
}

pub fn install_stub_executable() -> bool {
    // SAFETY: `wovenhat_*_start`/`_end` are linker symbols bounding an
    // immutable byte blob embedded in the kernel image (`end >= start`),
    // so the slice covers exactly that in-image region and lives for `'static`.
    let stub = unsafe {
        let start = &wovenhat_user_program_start as *const u8;
        let end = &wovenhat_user_program_end as *const u8;
        core::slice::from_raw_parts(start, end.offset_from(start) as usize)
    };
    build_stub_elf(stub)
        .is_some_and(|elf| crate::vfs::create_read_only("/bin/selftest", &elf).is_ok())
}

#[cfg(feature = "stage10-4-test")]
pub fn create_stage10_4_process() -> Option<UserProgram> {
    // SAFETY: `wovenhat_*_start`/`_end` are linker symbols bounding an
    // immutable byte blob embedded in the kernel image (`end >= start`),
    // so the slice covers exactly that in-image region and lives for `'static`.
    let stub = unsafe {
        let start = &wovenhat_stage10_4_program_start as *const u8;
        let end = &wovenhat_stage10_4_program_end as *const u8;
        core::slice::from_raw_parts(start, end.offset_from(start) as usize)
    };
    let elf = build_stub_elf(stub)?;
    load_elf(&elf)
}

#[cfg(feature = "stage10-5-test")]
pub fn create_stage10_5_process() -> Option<UserProgram> {
    // SAFETY: `wovenhat_*_start`/`_end` are linker symbols bounding an
    // immutable byte blob embedded in the kernel image (`end >= start`),
    // so the slice covers exactly that in-image region and lives for `'static`.
    let stub = unsafe {
        let start = &wovenhat_stage10_5_program_start as *const u8;
        let end = &wovenhat_stage10_5_program_end as *const u8;
        core::slice::from_raw_parts(start, end.offset_from(start) as usize)
    };
    let elf = build_stub_elf(stub)?;
    load_elf(&elf)
}

#[cfg(feature = "stage10-6-test")]
pub fn create_stage10_6_process() -> Option<UserProgram> {
    // SAFETY: `wovenhat_*_start`/`_end` are linker symbols bounding an
    // immutable byte blob embedded in the kernel image (`end >= start`),
    // so the slice covers exactly that in-image region and lives for `'static`.
    let stub = unsafe {
        let start = &wovenhat_stage10_6_program_start as *const u8;
        let end = &wovenhat_stage10_6_program_end as *const u8;
        core::slice::from_raw_parts(start, end.offset_from(start) as usize)
    };
    let elf = build_stub_elf(stub)?;
    load_elf(&elf)
}

#[cfg(feature = "stage10-7-test")]
pub fn create_stage10_7_process() -> Option<UserProgram> {
    // SAFETY: `wovenhat_*_start`/`_end` are linker symbols bounding an
    // immutable byte blob embedded in the kernel image (`end >= start`),
    // so the slice covers exactly that in-image region and lives for `'static`.
    let stub = unsafe {
        let start = &wovenhat_stage10_7_program_start as *const u8;
        let end = &wovenhat_stage10_7_program_end as *const u8;
        core::slice::from_raw_parts(start, end.offset_from(start) as usize)
    };
    let elf = build_stub_elf(stub)?;
    load_elf(&elf)
}

#[cfg(feature = "stage11-2-test")]
pub fn create_stage11_2_thread_process() -> Option<UserProgram> {
    // SAFETY: `wovenhat_*_start`/`_end` are linker symbols bounding an
    // immutable byte blob embedded in the kernel image (`end >= start`),
    // so the slice covers exactly that in-image region and lives for `'static`.
    let stub = unsafe {
        let start = &wovenhat_stage11_2_program_start as *const u8;
        let end = &wovenhat_stage11_2_program_end as *const u8;
        core::slice::from_raw_parts(start, end.offset_from(start) as usize)
    };
    load_elf(&build_stub_elf(stub)?)
}

pub fn create_exec_process() -> Option<UserProgram> {
    // SAFETY: `wovenhat_*_start`/`_end` are linker symbols bounding an
    // immutable byte blob embedded in the kernel image (`end >= start`),
    // so the slice covers exactly that in-image region and lives for `'static`.
    let stub = unsafe {
        let start = &wovenhat_exec_program_start as *const u8;
        let end = &wovenhat_exec_program_end as *const u8;
        core::slice::from_raw_parts(start, end.offset_from(start) as usize)
    };
    let elf = build_stub_elf(stub)?;
    load_elf(&elf)
}

/// Spawnable userspace init process (`argv[0] == "/init"`).
pub fn create_init_process() -> Option<UserProgram> {
    // SAFETY: `wovenhat_*_start`/`_end` are linker symbols bounding an
    // immutable byte blob embedded in the kernel image (`end >= start`),
    // so the slice covers exactly that in-image region and lives for `'static`.
    let stub = unsafe {
        let start = &wovenhat_init_program_start as *const u8;
        let end = &wovenhat_init_program_end as *const u8;
        core::slice::from_raw_parts(start, end.offset_from(start) as usize)
    };
    let elf = build_stub_elf(stub)?;
    load_elf_with_argv(&elf, &["/init"])
}

/// Install `/bin/init` into the VFS for later `exec`.
pub fn install_init_executable() -> bool {
    // SAFETY: `wovenhat_*_start`/`_end` are linker symbols bounding an
    // immutable byte blob embedded in the kernel image (`end >= start`),
    // so the slice covers exactly that in-image region and lives for `'static`.
    let stub = unsafe {
        let start = &wovenhat_init_program_start as *const u8;
        let end = &wovenhat_init_program_end as *const u8;
        core::slice::from_raw_parts(start, end.offset_from(start) as usize)
    };
    build_stub_elf(stub).is_some_and(|elf| crate::vfs::create_read_only("/bin/init", &elf).is_ok())
}

/// Interactive userspace shell (`argv[0] == "/bin/sh"`).
pub fn create_shell_process() -> Option<UserProgram> {
    // SAFETY: `wovenhat_*_start`/`_end` are linker symbols bounding an
    // immutable byte blob embedded in the kernel image (`end >= start`),
    // so the slice covers exactly that in-image region and lives for `'static`.
    let stub = unsafe {
        let start = &wovenhat_sh_program_start as *const u8;
        let end = &wovenhat_sh_program_end as *const u8;
        core::slice::from_raw_parts(start, end.offset_from(start) as usize)
    };
    let elf = build_stub_elf(stub)?;
    load_elf_with_argv(&elf, &["/bin/sh"])
}

/// Create the minimal `/bin/true` Ring-3 image directly in memory.
///
/// The program performs only `exit(0)`, making it suitable for Stage 7.3's
/// pinned-AP userspace execution proof without exercising BSP-owned file,
/// network, pager or device-service paths.
pub fn create_true_process() -> Option<UserProgram> {
    // SAFETY: `wovenhat_*_start`/`_end` are linker symbols bounding an
    // immutable byte blob embedded in the kernel image (`end >= start`),
    // so the slice covers exactly that in-image region and lives for `'static`.
    let stub = unsafe {
        let start = &wovenhat_true_program_start as *const u8;
        let end = &wovenhat_true_program_end as *const u8;
        core::slice::from_raw_parts(start, end.offset_from(start) as usize)
    };
    let elf = build_stub_elf(stub)?;
    load_elf_with_argv(&elf, &["/bin/true"])
}
/// Install `/bin/true` into the VFS.
pub fn install_true_executable() -> bool {
    // SAFETY: `wovenhat_*_start`/`_end` are linker symbols bounding an
    // immutable byte blob embedded in the kernel image (`end >= start`),
    // so the slice covers exactly that in-image region and lives for `'static`.
    let stub = unsafe {
        let start = &wovenhat_true_program_start as *const u8;
        let end = &wovenhat_true_program_end as *const u8;
        core::slice::from_raw_parts(start, end.offset_from(start) as usize)
    };
    build_stub_elf(stub).is_some_and(|elf| crate::vfs::create_read_only("/bin/true", &elf).is_ok())
}

pub fn install_false_executable() -> bool {
    // SAFETY: `wovenhat_*_start`/`_end` are linker symbols bounding an
    // immutable byte blob embedded in the kernel image (`end >= start`),
    // so the slice covers exactly that in-image region and lives for `'static`.
    let stub = unsafe {
        let start = &wovenhat_false_program_start as *const u8;
        let end = &wovenhat_false_program_end as *const u8;
        core::slice::from_raw_parts(start, end.offset_from(start) as usize)
    };
    build_stub_elf(stub).is_some_and(|elf| crate::vfs::create_read_only("/bin/false", &elf).is_ok())
}

pub fn install_ls_executable() -> bool {
    // SAFETY: `wovenhat_*_start`/`_end` are linker symbols bounding an
    // immutable byte blob embedded in the kernel image (`end >= start`),
    // so the slice covers exactly that in-image region and lives for `'static`.
    let stub = unsafe {
        let start = &wovenhat_ls_program_start as *const u8;
        let end = &wovenhat_ls_program_end as *const u8;
        core::slice::from_raw_parts(start, end.offset_from(start) as usize)
    };
    build_stub_elf(stub).is_some_and(|elf| crate::vfs::create_read_only("/bin/ls", &elf).is_ok())
}

pub fn install_sleep_executable() -> bool {
    // SAFETY: `wovenhat_*_start`/`_end` are linker symbols bounding an
    // immutable byte blob embedded in the kernel image (`end >= start`),
    // so the slice covers exactly that in-image region and lives for `'static`.
    let stub = unsafe {
        let start = &wovenhat_sleepbin_program_start as *const u8;
        let end = &wovenhat_sleepbin_program_end as *const u8;
        core::slice::from_raw_parts(start, end.offset_from(start) as usize)
    };
    build_stub_elf(stub).is_some_and(|elf| crate::vfs::create_read_only("/bin/sleep", &elf).is_ok())
}

pub fn install_cat_executable() -> bool {
    // SAFETY: `wovenhat_*_start`/`_end` are linker symbols bounding an
    // immutable byte blob embedded in the kernel image (`end >= start`),
    // so the slice covers exactly that in-image region and lives for `'static`.
    let stub = unsafe {
        let start = &wovenhat_cat_program_start as *const u8;
        let end = &wovenhat_cat_program_end as *const u8;
        core::slice::from_raw_parts(start, end.offset_from(start) as usize)
    };
    build_stub_elf(stub).is_some_and(|elf| crate::vfs::create_read_only("/bin/cat", &elf).is_ok())
}

pub fn install_echo_executable() -> bool {
    // SAFETY: `wovenhat_*_start`/`_end` are linker symbols bounding an
    // immutable byte blob embedded in the kernel image (`end >= start`),
    // so the slice covers exactly that in-image region and lives for `'static`.
    let stub = unsafe {
        let start = &wovenhat_echo_program_start as *const u8;
        let end = &wovenhat_echo_program_end as *const u8;
        core::slice::from_raw_parts(start, end.offset_from(start) as usize)
    };
    build_stub_elf(stub).is_some_and(|elf| crate::vfs::create_read_only("/bin/echo", &elf).is_ok())
}

pub fn install_pwd_executable() -> bool {
    // SAFETY: `wovenhat_*_start`/`_end` are linker symbols bounding an
    // immutable byte blob embedded in the kernel image (`end >= start`),
    // so the slice covers exactly that in-image region and lives for `'static`.
    let stub = unsafe {
        core::slice::from_raw_parts(
            &wovenhat_pwd_program_start,
            (&wovenhat_pwd_program_end as *const u8).offset_from(&wovenhat_pwd_program_start)
                as usize,
        )
    };
    build_stub_elf(stub).is_some_and(|elf| crate::vfs::create_read_only("/bin/pwd", &elf).is_ok())
}

pub fn install_mkdir_executable() -> bool {
    // SAFETY: `wovenhat_*_start`/`_end` are linker symbols bounding an
    // immutable byte blob embedded in the kernel image (`end >= start`),
    // so the slice covers exactly that in-image region and lives for `'static`.
    let stub = unsafe {
        core::slice::from_raw_parts(
            &wovenhat_mkdir_program_start,
            (&wovenhat_mkdir_program_end as *const u8).offset_from(&wovenhat_mkdir_program_start)
                as usize,
        )
    };
    build_stub_elf(stub).is_some_and(|elf| crate::vfs::create_read_only("/bin/mkdir", &elf).is_ok())
}

pub fn install_rm_executable() -> bool {
    // SAFETY: `wovenhat_*_start`/`_end` are linker symbols bounding an
    // immutable byte blob embedded in the kernel image (`end >= start`),
    // so the slice covers exactly that in-image region and lives for `'static`.
    let stub = unsafe {
        core::slice::from_raw_parts(
            &wovenhat_rm_program_start,
            (&wovenhat_rm_program_end as *const u8).offset_from(&wovenhat_rm_program_start)
                as usize,
        )
    };
    build_stub_elf(stub).is_some_and(|elf| crate::vfs::create_read_only("/bin/rm", &elf).is_ok())
}

pub fn install_shell_executable() -> bool {
    // SAFETY: `wovenhat_*_start`/`_end` are linker symbols bounding an
    // immutable byte blob embedded in the kernel image (`end >= start`),
    // so the slice covers exactly that in-image region and lives for `'static`.
    let stub = unsafe {
        let start = &wovenhat_sh_program_start as *const u8;
        let end = &wovenhat_sh_program_end as *const u8;
        core::slice::from_raw_parts(start, end.offset_from(start) as usize)
    };
    build_stub_elf(stub).is_some_and(|elf| crate::vfs::create_read_only("/bin/sh", &elf).is_ok())
}

pub fn load_signed_elf_with_argv(package: &[u8], args: &[&str]) -> Option<UserProgram> {
    let verified = crate::signed_app::verify_package(package).ok()?;
    load_elf_with_argv(verified.bytes(), args)
}

fn is_kernel_trusted_executable(path: &str) -> bool {
    matches!(
        path,
        "/bin/init"
            | "/bin/sh"
            | "/bin/woven-shell"
            | "/bin/wovenhat-recovery"
            | "/bin/hello-gui"
            | "/bin/true"
            | "/bin/false"
            | "/bin/ls"
            | "/bin/sleep"
            | "/bin/cat"
            | "/bin/echo"
            | "/bin/pwd"
            | "/bin/mkdir"
            | "/bin/rm"
            | "/bin/selftest"
            | "/bin/ip"
            | "/bin/netstat"
            | "/bin/dns"
            | "/bin/udp"
            | "/bin/nc"
            | "/bin/ping"
            | "/bin/bin"
            | "/bin/en"
            | "/bin/env"
            | "/bin/ps"
            | "/bin/uptime"
            | "/bin/tcpd"
            | "/bin/mmaptest"
    )
}

/// Preserve the established in-kernel image ABI while routing WAPP packages
/// through signature verification before ELF parsing. Raw ELF remains accepted
/// only for the fixed kernel-owned system image paths; user-controlled paths
/// must carry a WAPP envelope.
pub fn load_elf_with_argv_verified(bytes: &[u8], args: &[&str]) -> Option<UserProgram> {
    if bytes.starts_with(&crate::signed_app::PACKAGE_MAGIC) {
        load_signed_elf_with_argv(bytes, args)
    } else if args
        .first()
        .is_some_and(|path| is_kernel_trusted_executable(path))
    {
        load_elf_with_argv(bytes, args)
    } else {
        None
    }
}

#[cfg(feature = "stage27-5-recovery-test")]
pub fn load_elf_with_argv_verified_at_bias(
    bytes: &[u8],
    args: &[&str],
    bias: u64,
) -> Option<UserProgram> {
    let verified = crate::signed_app::verify_package(bytes).ok()?;
    linker::load_with_candidate_bias(verified.bytes(), args, bias)
}

pub fn load_elf(bytes: &[u8]) -> Option<UserProgram> {
    linker::load(bytes, &["a.out"])
}

#[cfg(feature = "stage11-exit-status-test")]
pub fn load_fixed_placement_probe(bytes: &[u8]) -> Option<UserProgram> {
    // Exercise the same production loader with a definitely nonzero ASLR draw.
    // Other boot probes keep their established deterministic placements.
    linker::load_with_candidate_bias(bytes, &["exit-status-fixture"], 0x30_000)
}

#[cfg(feature = "stage11-exit-status-test")]
pub fn load_pie_placement_probe() -> Option<UserProgram> {
    // Position-independent x86-64 scalar Exit(37), followed by an unreachable
    // trap. No absolute address or TLS is involved in this placement probe.
    let mut bytes = build_stub_elf(&[0xbf, 37, 0, 0, 0, 0xb8, 3, 0, 0, 0, 0xcd, 0x80, 0x0f, 0x0b])?;
    write_u16(&mut bytes, 16, 3)?;
    linker::load_with_candidate_bias(&bytes, &["pie-placement"], 0x30_000)
}

#[cfg(feature = "stage11-5-test")]
pub fn shared_library_self_test() -> bool {
    linker::shared_library_self_test()
}

#[cfg(feature = "stage11-compiler-test")]
#[inline(never)]
pub fn compiler_loader_self_test() -> bool {
    linker::compiler_loader_self_test()
}

#[cfg(feature = "stage11-6-test")]
#[inline(never)]
pub fn module_staging_self_test() -> bool {
    crate::task::dynamic_module_transaction_recovery_self_test()
        && linker::module_staging_self_test()
}

/// Load an ELF and place a custom argv vector on the user stack.
pub fn load_elf_with_argv(bytes: &[u8], args: &[&str]) -> Option<UserProgram> {
    load_elf_with_argv_env(bytes, args, &[])
}

/// Load an ELF with an explicit bounded argv and initial environment.
///
/// This remains a kernel loader API only. The process syscalls do not expose
/// environment inheritance or arbitrary environment injection.
pub fn load_elf_with_argv_env(bytes: &[u8], args: &[&str], env: &[&str]) -> Option<UserProgram> {
    linker::load_with_env(bytes, args, env)
}

pub fn map_anonymous(
    address_space: AddressSpace,
    slot: usize,
    size: usize,
    writable: bool,
) -> Option<AnonymousMapping> {
    if slot >= MAX_ANONYMOUS_MAPPINGS
        || size == 0
        || size > USER_MMAP_MAX_SIZE
        || !size.is_multiple_of(4096)
    {
        return None;
    }
    let address = address_space
        .mmap_base
        .checked_add((slot as u64).checked_mul(USER_MMAP_STRIDE)?)?;
    let lifetime = MAPPING_LIFETIMES.issue()?;
    if paging::map_user_range_in(address_space.paging, address, size, writable, false).is_err() {
        return None;
    }
    if paging::zero_user_range_in(address_space.paging, address, size).is_err() {
        let _ = paging::unmap_user_range_in(address_space.paging, address, size);
        return None;
    }
    Some(AnonymousMapping {
        lifetime,
        address,
        size,
        writable,
        lazy: None,
        resident: 0,
        dirty: 0,
        swap_slots: [None; USER_MMAP_PAGES],
    })
}

/// Initialize a private TLS allocation from the immutable relocated template.
/// New threads never inherit mutable parent-thread values or its self pointer.
pub fn clone_initial_tls(
    address_space: AddressSpace,
    slot: usize,
) -> Option<(AnonymousMapping, u64)> {
    let tls = address_space.tls?;
    let mapping = map_anonymous(address_space, slot, tls.layout.mapping_size, true)?;
    let pointer = initialize_tls(address_space.paging, mapping.address, tls);
    if let Some(pointer) = pointer {
        Some((mapping, pointer))
    } else {
        let _ = unmap_anonymous(address_space, mapping);
        None
    }
}

fn copy_tls_bytes(
    space: paging::AddressSpace,
    source: u64,
    target: u64,
    size: usize,
) -> Option<()> {
    let mut buffer = [0u8; 512];
    let mut offset = 0usize;
    while offset < size {
        let count = buffer.len().min(size - offset);
        paging::read_user_bytes_in(
            space,
            source.checked_add(offset as u64)?,
            &mut buffer[..count],
        )
        .ok()?;
        paging::write_user_bytes(space, target.checked_add(offset as u64)?, &buffer[..count])
            .ok()?;
        offset += count;
    }
    Some(())
}

fn initialize_tls(space: paging::AddressSpace, start: u64, tls: InitialTls) -> Option<u64> {
    paging::zero_user_range_in(space, start, tls.layout.mapping_size).ok()?;
    if let Some((template, _)) = tls.template {
        copy_tls_bytes(space, template, start, tls.template_size)?;
    } else if tls.template_size != 0 {
        return None;
    }
    let pointer = start.checked_add(tls.layout.thread_pointer_offset as u64)?;
    paging::write_user_bytes(space, pointer, &pointer.to_le_bytes()).ok()?;
    Some(pointer)
}

/// Populate private NX pages without advancing the file offset.
/// Mapping lifetime is independent of the descriptor and subsequent file writes.
pub fn map_file_private(
    address_space: AddressSpace,
    slot: usize,
    file: crate::vfs::OpenFileId,
    offset: usize,
    length: usize,
    writable: bool,
) -> Option<AnonymousMapping> {
    let size = crate::file_mapping::mapped_size(crate::vfs::file_size(file).ok()?, offset, length)?;
    let mapping = map_anonymous(address_space, slot, size, writable)?;
    let mut buffer = [0; 1024];
    let mut copied = 0;
    while copied < length {
        let count = buffer.len().min(length - copied);
        if crate::vfs::read_at(file, offset + copied, &mut buffer[..count]) != Ok(count)
            || paging::write_user_bytes(
                address_space.paging,
                mapping.address + copied as u64,
                &buffer[..count],
            )
            .is_err()
        {
            let _ = unmap_anonymous(address_space, mapping);
            return None;
        }
        copied += count;
    }
    Some(mapping)
}

/// Reserve an arena slot without allocating or reading any payload pages.
pub fn map_file_lazy(
    address_space: AddressSpace,
    slot: usize,
    file: crate::vfs::OpenFileId,
    offset: usize,
    length: usize,
    writable: bool,
) -> Option<AnonymousMapping> {
    if slot >= MAX_ANONYMOUS_MAPPINGS {
        return None;
    }
    let size = crate::file_mapping::mapped_size(crate::vfs::file_size(file).ok()?, offset, length)?;
    let address = address_space
        .mmap_base
        .checked_add((slot as u64).checked_mul(USER_MMAP_STRIDE)?)?;
    if !paging::user_range_is_unmapped_in(address_space.paging, address, size) {
        return None;
    }
    let generation = crate::vfs::file_generation(file).ok()?;
    let lifetime = MAPPING_LIFETIMES.issue()?;
    let file = crate::vfs::clone_open_file(file).ok()?;
    Some(AnonymousMapping {
        lifetime,
        address,
        size,
        writable,
        resident: 0,
        dirty: 0,
        swap_slots: [None; USER_MMAP_PAGES],
        lazy: Some(LazyFile {
            file,
            generation,
            offset,
            length,
            shared: false,
        }),
    })
}

/// Install one bounded, read-only window for a staged asset larger than an
/// ordinary mapping slot (the system font). The bytes are copied once, so no
/// lazy fault record or file reference outlives the call; the window is owned
/// by the address space and reclaimed with it. A second large mapping is
/// rejected rather than silently replacing the first.
pub fn map_file_large_readonly(
    address_space: AddressSpace,
    file: crate::vfs::OpenFileId,
    offset: usize,
    length: usize,
) -> Option<LargeFileMapping> {
    if length == 0
        || length > LARGE_MAP_MAX_SIZE
        || !offset.is_multiple_of(4096)
        || address_space.large_mapping.is_some()
    {
        return None;
    }
    let size = length.checked_add(4095)? & !4095;
    let file_size = crate::vfs::file_size(file).ok()?;
    if offset.checked_add(length)? > file_size {
        return None;
    }
    let address = USER_LARGE_MAP_START;
    if !paging::user_range_is_unmapped_in(address_space.paging, address, size)
        || paging::map_user_range_in(address_space.paging, address, size, false, false).is_err()
    {
        return None;
    }
    // Every byte below `length` is overwritten by the file copy, so only the
    // EOF tail of the final page needs clearing. A bulk zero of freshly
    // allocated frames is redundant here and can fault under frame pressure.
    let mut buffer = [0; 1024];
    let mut copied = 0;
    while copied < length {
        let count = buffer.len().min(length - copied);
        if crate::vfs::read_at(file, offset + copied, &mut buffer[..count]) != Ok(count)
            || paging::write_user_bytes(
                address_space.paging,
                address + copied as u64,
                &buffer[..count],
            )
            .is_err()
        {
            let _ = paging::unmap_user_range_in(address_space.paging, address, size);
            return None;
        }
        copied += count;
    }
    let mut tail = 0;
    while tail < size - length {
        let count = buffer.len().min(size - length - tail);
        if paging::write_user_bytes(
            address_space.paging,
            address + length as u64 + tail as u64,
            &buffer[..count],
        )
        .is_err()
        {
            let _ = paging::unmap_user_range_in(address_space.paging, address, size);
            return None;
        }
        tail += count;
    }
    Some(LargeFileMapping { address, size })
}

/// Release a large mapping explicitly. Process teardown also reclaims it via
/// `destroy`, but an explicit munmap must not leave it mapped.
pub fn unmap_large(address_space: AddressSpace, mapping: LargeFileMapping) -> bool {
    paging::unmap_user_range_in(address_space.paging, mapping.address, mapping.size).is_ok()
}

pub fn map_file_shared(
    space: AddressSpace,
    slot: usize,
    file: crate::vfs::OpenFileId,
    offset: usize,
    length: usize,
) -> Option<AnonymousMapping> {
    let size = crate::vfs::file_size(file).ok()?;
    crate::file_mapping::mapped_size(size, offset, length)?;
    if slot >= MAX_ANONYMOUS_MAPPINGS {
        return None;
    }
    // Shared aliases use the same complete backing page and EOF tail.
    if !length.is_multiple_of(4096) && offset.checked_add(length)? != size {
        return None;
    }
    crate::vfs::prepare_shared_file(file).ok()?;
    let mut mapping = map_file_lazy(space, slot, file, offset, length, true)?;
    mapping.lazy.as_mut()?.shared = true;
    Some(mapping)
}

pub fn sync_file_mapping(space: AddressSpace, mapping: AnonymousMapping, durable: bool) -> bool {
    let Some(backing) = mapping.lazy.filter(|b| b.shared) else {
        return false;
    };
    let Ok(length) = crate::vfs::file_size(backing.file) else {
        return false;
    };
    for index in 0..mapping.size / 4096 {
        if mapping.resident & (1_u16 << index) == 0 {
            continue;
        }
        let offset = backing.offset + index * 4096;
        let count = length
            .saturating_sub(offset)
            .min(backing.length.saturating_sub(index * 4096))
            .min(4096);
        if count == 0 {
            continue;
        }
        let mut bytes = [0; 4096];
        if paging::read_user_bytes_in(
            space.paging,
            mapping.address + (index * 4096) as u64,
            &mut bytes[..count],
        )
        .is_err()
            || crate::vfs::write_mapping_at(backing.file, offset, &bytes[..count]).is_err()
        {
            return false;
        }
    }
    !durable || crate::task::file_fault_io(|| crate::vfs::persist_mapping(backing.file)).is_ok()
}

/// Copy a bounded range of user memory for a debug/diagnostic reader (the GDB
/// memory-read boundary). Delegates entirely to the existing bounds- and
/// `USER_ACCESSIBLE`-checked `paging::read_user_bytes_in`; this wrapper exists
/// only because `AddressSpace::paging` is private to this module.
#[cfg(feature = "gdb-entry")]
pub(crate) fn read_user_memory(space: AddressSpace, address: u64, out: &mut [u8]) -> bool {
    paging::read_user_bytes_in(space.paging, address, out).is_ok()
}

/// Populate one absent page. Callers serialize this with process mapping updates.
pub fn populate_file_page(
    space: AddressSpace,
    mapping: &mut AnonymousMapping,
    address: u64,
    write: bool,
) -> bool {
    let Some(backing) = mapping.lazy else {
        return false;
    };
    if address < mapping.address
        || address >= mapping.address + mapping.size as u64
        || (write && !mapping.writable)
    {
        return false;
    }
    let index = ((address - mapping.address) / 4096) as usize;
    let bit = 1_u16 << index;
    if mapping.resident & bit != 0 {
        return false;
    }
    let page = mapping.address + (index * 4096) as u64;
    if let Some(slot) = mapping.swap_slots[index] {
        let mut bytes = [0; 4096];
        if !crate::swap::read_page(slot, &mut bytes)
            || !paging::map_private_frame_from_bytes(space.paging, page, &bytes, mapping.writable)
        {
            return false;
        }
        let _ = crate::swap::release_page(slot);
        mapping.swap_slots[index] = None;
        mapping.resident |= bit;
        mapping.dirty |= bit;
        return true;
    }
    let count = backing.length.saturating_sub(index * 4096).min(4096);
    if !crate::file_frames::map(
        space.paging,
        page,
        backing.file,
        backing.generation,
        backing.offset + index * 4096,
        count,
        backing.shared,
    ) {
        return false;
    }
    mapping.resident |= bit;
    true
}

pub fn mark_file_page_dirty(mapping: &mut AnonymousMapping, address: u64) -> bool {
    let Some(backing) = mapping.lazy else {
        return false;
    };
    if backing.shared
        || !mapping.writable
        || address < mapping.address
        || address >= mapping.address + mapping.size as u64
    {
        return false;
    }
    let index = ((address - mapping.address) / 4096) as usize;
    let bit = 1_u16 << index;
    if mapping.resident & bit == 0 {
        return false;
    }
    mapping.dirty |= bit;
    true
}

/// Evict one reconstructable file-backed resident page.
///
/// Clean private pages are discarded and refaulted from their retained backing
/// file. Dirty private pages are copied into a bounded swap slot before unmap.
/// Shared pages are copied back to the inode before unmap.
pub fn evict_file_page(space: AddressSpace, mapping: &mut AnonymousMapping, address: u64) -> bool {
    let Some(backing) = mapping.lazy else {
        return false;
    };
    if address < mapping.address || address >= mapping.address + mapping.size as u64 {
        return false;
    }
    let index = ((address - mapping.address) / 4096) as usize;
    let bit = 1_u16 << index;
    if mapping.resident & bit == 0 {
        return false;
    }
    let page = mapping.address + (index * 4096) as u64;
    let dirty_private = !backing.shared && mapping.dirty & bit != 0;
    let mut new_swap_slot = None;
    if dirty_private {
        let mut bytes = [0; 4096];
        if paging::read_user_bytes_in(space.paging, page, &mut bytes).is_err() {
            return false;
        }
        let Some(slot) = crate::swap::allocate_page(&bytes) else {
            return false;
        };
        new_swap_slot = Some(slot);
    } else if backing.shared {
        let count = backing.length.saturating_sub(index * 4096).min(4096);
        if count > 0 {
            let mut bytes = [0; 4096];
            if paging::read_user_bytes_in(space.paging, page, &mut bytes[..count]).is_err()
                || crate::vfs::write_mapping_at(
                    backing.file,
                    backing.offset + index * 4096,
                    &bytes[..count],
                )
                .is_err()
            {
                return false;
            }
        }
    }
    if paging::unmap_user_range_in(space.paging, page, 4096).is_err() {
        if let Some(slot) = new_swap_slot {
            let _ = crate::swap::release_page(slot);
        }
        return false;
    }
    if let Some(old) = mapping.swap_slots[index].take() {
        let _ = crate::swap::release_page(old);
    }
    if let Some(slot) = new_swap_slot {
        mapping.swap_slots[index] = Some(slot);
    }
    mapping.resident &= !bit;
    crate::file_frames::reclaim_unused();
    true
}

pub fn unmap_anonymous(address_space: AddressSpace, mapping: AnonymousMapping) -> bool {
    if let Some(backing) = mapping.lazy {
        if backing.shared && !sync_file_mapping(address_space, mapping, false) {
            return false;
        }
        for index in 0..mapping.size / 4096 {
            if mapping.resident & (1_u16 << index) != 0
                && paging::unmap_user_range_in(
                    address_space.paging,
                    mapping.address + (index * 4096) as u64,
                    4096,
                )
                .is_err()
            {
                return false;
            }
        }
        release_mapping_swap_slots(mapping);
        let closed = crate::vfs::close_open_file(backing.file).is_ok();
        crate::file_frames::reclaim_unused();
        closed
    } else {
        paging::unmap_user_range_in(address_space.paging, mapping.address, mapping.size).is_ok()
    }
}
pub fn destroy_process_address_space(
    address_space: AddressSpace,
    anonymous: [Option<AnonymousMapping>; MAX_ANONYMOUS_MAPPINGS],
) -> bool {
    for mapping in anonymous.into_iter().flatten() {
        if !unmap_anonymous(address_space, mapping) {
            return false;
        }
    }
    destroy(address_space)
}
pub fn destroy(address_space: AddressSpace) -> bool {
    let mut ranges = [(0, 0); MAX_IMAGE_MAPPINGS + 4 + MAX_DYNAMIC_MODULES];
    ranges[0] = (address_space.stack_base, UserStack::SIZE);
    for (range, mapping) in ranges[1..].iter_mut().zip(
        address_space.mappings[..address_space.mapping_count]
            .iter()
            .rev(),
    ) {
        *range = (mapping.start(), mapping.size());
    }
    let mut count = address_space.mapping_count + 1;
    if let Some(tls) = address_space.tls {
        ranges[count] = tls.range();
        count += 1;
        if let Some(template) = tls.template {
            ranges[count] = template;
            count += 1;
        }
    }
    for module in address_space
        .dynamic_modules
        .iter()
        .filter(|module| module.live && module.owns_mapping)
    {
        ranges[count] = (module.mapping_start, module.mapping_size);
        count += 1;
    }
    if let Some(large) = address_space.large_mapping {
        ranges[count] = (large.address, large.size);
        count += 1;
    }
    paging::destroy_user_address_space(address_space.paging, &ranges[..count]).is_ok()
}

pub fn clone_address_space(
    source: AddressSpace,
    anonymous: &[Option<AnonymousMapping>; MAX_ANONYMOUS_MAPPINGS],
) -> Option<AddressSpace> {
    let destination_paging = paging::create_user_address_space(source.stack_base)?;
    let destination = AddressSpace {
        paging: destination_paging,
        stack_base: source.stack_base,
        mmap_base: source.mmap_base,
        mappings: source.mappings,
        mapping_count: source.mapping_count,
        relro: source.relro,
        library_relro: source.library_relro,
        tls: source.tls,
        dynamic_modules: source.dynamic_modules,
        runtime_symbols: source.runtime_symbols,
        destructors: source.destructors,
        destructor_count: source.destructor_count,
        destructor_pending: source.destructor_pending,
        lifecycle_trampoline: source.lifecycle_trampoline,
        lazy_bindings: source.lazy_bindings,
        lazy_binding_count: source.lazy_binding_count,
        large_mapping: source.large_mapping,
    };
    let mut completed = [(0_u64, 0_usize);
        MAX_IMAGE_MAPPINGS + 3 + MAX_DYNAMIC_MODULES + MAX_ANONYMOUS_MAPPINGS * 16];
    let mut completed_count = 0;

    // Copy-on-write: share physical frames and mark writable ranges read-only.
    for mapping in &source.mappings[..source.mapping_count] {
        if paging::share_user_range_in(
            source.paging,
            destination.paging,
            mapping.start(),
            mapping.size(),
            mapping.writable,
            mapping.executable,
        )
        .is_err()
        {
            release_clone(destination.paging, &completed[..completed_count]);
            return None;
        }
        completed[completed_count] = (mapping.start(), mapping.size());
        completed_count += 1;
    }
    if paging::share_user_range_in(
        source.paging,
        destination.paging,
        source.stack_base,
        UserStack::SIZE,
        true,
        false,
    )
    .is_err()
    {
        release_clone(destination.paging, &completed[..completed_count]);
        return None;
    }
    completed[completed_count] = (source.stack_base, UserStack::SIZE);
    completed_count += 1;

    if let Some(tls) = source.tls {
        let (tls_start, tls_size) = tls.range();
        if paging::share_user_range_in(
            source.paging,
            destination.paging,
            tls_start,
            tls_size,
            true,
            false,
        )
        .is_err()
        {
            release_clone(destination.paging, &completed[..completed_count]);
            return None;
        }
        completed[completed_count] = (tls_start, tls_size);
        completed_count += 1;
        if let Some((start, size)) = tls.template {
            if paging::share_user_range_in(
                source.paging,
                destination.paging,
                start,
                size,
                false,
                false,
            )
            .is_err()
            {
                release_clone(destination.paging, &completed[..completed_count]);
                return None;
            }
            completed[completed_count] = (start, size);
            completed_count += 1;
        }
    }

    // Borrowed static TLS subranges were copied with InitialTls above.
    // Independently owned dynamic allocations need their own child mappings.
    for module in source
        .dynamic_modules
        .iter()
        .filter(|module| module.live && module.owns_mapping)
    {
        if paging::share_user_range_in(
            source.paging,
            destination.paging,
            module.mapping_start,
            module.mapping_size,
            true,
            false,
        )
        .is_err()
        {
            release_clone(destination.paging, &completed[..completed_count]);
            return None;
        }
        completed[completed_count] = (module.mapping_start, module.mapping_size);
        completed_count += 1;
    }

    for mapping in anonymous.iter().flatten() {
        for index in 0..mapping.size / 4096 {
            if mapping.lazy.is_some() && mapping.resident & (1_u16 << index) == 0 {
                continue;
            }
            let page = mapping.address + (index * 4096) as u64;
            let shared = mapping.lazy.is_some_and(|b| b.shared);
            let copied = if shared {
                paging::user_frame_in(source.paging, page).is_some_and(|frame| {
                    paging::map_file_frame(destination.paging, page, frame, true)
                })
            } else {
                paging::share_user_range_in(
                    source.paging,
                    destination.paging,
                    page,
                    4096,
                    mapping.writable,
                    false,
                )
                .is_ok()
            };
            if !copied {
                release_clone(destination.paging, &completed[..completed_count]);
                return None;
            }
            completed[completed_count] = (page, 4096);
            completed_count += 1;
        }
    }
    // Each child mapping owns its own backing reference, even with no resident pages.
    for (index, mapping) in anonymous.iter().enumerate() {
        if let Some(backing) = mapping.and_then(|m| m.lazy) {
            if crate::vfs::clone_open_file(backing.file).is_err() {
                for prior in anonymous[..index].iter().flatten() {
                    if let Some(backing) = prior.lazy {
                        let _ = crate::vfs::close_open_file(backing.file);
                    }
                }
                release_clone(destination.paging, &completed[..completed_count]);
                return None;
            }
        }
    }
    for (index, mapping) in anonymous.iter().flatten().copied().enumerate() {
        if share_mapping_swap_slots(mapping) {
            continue;
        }
        for prior in anonymous.iter().flatten().copied().take(index) {
            release_mapping_swap_slots(prior);
        }
        for mapping in anonymous.iter().flatten() {
            if let Some(backing) = mapping.lazy {
                let _ = crate::vfs::close_open_file(backing.file);
            }
        }
        release_clone(destination.paging, &completed[..completed_count]);
        return None;
    }
    // The large asset window is read-only in both spaces; share its frames
    // instead of copying a second font image on fork.
    if let Some(large) = source.large_mapping {
        if paging::share_user_range_in(
            source.paging,
            destination_paging,
            large.address,
            large.size,
            false,
            false,
        )
        .is_err()
        {
            release_clone(destination_paging, &completed[..completed_count]);
            return None;
        }
    }
    Some(destination)
}

fn release_clone(address_space: paging::AddressSpace, ranges: &[(u64, usize)]) {
    if ranges.is_empty() {
        let _ = paging::discard_empty_user_address_space(address_space);
    } else {
        let _ = paging::destroy_user_address_space(address_space, ranges);
    }
}

fn stage5_program(start: *const u8, end: *const u8) -> Option<&'static [u8]> {
    let len = (end as usize).checked_sub(start as usize)?;
    if len == 0 {
        return None;
    }
    // SAFETY: callers pass the linker-provided start/end symbols that bound an
    // immutable byte blob embedded in the kernel image. `len = end - start` was
    // computed with a checked subtraction and is non-zero, so the slice covers
    // exactly that in-image region, which is valid and lives for `'static`.
    Some(unsafe { core::slice::from_raw_parts(start, len) })
}

pub fn install_ip_executable() -> bool {
    let stub = stage5_program(
        core::ptr::addr_of!(wovenhat_ip_program_start),
        core::ptr::addr_of!(wovenhat_ip_program_end),
    );
    stub.and_then(build_stub_elf)
        .is_some_and(|elf| crate::vfs::create_read_only("/bin/ip", &elf).is_ok())
}
pub fn install_netstat_executable() -> bool {
    let stub = stage5_program(
        core::ptr::addr_of!(wovenhat_netstat_program_start),
        core::ptr::addr_of!(wovenhat_netstat_program_end),
    );
    stub.and_then(build_stub_elf)
        .is_some_and(|elf| crate::vfs::create_read_only("/bin/netstat", &elf).is_ok())
}
pub fn install_dns_executable() -> bool {
    let stub = stage5_program(
        core::ptr::addr_of!(wovenhat_dns_program_start),
        core::ptr::addr_of!(wovenhat_dns_program_end),
    );
    stub.and_then(build_stub_elf)
        .is_some_and(|elf| crate::vfs::create_read_only("/bin/dns", &elf).is_ok())
}
pub fn install_udp_executable() -> bool {
    let stub = stage5_program(
        core::ptr::addr_of!(wovenhat_udp_program_start),
        core::ptr::addr_of!(wovenhat_udp_program_end),
    );
    stub.and_then(build_stub_elf)
        .is_some_and(|elf| crate::vfs::create_read_only("/bin/udp", &elf).is_ok())
}
pub fn install_nc_executable() -> bool {
    let stub = stage5_program(
        core::ptr::addr_of!(wovenhat_nc_program_start),
        core::ptr::addr_of!(wovenhat_nc_program_end),
    );
    stub.and_then(build_stub_elf)
        .is_some_and(|elf| crate::vfs::create_read_only("/bin/nc", &elf).is_ok())
}

pub fn install_ping_executable() -> bool {
    let stub = stage5_program(
        core::ptr::addr_of!(wovenhat_ping_program_start),
        core::ptr::addr_of!(wovenhat_ping_program_end),
    );
    stub.and_then(build_stub_elf)
        .is_some_and(|elf| crate::vfs::create_read_only("/bin/ping", &elf).is_ok())
}

pub fn install_bin_executable() -> bool {
    let stub = stage5_program(
        core::ptr::addr_of!(wovenhat_bin_program_start),
        core::ptr::addr_of!(wovenhat_bin_program_end),
    );
    stub.and_then(build_stub_elf)
        .is_some_and(|elf| crate::vfs::create_read_only("/bin/bin", &elf).is_ok())
}

pub fn install_en_executable() -> bool {
    let stub = stage5_program(
        core::ptr::addr_of!(wovenhat_env_program_start),
        core::ptr::addr_of!(wovenhat_env_program_end),
    );
    stub.and_then(build_stub_elf)
        .is_some_and(|elf| crate::vfs::create_read_only("/bin/en", &elf).is_ok())
}

pub fn install_env_executable() -> bool {
    let stub = stage5_program(
        core::ptr::addr_of!(wovenhat_env_program_start),
        core::ptr::addr_of!(wovenhat_env_program_end),
    );
    stub.and_then(build_stub_elf)
        .is_some_and(|elf| crate::vfs::create_read_only("/bin/env", &elf).is_ok())
}

pub fn install_ps_executable() -> bool {
    let stub = stage5_program(
        core::ptr::addr_of!(wovenhat_ps_program_start),
        core::ptr::addr_of!(wovenhat_ps_program_end),
    );
    stub.and_then(build_stub_elf)
        .is_some_and(|elf| crate::vfs::create_read_only("/bin/ps", &elf).is_ok())
}
pub fn install_uptime_executable() -> bool {
    let stub = stage5_program(
        core::ptr::addr_of!(wovenhat_uptime_program_start),
        core::ptr::addr_of!(wovenhat_uptime_program_end),
    );
    stub.and_then(build_stub_elf)
        .is_some_and(|elf| crate::vfs::create_read_only("/bin/uptime", &elf).is_ok())
}

pub fn install_tcpd_executable() -> bool {
    let stub = stage5_program(
        core::ptr::addr_of!(wovenhat_tcpd_program_start),
        core::ptr::addr_of!(wovenhat_tcpd_program_end),
    );
    stub.and_then(build_stub_elf)
        .is_some_and(|elf| crate::vfs::create_read_only("/bin/tcpd", &elf).is_ok())
}

fn build_stub_elf(stub: &[u8]) -> Option<alloc::vec::Vec<u8>> {
    const PAYLOAD_OFFSET: usize = 4096;
    const PROGRAM_HEADER_OFFSET: usize = 64;
    let total_size = PAYLOAD_OFFSET.checked_add(stub.len())?;
    let mut bytes = alloc::vec![0_u8; total_size];
    bytes[..4].copy_from_slice(b"\x7fELF");
    bytes[4] = 2;
    bytes[5] = 1;
    bytes[6] = 1;
    write_u16(&mut bytes, 16, 2)?;
    write_u16(&mut bytes, 18, 0x3e)?;
    write_u32(&mut bytes, 20, 1)?;
    write_u64(&mut bytes, 24, USER_REGION_START)?;
    write_u64(&mut bytes, 32, PROGRAM_HEADER_OFFSET as u64)?;
    write_u16(&mut bytes, 52, 64)?;
    write_u16(&mut bytes, 54, 56)?;
    write_u16(&mut bytes, 56, 1)?;

    write_u32(&mut bytes, PROGRAM_HEADER_OFFSET, 1)?;
    write_u32(&mut bytes, PROGRAM_HEADER_OFFSET + 4, 5)?;
    write_u64(&mut bytes, PROGRAM_HEADER_OFFSET + 8, PAYLOAD_OFFSET as u64)?;
    write_u64(&mut bytes, PROGRAM_HEADER_OFFSET + 16, USER_REGION_START)?;
    write_u64(&mut bytes, PROGRAM_HEADER_OFFSET + 32, stub.len() as u64)?;
    // The generated user programs started as sub-page stubs, but the shell and
    // future userland binaries can grow beyond one 4 KiB page.  ELF requires
    // p_memsz >= p_filesz, so size the load segment dynamically and round it
    // up to a page boundary for the mapper.  Keep at least one page so the
    // original tiny-stub layout and self-tests remain valid.
    let memory_size = stub.len().max(USER_CODE_SIZE).checked_add(4095)? & !4095;
    write_u64(&mut bytes, PROGRAM_HEADER_OFFSET + 40, memory_size as u64)?;
    write_u64(&mut bytes, PROGRAM_HEADER_OFFSET + 48, 4096)?;
    bytes[PAYLOAD_OFFSET..].copy_from_slice(stub);
    Some(bytes)
}

fn write_u16(bytes: &mut [u8], offset: usize, value: u16) -> Option<()> {
    bytes
        .get_mut(offset..offset + 2)?
        .copy_from_slice(&value.to_le_bytes());
    Some(())
}

fn write_u32(bytes: &mut [u8], offset: usize, value: u32) -> Option<()> {
    bytes
        .get_mut(offset..offset + 4)?
        .copy_from_slice(&value.to_le_bytes());
    Some(())
}

fn write_u64(bytes: &mut [u8], offset: usize, value: u64) -> Option<()> {
    bytes
        .get_mut(offset..offset + 8)?
        .copy_from_slice(&value.to_le_bytes());
    Some(())
}

/// Durable writeback probe; an existing file is verified, never overwritten.
pub fn shared_disk_mmap_self_test() -> bool {
    x86_64::instructions::interrupts::without_interrupts(|| {
        const PATH: &str = "/mnt/vmsync.txt";
        const MARKER: &[u8] = b"WOVENHAT MSYNC OK\n";
        if !crate::storage::system_volume_writable() {
            return false;
        }
        if crate::vfs::stat(PATH).is_ok() {
            let mut bytes = [0; 64];
            return crate::task::file_fault_io(|| {
                crate::storage::read_disk_file(PATH, 0, &mut bytes)
            }) == Ok(MARKER.len())
                && &bytes[..MARKER.len()] == MARKER;
        }
        if crate::vfs::write_file(PATH, &[0; MARKER.len()]).is_err() {
            return false;
        }
        let Ok(file) = crate::vfs::open(PATH) else {
            return false;
        };
        let Some(root) = paging::create_user_address_space(USER_MMAP_START) else {
            let _ = crate::vfs::close_open_file(file);
            return false;
        };
        let space = AddressSpace {
            paging: root,
            stack_base: 0,
            mmap_base: USER_MMAP_START,
            mappings: [UserMapping::EMPTY; MAX_IMAGE_MAPPINGS],
            mapping_count: 0,
            relro: None,
            library_relro: [None; crate::elf::MAX_NEEDED_LIBRARIES],
            tls: None,
            dynamic_modules: [DynamicModule::EMPTY; MAX_DYNAMIC_MODULES],
            runtime_symbols: [None; MAX_RUNTIME_SYMBOLS],
            destructors: [0; crate::elf::MAX_SCOPE_IMAGES * crate::elf::MAX_LIFECYCLE_FUNCTIONS],
            destructor_count: 0,
            destructor_pending: false,
            lifecycle_trampoline: 0,
            lazy_bindings: [LazyBinding::EMPTY; MAX_LAZY_BINDINGS],
            lazy_binding_count: 0,
            large_mapping: None,
        };
        let anchor = USER_MMAP_START + 15 * USER_MMAP_STRIDE;
        if paging::map_user_range_in(root, anchor, 4096, false, false).is_err() {
            let _ = paging::discard_empty_user_address_space(root);
            let _ = crate::vfs::close_open_file(file);
            return false;
        }
        let mut passed = false;
        if let Some(mut mapping) = map_file_shared(space, 0, file, 0, MARKER.len()) {
            passed = populate_file_page(space, &mut mapping, USER_MMAP_START, true)
                && paging::write_user_bytes(root, mapping.address, MARKER).is_ok()
                && sync_file_mapping(space, mapping, true);
            passed &= unmap_anonymous(space, mapping);
        }
        passed &= paging::destroy_user_address_space(root, &[(anchor, 4096)]).is_ok();
        passed &= crate::vfs::close_open_file(file).is_ok();
        let mut bytes = [0; 64];
        passed
            && crate::task::file_fault_io(|| crate::storage::read_disk_file(PATH, 0, &mut bytes))
                == Ok(MARKER.len())
            && &bytes[..MARKER.len()] == MARKER
    })
}

pub fn disk_unlink_mmap_self_test() -> bool {
    x86_64::instructions::interrupts::without_interrupts(|| {
        const PATH: &str = "/mnt/vmpin.txt";
        let mut bytes = [0; 4096];
        if crate::vfs::stat(PATH).is_ok() {
            return crate::task::file_fault_io(|| {
                crate::storage::read_disk_file(PATH, 0, &mut bytes)
            }) == Ok(4096)
                && bytes == [66; 4096];
        }
        if crate::vfs::write_file(PATH, &[65; 4096]).is_err()
            || crate::task::file_fault_io(|| crate::storage::persist_path(PATH)).is_err()
            || crate::vfs::remove(PATH).is_err()
            || crate::vfs::create_disk_file(PATH, 4096).is_err()
        {
            return false;
        }
        let Ok(file) = crate::vfs::open(PATH) else {
            return false;
        };
        let Some(root) = paging::create_user_address_space(USER_MMAP_START) else {
            return false;
        };
        let space = AddressSpace {
            paging: root,
            stack_base: 0,
            mmap_base: USER_MMAP_START,
            mappings: [UserMapping::EMPTY; MAX_IMAGE_MAPPINGS],
            mapping_count: 0,
            relro: None,
            library_relro: [None; crate::elf::MAX_NEEDED_LIBRARIES],
            tls: None,
            dynamic_modules: [DynamicModule::EMPTY; MAX_DYNAMIC_MODULES],
            runtime_symbols: [None; MAX_RUNTIME_SYMBOLS],
            destructors: [0; crate::elf::MAX_SCOPE_IMAGES * crate::elf::MAX_LIFECYCLE_FUNCTIONS],
            destructor_count: 0,
            destructor_pending: false,
            lifecycle_trampoline: 0,
            lazy_bindings: [LazyBinding::EMPTY; MAX_LAZY_BINDINGS],
            lazy_binding_count: 0,
            large_mapping: None,
        };
        let anchor = USER_MMAP_START + 15 * USER_MMAP_STRIDE;
        if paging::map_user_range_in(root, anchor, 4096, false, false).is_err() {
            return false;
        }
        let Some(mut mapping) = map_file_lazy(space, 0, file, 0, 4096, false) else {
            return false;
        };
        let mut passed = crate::vfs::close_open_file(file).is_ok()
            && crate::vfs::remove(PATH).is_ok()
            && crate::vfs::write_file(PATH, &[66; 4096]).is_ok()
            && crate::task::file_fault_io(|| crate::storage::persist_path(PATH)).is_ok();
        passed &= populate_file_page(space, &mut mapping, USER_MMAP_START, false)
            && paging::read_user_bytes_in(root, mapping.address, &mut bytes).is_ok()
            && bytes == [65; 4096];
        passed &= unmap_anonymous(space, mapping);
        passed &= paging::destroy_user_address_space(root, &[(anchor, 4096)]).is_ok();
        passed
            && crate::task::file_fault_io(|| crate::storage::read_disk_file(PATH, 0, &mut bytes))
                == Ok(4096)
            && bytes == [66; 4096]
    })
}

pub fn shared_file_mmap_self_test() -> bool {
    const PATH: &str = "/tmp/shared-mmap-test";
    static DATA: [u8; 8193] = [65; 8193];
    let frames = crate::memory::stats().allocated_frames;
    let descriptors = crate::vfs::open_file_description_count();
    if crate::vfs::stat(PATH).is_ok() || crate::vfs::write_file(PATH, &DATA).is_err() {
        return false;
    }
    let Ok(file) = crate::vfs::open(PATH) else {
        return false;
    };
    let Some(root) = paging::create_user_address_space(USER_MMAP_START) else {
        return false;
    };
    let space = AddressSpace {
        paging: root,
        stack_base: 0,
        mmap_base: USER_MMAP_START,
        mappings: [UserMapping::EMPTY; MAX_IMAGE_MAPPINGS],
        mapping_count: 0,
        relro: None,
        library_relro: [None; crate::elf::MAX_NEEDED_LIBRARIES],
        tls: None,
        dynamic_modules: [DynamicModule::EMPTY; MAX_DYNAMIC_MODULES],
        runtime_symbols: [None; MAX_RUNTIME_SYMBOLS],
        destructors: [0; crate::elf::MAX_SCOPE_IMAGES * crate::elf::MAX_LIFECYCLE_FUNCTIONS],
        destructor_count: 0,
        destructor_pending: false,
        lifecycle_trampoline: 0,
        lazy_bindings: [LazyBinding::EMPTY; MAX_LAZY_BINDINGS],
        lazy_binding_count: 0,
        large_mapping: None,
    };
    let anchor = USER_MMAP_START + 15 * USER_MMAP_STRIDE;
    if paging::map_user_range_in(root, anchor, 4096, false, false).is_err() {
        return false;
    }
    let Some(mut first) = map_file_shared(space, 0, file, 0, DATA.len()) else {
        return false;
    };
    let Some(mut second) = map_file_shared(space, 1, file, 0, DATA.len()) else {
        return false;
    };
    let Some(mut private) = map_file_lazy(space, 2, file, 0, DATA.len(), true) else {
        return false;
    };
    let mut passed = populate_file_page(space, &mut first, USER_MMAP_START, true);
    let after_first = crate::memory::stats().allocated_frames;
    passed &= populate_file_page(space, &mut second, USER_MMAP_START + USER_MMAP_STRIDE, true);
    passed &= crate::memory::stats().allocated_frames == after_first
        && paging::user_frame_in(root, first.address)
            == paging::user_frame_in(root, second.address)
        && crate::file_frames::reclaim_unused() == 0;
    passed &= paging::write_user_bytes(root, first.address, &[66]).is_ok();
    let mut byte = [0];
    passed &= paging::read_user_bytes_in(root, second.address, &mut byte).is_ok() && byte == [66];
    passed &= crate::vfs::read_at(file, 0, &mut byte) == Ok(1) && byte == [66];
    passed &= populate_file_page(
        space,
        &mut private,
        USER_MMAP_START + 2 * USER_MMAP_STRIDE,
        false,
    );
    passed &= paging::read_user_bytes_in(root, private.address, &mut byte).is_ok() && byte == [66];
    passed &= paging::try_break_cow(root, private.address);
    passed &= paging::write_user_bytes(root, private.address, &[80]).is_ok();
    passed &= paging::read_user_bytes_in(root, first.address, &mut byte).is_ok() && byte == [66];
    passed &= paging::write_user_bytes(root, first.address, &[67]).is_ok();
    passed &= sync_file_mapping(space, first, false);
    passed &= crate::vfs::write_file(PATH, b"Z").is_ok();
    let mut tail = [9; 2];
    passed &=
        paging::read_user_bytes_in(root, second.address, &mut tail).is_ok() && tail == [90, 0];
    passed &= paging::read_user_bytes_in(root, private.address, &mut byte).is_ok() && byte == [80];
    // Truncated absent pages fault; existing shared pages have a zeroed tail.
    passed &= !populate_file_page(space, &mut first, USER_MMAP_START + 4096, false);
    passed &= crate::vfs::remove(PATH).is_ok() && crate::vfs::write_file(PATH, b"R").is_ok();
    passed &= sync_file_mapping(space, first, true);
    passed &= crate::vfs::read_all(PATH, &mut byte) == Ok(1) && byte == [82];
    passed &= crate::vfs::close_open_file(file).is_ok();
    passed &= unmap_anonymous(space, first);
    passed &= paging::read_user_bytes_in(root, second.address, &mut byte).is_ok() && byte == [90];
    passed &= unmap_anonymous(space, second) && unmap_anonymous(space, private);
    passed &= paging::destroy_user_address_space(root, &[(anchor, 4096)]).is_ok();
    passed &= crate::vfs::remove(PATH).is_ok();
    passed
        && crate::memory::stats().allocated_frames == frames
        && crate::vfs::open_file_description_count() == descriptors
}

/// Verify reservations are truly absent, and loading touches exactly one page.
pub fn lazy_file_mmap_self_test() -> bool {
    const PATH: &str = "/tmp/lazy-mmap-test";
    static DATA: [u8; 8193] = {
        let mut data = [65; 8193];
        data[3] = 0x33;
        data
    };
    static CHANGED: [u8; 8193] = [66; 8193];
    let frames_before = crate::memory::stats().allocated_frames;
    let before = crate::vfs::open_file_description_count();
    if crate::vfs::stat(PATH).is_ok() || crate::vfs::write_file(PATH, &DATA).is_err() {
        return false;
    }
    let Ok(file) = crate::vfs::open(PATH) else {
        return false;
    };
    let Some(root) = paging::create_user_address_space(USER_MMAP_START) else {
        return false;
    };
    let space = AddressSpace {
        paging: root,
        stack_base: 0,
        mmap_base: USER_MMAP_START,
        mappings: [UserMapping::EMPTY; MAX_IMAGE_MAPPINGS],
        mapping_count: 0,
        relro: None,
        library_relro: [None; crate::elf::MAX_NEEDED_LIBRARIES],
        tls: None,
        dynamic_modules: [DynamicModule::EMPTY; MAX_DYNAMIC_MODULES],
        runtime_symbols: [None; MAX_RUNTIME_SYMBOLS],
        destructors: [0; crate::elf::MAX_SCOPE_IMAGES * crate::elf::MAX_LIFECYCLE_FUNCTIONS],
        destructor_count: 0,
        destructor_pending: false,
        lifecycle_trampoline: 0,
        lazy_bindings: [LazyBinding::EMPTY; MAX_LAZY_BINDINGS],
        lazy_binding_count: 0,
        large_mapping: None,
    };
    // Keep a teardown anchor while sparse mapping pages are removed individually.
    let anchor = USER_MMAP_START + 15 * USER_MMAP_STRIDE;
    if paging::map_user_range_in(root, anchor, 4096, false, false).is_err() {
        return false;
    }
    let reservation_frames = crate::memory::stats().allocated_frames;
    let Some(mut mapping) = map_file_lazy(space, 0, file, 0, DATA.len(), false) else {
        return false;
    };
    let mut passed = crate::memory::stats().allocated_frames == reservation_frames
        && mapping.resident == 0
        && paging::user_range_is_unmapped_in(root, mapping.address, mapping.size)
        && !populate_file_page(space, &mut mapping, USER_MMAP_START, true)
        && mapping.resident == 0
        && map_file_lazy(space, 1, file, 1, 1, true).is_none()
        && map_file_lazy(space, 1, file, 0, 0, true).is_none();
    passed &= crate::vfs::seek(file, 3) == Ok(3);
    passed &= populate_file_page(space, &mut mapping, USER_MMAP_START + 8192, false);
    let mut tail = [9; 8];
    passed &= crate::memory::stats().allocated_frames == reservation_frames + 1
        && mapping.resident == 4
        && paging::user_range_is_unmapped_in(root, mapping.address, 8192)
        && paging::user_range_has_protection_in(root, mapping.address + 8192, 4096, false, false)
        && paging::read_user_bytes_in(root, mapping.address + 8192, &mut tail).is_ok()
        && tail == [65, 0, 0, 0, 0, 0, 0, 0];
    passed &= evict_file_page(space, &mut mapping, USER_MMAP_START + 8192)
        && mapping.resident == 0
        && paging::user_range_is_unmapped_in(root, mapping.address + 8192, 4096)
        && crate::memory::stats().allocated_frames == reservation_frames;
    passed &= populate_file_page(space, &mut mapping, USER_MMAP_START + 8192, false)
        && mapping.resident == 4
        && paging::read_user_bytes_in(root, mapping.address + 8192, &mut tail).is_ok()
        && tail == [65, 0, 0, 0, 0, 0, 0, 0];
    let mut byte = [0];
    passed &= crate::vfs::read(file, &mut byte) == Ok(1) && byte == [0x33];
    passed &= crate::vfs::close_open_file(file).is_ok();
    passed &= crate::vfs::write_file(PATH, b"changed").is_ok();
    // Short backing reads fail atomically, retaining the absent PTE.
    passed &= !populate_file_page(space, &mut mapping, USER_MMAP_START, false)
        && paging::user_range_is_unmapped_in(root, mapping.address, 4096);
    passed &= crate::vfs::write_file(PATH, &CHANGED).is_ok();
    passed &= populate_file_page(space, &mut mapping, USER_MMAP_START, false);
    passed &= paging::read_user_bytes_in(root, mapping.address, &mut byte).is_ok() && byte == [66];
    passed &=
        paging::read_user_bytes_in(root, mapping.address + 8192, &mut byte).is_ok() && byte == [65];
    passed &= crate::vfs::remove(PATH).is_ok();
    passed &= crate::vfs::write_file(PATH, &DATA).is_ok();
    // Unlink removes the name, while the mapping retains the original node.
    // Recreating the same path must not redirect faults to the replacement.
    passed &= populate_file_page(space, &mut mapping, USER_MMAP_START + 4096, false);
    passed &=
        paging::read_user_bytes_in(root, mapping.address + 4096, &mut byte).is_ok() && byte == [66];
    passed &= unmap_anonymous(space, mapping);
    passed &= paging::destroy_user_address_space(root, &[(anchor, 4096)]).is_ok();
    passed &= crate::vfs::remove(PATH).is_ok();
    passed
        && crate::vfs::open_file_description_count() == before
        && crate::memory::stats().allocated_frames == frames_before
}

/// Verify dirty private lazy pages survive eviction through swap slots.
pub fn private_lazy_swap_self_test() -> bool {
    const PATH: &str = "/tmp/private-swap-mmap-test";
    static DATA: [u8; 8192] = [65; 8192];
    let frames_before = crate::memory::stats().allocated_frames;
    let descriptors_before = crate::vfs::open_file_description_count();
    if crate::vfs::stat(PATH).is_ok() || crate::vfs::write_file(PATH, &DATA).is_err() {
        return false;
    }
    let Ok(file) = crate::vfs::open(PATH) else {
        let _ = crate::vfs::remove(PATH);
        return false;
    };
    let Some(root) = paging::create_user_address_space(USER_MMAP_START) else {
        let _ = crate::vfs::close_open_file(file);
        let _ = crate::vfs::remove(PATH);
        return false;
    };
    let space = AddressSpace {
        paging: root,
        stack_base: 0,
        mmap_base: USER_MMAP_START,
        mappings: [UserMapping::EMPTY; MAX_IMAGE_MAPPINGS],
        mapping_count: 0,
        relro: None,
        library_relro: [None; crate::elf::MAX_NEEDED_LIBRARIES],
        tls: None,
        dynamic_modules: [DynamicModule::EMPTY; MAX_DYNAMIC_MODULES],
        runtime_symbols: [None; MAX_RUNTIME_SYMBOLS],
        destructors: [0; crate::elf::MAX_SCOPE_IMAGES * crate::elf::MAX_LIFECYCLE_FUNCTIONS],
        destructor_count: 0,
        destructor_pending: false,
        lifecycle_trampoline: 0,
        lazy_bindings: [LazyBinding::EMPTY; MAX_LAZY_BINDINGS],
        lazy_binding_count: 0,
        large_mapping: None,
    };
    let anchor = USER_MMAP_START + 15 * USER_MMAP_STRIDE;
    if paging::map_user_range_in(root, anchor, 4096, false, false).is_err() {
        let _ = paging::discard_empty_user_address_space(root);
        let _ = crate::vfs::close_open_file(file);
        let _ = crate::vfs::remove(PATH);
        return false;
    }
    let reservation_frames = crate::memory::stats().allocated_frames;
    let Some(mut mapping) = map_file_lazy(space, 0, file, 0, DATA.len(), true) else {
        let _ = paging::destroy_user_address_space(root, &[(anchor, 4096)]);
        let _ = crate::vfs::close_open_file(file);
        let _ = crate::vfs::remove(PATH);
        return false;
    };
    let page = mapping.address + 4096;
    let mut byte = [0];
    let mut passed = populate_file_page(space, &mut mapping, page, false)
        && paging::try_break_cow(root, page)
        && paging::write_user_bytes(root, page, &[90]).is_ok()
        && mark_file_page_dirty(&mut mapping, page)
        && paging::read_user_bytes_in(root, page, &mut byte).is_ok()
        && byte == [90]
        && crate::vfs::read_at(file, 4096, &mut byte) == Ok(1)
        && byte == [65];
    passed &= evict_file_page(space, &mut mapping, page)
        && mapping.resident == 0
        && paging::user_range_is_unmapped_in(root, page, 4096)
        && crate::memory::stats().allocated_frames == reservation_frames;
    passed &= populate_file_page(space, &mut mapping, page, false)
        && mapping.resident == 2
        && paging::read_user_bytes_in(root, page, &mut byte).is_ok()
        && byte == [90]
        && crate::vfs::read_at(file, 4096, &mut byte) == Ok(1)
        && byte == [65];
    passed &= unmap_anonymous(space, mapping);
    passed &= paging::destroy_user_address_space(root, &[(anchor, 4096)]).is_ok();
    passed &= crate::vfs::close_open_file(file).is_ok();
    passed &= crate::vfs::remove(PATH).is_ok();
    passed
        && crate::vfs::open_file_description_count() == descriptors_before
        && crate::memory::stats().allocated_frames == frames_before
}
/// Test real file mappings before scheduler-dependent boot tests.
pub fn file_mmap_self_test() -> bool {
    const PATH: &str = "/tmp/file-mmap-test";
    static DATA: [u8; 4103] = {
        let mut data = [5; 4103];
        data[3] = 0x33;
        data
    };
    if crate::vfs::stat(PATH).is_ok() || crate::vfs::write_file(PATH, &DATA).is_err() {
        return false;
    }
    let Ok(file) = crate::vfs::open(PATH) else {
        let _ = crate::vfs::remove(PATH);
        return false;
    };
    let Some(root) = paging::create_user_address_space(USER_MMAP_START) else {
        let _ = crate::vfs::close_open_file(file);
        let _ = crate::vfs::remove(PATH);
        return false;
    };
    let space = AddressSpace {
        paging: root,
        stack_base: 0,
        mmap_base: USER_MMAP_START,
        mappings: [UserMapping::EMPTY; MAX_IMAGE_MAPPINGS],
        mapping_count: 0,
        relro: None,
        library_relro: [None; crate::elf::MAX_NEEDED_LIBRARIES],
        tls: None,
        dynamic_modules: [DynamicModule::EMPTY; MAX_DYNAMIC_MODULES],
        runtime_symbols: [None; MAX_RUNTIME_SYMBOLS],
        destructors: [0; crate::elf::MAX_SCOPE_IMAGES * crate::elf::MAX_LIFECYCLE_FUNCTIONS],
        destructor_count: 0,
        destructor_pending: false,
        lifecycle_trampoline: 0,
        lazy_bindings: [LazyBinding::EMPTY; MAX_LAZY_BINDINGS],
        lazy_binding_count: 0,
        large_mapping: None,
    };
    let _ = crate::vfs::seek(file, 3);
    let Some(mapping) = map_file_private(space, 0, file, 0, DATA.len(), false) else {
        let _ = paging::discard_empty_user_address_space(root);
        let _ = crate::vfs::close_open_file(file);
        let _ = crate::vfs::remove(PATH);
        return false;
    };
    let mut byte = [0; 1];
    let mut tail = [9; 8];
    let mut passed = crate::vfs::read(file, &mut byte) == Ok(1)
        && byte == [0x33]
        && paging::user_range_has_protection_in(root, mapping.address, mapping.size, false, false)
        && paging::read_user_bytes_in(root, mapping.address + 4100, &mut tail).is_ok()
        && tail == [5, 5, 5, 0, 0, 0, 0, 0]
        && map_file_private(space, 1, file, 1, 1, false).is_none()
        && map_file_private(space, 1, file, 0, 0, false).is_none()
        && map_file_private(space, 1, file, 4096, 8, false).is_none();
    if let Some(offset_map) = map_file_private(space, 1, file, 4096, 7, false) {
        passed &= paging::read_user_bytes_in(root, offset_map.address, &mut tail).is_ok()
            && tail == [5, 5, 5, 5, 5, 5, 5, 0];
        passed &= unmap_anonymous(space, offset_map);
    } else {
        passed = false;
    }
    if let Some(private) = map_file_private(space, 2, file, 0, DATA.len(), true) {
        passed &=
            paging::user_range_has_protection_in(root, private.address, private.size, true, false);
        passed &= paging::write_user_bytes(root, private.address, &[0x42]).is_ok();
        passed &=
            paging::read_user_bytes_in(root, private.address, &mut byte).is_ok() && byte == [0x42];
        passed &=
            paging::read_user_bytes_in(root, mapping.address, &mut byte).is_ok() && byte == [5];
        passed &= crate::vfs::read_at(file, 0, &mut byte) == Ok(1) && byte == [5];
        passed &= unmap_anonymous(space, private);
    } else {
        passed = false;
    }
    passed &= crate::vfs::write_file(PATH, b"changed").is_ok();
    passed &= crate::vfs::close_open_file(file).is_ok();
    passed &= paging::read_user_bytes_in(root, mapping.address, &mut byte).is_ok() && byte == [5];
    passed &= paging::destroy_user_address_space(root, &[(mapping.address, mapping.size)]).is_ok();
    passed &= crate::vfs::remove(PATH).is_ok();

    passed
}

#[cfg(feature = "large-map-test")]
/// Focused gate for the bounded read-only asset window used by the system
/// font. It runs with a larger guest RAM budget so the 256 MiB stress matrix's
/// frame pressure cannot make this gate flaky.
pub fn large_mapping_self_test() -> bool {
    const PATH: &str = "/tmp/large-window-test";
    static DATA: [u8; USER_MMAP_MAX_SIZE + 7] = {
        let mut data = [0x5a; USER_MMAP_MAX_SIZE + 7];
        data[3] = 0xa5;
        data
    };
    if crate::vfs::stat(PATH).is_ok() || crate::vfs::write_file(PATH, &DATA).is_err() {
        return false;
    }
    let Ok(file) = crate::vfs::open(PATH) else {
        let _ = crate::vfs::remove(PATH);
        return false;
    };
    let Some(root) = paging::create_user_address_space(USER_MMAP_START) else {
        let _ = crate::vfs::close_open_file(file);
        let _ = crate::vfs::remove(PATH);
        return false;
    };
    let mut space = AddressSpace {
        paging: root,
        stack_base: 0,
        mmap_base: USER_MMAP_START,
        mappings: [UserMapping::EMPTY; MAX_IMAGE_MAPPINGS],
        mapping_count: 0,
        relro: None,
        library_relro: [None; crate::elf::MAX_NEEDED_LIBRARIES],
        tls: None,
        dynamic_modules: [DynamicModule::EMPTY; MAX_DYNAMIC_MODULES],
        runtime_symbols: [None; MAX_RUNTIME_SYMBOLS],
        destructors: [0; crate::elf::MAX_SCOPE_IMAGES * crate::elf::MAX_LIFECYCLE_FUNCTIONS],
        destructor_count: 0,
        destructor_pending: false,
        lifecycle_trampoline: 0,
        lazy_bindings: [LazyBinding::EMPTY; MAX_LAZY_BINDINGS],
        lazy_binding_count: 0,
        large_mapping: None,
    };
    let Some(mapping) = map_file_large_readonly(space, file, 0, DATA.len()) else {
        let _ = paging::discard_empty_user_address_space(root);
        let _ = crate::vfs::close_open_file(file);
        let _ = crate::vfs::remove(PATH);
        return false;
    };
    let mut bytes = [0u8; 4];
    let protection =
        paging::user_range_has_protection_in(root, mapping.address, mapping.size, false, false);
    let read = paging::read_user_bytes_in(root, mapping.address + 3, &mut bytes);
    space.set_large_mapping(Some(mapping));
    let second = map_file_large_readonly(space, file, 0, DATA.len());
    let unaligned = map_file_large_readonly(space, file, 1, 4096);
    let zero = map_file_large_readonly(space, file, 0, 0);
    let unmapped = unmap_large(space, mapping);
    let ok = protection
        && read.is_ok()
        && bytes == [0xa5, 0x5a, 0x5a, 0x5a]
        && second.is_none()
        && unaligned.is_none()
        && zero.is_none()
        && unmapped;
    let _ = paging::destroy_user_address_space(root, &[(mapping.address, mapping.size)]);
    let _ = crate::vfs::close_open_file(file);
    let _ = crate::vfs::remove(PATH);
    ok
}

global_asm!(
    r#"
.section .rodata.wovenhat_file_mmap_stub, "a"
.global wovenhat_file_mmap_start
.global wovenhat_file_mmap_end
wovenhat_file_mmap_start:
    sub rsp, 16
    mov eax, 2
    lea rdi, [rip + wovenhat_file_mmap_path]
    mov esi, 9
    int 0x80
    cmp rax, -1
    je wovenhat_file_mmap_fail
    mov rbx, rax
    mov eax, 27
    mov rdi, rbx
    mov esi, 3
    int 0x80
    cmp rax, 3
    jne wovenhat_file_mmap_fail
    mov eax, 58
    mov rdi, rbx
    mov esi, 24
    xor edx, edx
    int 0x80
    cmp rax, -1
    je wovenhat_file_mmap_fail
    mov r12, rax
    cmp dword ptr [r12], 0x636c6557
    jne wovenhat_file_mmap_fail
    cmp byte ptr [r12 + 24], 0
    jne wovenhat_file_mmap_fail
    xor eax, eax
    mov rdi, rbx
    mov rsi, rsp
    mov edx, 1
    int 0x80
    cmp rax, 1
    jne wovenhat_file_mmap_fail
    cmp byte ptr [rsp], 99
    jne wovenhat_file_mmap_fail
    mov eax, 58
    mov rdi, rbx
    mov esi, 1
    mov edx, 1
    int 0x80
    cmp rax, -1
    jne wovenhat_file_mmap_fail
    mov eax, 58
    mov edi, 1
    mov esi, 1
    xor edx, edx
    int 0x80
    cmp rax, -1
    jne wovenhat_file_mmap_fail
    // Writable private copy of read-only /etc/motd.
    mov eax, 59
    mov rdi, rbx
    mov esi, 24
    xor edx, edx
    int 0x80
    cmp rax, -1
    je wovenhat_file_mmap_fail
    mov r13, rax
    cmp dword ptr [r13], 0x636c6557
    jne wovenhat_file_mmap_fail
    mov byte ptr [r13], 88
    cmp byte ptr [r12], 87
    jne wovenhat_file_mmap_fail
    cmp byte ptr [r13 + 24], 0
    jne wovenhat_file_mmap_fail
    mov byte ptr [r13 + 4095], 90
    // fork shares private frames through COW; child writes must stay private.
    mov eax, 16
    int 0x80
    cmp rax, -1
    je wovenhat_file_mmap_fail
    test rax, rax
    jz wovenhat_file_mmap_child
    mov rbp, rax
wovenhat_file_mmap_wait:
    mov eax, 5
    mov rdi, rbp
    int 0x80
    cmp rax, -2
    jne wovenhat_file_mmap_reaped
    mov eax, 7
    int 0x80
    jmp wovenhat_file_mmap_wait
wovenhat_file_mmap_reaped:
    cmp rax, 42
    jne wovenhat_file_mmap_fail
    cmp byte ptr [r13], 88
    jne wovenhat_file_mmap_fail
    // After the child exits, restoring sole-owner write access must flush TLBs.
    mov byte ptr [r13], 90
    mov byte ptr [r13], 88
    // A second writable mapping starts with the unchanged file bytes.
    mov eax, 59
    mov rdi, rbx
    mov esi, 24
    xor edx, edx
    int 0x80
    cmp rax, -1
    je wovenhat_file_mmap_fail
    mov r14, rax
    cmp byte ptr [r14], 87
    jne wovenhat_file_mmap_fail
    mov eax, 9
    mov rdi, r14
    mov esi, 24
    int 0x80
    test rax, rax
    jne wovenhat_file_mmap_fail
    // The underlying descriptor still reads the original source.
    mov eax, 27
    mov rdi, rbx
    xor esi, esi
    int 0x80
    test rax, rax
    jne wovenhat_file_mmap_fail
    xor eax, eax
    mov rdi, rbx
    mov rsi, rsp
    mov edx, 1
    int 0x80
    cmp rax, 1
    jne wovenhat_file_mmap_fail
    cmp byte ptr [rsp], 87
    jne wovenhat_file_mmap_fail
    mov eax, 6
    mov rdi, rbx
    int 0x80
    test rax, rax
    jne wovenhat_file_mmap_fail
    cmp dword ptr [r12], 0x636c6557
    jne wovenhat_file_mmap_fail
    cmp byte ptr [r13], 88
    jne wovenhat_file_mmap_fail
    mov eax, 9
    mov rdi, r13
    mov esi, 24
    int 0x80
    test rax, rax
    jne wovenhat_file_mmap_fail
    mov eax, 9
    mov rdi, r12
    mov esi, 4097
    int 0x80
    cmp rax, -1
    jne wovenhat_file_mmap_fail
    mov eax, 9
    mov rdi, r12
    mov esi, 24
    int 0x80
    test rax, rax
    jne wovenhat_file_mmap_fail
    mov eax, 9
    mov rdi, r12
    mov esi, 24
    int 0x80
    cmp rax, -1
    jne wovenhat_file_mmap_fail
    // Lazy mappings: retain backing after close and leave holes across fork.
    mov eax, 2
    lea rdi, [rip + wovenhat_lazy_path]
    mov esi, 15
    int 0x80
    cmp rax, -1
    je wovenhat_file_mmap_fail
    mov rbx, rax
    mov eax, 60
    mov rdi, rbx
    mov esi, 8193
    xor edx, edx
    int 0x80
    cmp rax, -1
    je wovenhat_file_mmap_fail
    mov r12, rax
    mov eax, 61
    mov rdi, rbx
    mov esi, 8193
    xor edx, edx
    int 0x80
    cmp rax, -1
    je wovenhat_file_mmap_fail
    mov r13, rax
    mov eax, 60
    mov rdi, rbx
    mov esi, 8193
    xor edx, edx
    int 0x80
    cmp rax, -1
    je wovenhat_file_mmap_fail
    mov r14, rax
    mov eax, 6
    mov rdi, rbx
    int 0x80
    test rax, rax
    jne wovenhat_file_mmap_fail
    // First access is a store to an absent writable page.
    mov byte ptr [r13 + 4096], 88
    mov eax, 16
    int 0x80
    cmp rax, -1
    je wovenhat_file_mmap_fail
    test rax, rax
    jz wovenhat_lazy_child
    mov rbp, rax
wovenhat_lazy_wait:
    mov eax, 5
    mov rdi, rbp
    int 0x80
    cmp rax, -2
    jne wovenhat_lazy_reaped
    mov eax, 7
    int 0x80
    jmp wovenhat_lazy_wait
wovenhat_lazy_reaped:
    cmp rax, 42
    jne wovenhat_file_mmap_fail
    cmp byte ptr [r13 + 4096], 88
    jne wovenhat_file_mmap_fail
    // Child populated and changed this previously absent page privately.
    cmp byte ptr [r13 + 8192], 65
    jne wovenhat_file_mmap_fail
    cmp byte ptr [r13 + 8193], 0
    jne wovenhat_file_mmap_fail
    // Kernel copy_from_user must fault in this still-absent pathname page.
    mov eax, 2
    mov rdi, r12
    mov esi, 9
    int 0x80
    cmp rax, -1
    je wovenhat_file_mmap_fail
    mov rbx, rax
    // Kernel copy_to_user must fault in a still-absent writable page.
    xor eax, eax
    mov rdi, rbx
    mov rsi, r13
    mov edx, 1
    int 0x80
    cmp rax, 1
    jne wovenhat_file_mmap_fail
    cmp byte ptr [r13], 87
    jne wovenhat_file_mmap_fail
    cmp byte ptr [r12], 47
    jne wovenhat_file_mmap_fail
    mov eax, 6
    mov rdi, rbx
    int 0x80
    test rax, rax
    jne wovenhat_file_mmap_fail
    // Unmap untouched, partially populated, and fully populated lazy ranges.
    mov eax, 9
    mov rdi, r14
    mov esi, 8193
    int 0x80
    test rax, rax
    jne wovenhat_file_mmap_fail
    mov eax, 9
    mov rdi, r12
    mov esi, 8193
    int 0x80
    test rax, rax
    jne wovenhat_file_mmap_fail
    mov eax, 9
    mov rdi, r13
    mov esi, 8193
    int 0x80
    test rax, rax
    jne wovenhat_file_mmap_fail
    // Shared aliases and msync through the real syscall ABI.
    mov eax, 2
    lea rdi, [rip + wovenhat_shared_path]
    mov esi, 15
    int 0x80
    cmp rax, -1
    je wovenhat_file_mmap_fail
    mov rbx, rax
    mov byte ptr [rsp], 65
    mov eax, 10
    mov rdi, rbx
    mov rsi, rsp
    mov edx, 1
    int 0x80
    cmp rax, 1
    jne wovenhat_file_mmap_fail
    mov eax, 62
    mov rdi, rbx
    mov esi, 4096
    xor edx, edx
    int 0x80
    cmp rax, -1
    je wovenhat_file_mmap_fail
    mov r12, rax
    mov eax, 62
    mov rdi, rbx
    mov esi, 4096
    xor edx, edx
    int 0x80
    cmp rax, -1
    je wovenhat_file_mmap_fail
    mov r13, rax
    mov byte ptr [r12], 66
    cmp byte ptr [r13], 66
    jne wovenhat_file_mmap_fail
    mov eax, 16
    int 0x80
    cmp rax, -1
    je wovenhat_file_mmap_fail
    test rax, rax
    jz wovenhat_shared_child
    mov rbp, rax
wovenhat_shared_wait:
    mov eax, 5
    mov rdi, rbp
    int 0x80
    cmp rax, -2
    jne wovenhat_shared_reaped
    mov eax, 7
    int 0x80
    jmp wovenhat_shared_wait
wovenhat_shared_reaped:
    cmp rax, 42
    jne wovenhat_file_mmap_fail
    cmp byte ptr [r13], 67
    jne wovenhat_file_mmap_fail
    mov eax, 63
    lea rdi, [r12 + 1]
    mov esi, 4096
    int 0x80
    cmp rax, -1
    jne wovenhat_file_mmap_fail
    mov eax, 63
    mov rdi, r12
    mov esi, 4096
    int 0x80
    test rax, rax
    jne wovenhat_file_mmap_fail
    mov eax, 9
    mov rdi, r12
    mov esi, 4096
    int 0x80
    test rax, rax
    jne wovenhat_file_mmap_fail
    mov eax, 9
    mov rdi, r13
    mov esi, 4096
    int 0x80
    test rax, rax
    jne wovenhat_file_mmap_fail
    mov eax, 27
    mov rdi, rbx
    xor esi, esi
    int 0x80
    xor eax, eax
    mov rdi, rbx
    mov rsi, rsp
    mov edx, 1
    int 0x80
    cmp rax, 1
    jne wovenhat_file_mmap_fail
    cmp byte ptr [rsp], 67
    jne wovenhat_file_mmap_fail
    mov eax, 6
    mov rdi, rbx
    int 0x80
    test rax, rax
    jne wovenhat_file_mmap_fail
    lea rsi, [rip + wovenhat_file_mmap_pass]
    xor ebx, ebx
    jmp wovenhat_file_mmap_report
wovenhat_shared_child:
    mov byte ptr [r12], 67
    cmp byte ptr [r13], 67
    jne wovenhat_file_mmap_fail
    mov eax, 3
    mov edi, 42
    int 0x80
    jmp wovenhat_shared_child
wovenhat_lazy_child:
    cmp byte ptr [r13 + 4096], 88
    jne wovenhat_file_mmap_fail
    mov byte ptr [r13 + 4096], 89
    mov byte ptr [r13 + 8192], 90
    cmp byte ptr [r13 + 8192], 90
    jne wovenhat_file_mmap_fail
    cmp byte ptr [r12 + 8192], 65
    jne wovenhat_file_mmap_fail
    cmp byte ptr [r12 + 8193], 0
    jne wovenhat_file_mmap_fail
    mov eax, 3
    mov edi, 42
    int 0x80
    jmp wovenhat_lazy_child
wovenhat_file_mmap_child:
    cmp byte ptr [r13], 88
    jne wovenhat_file_mmap_fail
    mov byte ptr [r13], 89
    cmp byte ptr [r13], 89
    jne wovenhat_file_mmap_fail
    mov eax, 3
    mov edi, 42
    int 0x80
    jmp wovenhat_file_mmap_child
wovenhat_file_mmap_fail:
    lea rsi, [rip + wovenhat_file_mmap_bad]
    mov ebx, 1
wovenhat_file_mmap_report:
    mov eax, 1
    mov edi, 1
    mov edx, 16
    int 0x80
    mov eax, 3
    mov edi, ebx
    int 0x80
2:  jmp 2b
wovenhat_shared_path: .ascii "/tmp/mmap-share"
wovenhat_lazy_path: .ascii "/etc/mmap-pages"
wovenhat_file_mmap_path: .ascii "/etc/motd"
wovenhat_file_mmap_pass: .ascii "FILE MMAP: PASS\n"
wovenhat_file_mmap_bad: .ascii "FILE MMAP: FAIL\n"
wovenhat_file_mmap_end:
.previous
.global wovenhat_sys_mmap_file
wovenhat_sys_mmap_file:
    mov eax, 58
    int 0x80
    ret
.global wovenhat_sys_mmap_file_shared
wovenhat_sys_mmap_file_shared:
    mov eax, 62
    int 0x80
    ret
.global wovenhat_sys_msync
wovenhat_sys_msync:
    mov eax, 63
    int 0x80
    ret
.global wovenhat_sys_mmap_file_lazy
wovenhat_sys_mmap_file_lazy:
    mov eax, 60
    int 0x80
    ret
.global wovenhat_sys_mmap_file_lazy_writable
wovenhat_sys_mmap_file_lazy_writable:
    mov eax, 61
    int 0x80
    ret
.global wovenhat_sys_mmap_file_writable
wovenhat_sys_mmap_file_writable:
    mov eax, 59
    int 0x80
    ret
"#
);

pub fn install_file_mmap_test() -> bool {
    static LAZY_DATA: [u8; 8193] = {
        let mut data = [65; 8193];
        let path = b"/etc/motd";
        let mut index = 0;
        while index < path.len() {
            data[index] = path[index];
            index += 1;
        }
        data
    };
    if crate::vfs::stat("/etc/mmap-pages").is_err()
        && crate::vfs::create_read_only("/etc/mmap-pages", &LAZY_DATA).is_err()
    {
        return false;
    }
    if crate::vfs::stat("/tmp/mmap-share").is_err()
        && crate::vfs::write_file("/tmp/mmap-share", &[65; 4096]).is_err()
    {
        return false;
    }
    unsafe extern "C" {
        static wovenhat_file_mmap_start: u8;
        static wovenhat_file_mmap_end: u8;
    }
    // SAFETY: `wovenhat_*_start`/`_end` are linker symbols bounding an
    // immutable byte blob embedded in the kernel image (`end >= start`),
    // so the slice covers exactly that in-image region and lives for `'static`.
    let stub = unsafe {
        let start = &wovenhat_file_mmap_start as *const u8;
        let end = &wovenhat_file_mmap_end as *const u8;
        core::slice::from_raw_parts(start, end.offset_from(start) as usize)
    };
    build_stub_elf(stub)
        .is_some_and(|elf| crate::vfs::create_read_only("/bin/mmaptest", &elf).is_ok())
}
