//! The desktop session (Stage 20.15).
//!
//! A system-apps boot starts WovenShell as the session: it takes the
//! display and input focus, and its launcher lists the installed system
//! applications. F12 switches between the session and the kernel's
//! diagnostic console, which keeps working for testers (`note`, `savelog`,
//! `poweroff`): the compositor holds back the session's frames and the
//! terminal gets the display and the keyboard, then F12 hands both back.

use core::sync::atomic::{AtomicBool, AtomicU64, Ordering};

#[cfg(any(
    feature = "system-apps",
    feature = "stage20-12-test",
    feature = "stage20-15-test"
))]
use crate::capability::{Capability, CapabilitySet};

/// The session's process id; 0 before a session starts.
static SESSION: AtomicU64 = AtomicU64::new(0);
/// The session's process, to tell when it has exited.
#[cfg(feature = "system-apps")]
static SESSION_PROCESS: spin::Mutex<Option<crate::task::ProcessId>> = spin::Mutex::new(None);
static CONSOLE: AtomicBool = AtomicBool::new(false);

#[cfg(any(
    feature = "system-apps",
    feature = "stage20-12-test",
    feature = "stage20-15-test"
))]
/// Why the session could not start.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    /// The shell image is not a loadable program.
    Image,
    Spawn,
    Identity,
}

#[cfg(any(
    feature = "system-apps",
    feature = "stage20-12-test",
    feature = "stage20-15-test"
))]
/// What the session may do: draw, take input, talk to applications, read
/// the catalog, launch applications, play sound, turn the machine off, and
/// change the signed-in account's own PIN.
pub const CAPABILITIES: CapabilitySet = CapabilitySet::only(Capability::Console)
    .with(Capability::DisplayIo)
    .with(Capability::InputIo)
    .with(Capability::Ipc)
    .with(Capability::FileRead)
    .with(Capability::ProcessCreate)
    .with(Capability::AudioPlayback)
    .with(Capability::PowerControl)
    .with(Capability::AccountManage);

#[cfg(any(
    feature = "system-apps",
    feature = "stage20-12-test",
    feature = "stage20-15-test"
))]
/// Start WovenShell from `image` as the session. With accounts, it opens
/// at the sign-in screen.
pub fn start(image: &[u8], accounts: Option<&str>) -> Result<u64, Error> {
    #[cfg(feature = "system-apps")]
    let accounts = accounts.ok_or(Error::Identity)?;
    #[cfg(feature = "system-apps")]
    crate::identity_runtime::load_durable_or_accounts(accounts).map_err(|_| Error::Identity)?;
    #[cfg(feature = "system-apps")]
    let public_accounts = Some(crate::identity_runtime::PUBLIC_USERS_PATH);
    #[cfg(not(feature = "system-apps"))]
    let public_accounts = accounts;
    #[cfg(any(
        feature = "system-apps",
        feature = "stage20-12-test",
        feature = "stage20-15-test"
    ))]
    let settings = crate::vfs::stat("/etc/wovenhat/settings.json")
        .ok()
        .filter(|stat| stat.kind == crate::vfs::NodeKind::File)
        .map(|_| "/etc/wovenhat/settings.json");
    #[cfg(not(any(
        feature = "system-apps",
        feature = "stage20-12-test",
        feature = "stage20-15-test"
    )))]
    let settings: Option<&str> = None;
    // Build one bounded argv without allocating. The emulated demo uses the
    // existing flat renderer and reduced motion; other sessions retain their
    // established defaults and all profiles keep the 3D settings toggle.
    // Compile-time taskbar overrides let QEMU acceptance gates verify layout
    // preferences without inventing a writable settings path.
    let mut argv = [""; 13];
    let mut argc = 1;
    argv[0] = "/bin/woven-shell";
    if let Some(path) = public_accounts {
        argv[argc] = "--accounts";
        argv[argc + 1] = path;
        argc += 2;
    }
    if let Some(path) = settings {
        argv[argc] = "--settings";
        argv[argc + 1] = path;
        argc += 2;
    }
    if cfg!(feature = "hardware-demo") {
        argv[argc] = "--no-3d";
        argv[argc + 1] = "--reduced-motion";
        argc += 2;
    }
    if let Some(value) = option_env!("WOVENHAT_SHELL_TASKBAR_ALIGNMENT") {
        argv[argc] = "--taskbar-alignment";
        argv[argc + 1] = value;
        argc += 2;
    }
    if let Some(value) = option_env!("WOVENHAT_SHELL_TASKBAR_ICON_SIZE") {
        argv[argc] = "--taskbar-icon-size";
        argv[argc + 1] = value;
        argc += 2;
    }
    if let Some(value) = option_env!("WOVENHAT_SHELL_TASKBAR_AUTO_HIDE") {
        argv[argc] = "--taskbar-auto-hide";
        argv[argc + 1] = value;
        argc += 2;
    }
    let program = crate::userspace::load_elf_with_argv(image, &argv[..argc]).ok_or(Error::Image)?;
    let (pid, _, _) = crate::task::spawn_user_system_service("woven-shell", program, CAPABILITIES)
        .map_err(|_| Error::Spawn)?;
    CONSOLE.store(false, Ordering::Release);
    SESSION.store(pid.as_u64(), Ordering::Release);
    #[cfg(feature = "system-apps")]
    {
        *SESSION_PROCESS.lock() = Some(pid);
    }
    Ok(pid.as_u64())
}

/// Whether a session was started and its process has exited.
#[cfg(feature = "system-apps")]
#[allow(dead_code)]
pub fn ended() -> bool {
    SESSION_PROCESS
        .lock()
        .is_some_and(crate::task::process_exited)
}

/// The running session's process id.
pub fn active() -> Option<u64> {
    let pid = SESSION.load(Ordering::Acquire);
    (pid != 0 && crate::compositor::holder() == Some(pid)).then_some(pid)
}

/// The designated desktop-session process, including while its compositor is
/// hidden or it is still at the pre-authentication screen.
pub fn primary_process() -> Option<u64> {
    let pid = SESSION.load(Ordering::Acquire);
    (pid != 0).then_some(pid)
}

/// Whether the diagnostic console is showing instead of the session.
pub fn console_active() -> bool {
    CONSOLE.load(Ordering::Acquire)
}

/// F12: show the diagnostic console, or return to the session. Nothing
/// happens without a session.
pub fn toggle_console() {
    if active().is_none() {
        return;
    }
    let entering = !CONSOLE.load(Ordering::Acquire);
    CONSOLE.store(entering, Ordering::Release);
    if entering {
        crate::compositor::set_console(true);
        crate::terminal::clear();
        crate::terminal::write_bytes(
            b"WOVENHAT DIAGNOSTIC CONSOLE  (F12: BACK TO THE DESKTOP)\n",
        );
        #[cfg(not(feature = "qemu-test"))]
        {
            let mut status = [0; 768];
            let length = crate::storage::copy_usb_status(&mut status);
            if length != 0 {
                crate::terminal::write_bytes(&status[..length]);
            }
        }
        crate::terminal::write_bytes(b"> ");
        crate::serial::write_line(format_args!("[SESSION] diagnostic console"));
    } else {
        crate::compositor::set_console(false);
        crate::serial::write_line(format_args!("[SESSION] back to the desktop"));
    }
}
