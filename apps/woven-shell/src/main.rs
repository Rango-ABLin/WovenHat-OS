//! WovenShell: the WovenHat desktop.
//!
//! A userspace program that takes the compositor lease and runs the desktop:
//! a procedural wallpaper, a translucent taskbar with the WovenStart button,
//! one entry per window and a clock, a system tray, notification toasts,
//! client windows with title bars, and a pointer.
//!
//! # Drawing
//!
//! Client surfaces are capped at 320×240, so the desktop is never one
//! surface. The shell's own layers (desktop, title bars, toast, pointer) are
//! rendered in software into a [`Canvas`] in chunks of at most 320×40,
//! uploaded into one staging surface and blitted with a region blit.
//!
//! Every change becomes a repaint of an exposed rectangle, which recomposes
//! that rectangle completely, bottom to top: desktop, tray icons, each window
//! (title bar, then the client's shared surface copied with a region blit),
//! the toast, and the pointer. Region blits copy only the part of each layer
//! inside the rectangle, so nothing stacked above is overdrawn outside it.
//!
//! # Protocol
//!
//! Applications talk to the shell over IPC. Every message starts with a
//! four-byte tag:
//! - `WOPN`, token (u64), width (u16), height (u16), title (up to 24 bytes):
//!   open a window showing a surface the sender shared with the shell.
//! - `TRAY`, token (u64): show a 16×16 surface in the system tray.
//! - `NOTE`, text: show a notification toast for four seconds.
//! - `WPMV`, x (u16), y (u16): report a pointer move in client coordinates.
//! - `WPBT`, button (u8), pressed (u8), x (u16), y (u16): report a bounded
//!   client button edge in client coordinates.
//! - `WCAP`, version (u8 = 1): opt the sender's open window into cancellation.
//! - `WKV2`, version (u8 = 1): opt into the versioned `WKEY2` key protocol.
//!   Only opted-in windows receive `WKEY2`, key code and optional ASCII byte.
//! - `WREQ`, action (u8), optional payload: a bounded window-manager request
//!   from an opted-in owner. `SET_TITLE` carries up to 24 title bytes; `FOCUS`
//!   raises the sender's window. Both are authenticated against its surface.
//! - `WCAN`: cancel an opted-in client's pointer actions before a synthetic
//!   `WPBT` release when locking or leaving a workspace. Legacy clients get
//!   only the established release message.
//!
//! A surface is accepted only if the sender owns it: the token names its
//! owner, and the kernel enforces that name on every operation. A window or
//! icon goes away when its surface does, normally because its owner exited.
//! ASCII keystrokes go to the focused window's owner as one-byte messages.
//! Enter and Backspace use the bounded `WKEY` message (`WKEY`, code), keeping
//! special keys distinguishable from text without exposing input authority.
//!
//! A new window fades in: its opacity follows a [`Spring`] from 0 to 255,
//! and its title bar, client area and shadow are composed at that opacity.
//! While anything animates the shell runs a 20 ms frame clock; otherwise
//! 250 ms.
//!
//! The launcher panel and the toast are translucent over whatever lies
//! beneath, windows included: their background is region-blended, and their
//! border and text are an overlay drawn on the transparent key and copied with
//! a keyed blit, as is the pointer. Nothing is read back from the screen.
//!
//! Every window casts a soft shadow of two translucent bands, offset down and
//! right; the focused window sits higher, so its shadow falls further and
//! darker. Shadows stay off the taskbar.
//!
//! Windows change size by request: the shell sends the owner `WSIZ` with a
//! client size, and the owner answers `WRSZ` with a new surface of that size
//! (token, width, height), releasing the old one. Dropping a window on the
//! left or right edge snaps it to that half of the screen. F2 toggles
//! tiling: master and stack, the first window on the left half and the rest
//! sharing the right, re-tiled as windows open and close.
//!
//! A window is moved by dragging its title bar. Its close control sends the
//! owner `WCLS`, a request: the window goes when the owner releases its
//! surface, so an application can finish first, or decline.
//!
//! # Notification Center
//!
//! Every notification is kept after its toast expires: the last
//! [`MAX_NOTES`], newest first, each labelled with the sender's window title.
//! A badge beside the clock counts the unread ones. Clicking the clock opens
//! the Notification Center, a translucent panel listing them, and marks them
//! read; its Clear button empties the history.
//!
//! # Quick Settings
//!
//! The button left of the tray opens Quick Settings, a translucent panel of
//! toggles that act on the system today: the display scale (1x or 2x, with
//! every window laid out again at the new geometry), Do Not Disturb (no
//! toasts; notifications are still remembered and counted), and tiling (as
//! F2). Settings the system cannot act on yet are not offered.
//!
//! # Lock screen
//!
//! Quick Settings' last row locks the desktop. The lock screen covers
//! everything: no window is drawn, no keystroke reaches an application, and
//! a notification is remembered and counted but never shown. It shows the
//! time and a PIN prompt, with one masked dot per digit typed.
//!
//! The PIN is given with `--pin <digits>` and kept in the shell's own
//! memory: the kernel's secret vault needs the `Secrets` capability, which
//! the security model reserves for broker-granted applications and keeps out
//! of system services such as the shell. Attempts are compared in constant
//! time and typed digits are wiped after each one. Three wrong PINs in a row
//! lock entry out for five seconds. Without `--pin`, Enter unlocks: real
//! accounts and credentials come with the login manager.
//!
//! # Login
//!
//! With `--accounts <file>` the shell starts at a sign-in screen. The file
//! holds one local account per line, `name:salt-hex:hash-hex`, the hash
//! being `PBKDF2-HMAC-SHA256(PIN, salt, PBKDF2_ITERATIONS)` (see
//! `libwoven::accounts`); no PIN is stored.
//! Tab chooses the account, digits enter its PIN, Enter signs in, with the
//! same masking and lockout as the lock screen. Once signed in, the
//! account's name is shown in the taskbar, and the lock screen asks for that
//! account's PIN. The kernel identity service owns the authenticated session
//! and applies its credentials to this process.
//!
//! # Monitors
//!
//! With several monitors (a multi-head display), the desktop spans them
//! left to right. The first is the primary: the taskbar, panels, launcher,
//! new windows and tiling use it, while the wallpaper, pointer and window
//! dragging cover every monitor.
//!
//! # Workspaces
//!
//! Four workspaces, each with its own windows and stacking order. The
//! switcher left of the Quick Settings button shows them, the current one
//! highlighted; clicking one, or F3, switches. F4 moves the focused window
//! to the next workspace and follows it. Windows open on the current
//! workspace; tiling and the taskbar's window entries cover only it.
//!
//! # WovenStart
//!
//! The start button, or F1, opens the launcher: the applications listed in
//! `/share/applications`, filtered as you type. Enter or a click launches
//! one. Each catalog entry is a small file of `Name=` and `Exec=` lines;
//! `%p` in the command becomes the shell's process id, which is how a
//! launched application finds the shell. Launched applications are the
//! shell's children, and it reaps them as they exit.
//!
//! On a display at least 1280×800 the shell switches to display scale 2, so
//! the 5×7 font stays legible. With `--seconds` the clock shows seconds.
#![no_std]
#![no_main]

use core::cell::UnsafeCell;
use core::panic::PanicInfo;
use core::sync::atomic::Ordering;

use libwoven::graphics::{
    Camera, Color, DepthBuffer, Rect, Renderer, Vertex3, Vertex3Field, Vertex3Tex,
};
use libwoven::gui_protocol;
use libwoven::layout::{self, Frame};
use libwoven::semantic_search;
use libwoven::ui::DesignTokens;
use libwoven::{
    blend, font, process, rgb, wait, Args, Canvas, DateTime, FrameEvent, GraphicsSurface,
    InputEvent, Key, Spring,
};

libwoven::entry!(main);

mod tokens;
use tokens::*;
mod geometry;
use geometry::{Area, Dirty};
mod textures;
use textures::{CENTER_TEXTURE, QS_PANEL_TEXTURE, TILE, TILE_DEPTH_3D, TOAST_TEXTURE};
mod window_switcher;

/// The first desktop release keeps a small, curated set of shortcuts visible
/// so the desktop feels useful before the launcher is opened. The catalog
/// remains the source of truth: these names are resolved against it at click
/// time, so a missing package simply leaves the shortcut inert.
const DESKTOP_ICON_NAMES: [&str; 3] = ["WovenFiles", "WovenTerminal", "WovenStore"];
/// Default pinned taskbar applications; resolved against the installed catalog.
const DESKTOP_ICON_LABELS: [&str; 3] = ["Files", "Terminal", "Store"];

/// Application ids used by the bounded `woven.search` service, in that
/// service's own order. The launcher sorts its catalog by name, so ids must
/// never be used directly as grid indices.
const SEARCH_APP_NAMES: [&[u8]; 11] = [
    b"WovenCalculator",
    b"WovenTerminal",
    b"WovenFiles",
    b"WovenMonitor",
    b"WovenSettings",
    b"WovenSecurity",
    b"WovenEditor",
    b"WovenImages",
    b"WovenUpdate",
    b"WovenStore",
    b"WovenInstaller",
];
const DESKTOP_ICON_X: i32 = 24;
const DESKTOP_ICON_Y: i32 = 52;
const DESKTOP_ICON_STEP: i32 = 80;
const DESKTOP_ICON_SIZE: i32 = 40;

mod icons;
use icons::{app_icon, draw_app_icon};
use libwoven::icons::KitIcon;
mod status;
use status::{BatteryStatus, NetworkStatus, StatusSnapshot, VolumeStatus};
mod taskbar_prefs;
use taskbar_prefs::{Alignment, AutoHide, IconSize, TaskbarPrefs, AUTO_HIDE_HOLD};
mod pinned_apps;
use pinned_apps::{PinError, PinnedApps, MAX_PINNED as PIN_CAP};

/// Settings pages searchable from the launcher.
const SETTINGS_PAGES: [(&[u8], &[u8]); 8] = [
    (b"display", b"Display settings"),
    (b"graphics", b"Graphics settings"),
    (b"network", b"Network settings"),
    (b"sound", b"Sound settings"),
    (b"storage", b"Storage settings"),
    (b"accounts", b"Account settings"),
    (b"accessibility", b"Accessibility settings"),
    (b"personalization", b"Personalization settings"),
];

/// Discoverable commands (wh ...).
const DISCOVERABLE_COMMANDS: [(&[u8], &[u8]); 7] = [
    (b"wh system info", b"System information"),
    (b"wh graphics status", b"Graphics status"),
    (b"wh network diagnose", b"Network diagnostics"),
    (b"explorer .", b"Open Explorer here"),
    (b"terminal", b"Open terminal"),
    (b"calculator", b"Open calculator"),
    (b">files ", b"Search files"),
];

/// One taskbar group entry: a window on the current workspace, or a pinned
/// catalog app that is not running on it. A pinned app with a running window
/// shows that window's entry at the pin's position.
#[derive(Clone, Copy)]
enum TaskbarEntry {
    /// Window slot.
    Window(usize),
    /// Catalog app index.
    PinnedApp(usize),
}

/// Bounded system-status indicators in the taskbar tray. The module only
/// reads existing status calls and never adds a capability; see `status.rs`.
/// Quick Settings presents the same sampled values in its own panel.
const STATUS_ICONS: usize = 3;
const STATUS_SAMPLE_PERIOD: u64 = 2 * libwoven::time::TICKS_PER_SECOND;

/// Notifications remembered for the Notification Center.
const MAX_NOTES: usize = 8;
const CENTER_WIDTH: i32 = 220;
const CENTER_TITLE: &str = "Notifications";
const CENTER_CLEAR: &str = "Clear";
const QS_TITLE: &str = "Quick Settings";
/// Quick Settings panel, Win11-style: action grid + sliders + footer.
const QS_WIDTH: i32 = 400;
const QS_PADDING: i32 = 14;
const QS_GRID_COLS: usize = 3;
const QS_GRID_GAP: i32 = 10;
const QS_BUTTON_HEIGHT: i32 = 56;
const QS_BUTTON_RADIUS: usize = 10;
const QS_SLIDER_HEIGHT: i32 = 38;
const QS_SLIDER_GAP: i32 = 12;
const QS_SECTION_GAP: i32 = 10;
const QS_FOOTER_HEIGHT: i32 = 44;
/// Grid rows shown in the quick-action panel. Five rows hold the combined
/// action set from both reconciled Phase B branches (one spare cell).
const QS_GRID_ROWS: usize = 5;
/// Both branches' controls are retained: honest radios/power/display plus the
/// taskbar layout controls. The final grid cell is intentionally unused.
const QS_ACTIONS: usize = 14;

#[derive(Clone, Copy, PartialEq, Eq)]
enum QsAction {
    Wifi,
    Bluetooth,
    Airplane,
    BatterySaver,
    TaskbarAlign,
    FocusAssist,
    NightLight,
    TaskbarIconSize,
    Accessibility,
    DisplayScale,
    Tiling,
    ThreeD,
    Language,
    ChangePin,
}

const QS_ACTION_ORDER: [QsAction; QS_ACTIONS] = [
    QsAction::Wifi,
    QsAction::Bluetooth,
    QsAction::Airplane,
    QsAction::BatterySaver,
    QsAction::TaskbarAlign,
    QsAction::FocusAssist,
    QsAction::NightLight,
    QsAction::TaskbarIconSize,
    QsAction::Accessibility,
    QsAction::DisplayScale,
    QsAction::Tiling,
    QsAction::ThreeD,
    QsAction::Language,
    QsAction::ChangePin,
];

/// How dark the lock screen makes the wallpaper behind it.
const LOCK_DIM: u8 = 160;
const MAX_PIN: usize = 16;
/// Wrong PINs in a row before entry is locked out, and for how long.
const PIN_ATTEMPTS: u32 = 3;
const PIN_LOCKOUT: u64 = 5 * libwoven::time::TICKS_PER_SECOND;

/// Accounts the sign-in screen offers.
const MAX_ACCOUNTS: usize = 4;

/// Public login profile supplied by the kernel. Credential salts and
/// verifiers stay in the privileged identity authority and are never parsed
/// by WovenShell.
#[derive(Clone, Copy)]
struct PublicAccount {
    name: [u8; libwoven::accounts::MAX_NAME],
    name_len: usize,
}

impl PublicAccount {
    fn parse(line: &[u8]) -> Option<Self> {
        let line = line.strip_suffix(b"\r").unwrap_or(line);
        if line.is_empty()
            || line.len() > libwoven::accounts::MAX_NAME
            || !line.iter().all(|byte| (b' '..=b'~').contains(byte))
            || line.contains(&b':')
        {
            return None;
        }
        let mut account = Self {
            name: [0; libwoven::accounts::MAX_NAME],
            name_len: line.len(),
        };
        account.name[..line.len()].copy_from_slice(line);
        Some(account)
    }

    fn name(&self) -> &[u8] {
        &self.name[..self.name_len]
    }
}

/// Whether the locked screen is the sign-in screen, the lock screen, or the
/// signed-in account changing its own PIN.
#[derive(Clone, Copy, PartialEq, Eq)]
enum LockMode {
    SignIn,
    Lock,
    ChangePin,
}

/// A step of `LockMode::ChangePin`, in order.
#[derive(Clone, Copy, PartialEq, Eq)]
enum ChangePinStep {
    /// Verify the account's current PIN.
    Current,
    /// Collect the new PIN.
    New,
    /// Collect it again, and only proceed if the two match.
    Confirm,
}

/// What the lock screen's prompt says.
#[derive(Clone, Copy, PartialEq, Eq)]
enum LockPrompt {
    Enter,
    Wrong,
    LockedOut,
}

/// Characters of a `source: text` row that fit.
const CENTER_CHARS: usize = ((CENTER_WIDTH - 12) / font::ADVANCE) as usize;

const TILE_WIDTH: usize = 320;
const TILE_HEIGHT: usize = 40;

/// The shell wakes at least four times a second for the clock, the toast
/// timer and window liveness.
const FRAME_PERIOD: u64 = libwoven::time::TICKS_PER_SECOND / 4;
/// How long a resize may take before a vanished surface counts as an exit.
// A resize client may need to copy a bounded replacement Canvas before its
// WRSZ message reaches the shell on a slow, multi-CPU-free QEMU guest.
const RESIZE_GRACE: u64 = 5 * libwoven::time::TICKS_PER_SECOND;
/// The frame clock while something animates: 20 ms.
const ANIMATION_PERIOD: u64 = 2;
const KEY_ENTER: u8 = 1;
const KEY_BACKSPACE: u8 = 2;

/// The desktop's state, in .bss too: the user stack is 16 KiB, and the state
/// built in `main`'s frame, with the catalog loader's on top, overflowed it.
struct DesktopState(UnsafeCell<Desktop>);

// SAFETY: the shell is single-threaded, and `main` takes the only reference.
unsafe impl Sync for DesktopState {}

static DESKTOP: DesktopState = DesktopState(UnsafeCell::new(Desktop::INITIAL));

/// Exit with a numeric reason so the gate can tell which step failed.
fn fail(code: u64) -> ! {
    let _ = libwoven::print("woven-shell: failure at step ");
    let mut digits = [0u8; 20];
    let _ = libwoven::write(
        libwoven::syscall::STDOUT,
        libwoven::format_u64(code, &mut digits),
    );
    let _ = libwoven::print("\n");
    libwoven::exit(code)
}

fn log(parts: &[&[u8]]) {
    for part in parts {
        let _ = libwoven::write(libwoven::syscall::STDOUT, part);
    }
    let _ = libwoven::print("\n");
}

/// Wallpaper colour at `(x, y)` on a screen `height` pixels tall: a vertical
/// gradient with a basket-weave texture over it, alternating faint diagonal
/// light and dark bands at the `WEAVE_PITCH` interval.
fn wallpaper(x: i32, y: i32, height: i32) -> u32 {
    weave_color(wallpaper_base(y, height, high_contrast()), weave_band(x, y))
}

fn wallpaper_base(y: i32, height: i32, contrast: bool) -> u32 {
    if contrast {
        return 0;
    }
    let span = (height - 1).max(1);
    let t = (y.clamp(0, span) * 255 / span) as u8;
    blend(WALLPAPER_BOTTOM, WALLPAPER_TOP, t)
}

fn weave_band(x: i32, y: i32) -> usize {
    usize::from(((x + y) / WEAVE_PITCH) % 2 != 0)
}

fn weave_color(base: u32, band: usize) -> u32 {
    let tint = if band == 0 { WEAVE } else { WEAVE_SHADE };
    blend(tint, base, WEAVE_TINT_OPACITY)
}

/// Flat tiles visit each scanline in order. Compute its two weave colors
/// once and reuse them for all pixels, including tiles clipped to damage.
fn shade_flat_wallpaper(canvas: &mut Canvas<'_>, height: i32, contrast: bool, dimmed: bool) {
    let mut previous_y = None;
    let mut colors = [0; 2];
    canvas.shade(|x, y| {
        if previous_y != Some(y) {
            let base = wallpaper_base(y, height, contrast);
            colors = [weave_color(base, 0), weave_color(base, 1)];
            if dimmed {
                colors = colors.map(|color| blend(rgb(0, 0, 0), color, LOCK_DIM));
            }
            previous_y = Some(y);
        }
        colors[weave_band(x, y)]
    });
}

/// Clock text for `time`: `HH:MM`, or `HH:MM:SS` with `seconds`, and dashes
/// when the clock could not be read. Returns the bytes and their length.
fn clock_text(time: Option<DateTime>, seconds: bool) -> ([u8; 8], usize) {
    let digits = |value: u8| [b'0' + value / 10 % 10, b'0' + value % 10];
    let mut text = match time {
        Some(time) => {
            let [h0, h1] = digits(time.hour);
            let [m0, m1] = digits(time.minute);
            let [s0, s1] = digits(time.second);
            [h0, h1, b':', m0, m1, b':', s0, s1]
        }
        None => *b"--:--:--",
    };
    let length = if seconds { 8 } else { 5 };
    text[length..].fill(0);
    (text, length)
}

/// Login-screen date in an unambiguous, fixed-width form.
fn date_text(time: Option<DateTime>) -> [u8; 10] {
    let Some(time) = time else {
        return *b"---- -- --";
    };
    let year = time.year;
    [
        b'0' + ((year / 1000) % 10) as u8,
        b'0' + ((year / 100) % 10) as u8,
        b'0' + ((year / 10) % 10) as u8,
        b'0' + (year % 10) as u8,
        b'-',
        b'0' + time.month / 10,
        b'0' + time.month % 10,
        b'-',
        b'0' + time.day / 10,
        b'0' + time.day % 10,
    ]
}

/// Fill an already-allocated, already-zeroed catalog in place. Never builds
/// or returns a `Catalog` by value: at `MAX_TRANSLATIONS` entries it is
/// several KiB, and the user stack is 16 KiB (see `DesktopState`), so even a
/// transient by-value copy on the way into a static overflowed it.
fn fill_shell_catalog(catalog: &mut libwoven::i18n::Catalog, language: libwoven::i18n::Language) {
    use libwoven::i18n::Language;
    let entries: &[(&str, &str)] = match language {
        Language::English => &[
            ("sign_in", "Sign in"),
            ("locked", "Locked"),
            ("change_pin", "Change PIN"),
            ("current_pin", "Current PIN"),
            ("new_pin", "New PIN"),
            ("confirm_new_pin", "Confirm new PIN"),
            ("enter_pin", "Enter PIN"),
            ("wrong_pin", "Wrong PIN"),
            ("try_again_shortly", "Try again shortly"),
            // M5: the Overview taskbar and launcher overview
            // (new strings since M2/M3, not part of the already-accepted
            // lock-screen gates above).
            ("start", "Start"),
            ("type_to_search", "Type to search"),
            ("no_open_windows", "No open windows on this workspace"),
            ("pinned", "Pinned"),
            ("all_apps", "All apps"),
            ("network", "Network"),
            ("volume", "Volume"),
            ("battery", "Battery"),
            ("online", "Connected"),
            ("offline", "Offline"),
            ("unavailable", "Unavailable"),
            ("muted", "Muted"),
            ("not_available", "Not available"),
        ],
        Language::Chichewa => &[
            ("sign_in", "Lowani"),
            ("locked", "Yatsekedwa"),
            ("change_pin", "Sinthani PIN"),
            ("current_pin", "PIN Yamakono"),
            ("new_pin", "PIN Yatsopano"),
            ("confirm_new_pin", "Tsimikizani PIN Yatsopano"),
            ("enter_pin", "Lowetsani PIN"),
            ("wrong_pin", "PIN Yolakwika"),
            ("try_again_shortly", "Yesaninso Posachedwa"),
            ("start", "Yambani"),
            ("type_to_search", "Lembani kufunafuna"),
            ("no_open_windows", "Palibe mawindo otseguka pa gawo ili"),
            ("pinned", "Zokhazikika"),
            ("all_apps", "Mapulogalamu onse"),
            ("network", "Netiweki"),
            ("volume", "Voliyumu"),
            ("battery", "Batri"),
            ("online", "Yalumikizana"),
            ("offline", "Siyalumikizana"),
            ("unavailable", "Sikupezeka"),
            ("muted", "Yachetsetsedwa"),
            ("not_available", "Sikupezeka"),
        ],
        Language::Arabic => &[
            ("sign_in", "تسجيل الدخول"),
            ("locked", "مقفل"),
            ("change_pin", "تغيير الرقم السري"),
            ("current_pin", "الرقم السري الحالي"),
            ("new_pin", "الرقم السري الجديد"),
            ("confirm_new_pin", "تأكيد الرقم السري الجديد"),
            ("enter_pin", "أدخل الرقم السري"),
            ("wrong_pin", "الرقم السري غير صحيح"),
            ("try_again_shortly", "حاول مرة أخرى قريباً"),
            ("start", "ابدأ"),
            ("type_to_search", "اكتب للبحث"),
            ("no_open_windows", "لا توجد نوافذ مفتوحة في مساحة العمل"),
            ("pinned", "مثبت"),
            ("all_apps", "كل التطبيقات"),
            ("network", "الشبكة"),
            ("volume", "الصوت"),
            ("battery", "البطارية"),
            ("online", "متصل"),
            ("offline", "غير متصل"),
            ("unavailable", "غير متاح"),
            ("muted", "مكتوم"),
            ("not_available", "غير متاح"),
        ],
    };
    for (key, value) in entries {
        let _ = catalog.insert(key, value);
    }
}

/// Both shell catalogs (lock screen, taskbar, launcher overview),
/// const-initialized to `Catalog::new()` (an all-zero value LLVM places in
/// `.bss`, not `.data`) and filled in place on first use, so no by-value
/// `Catalog` is ever constructed on the stack.
struct ShellCatalogs {
    english: UnsafeCell<libwoven::i18n::Catalog>,
    chichewa: UnsafeCell<libwoven::i18n::Catalog>,
    arabic: UnsafeCell<libwoven::i18n::Catalog>,
    built: UnsafeCell<bool>,
}

// SAFETY: the shell is single-threaded, and `shell_catalog` takes the only reference.
unsafe impl Sync for ShellCatalogs {}

static SHELL_CATALOGS: ShellCatalogs = ShellCatalogs {
    english: UnsafeCell::new(libwoven::i18n::Catalog::new()),
    chichewa: UnsafeCell::new(libwoven::i18n::Catalog::new()),
    arabic: UnsafeCell::new(libwoven::i18n::Catalog::new()),
    built: UnsafeCell::new(false),
};

/// The shell's translatable strings for `language` -- the lock screen,
/// and, since M5, the taskbar and launcher overview -- built
/// once (lazily, in place) through `libwoven::i18n::Catalog` (Stage
/// 26.5). English values are byte-for-byte the literals every
/// already-accepted lock-screen gate expects, so the default language
/// changes nothing; Chichewa is a best-effort demo translation, not a
/// reviewed localization.
fn shell_catalog(language: libwoven::i18n::Language) -> &'static libwoven::i18n::Catalog {
    use libwoven::i18n::Language;
    // SAFETY: single-threaded; build-once guarded by `built`, and every
    // reference handed out is immutable.
    unsafe {
        if !*SHELL_CATALOGS.built.get() {
            fill_shell_catalog(&mut *SHELL_CATALOGS.english.get(), Language::English);
            fill_shell_catalog(&mut *SHELL_CATALOGS.chichewa.get(), Language::Chichewa);
            fill_shell_catalog(&mut *SHELL_CATALOGS.arabic.get(), Language::Arabic);
            *SHELL_CATALOGS.built.get() = true;
        }
        match language {
            Language::English => &*SHELL_CATALOGS.english.get(),
            Language::Chichewa => &*SHELL_CATALOGS.chichewa.get(),
            Language::Arabic => &*SHELL_CATALOGS.arabic.get(),
        }
    }
}

/// `bytes` as text, cut to `limit` characters; anything not printable ASCII
/// is shown as `?`, so the font's replacement box never appears.
fn label(bytes: &[u8], limit: usize, buffer: &mut [u8]) -> usize {
    let length = bytes.len().min(limit).min(buffer.len());
    for (slot, byte) in buffer.iter_mut().zip(&bytes[..length]) {
        *slot = if (b' '..=b'~').contains(byte) {
            *byte
        } else {
            b'?'
        };
    }
    length
}

/// `prefix + name` for a pin/unpin toast, truncated to the caller's buffer.
/// Catalog names are bounded ASCII, so this never escapes the buffer.
fn pin_text<'a>(prefix: &[u8], name: &[u8], buffer: &'a mut [u8; 48]) -> &'a str {
    let length = (prefix.len() + name.len()).min(buffer.len());
    buffer[..prefix.len()].copy_from_slice(prefix);
    buffer[prefix.len()..length].copy_from_slice(&name[..length - prefix.len()]);
    core::str::from_utf8(&buffer[..length]).unwrap_or("Pinned")
}

/// `bytes` as text, cut to the longest prefix that fits `max_width` at the
/// body size, with the same printable-ASCII substitution as [`label`].
fn truncate_to_width(bytes: &[u8], max_width: i32, buffer: &mut [u8; 64]) -> usize {
    let mut length = bytes.len().min(buffer.len());
    while length > 0 {
        let Ok(candidate) = core::str::from_utf8(&bytes[..length]) else {
            length -= 1;
            continue;
        };
        if libwoven::ui_text_width(candidate, BODY_TEXT) <= max_width {
            break;
        }
        length -= 1;
    }
    for (slot, byte) in buffer.iter_mut().zip(&bytes[..length]) {
        *slot = if (b' '..=b'~').contains(byte) {
            *byte
        } else {
            b'?'
        };
    }
    length
}

/// A one-pixel outline of `area` in `color`.
fn outline(canvas: &mut Canvas<'_>, area: Area, color: u32) {
    let (width, height) = (area.width as usize, area.height as usize);
    canvas.fill_rect(area.x, area.y, width, 1, color);
    canvas.fill_rect(area.x, area.y + area.height - 1, width, 1, color);
    canvas.fill_rect(area.x, area.y, 1, height, color);
    canvas.fill_rect(area.x + area.width - 1, area.y, 1, height, color);
}

/// Corner radius shared by window chrome, the taskbar, the Start button, and
/// toasts, so the desktop reads as one consistent style rather than a
/// patchwork of ad hoc roundings.
const CHROME_RADIUS: usize = 6;
/// A smaller radius for compact controls (the window close button) where the
/// full `CHROME_RADIUS` would look disproportionate.
const CHROME_RADIUS_SMALL: usize = 3;

/// The shared type scale. Sizes come from `libwoven::ui::DesignTokens` so the
/// shell's sign-in, taskbar, and window chrome agree with every WovenUI app.
const TOKENS: DesignTokens = DesignTokens::DEFAULT;
const BODY_TEXT: u16 = TOKENS.type_body;

fn rect_of(area: Area) -> Rect {
    Rect {
        x: area.x,
        y: area.y,
        width: area.width.max(0) as usize,
        height: area.height.max(0) as usize,
    }
}

fn color_of(packed: u32) -> Color {
    Color::rgb((packed >> 16) as u8, (packed >> 8) as u8, packed as u8)
}

/// A filled rounded rectangle in `area`, replacing a flat `fill_rect` call
/// with WovenGraphics's anti-aliased corner blending.
fn fill_rounded(canvas: &mut Canvas<'_>, area: Area, radius: usize, color: u32) {
    Renderer::new(canvas).rounded_rect(rect_of(area), radius, color_of(color));
}

/// A filled rounded rectangle with explicit opacity, for translucent chrome
/// (the sign-in/lock card) rather than a fully opaque fill.
fn fill_rounded_blended(
    canvas: &mut Canvas<'_>,
    area: Area,
    radius: usize,
    color: u32,
    opacity: u8,
) {
    Renderer::new(canvas).rounded_rect_blended(rect_of(area), radius, color_of(color), opacity);
}

/// A filled circle of `diameter` centred at `(center_x, center_y)`. A circle
/// is a square rounded rectangle whose radius is half its side, so this
/// reuses `rounded_rect` rather than adding a second corner-distance
/// implementation.
fn fill_circle(canvas: &mut Canvas<'_>, center_x: i32, center_y: i32, diameter: i32, color: u32) {
    let area = Area::new(
        center_x - diameter / 2,
        center_y - diameter / 2,
        diameter,
        diameter,
    );
    fill_rounded(canvas, area, (diameter / 2).max(0) as usize, color);
}

/// `color`, lightened toward white by `amount` (0..=255) -- used to derive a
/// gradient's lighter top stop from a single existing theme colour, so theme
/// swaps (e.g. high-contrast mode) only need to change one value.
fn lighten(color: u32, amount: u8) -> u32 {
    let mix = |channel: u8| {
        let headroom = 255 - channel;
        channel + ((u16::from(headroom) * u16::from(amount)) / 255) as u8
    };
    rgb(
        mix(((color >> 16) & 0xff) as u8),
        mix(((color >> 8) & 0xff) as u8),
        mix((color & 0xff) as u8),
    )
}

mod sign_in;
mod model;
use model::{load_catalog, matches, App, Child, Note, Toast, TrayIcon, Window};

mod painter;
use painter::Painter;

/// The desktop taskbar's launcher affordance. Opens WovenStart.
const START_LABEL: &str = "Start";
const TASKBAR_MARGIN: i32 = 12;
const TASKBAR_ENTRY_GAP: i32 = 4;
const TASKBAR_STATUS_SLOT: i32 = 26;
const START_ICON_SIZE: i32 = 22;

/// Bounded WovenStart menu. It stays above the bottom taskbar instead of
/// becoming a full-screen workspace/Activities overview.
const OVERVIEW_MARGIN: i32 = 18;
const OVERVIEW_SEARCH_HEIGHT: i32 = 40;
const OVERVIEW_CELL_HEIGHT: i32 = 42;
const OVERVIEW_CELL_GAP: i32 = 6;
const OVERVIEW_APP_ICON_SIZE: i32 = 24;
const OVERVIEW_FOOTER_HEIGHT: i32 = 32;
const OVERVIEW_TEXT_HEIGHT: i32 = font::HEIGHT as i32 * font::SCALE as i32;
const OVERVIEW_TEXT_ADVANCE: i32 = font::ADVANCE * font::SCALE as i32;

struct Desktop {
    /// The primary monitor's width; the taskbar spans it.
    width: i32,
    /// The whole desktop's width, across every monitor.
    desktop_width: i32,
    height: i32,
    seconds: bool,
    /// The time on screen, `None` if the clock could not be read.
    time: Option<DateTime>,
    clock_next_sample: u64,
    windows: [Option<Window>; MAX_WINDOWS],
    /// The current workspace's window slots bottom to top; the last is
    /// focused.
    stack: [usize; MAX_WINDOWS],
    stacked: usize,
    /// The current workspace, and every other workspace's saved stack.
    workspace: usize,
    saved: [([usize; MAX_WINDOWS], usize); WORKSPACES],
    /// Windows opened so far, for the cascade.
    opened: i32,
    tray: [Option<TrayIcon>; MAX_TRAY],
    toast: Option<Toast>,
    /// Remembered notifications, newest first.
    notes: [Option<Note>; MAX_NOTES],
    /// How many of them arrived since the Notification Center was last
    /// opened.
    unread: usize,
    center_open: bool,
    qs_open: bool,
    /// Do Not Disturb: notifications are remembered but raise no toast.
    dnd: bool,
    /// Bottom taskbar placement and entry size, from the installed settings.
    taskbar: TaskbarPrefs,
    /// Taskbar auto-hide state: the settings-seeded preference plus its
    /// reveal/hide timing. In-session state like pins: the shell holds
    /// `FileRead` and no settings-write path exists, so it resets to the
    /// record's value on the next boot.
    auto_hide: AutoHide,
    /// Bounded pinned catalog names, in pin order. Seeded from the installed
    /// settings record's `pinned_apps` value (absent: the curated defaults;
    /// empty: nothing pinned) and changed in-session by right-clicking a
    /// taskbar entry. The same list drives the Overview Dash. In-session state
    /// only: the shell process holds `FileRead` and no settings-write path
    /// exists, so pins honestly reset to the record's list on the next boot.
    pinned: PinnedApps,
    /// Brightness percentage for the quick-settings slider (0-100).
    brightness: u8,
    /// The display scale the shell set.
    scale: u32,
    /// Last sampled network/volume/battery state behind the tray indicators.
    status: StatusSnapshot,
    /// Tick at which the next bounded status re-sample is due.
    status_next_sample: u64,
    /// Installed settings path supplied by `--settings`, used for bounded
    /// live re-reads. The shell has `FileRead` only and never writes it.
    settings_path: [u8; 256],
    settings_path_len: usize,
    /// Last observed settings digest and the next bounded re-read tick.
    settings_hash: u64,
    settings_next_sample: u64,
    /// The lock screen's language. Defaults to English, which keeps the
    /// exact strings every already-accepted lock-screen gate expects;
    /// Quick Settings can switch it to Chichewa.
    language: libwoven::i18n::Language,
    /// Whether the desktop renders in 3D: the wallpaper and lock screen as
    /// a receding floor, the taskbar, title bars, and every floating panel
    /// (Quick Settings, launcher, Notification Center, toast) as tilted
    /// cards. Production sessions start in this mode; Quick Settings can
    /// still switch to the flat compatibility presentation.
    three_d: bool,
    /// Accessibility: skip the window-open fade-in animation, appearing at
    /// full opacity immediately. Defaults to off, matching
    /// `libwoven::accessibility::Settings::reduced_motion`'s own default.
    reduced_motion: bool,
    locked: bool,
    /// The PIN and its length, if one was given.
    pin: Option<([u8; MAX_PIN], usize)>,
    /// Digits typed at the lock screen so far.
    entry: [u8; MAX_PIN],
    entry_length: usize,
    failures: u32,
    lockout_until: libwoven::time::Ticks,
    prompt: LockPrompt,
    mode: LockMode,
    login_picker_open: bool,
    login_reveal_until: u64,
    login_dimmed: bool,
    login_artwork: Option<&'static [u8]>,
    accounts: [Option<PublicAccount>; MAX_ACCOUNTS],
    /// The account chosen on the sign-in screen.
    chosen: usize,
    /// The account signed in, if any.
    session: Option<usize>,
    /// Kernel-owned authentication token for the signed-in account.
    kernel_session: Option<libwoven::identity::SessionId>,
    /// Which step of changing the signed-in account's PIN is active, under
    /// `LockMode::ChangePin`.
    change_pin: Option<ChangePinStep>,
    /// The current PIN, verified at the `Current` step and kept only long
    /// enough to reach the `Confirm` step; wiped once the change completes,
    /// fails, or is cancelled.
    change_pin_old: [u8; MAX_PIN],
    change_pin_old_length: usize,
    /// The new PIN typed at the `New` step, kept to compare against the
    /// `Confirm` step's entry.
    change_pin_new: [u8; MAX_PIN],
    change_pin_new_length: usize,
    pointer: (i32, i32),
    pointer_visible: bool,
    /// The window being dragged, and where in it the pointer took hold.
    drag: Option<(usize, i32, i32)>,
    /// The client receiving the current primary-button click sequence.
    pointer_capture: Option<usize>,
    /// Whether windows are tiled.
    tiled: bool,
    apps: [Option<App>; MAX_APPS],
    app_count: usize,
    launcher_open: bool,
    // WeaveLaunch: view mode (false=grid, true=compact list)
    compact_view: bool,
    // WeaveLaunch: performance measurement
    launcher_open_tick: u64,
    // WeaveLaunch: performance tracking
    last_search_latency: u64,
    /// The first overview frame publishes the panel and search field; the
    /// app grid follows on the next frame so a cold paint cannot stall input.
    query: [u8; MAX_QUERY],
    search_generation: u64,
    // WeaveLaunch: search history
    search_history: [[u8; MAX_QUERY]; 8],
    search_history_lens: [usize; 8],
    search_history_count: usize,
    query_length: usize,
    /// Bounded hit list from the semantic search service, mapped to catalog
    /// indices. Empty means the service was unavailable or the query is empty.
    semantic_indices: [usize; MAX_APPS],
    semantic_count: usize,
    selected: usize,
    children: [Option<Child>; MAX_CHILDREN],
    // WeaveLaunch: recent activity
    recent_apps: [usize; 8],
    recent_count: usize,
    // WeaveLaunch: recent file for "Continue working"
    recent_file: [u8; 128],
    recent_file_len: usize,
    // WeaveLaunch: recent files list
    recent_files: [[u8; 128]; 8],
    recent_files_count: usize,
}

impl Desktop {
    /// The state before `main` fills in the display, options and catalog.
    const INITIAL: Desktop = Desktop {
        width: 0,
        desktop_width: 0,
        height: 0,
        seconds: false,
        time: None,
        clock_next_sample: 0,
        windows: [None; MAX_WINDOWS],
        stack: [0; MAX_WINDOWS],
        stacked: 0,
        workspace: 0,
        saved: [([0; MAX_WINDOWS], 0); WORKSPACES],
        opened: 0,
        tray: [None; MAX_TRAY],
        toast: None,
        notes: [None; MAX_NOTES],
        unread: 0,
        center_open: false,
        qs_open: false,
        dnd: false,
        taskbar: TaskbarPrefs::DEFAULT,
        auto_hide: AutoHide::off(),
        pinned: PinnedApps::curated(),
        brightness: 80,
        scale: 1,
        status: StatusSnapshot {
            network: NetworkStatus::Unavailable,
            volume: VolumeStatus::Unavailable,
            battery: BatteryStatus::Unavailable,
        },
        status_next_sample: 0,
        settings_path: [0; 256],
        settings_path_len: 0,
        settings_hash: 0,
        settings_next_sample: 0,
        language: libwoven::i18n::Language::English,
        // Production presentation is 3D by default. The 3D path still calls
        // the bounded 2D painters to populate textures before projecting
        // them through the software depth-tested renderer.
        // Start in the stable flat compositor path. 3D projection remains
        // available through Quick Settings, but must not be the default for
        // interactive desktop sessions where crisp text and window edges are
        // the primary contract.
        three_d: false,
        reduced_motion: false,
        locked: false,
        pin: None,
        entry: [0; MAX_PIN],
        entry_length: 0,
        failures: 0,
        lockout_until: 0,
        prompt: LockPrompt::Enter,
        mode: LockMode::SignIn,
        login_picker_open: false,
        login_reveal_until: 0,
        login_dimmed: false,
        login_artwork: None,
        accounts: [None; MAX_ACCOUNTS],
        chosen: 0,
        session: None,
        kernel_session: None,
        change_pin: None,
        change_pin_old: [0; MAX_PIN],
        change_pin_old_length: 0,
        change_pin_new: [0; MAX_PIN],
        change_pin_new_length: 0,
        pointer: (0, 0),
        pointer_visible: false,
        drag: None,
        pointer_capture: None,
        tiled: false,
        apps: [None; MAX_APPS],
        app_count: 0,
        launcher_open: false,
        compact_view: false,
        launcher_open_tick: 0,
        last_search_latency: 0,
        query: [0; MAX_QUERY],
        search_generation: 0,
        search_history: [[0; MAX_QUERY]; 8],
        search_history_lens: [0; 8],
        search_history_count: 0,
        query_length: 0,
        semantic_indices: [0; MAX_APPS],
        semantic_count: 0,
        selected: 0,
        children: [None; MAX_CHILDREN],
        recent_apps: [0; 8],
        recent_count: 0,
        recent_file: [0; 128],
        recent_file_len: 0,
        recent_files: [[0; 128]; 8],
        recent_files_count: 0,
    };

    fn screen(&self) -> Area {
        Area::new(0, 0, self.desktop_width, self.height)
    }

    /// The taskbar sits flush at the bottom edge of the screen. Keep this as a
    /// function so every layout calculation shares one chrome origin.
    fn taskbar_top(&self) -> i32 {
        (self.height - TASKBAR_HEIGHT).max(0)
    }

    fn taskbar(&self) -> Area {
        Area::new(0, self.taskbar_top(), self.width, TASKBAR_HEIGHT)
    }

    /// The screen's usable band for windows: everything when the bar is
    /// hidden, everything above the bar when it is not. Shared by every
    /// window-placement/clamp site (`work_area`, `open`, `resized`,
    /// `toggle_scale`, `drag_to_pointer`); the revealed bar simply draws
    /// over whatever a window placed in the freed strip.
    fn usable_band(&self) -> (i32, i32) {
        let height = if self.auto_hide.is_hidden() {
            self.height
        } else {
            (self.height - TASKBAR_HEIGHT).max(0)
        };
        (0, height)
    }

    fn taskbar_control(&self, x: i32, width: i32) -> Area {
        Area::new(
            x,
            self.taskbar_top() + (TASKBAR_HEIGHT - TASKBAR_CONTROL_HEIGHT) / 2,
            width,
            TASKBAR_CONTROL_HEIGHT,
        )
    }

    fn clock_area(&self) -> Area {
        self.taskbar_control(self.width - CLOCK_WIDTH - TASKBAR_MARGIN, CLOCK_WIDTH)
    }

    fn tray_area(&self, index: usize) -> Area {
        let x = self.qs_button().x - 6 - (index as i32 + 1) * (TRAY_ICON + TRAY_GAP);
        let y = self.taskbar_top() + (TASKBAR_HEIGHT - TRAY_ICON) / 2;
        Area::new(x, y, TRAY_ICON, TRAY_ICON)
    }

    /// Bottom-right, floating above the taskbar (Win11-style).
    fn toast_area(&self) -> Area {
        Area::new(
            (self.width - TOAST_WIDTH - TOAST_MARGIN).max(0),
            (self.taskbar_top() - TOAST_HEIGHT - TOAST_MARGIN).max(0),
            TOAST_WIDTH,
            TOAST_HEIGHT,
        )
    }

    fn cursor_area(&self) -> Area {
        if !self.pointer_visible {
            return Area::new(0, 0, 0, 0);
        }
        Area::new(self.pointer.0, self.pointer.1, CURSOR_WIDTH, CURSOR_HEIGHT)
    }

    /// Ask the bounded `woven.search` broker for application hits and cache
    /// them as catalog indices. A missing service or malformed reply simply
    /// leaves the semantic list empty so `filtered` keeps the local fallback.
    /// Service ids are its own catalog order, not the launcher's alphabetical
    /// grid order, so each hit is resolved by its application name.
    fn refresh_semantic_search(&mut self) {
        self.semantic_count = 0;
        if self.query_length == 0 {
            return;
        }
        let Ok(query) = core::str::from_utf8(&self.query[..self.query_length]) else {
            return;
        };
        let Ok(reply) = libwoven::search(query, 1) else {
            return;
        };
        for hit in
            reply.hits[..reply.hit_count.min(semantic_search::MAX_HITS as u8) as usize].iter()
        {
            if hit.kind != semantic_search::Kind::Application {
                continue;
            }
            let Some(name) = hit
                .id
                .checked_sub(1)
                .and_then(|id| SEARCH_APP_NAMES.get(id as usize))
            else {
                continue;
            };
            let Some(index) = self.apps[..self.app_count]
                .iter()
                .position(|app| app.is_some_and(|app| app.name() == *name))
            else {
                continue;
            };
            if self.semantic_count < MAX_APPS
                && !self.semantic_indices[..self.semantic_count].contains(&index)
            {
                self.semantic_indices[self.semantic_count] = index;
                self.semantic_count += 1;
            }
        }
        // Preserve the launcher's established catalog order: the service
        // ranks by score, but keyboard/pointer acceptance expects the same
        // grid position a substring filter would have produced.
        for outer in 1..self.semantic_count {
            let mut cursor = outer;
            while cursor > 0 && self.semantic_indices[cursor] < self.semantic_indices[cursor - 1] {
                self.semantic_indices.swap(cursor, cursor - 1);
                cursor -= 1;
            }
        }
        if self.semantic_count > 0 {
            log(&[b"woven-shell: semantic search hits"]);
        }
    }

    /// Catalog indices matching the query, in catalog order.
    fn filtered(&self) -> ([usize; MAX_APPS], usize) {
        let mut found = [0; MAX_APPS];
        let mut count = 0;
        if self.semantic_count > 0 {
            for &index in &self.semantic_indices[..self.semantic_count] {
                if self.apps[index].is_some() && count < MAX_APPS {
                    found[count] = index;
                    count += 1;
                }
            }
            return (found, count);
        }
        let query = &self.query[..self.query_length];
        // Command mode: query starts with '>'
        if self.query_length > 0 && self.query[0] == b'>' {
            return (found, 0);
        }
        // Two-pass: prefix matches first, then substring
        for (index, app) in self.apps[..self.app_count].iter().enumerate() {
            if app.is_some_and(|app| {
                let name = app.name();
                name.len() >= query.len()
                    && name[..query.len()].eq_ignore_ascii_case(query)
            }) && count < MAX_APPS {
                found[count] = index;
                count += 1;
            }
        }
        let prefix_count = count;
        for (index, app) in self.apps[..self.app_count].iter().enumerate() {
            if count >= MAX_APPS { break; }
            if found[..prefix_count].contains(&index) { continue; }
            if app.is_some_and(|app| matches(app.name(), query)) {
                found[count] = index;
                count += 1;
            }
        }
        (found, count)
    }

    /// M6: a real, measured search-filter latency number (not assumed),
    /// logged each time the query actually changes. Uses only the
    /// existing `libwoven::ticks()` clock and `log()` -- no new
    /// capability. `self.app_count` is the catalog size actually loaded
    /// this boot; report it alongside the latency, since the design
    /// brief's "over 64 apps" budget assumes `MAX_APPS` (64) entries and
    /// the demo catalog fixture currently has far fewer.
    fn log_search_latency(&mut self) {
        let start = libwoven::ticks();
        let (_, count) = self.filtered();
        let elapsed = libwoven::ticks().saturating_sub(start);
        self.last_search_latency = elapsed;
        let mut digits = [0u8; 20];
        let elapsed_text = libwoven::format_u64(elapsed, &mut digits);
        let mut count_digits = [0u8; 20];
        let count_text = libwoven::format_u64(count as u64, &mut count_digits);
        let mut catalog_digits = [0u8; 20];
        let catalog_text = libwoven::format_u64(self.app_count as u64, &mut catalog_digits);
        log(&[
            b"woven-shell: search latency ticks=",
            elapsed_text,
            b" matches=",
            count_text,
            b" catalog=",
            catalog_text,
        ]);
    }

    fn taskbar_start_width(&self) -> i32 {
        let label = shell_catalog(self.language).lookup("start", START_LABEL);
        40 + (font::text_width(label) as i32 * font::SCALE as i32)
    }

    fn taskbar_app_band(&self) -> (i32, i32) {
        let last_workspace = self.workspace_area(WORKSPACES - 1);
        let left = last_workspace.x + last_workspace.width + TASKBAR_MARGIN + 4;
        let tray_left = self
            .tray
            .iter()
            .rposition(Option::is_some)
            .map_or(self.qs_button().x, |index| self.tray_area(index).x);
        let right = tray_left - TASKBAR_MARGIN;
        (left, right)
    }

    fn taskbar_app_geometry(&self, count: usize) -> (Area, i32, usize) {
        let (left, right) = self.taskbar_app_band();
        let start_width = self.taskbar_start_width();
        let available = (right - left - start_width - 8).max(0);
        let preferred = self.taskbar.icon_size.entry_width();
        let minimum = 30;
        let fit = ((available + TASKBAR_ENTRY_GAP) / (minimum + TASKBAR_ENTRY_GAP)) as usize;
        let visible = count.min(fit);
        let width = preferred.min(
            ((available + TASKBAR_ENTRY_GAP) / visible.max(1) as i32 - TASKBAR_ENTRY_GAP)
                .max(minimum),
        );
        let group = if visible == 0 {
            start_width
        } else {
            start_width + 8 + visible as i32 * (width + TASKBAR_ENTRY_GAP) - TASKBAR_ENTRY_GAP
        };
        let x = match self.taskbar.alignment {
            Alignment::Center => ((self.width - group) / 2).clamp(left, (right - group).max(left)),
            Alignment::Left => left,
        };
        (self.taskbar_control(x, start_width), width, visible)
    }

    fn taskbar_entry_area(&self, start: Area, width: i32, index: usize) -> Area {
        let x = start.x + start.width + 8 + index as i32 * (width + TASKBAR_ENTRY_GAP);
        self.taskbar_control(x, width)
    }

    fn panel_damage_area(&self) -> Area {
        self.overview_area()
    }

    /// Floating Start panel above the taskbar. Empty while closed.
    fn overview_area(&self) -> Area {
        if !self.launcher_open {
            return Area::new(0, 0, 0, 0);
        }
        let width = (self.width - 32).clamp(0, 676);
        let height = (self.taskbar_top() - 20).clamp(0, 426);
        let x = match self.taskbar.alignment {
            Alignment::Center => (self.width - width) / 2,
            Alignment::Left => self.taskbar_app_band().0.min(self.width - width - 16),
        };
        Area::new(x, self.taskbar_top() - height - 10, width, height)
    }

    fn overview_search_area(&self) -> Area {
        let panel = self.overview_area();
        Area::new(
            panel.x + OVERVIEW_MARGIN,
            panel.y + OVERVIEW_MARGIN,
            panel.width - 2 * OVERVIEW_MARGIN,
            OVERVIEW_SEARCH_HEIGHT,
        )
    }

    fn overview_cols(&self) -> usize {
        ((self.overview_search_area().width + OVERVIEW_CELL_GAP) / 164).clamp(1, 3) as usize
    }

    fn overview_cell_area(&self, top: i32, index: usize) -> Area {
        let search = self.overview_search_area();
        let cols = self.overview_cols();
        let width = (search.width - (cols as i32 - 1) * OVERVIEW_CELL_GAP) / cols as i32;
        let x = search.x + (index % cols) as i32 * (width + OVERVIEW_CELL_GAP);
        let y = top + (index / cols) as i32 * (OVERVIEW_CELL_HEIGHT + OVERVIEW_CELL_GAP);
        Area::new(x, y, width, OVERVIEW_CELL_HEIGHT)
    }

    fn overview_pinned_top(&self) -> i32 {
        let search = self.overview_search_area();
        search.y + search.height + 40
    }

    fn overview_pins(&self) -> ([usize; PIN_CAP], usize) {
        let mut apps = [0; PIN_CAP];
        let mut count = 0;
        let panel = self.overview_area();
        let row_stride = OVERVIEW_CELL_HEIGHT + OVERVIEW_CELL_GAP;
        let available = panel.y + panel.height
            - OVERVIEW_FOOTER_HEIGHT
            - self.overview_pinned_top()
            - 30
            - OVERVIEW_CELL_HEIGHT;
        let limit = ((available / row_stride).max(0) as usize * self.overview_cols()).min(PIN_CAP);
        for index in 0..self.pinned.len() {
            if count == limit {
                break;
            }
            if let Some(app) = self
                .pinned
                .get(index)
                .and_then(|name| self.app_by_name(name.as_bytes()))
            {
                apps[count] = app;
                count += 1;
            }
        }
        (apps, count)
    }

    fn overview_grid_top(&self, pins: usize) -> i32 {
        if self.query_length > 0 || pins == 0 {
            return self.overview_pinned_top();
        }
        self.overview_pinned_top()
            + pins.div_ceil(self.overview_cols()) as i32
                * (OVERVIEW_CELL_HEIGHT + OVERVIEW_CELL_GAP)
            + 30
    }

    fn overview_page_size(&self, grid_top: i32) -> usize {
        let panel = self.overview_area();
        let available = panel.y + panel.height - OVERVIEW_FOOTER_HEIGHT - 6 - grid_top;
        let rows =
            ((available + OVERVIEW_CELL_GAP) / (OVERVIEW_CELL_HEIGHT + OVERVIEW_CELL_GAP)).max(1);
        rows as usize * self.overview_cols()
    }

    fn overview_page_controls(&self) -> (Area, Area) {
        let panel = self.overview_area();
        let y = panel.y + panel.height - OVERVIEW_FOOTER_HEIGHT;
        let left = Area::new(panel.x + OVERVIEW_MARGIN, y, 106, 26);
        let right = Area::new(panel.x + panel.width - OVERVIEW_MARGIN - 88, y, 88, 26);
        (left, right)
    }

    /// Open or close the launcher. Returns the area to repaint.
    fn toggle_launcher(&mut self) -> Area {
        let closing = self.launcher_open;
        let mut before = self.panel_damage_area().union(self.taskbar());
        if !self.launcher_open && (self.center_open || self.qs_open) {
            // Only one panel at a time.
            before = before
                .union(self.center_area())
                .union(self.qs_area())
                .union(self.qs_button());
            self.center_open = false;
            self.qs_open = false;
        }
        self.launcher_open = !self.launcher_open;
        self.query_length = 0;
        self.semantic_count = 0;
        self.selected = 0;
        if self.launcher_open {
            self.launcher_open_tick = libwoven::ticks();
            log(&[b"woven-shell: launcher opened"]);
            // Load persisted pins
            if let Ok(desc) = libwoven::open("/tmp/.wovenhat_pins") {
                let mut pbuf = [0u8; 256];
                if let Ok(n) = libwoven::read(desc, &mut pbuf) {
                    if n > 0 {
                        if let Ok(pins_str) = core::str::from_utf8(&pbuf[..n]) {
                            self.pinned = PinnedApps::from_setting(Some(pins_str));
                        }
                    }
                }
                let _ = libwoven::close(desc);
            }
            // Read recent file
            if let Ok(desc) = libwoven::open("/tmp/.wovenhat_last_file") {
                let mut rbuf = [0u8; 128];
                if let Ok(n) = libwoven::read(desc, &mut rbuf) {
                    if n > 0 {
                        self.recent_file[..n].copy_from_slice(&rbuf[..n]);
                        self.recent_file_len = n;
                    }
                }
                let _ = libwoven::close(desc);
            }
            // Read recent files list
            if let Ok(desc) = libwoven::open("/tmp/.wovenhat_recent_files") {
                let mut rbuf = [0u8; 2048];
                if let Ok(n) = libwoven::read(desc, &mut rbuf) {
                    if n > 0 {
                        let mut idx = 0usize;
                        let mut count = 0usize;
                        let mut line_start = 0usize;
                        while idx <= n && count < 8 {
                            if idx == n || rbuf[idx] == b'\n' {
                                let line_len = idx - line_start;
                                if line_len > 0 && line_len <= 128 {
                                    self.recent_files[count][..line_len].copy_from_slice(&rbuf[line_start..line_start + line_len]);
                                    for j in line_len..128 { self.recent_files[count][j] = 0; }
                                    count += 1;
                                }
                                line_start = idx + 1;
                            }
                            idx += 1;
                        }
                        self.recent_files_count = count;
                    }
                }
                let _ = libwoven::close(desc);
            }
            let elapsed = libwoven::ticks().saturating_sub(self.launcher_open_tick);
            let mut buf = [0u8; 20];
            let elapsed_str = libwoven::format_u64(elapsed, &mut buf);
            log(&[b"woven-shell: launcher closed, open duration ticks=", elapsed_str]);
        }
        // A close must restore every pixel under the projected card. The
        // launcher is a foreground mode switch, so a full recomposition is
        // bounded and prevents stale projected corners or icon glyphs.
        if closing {
            before.union(self.screen())
        } else {
            before.union(self.panel_damage_area())
        }
    }

    /// Launch catalog entry `index` and close the launcher. A failure is
    /// reported in a toast. Returns the area to repaint.
    fn launch(&mut self, index: usize) -> Area {
        self.toggle_launcher().union(self.start_app(index))
    }

    /// Start catalog entry `index` without touching the launcher: the
    /// taskbar's pinned entries call this directly, so clicking a pin does
    /// not open the Start panel. A failure is reported in a toast.
    /// Returns the area to repaint.
    fn start_app(&mut self, index: usize) -> Area {
        let empty = Area::new(0, 0, 0, 0);
        let Some(app) = self.apps[index] else {
            return empty;
        };
        let slot = self.children.iter().position(Option::is_none);
        let mut buffer = [0u8; 128];
        let started = match (slot, app.command(libwoven::current_pid(), &mut buffer)) {
            (Some(slot), Some(command)) => match libwoven::spawn(command) {
                Ok(pid) => {
                    self.children[slot] = Some(Child { pid, app: index });
                    log(&[b"woven-shell: launched ", app.name()]);
                    true
                }
                Err(_) => false,
            },
            _ => false,
        };
        if started {
            if !self.recent_apps[..self.recent_count].contains(&index) {
                if self.recent_count < 8 {
                    self.recent_apps[self.recent_count] = index;
                    self.recent_count += 1;
                } else {
                    for i in 0..7 { self.recent_apps[i] = self.recent_apps[i + 1]; }
                    self.recent_apps[7] = index;
                }
            }
        }
        if !started {
            let mut message = [0u8; 64];
            let prefix = b"Could not start ";
            let length = (prefix.len() + app.name().len()).min(message.len());
            message[..prefix.len()].copy_from_slice(prefix);
            message[prefix.len()..length].copy_from_slice(&app.name()[..length - prefix.len()]);
            let mut text = [0u8; TOAST_CHARS];
            let shown = label(&message[..length], TOAST_CHARS, &mut text);
            self.toast = Some(Toast {
                text,
                length: shown,
                until: libwoven::ticks() + TOAST_TICKS,
            });
            log(&[b"woven-shell: could not start ", app.name()]);
            return empty.union(self.toast_area());
        }
        empty
    }

    /// Keys while the launcher is open edit the search and choose.
    fn launcher_key(&mut self, key: Key) -> Area {
        let before = self.overview_area();
        match key {
            Key::Char(character) if (' '..='~').contains(&character) => {
                if (character == 'V' || character == 'v') && self.query_length == 0 {
                    self.compact_view = !self.compact_view;
                } else {
                    if self.query_length < MAX_QUERY {
                        self.query[self.query_length] = character as u8;
                        self.query_length += 1;
                    }
                    self.selected = 0;
                    self.search_generation = self.search_generation.wrapping_add(1);
                    self.refresh_semantic_search();
                    self.log_search_latency();
                }
            }
            Key::Backspace => {
                self.query_length = self.query_length.saturating_sub(1);
                self.selected = 0;
                self.refresh_semantic_search();
                self.log_search_latency();
            }
            Key::Tab
            | Key::ArrowDown
            | Key::ArrowRight
            | Key::ArrowUp
            | Key::ArrowLeft
            | Key::PageUp
            | Key::PageDown
            | Key::Home
            | Key::End => {
                let count = self.filtered().1;
                if count > 0 {
                    let cols = self.overview_cols();
                    let page =
                        self.overview_page_size(self.overview_grid_top(self.overview_pins().1));
                    self.selected = match key {
                        Key::ArrowDown => (self.selected + cols).min(count - 1),
                        Key::ArrowUp => self.selected.saturating_sub(cols),
                        Key::ArrowLeft => (self.selected + count - 1) % count,
                        Key::PageUp => self.selected.saturating_sub(page),
                        Key::PageDown => (self.selected + page).min(count - 1),
                        Key::Home => 0,
                        Key::End => count - 1,
                        _ => (self.selected + 1) % count,
                    };
                }
            }
            Key::Escape => return before.union(self.toggle_launcher()),
            Key::Enter => {
                // Record search history
                if self.query_length > 0 && self.query[0] != b'>' {
                    let q = &self.query[..self.query_length];
                    // Check if already in history
                    let mut found = false;
                    for i in 0..self.search_history_count {
                        if self.search_history_lens[i] == self.query_length
                            && self.search_history[i][..self.query_length] == *q
                        {
                            found = true;
                            break;
                        }
                    }
                    if !found {
                        if self.search_history_count < 8 {
                            self.search_history[self.search_history_count][..self.query_length]
                                .copy_from_slice(q);
                            self.search_history_lens[self.search_history_count] = self.query_length;
                            self.search_history_count += 1;
                        } else {
                            // Shift
                            for i in 0..7 {
                                self.search_history[i] = self.search_history[i + 1];
                                self.search_history_lens[i] = self.search_history_lens[i + 1];
                            }
                            self.search_history[7][..self.query_length].copy_from_slice(q);
                            self.search_history_lens[7] = self.query_length;
                        }
                    }
                }
                // Command palette mode: query starts with '>'
                if self.query_length > 1 && self.query[0] == b'>' {
                    let cmd = core::str::from_utf8(&self.query[1..self.query_length]).unwrap_or("").trim();
                    if !cmd.is_empty() {
                        // Handle special prefixes
                        if cmd.starts_with("files ") || cmd.starts_with("file ") {
                            let search_term = cmd.split_at(cmd.find(' ').unwrap_or(0)).1.trim();
                            // Search files
                            let mut found_file = false;
                            for dir in ["/mnt", "/usb"] {
                                let mut name_buf = [0u8; 255];
                                let mut idx = 0usize;
                                while idx < 64 {
                                    match libwoven::read_dir(dir, idx, &mut name_buf) {
                                        Ok((len, is_dir)) => {
                                            if !is_dir {
                                                let name = &name_buf[..len];
                                                if name.windows(search_term.len()).any(|w| w.eq_ignore_ascii_case(search_term.as_bytes())) {
                                                    // open WEX
                                                    let mut path_buf = [0u8; 256];
                                                    let mut plen = 0;
                                                    for &b in dir.as_bytes() { if plen < path_buf.len() { path_buf[plen] = b; plen += 1; } }
                                                    if plen < path_buf.len() && path_buf[plen-1] != b'/' { path_buf[plen] = b'/'; plen += 1; }
                                                    for &b in name { if plen < path_buf.len() { path_buf[plen] = b; plen += 1; } }
                                                    if let Ok(path) = core::str::from_utf8(&path_buf[..plen]) {
                                                        let mut buf = [0u8; 128];
                                                        let prefix = b"woven-files --gui ";
                                                        let mut l = prefix.len();
                                                        buf[..prefix.len()].copy_from_slice(prefix);
                                                        let mut digits = [0u8; 20];
                                                        let pid_str = libwoven::format_u64(libwoven::current_pid().0, &mut digits);
                                                        let pid_len = pid_str.len().min(buf.len() - l);
                                                        buf[l..l + pid_len].copy_from_slice(&pid_str[..pid_len]);
                                                        l += pid_len;
                                                        if let Ok(spawn_cmd) = core::str::from_utf8(&buf[..l]) {
                                                            let _ = libwoven::spawn(spawn_cmd);
                                                        }
                                                        found_file = true;
                                                        break;
                                                    }
                                                }
                                            }
                                            idx += 1;
                                        }
                                        Err(_) => break,
                                    }
                                }
                                if found_file { break; }
                            }
                            if found_file {
                                self.query_length = 0;
                                self.semantic_count = 0;
                                return before.union(self.toggle_launcher());
                            }
                            // No file found, fall through
                        }
                        // Default: run as terminal command
                        let mut buf = [0u8; 128];
                        let prefix = b"woven-terminal --gui ";
                        let mut len = prefix.len();
                        buf[..prefix.len()].copy_from_slice(prefix);
                        let mut digits = [0u8; 20];
                        let pid_str = libwoven::format_u64(libwoven::current_pid().0, &mut digits);
                        let pid_len = pid_str.len().min(buf.len() - len);
                        buf[len..len + pid_len].copy_from_slice(&pid_str[..pid_len]);
                        len += pid_len;
                        let cmd_prefix = b" --cmd ";
                        if len + cmd_prefix.len() + cmd.len() <= buf.len() {
                            buf[len..len + cmd_prefix.len()].copy_from_slice(cmd_prefix);
                            len += cmd_prefix.len();
                            let cmd_bytes = cmd.as_bytes();
                            let cmd_len = cmd_bytes.len().min(buf.len() - len);
                            buf[len..len + cmd_len].copy_from_slice(&cmd_bytes[..cmd_len]);
                            len += cmd_len;
                        }
                        if let Ok(spawn_cmd) = core::str::from_utf8(&buf[..len]) {
                            let _ = libwoven::spawn(spawn_cmd);
                        }
                        self.query_length = 0;
                        self.semantic_count = 0;
                        return before.union(self.toggle_launcher());
                    }
                }
                // Settings search: check if query matches a settings page
                let query_bytes = &self.query[..self.query_length];
                for (name, _desc) in SETTINGS_PAGES {
                    if query_bytes.eq_ignore_ascii_case(name) || (query_bytes.len() <= name.len() && name[..query_bytes.len()].eq_ignore_ascii_case(query_bytes)) {
                        // Launch settings
                        if let Some(index) = self.apps[..self.app_count].iter().position(|a| a.as_ref().map_or(false, |a| a.name() == b"WovenSettings")) {
                            return before.union(self.launch(index));
                        }
                    }
                }
                // Command discovery: if query matches a command, run it
                let query_str = core::str::from_utf8(&self.query[..self.query_length]).unwrap_or("").trim();
                for (cmd, _desc) in DISCOVERABLE_COMMANDS {
                    let cmd_str = core::str::from_utf8(cmd).unwrap_or("");
                    if query_str.eq_ignore_ascii_case(cmd_str) || cmd_str.to_ascii_lowercase().contains(&query_str.to_ascii_lowercase()) {
                        // Run as command
                        let mut buf = [0u8; 128];
                        let prefix = b"woven-terminal --gui ";
                        let mut len = prefix.len();
                        buf[..prefix.len()].copy_from_slice(prefix);
                        let mut digits = [0u8; 20];
                        let pid_str = libwoven::format_u64(libwoven::current_pid().0, &mut digits);
                        let pid_len = pid_str.len().min(buf.len() - len);
                        buf[len..len + pid_len].copy_from_slice(&pid_str[..pid_len]);
                        len += pid_len;
                        let cmd_prefix = b" --cmd ";
                        if len + cmd_prefix.len() + cmd.len() <= buf.len() {
                            buf[len..len + cmd_prefix.len()].copy_from_slice(cmd_prefix);
                            len += cmd_prefix.len();
                            let cmd_len = cmd.len().min(buf.len() - len);
                            buf[len..len + cmd_len].copy_from_slice(&cmd[..cmd_len]);
                            len += cmd_len;
                        }
                        if let Ok(spawn_cmd) = core::str::from_utf8(&buf[..len]) {
                            let _ = libwoven::spawn(spawn_cmd);
                        }
                        self.query_length = 0;
                        self.semantic_count = 0;
                        return before.union(self.toggle_launcher());
                    }
                }
                let (found, count) = self.filtered();
                if self.selected < count {
                    return before.union(self.launch(found[self.selected]));
                }
                // File search fallback: search /mnt and /usb for matching files
                {
                    let query_bytes = &self.query[..self.query_length];
                    let mut search_dirs = ["/mnt", "/usb"];
                    for dir in &mut search_dirs {
                        let mut name_buf = [0u8; 255];
                        let mut idx = 0usize;
                        while idx < 64 {
                            match libwoven::read_dir(dir, idx, &mut name_buf) {
                                Ok((len, is_dir)) => {
                                    if !is_dir {
                                        let name = &name_buf[..len];
                                        // check if name contains query (case-insensitive)
                                        let mut matches = false;
                                        if name.len() >= query_bytes.len() && query_bytes.len() > 0 {
                                            for i in 0..=name.len() - query_bytes.len() {
                                                if name[i..i + query_bytes.len()].eq_ignore_ascii_case(query_bytes) {
                                                    matches = true;
                                                    break;
                                                }
                                            }
                                        }
                                        if matches {
                                            // spawn WEX at this file's directory
                                            let mut path_buf = [0u8; 256];
                                            let mut plen = 0;
                                            for &b in dir.as_bytes() { if plen < path_buf.len() { path_buf[plen] = b; plen += 1; } }
                                            if plen < path_buf.len() && path_buf[plen-1] != b'/' { path_buf[plen] = b'/'; plen += 1; }
                                            for &b in name { if plen < path_buf.len() { path_buf[plen] = b; plen += 1; } }
                                            if let Ok(path) = core::str::from_utf8(&path_buf[..plen]) {
                                                let mut buf = [0u8; 128];
                                                let prefix = b"woven-files --gui ";
                                                let mut l = prefix.len();
                                                buf[..prefix.len()].copy_from_slice(prefix);
                                                let mut digits = [0u8; 20];
                                                let pid_str = libwoven::format_u64(libwoven::current_pid().0, &mut digits);
                                                let pid_len = pid_str.len().min(buf.len() - l);
                                                buf[l..l + pid_len].copy_from_slice(&pid_str[..pid_len]);
                                                l += pid_len;
                                                if let Ok(spawn_cmd) = core::str::from_utf8(&buf[..l]) {
                                                    let _ = libwoven::spawn(spawn_cmd);
                                                }
                                                self.query_length = 0;
                                                self.semantic_count = 0;
                                                return before.union(self.toggle_launcher());
                                            }
                                        }
                                    }
                                    idx += 1;
                                }
                                Err(_) => break,
                            }
                        }
                    }
                }
            }
            Key::F2 => {
                let next = (tokens::THEME_MODE.load(core::sync::atomic::Ordering::Relaxed) + 1) % 3;
                tokens::THEME_MODE.store(next, core::sync::atomic::Ordering::Relaxed);
                return before.union(self.overview_area());
            }
            Key::Char('P') | Key::Char('p') => {
                let (found, count) = self.filtered();
                if self.selected < count {
                    let app_index = found[self.selected];
                    if let Some(app) = self.apps[app_index] {
                        let name = core::str::from_utf8(app.name()).unwrap_or("");
                        if self.pinned.contains(name) {
                            self.pinned.unpin(name);
                        } else {
                            let _ = self.pinned.pin(name);
                        }
                        return before.union(self.overview_area());
                    }
                }
            }
            Key::F1 => return self.toggle_launcher(),
            // Keys outside launcher navigation and search are ignored here.
            _ => {}
        }
        before.union(self.overview_area())
    }

    /// Reap launched applications that have exited.
    fn reap(&mut self) {
        for child in self.children.iter_mut() {
            let Some(running) = *child else { continue };
            match libwoven::wait(running.pid) {
                Err(libwoven::Error::WouldBlock) => {}
                result => {
                    let app = self.apps[running.app];
                    let name = app.as_ref().map_or(&b"?"[..], |app| app.name());
                    if result.is_ok() {
                        log(&[b"woven-shell: reaped ", name]);
                    }
                    *child = None;
                }
            }
        }
    }

    fn focused(&self) -> Option<usize> {
        self.stacked.checked_sub(1).map(|top| self.stack[top])
    }

    /// Open windows in slot order: the taskbar's entries.
    /// The current workspace's windows, by slot.
    fn entries(&self) -> impl Iterator<Item = (usize, &Window)> {
        let workspace = self.workspace;
        self.windows
            .iter()
            .enumerate()
            .filter_map(|(slot, window)| window.as_ref().map(|window| (slot, window)))
            .filter(move |(_, window)| window.workspace == workspace)
    }

    /// Catalog index of the app named `name`, if the catalog lists it.
    fn app_index(&self, name: &[u8]) -> Option<usize> {
        self.apps[..self.app_count]
            .iter()
            .position(|app| app.is_some_and(|app| app.name() == name))
    }

    /// Catalog index of the app that owns window `slot`, when the shell
    /// launched it. Windows whose owner the shell did not spawn have no
    /// app, and are not pinnable.
    fn window_app(&self, slot: usize) -> Option<usize> {
        let owner = self.windows.get(slot)?.as_ref()?.owner;
        self.children
            .iter()
            .flatten()
            .find(|child| child.pid == owner)
            .map(|child| child.app)
    }

    /// The taskbar's application group, in display order: pinned apps in
    /// pin order first -- a pinned app with a window on this workspace
    /// shows that window's entry at the pin's position -- then every other
    /// window in slot order. A pin whose name is not in the catalog is
    /// not shown: a missing package leaves the pin inert, the same
    /// contract as the desktop shortcuts. Bounded by
    /// `MAX_PINNED` + `MAX_WINDOWS` entries.
    fn taskbar_entries(&self) -> ([TaskbarEntry; PIN_CAP + MAX_WINDOWS], usize) {
        let mut entries = [TaskbarEntry::Window(0); PIN_CAP + MAX_WINDOWS];
        let mut claimed = [false; MAX_WINDOWS];
        let mut count = 0;
        for pin in 0..self.pinned.len() {
            let Some(name) = self.pinned.get(pin) else {
                continue;
            };
            let Some(app) = self.app_index(name.as_bytes()) else {
                continue;
            };
            let claimed_slot = self.entries().find_map(|(slot, _)| {
                (!claimed[slot] && self.window_app(slot) == Some(app)).then_some(slot)
            });
            match claimed_slot {
                Some(slot) => {
                    claimed[slot] = true;
                    entries[count] = TaskbarEntry::Window(slot);
                }
                None => entries[count] = TaskbarEntry::PinnedApp(app),
            }
            count += 1;
        }
        for (slot, _) in self.entries() {
            if !claimed[slot] {
                entries[count] = TaskbarEntry::Window(slot);
                count += 1;
            }
        }
        (entries, count)
    }

    /// Workspace switcher on the leading edge of the taskbar.
    fn workspace_area(&self, index: usize) -> Area {
        let x = TASKBAR_MARGIN + 4 + index as i32 * (WORKSPACE_BOX + WORKSPACE_GAP);
        let height = 28;
        let y = self.taskbar_top() + (TASKBAR_HEIGHT - height) / 2;
        Area::new(x, y, WORKSPACE_BOX, height)
    }

    /// Show workspace `target`: save the current stack, restore the target's.
    fn switch_workspace(&mut self, target: usize) -> Area {
        if target >= WORKSPACES || target == self.workspace {
            return Area::new(0, 0, 0, 0);
        }
        self.cancel_pointer_gesture();
        let _ = self.close_panels();
        self.saved[self.workspace] = (self.stack, self.stacked);
        (self.stack, self.stacked) = self.saved[target];
        self.workspace = target;
        let digit = [b'1' + target as u8];
        log(&[b"woven-shell: workspace ", &digit]);
        let _ = self.retile();
        self.screen()
    }

    /// Move the focused window to the next workspace and follow it.
    fn move_focused_to_next_workspace(&mut self) -> Area {
        let Some(slot) = self.focused() else {
            return Area::new(0, 0, 0, 0);
        };
        let target = (self.workspace + 1) % WORKSPACES;
        // Off this workspace's stack, onto the top of the target's.
        self.stacked -= 1;
        let (stack, count) = &mut self.saved[target];
        if *count < MAX_WINDOWS {
            stack[*count] = slot;
            *count += 1;
        }
        if let Some(window) = self.windows[slot].as_mut() {
            window.workspace = target;
        }
        let _ = self.retile();
        self.switch_workspace(target)
    }

    /// A full-screen background, as a flat fill in 2D mode or, in 3D mode,
    /// perspective-projected as a floor receding into the distance -- the
    /// near edge, at the bottom of the screen, stays anchored; the far
    /// edge, at the top, recedes and narrows. This can span the whole
    /// virtual desktop, far larger than any fixed-size offscreen texture,
    /// so 3D mode samples `color` procedurally via
    /// [`libwoven::graphics::Renderer::procedural_triangle_3d`] instead of
    /// texturing a pre-rendered copy. Shared by the desktop wallpaper and
    /// the lock screen's dimmed wallpaper -- the two full-screen
    /// backgrounds, differing only in their per-pixel formula.
    fn render_floor_3d(&self, canvas: &mut Canvas<'_>, color: impl Fn(i32, i32) -> u32) {
        if !self.three_d {
            canvas.shade(&color);
            return;
        }
        let height = self.height;
        let width = self.desktop_width;
        let half_width = (width / 2) << 16;
        let half_height = ((height - 1) << 16) / 2;
        const DISTANCE: i32 = 200 << 16;
        const TILT_DEPTH: i32 = 70 << 16;
        let camera = Camera::new(DISTANCE, DISTANCE, width / 2, height / 2);
        let (Some(top_left), Some(top_right), Some(bottom_left), Some(bottom_right)) = (
            camera.project(-half_width, -half_height, TILT_DEPTH),
            camera.project(half_width, -half_height, TILT_DEPTH),
            camera.project(-half_width, half_height, 0),
            camera.project(half_width, half_height, 0),
        ) else {
            canvas.shade(&color);
            return;
        };
        let vertex = |(x, y, depth): (i32, i32, u16), source_x: i32, source_y: i32| {
            Vertex3Field::new(x, y, depth, source_x, source_y)
        };
        // SAFETY: single-threaded; this is the only live reference, and it
        // does not outlive this call.
        let depth_values = unsafe { &mut *TILE_DEPTH_3D.0.get() };
        let Some(mut depth) = DepthBuffer::new(
            depth_values,
            canvas.x(),
            canvas.y(),
            canvas.width(),
            canvas.height(),
        ) else {
            canvas.shade(&color);
            return;
        };
        depth.clear(u16::MAX);
        // The projected quad narrows at its receded top edge, so the
        // corners it no longer covers still need a sensible background.
        canvas.shade(&color);
        let mut renderer = Renderer::new(canvas);
        renderer.procedural_triangle_3d(
            &mut depth,
            vertex(top_left, 0, 0),
            vertex(top_right, width, 0),
            vertex(bottom_left, 0, height),
            &color,
        );
        renderer.procedural_triangle_3d(
            &mut depth,
            vertex(top_right, width, 0),
            vertex(bottom_right, width, height),
            vertex(bottom_left, 0, height),
            &color,
        );
    }

    /// The desktop background: the wallpaper.
    fn render_desktop_background(&self, canvas: &mut Canvas<'_>) {
        let height = self.height;
        if self.three_d {
            let contrast = high_contrast();
            self.render_floor_3d(canvas, |x, y| {
                weave_color(wallpaper_base(y, height, contrast), weave_band(x, y))
            });
        } else {
            shade_flat_wallpaper(canvas, height, high_contrast(), false);
        }
    }

    fn desktop_icon_area(&self, index: usize) -> Area {
        Area::new(
            DESKTOP_ICON_X,
            DESKTOP_ICON_Y + index as i32 * DESKTOP_ICON_STEP,
            64,
            66,
        )
    }

    fn desktop_icon_app(&self, index: usize) -> Option<usize> {
        let name = DESKTOP_ICON_NAMES.get(index)?.as_bytes();
        self.app_by_name(name)
    }

    /// Resolve a catalog entry by exact name. Pinned names come from the
    /// installed settings record, so an unknown or removed package simply has
    /// no Dash entry instead of being fabricated.
    fn app_by_name(&self, name: &[u8]) -> Option<usize> {
        self.apps[..self.app_count]
            .iter()
            .position(|app| app.is_some_and(|app| app.name() == name))
    }

    /// A small desktop dock: familiar shortcuts with a consistent tile and
    /// label treatment. It is painted above the wallpaper but below windows,
    /// so open applications retain normal z-order and the shortcuts remain
    /// useful on an otherwise empty desktop.
    fn paint_desktop_icons(&self, canvas: &mut Canvas<'_>) {
        for (index, name) in DESKTOP_ICON_LABELS.iter().enumerate() {
            let area = self.desktop_icon_area(index);
            let Some(app_index) = self.desktop_icon_app(index) else {
                continue;
            };
            let Some(app) = self.apps[app_index] else {
                continue;
            };
            let icon_x = area.x + (area.width - DESKTOP_ICON_SIZE) / 2;
            draw_app_icon(
                canvas,
                icon_x,
                area.y,
                app_icon(app.name()),
                DESKTOP_ICON_SIZE,
                false,
            );
            let width = font::text_width(name) as i32;
            let text_x = area.x + ((area.width - width) / 2).max(0);
            canvas.draw_text_system(text_x, area.y + 40, name, theme_text());
        }
    }

    /// The desktop layer: wallpaper and taskbar, with its start button,
    /// window entries and clock.
    fn render_desktop(&self, canvas: &mut Canvas<'_>) {
        self.render_desktop_background(canvas);
        self.paint_desktop_icons(canvas);
        let tile = Area::new(
            canvas.x(),
            canvas.y(),
            canvas.width() as i32,
            canvas.height() as i32,
        );
        // Taskbar decorations stay within the bottom strip. Avoid running
        // its icon and glyph rasterizers for the rest of the desktop.
        if !self.auto_hide.is_hidden() && !tile.intersect(self.taskbar()).is_empty() {
            self.paint_taskbar_content(canvas);
        }
    }

    /// The taskbar content: its translucent fill and bottom accent line, the
    /// Start launcher, current-workspace window entries, the centered clock,
    /// workspace switcher, the system menu button, and the unread badge --
    /// drawn at its own real screen position in `canvas`.
    fn paint_taskbar_content(&self, canvas: &mut Canvas<'_>) {
        let top = self.taskbar_top();
        let width = self.width as usize;
        let height = self.height;
        let left = canvas.x().max(0);
        let right = (canvas.x() + canvas.width() as i32).min(self.width);
        let first_row = canvas.y().max(top);
        let last_row = (canvas.y() + canvas.height() as i32).min(height);
        for y in first_row..last_row {
            for x in left..right {
                canvas.set(x, y, wallpaper(x, y, height));
            }
        }
        canvas.blend_rect(
            0,
            top,
            width,
            TASKBAR_HEIGHT as usize,
            theme_taskbar(),
            TASKBAR_OPACITY,
        );
        // Win11-like subtle top edge: a faint stroke separates chrome from the
        // desktop without the old heavy accent line.
        canvas.blend_rect(0, top, width, 1, theme_stroke(), 28);

        let visible = Area::new(
            canvas.x(),
            canvas.y(),
            canvas.width() as i32,
            canvas.height() as i32,
        );
        let (entries, count) = self.taskbar_entries();
        let (start, entry_width, visible_count) = self.taskbar_app_geometry(count);
        let catalog = shell_catalog(self.language);
        let hovered = start.contains(self.pointer.0, self.pointer.1);
        if !start.intersect(visible).is_empty() {
            let fill = if self.launcher_open || hovered {
                lighten(theme_start_fill(), if self.launcher_open { 14 } else { 8 })
            } else {
                theme_start_fill()
            };
            fill_rounded(canvas, start, 10, fill);
            let y = start.y + (start.height - START_ICON_SIZE) / 2;
            KitIcon::Launcher.draw(canvas, start.x + 9, y, START_ICON_SIZE);
            canvas.draw_text_system(
                start.x + 36,
                start.y + (start.height - OVERVIEW_TEXT_HEIGHT) / 2,
                catalog.lookup("start", START_LABEL),
                theme_text(),
            );
        }

        for (index, &entry) in entries[..visible_count].iter().enumerate() {
            let area = self.taskbar_entry_area(start, entry_width, index);
            if area.intersect(visible).is_empty() {
                continue;
            }
            let (icon, running, active, minimized) = match entry {
                TaskbarEntry::Window(slot) => {
                    let Some(window) = self.windows[slot] else {
                        continue;
                    };
                    (
                        app_icon(&window.title[..window.title_length]),
                        true,
                        self.focused() == Some(slot),
                        self.is_minimized(slot),
                    )
                }
                TaskbarEntry::PinnedApp(app) => {
                    let Some(app) = self.apps[app] else { continue };
                    (app_icon(app.name()), false, false, false)
                }
            };
            if active || area.contains(self.pointer.0, self.pointer.1) {
                fill_rounded(canvas, area, 9, theme_entry(active));
            }
            let size = match self.taskbar.icon_size {
                taskbar_prefs::IconSize::Small => 18,
                taskbar_prefs::IconSize::Medium => 24,
                taskbar_prefs::IconSize::Large => 28,
            }
            .min(area.width - 4);
            draw_app_icon(
                canvas,
                area.x + (area.width - size) / 2,
                area.y + (area.height - size) / 2 - 2,
                icon,
                size,
                false,
            );
            if running {
                let width = if active { 16 } else { 7 };
                let color = if active {
                    theme_accent()
                } else if minimized {
                    blend(theme_muted(), theme_taskbar(), 120)
                } else {
                    theme_muted()
                };
                fill_rounded(
                    canvas,
                    Area::new(
                        area.x + (area.width - width) / 2,
                        area.y + area.height - 4,
                        width,
                        3,
                    ),
                    1,
                    color,
                );
            }
        }

        let first = self.workspace_area(0);
        let last = self.workspace_area(WORKSPACES - 1);
        let workspace_strip = self.taskbar_control(first.x - 4, last.x + last.width - first.x + 8);
        fill_rounded(canvas, workspace_strip, 10, theme_panel());
        for index in 0..WORKSPACES {
            let area = self.workspace_area(index);
            if area.intersect(visible).is_empty() {
                continue;
            }
            let active = index == self.workspace;
            let hovered = area.contains(self.pointer.0, self.pointer.1);
            if active || hovered {
                fill_rounded(canvas, area, 7, theme_entry(active));
            }
            let digit = [b'1' + index as u8];
            canvas.draw_text_system(
                area.x + (area.width - OVERVIEW_TEXT_ADVANCE) / 2,
                area.y + (area.height - OVERVIEW_TEXT_HEIGHT) / 2,
                core::str::from_utf8(&digit).unwrap_or("?"),
                if active { theme_text() } else { theme_muted() },
            );
        }

        let button = self.qs_button();
        let status = button.union(self.status_area(0));
        fill_rounded(canvas, status, 10, theme_panel());
        let hovered = button.contains(self.pointer.0, self.pointer.1);
        if self.qs_open || hovered {
            fill_rounded(canvas, button, 8, theme_entry(self.qs_open));
        }
        // Sliders glyph for Quick Settings. The status icons have separate hit targets.
        for (row, offset) in [4, 9, 6].into_iter().enumerate() {
            let x = button.x + (button.width - 14) / 2;
            let y = button.y + 12 + row as i32 * 5;
            canvas.fill_rect(x, y, 14, 1, theme_muted());
            canvas.fill_rect(x + offset, y - 1, 3, 3, theme_text());
        }

        for index in 0..STATUS_ICONS {
            let place = self.status_area(index);
            if place.intersect(visible).is_empty() {
                continue;
            }
            if place.contains(self.pointer.0, self.pointer.1) {
                fill_rounded(canvas, place, 8, theme_entry(false));
            }
            let x = place.x + (place.width - TRAY_ICON) / 2;
            let y = place.y + (place.height - TRAY_ICON) / 2;
            let ink = theme_text();
            let dim = theme_muted();
            match index {
                0 => status::draw_network(canvas, x, y, self.status.network, ink, dim),
                1 => status::draw_volume(canvas, x, y, self.status.volume, ink, dim),
                _ => {
                    status::draw_battery(canvas, x, y, self.status.battery, theme_panel(), ink, dim)
                }
            }
        }

        for (index, icon) in self.tray.iter().enumerate() {
            let place = self.tray_area(index);
            if icon.is_some() && place.contains(self.pointer.0, self.pointer.1) {
                fill_rounded(canvas, place, 5, theme_entry(false));
            }
        }

        let clock = self.clock_area();
        if !clock.intersect(visible).is_empty() {
            let hovered = clock.contains(self.pointer.0, self.pointer.1);
            fill_rounded(
                canvas,
                clock,
                10,
                if self.center_open || hovered {
                    theme_entry(self.center_open)
                } else {
                    theme_panel()
                },
            );
            let (bytes, length) = clock_text(self.time, self.seconds);
            let text = core::str::from_utf8(&bytes[..length]).unwrap_or("");
            let text_width = font::text_width(text) as i32 * font::SCALE as i32;
            let text_area = if self.unread == 0 {
                clock.width
            } else {
                clock.width - 28
            };
            let y = clock.y + (clock.height - OVERVIEW_TEXT_HEIGHT) / 2;
            canvas.draw_text_system(
                clock.x + (text_area - text_width) / 2,
                y,
                text,
                theme_text(),
            );
            if self.unread > 0 {
                let badge = self.badge_area();
                fill_rounded(canvas, badge, 7, theme_start_fill());
                let digit = [b'0' + self.unread.min(9) as u8];
                canvas.draw_text_system(
                    badge.x + (badge.width - OVERVIEW_TEXT_ADVANCE) / 2,
                    y,
                    core::str::from_utf8(&digit).unwrap_or("?"),
                    theme_text(),
                );
            }
        }
    }

    fn paint_overview_content(&self, canvas: &mut Canvas<'_>) {
        let panel = self.overview_area();
        let edge = blend(theme_stroke(), theme_panel(), 44);
        fill_rounded(canvas, panel, 16, edge);
        let interior = Area::new(panel.x + 1, panel.y + 1, panel.width - 2, panel.height - 2);
        fill_rounded(canvas, interior, 15, theme_panel());

        let visible = Area::new(
            canvas.x(),
            canvas.y(),
            canvas.width() as i32,
            canvas.height() as i32,
        );
        let catalog = shell_catalog(self.language);
        let search = self.overview_search_area();
        if !visible.intersect(search).is_empty() {
            let edge = blend(theme_accent(), theme_panel(), 110);
            fill_rounded(canvas, search, 10, edge);
            let interior = Area::new(
                search.x + 1,
                search.y + 1,
                search.width - 2,
                search.height - 2,
            );
            fill_rounded(canvas, interior, 9, theme_taskbar());
            KitIcon::Search.draw(canvas, search.x + 12, search.y + 11, 18);
            let query = core::str::from_utf8(&self.query[..self.query_length]).unwrap_or("");
            let (text, ink) = if query.is_empty() {
                (
                    catalog.lookup("type_to_search", "Type to search"),
                    theme_muted(),
                )
            } else {
                (query, theme_text())
            };
            canvas.draw_text_system(
                search.x + 40,
                search.y + (search.height - OVERVIEW_TEXT_HEIGHT) / 2,
                text,
                ink,
            );
            // Show match count
            if !query.is_empty() {
                let (found, count) = self.filtered();
                let mut buf = [0u8; 8];
                let count_str = libwoven::format_u64(count as u64, &mut buf);
                let count_text = core::str::from_utf8(count_str).unwrap_or("0");
                canvas.draw_text_system(
                    search.x + search.width - 60,
                    search.y + (search.height - OVERVIEW_TEXT_HEIGHT) / 2,
                    count_text,
                    theme_muted(),
                );
                // Show result type hint
                let query_lower = query.to_ascii_lowercase();
                let query_bytes = query_lower.as_bytes();
                let mut hint = "";
                for (name, _) in SETTINGS_PAGES {
                    if name == query_bytes || (query_bytes.len() <= name.len() && name[..query_bytes.len()].eq_ignore_ascii_case(query_bytes)) {
                        hint = "[Settings]";
                        break;
                    }
                }
                if hint.is_empty() {
                    for (cmd, _) in DISCOVERABLE_COMMANDS {
                        let cmd_str = core::str::from_utf8(cmd).unwrap_or("");
                        if cmd_str.to_ascii_lowercase().contains(&query_lower) {
                            hint = "[Command]";
                            break;
                        }
                    }
                }
                if !hint.is_empty() {
                    canvas.draw_text_system(
                        search.x + search.width - 120,
                        search.y + (search.height - OVERVIEW_TEXT_HEIGHT) / 2,
                        hint,
                        theme_accent(),
                    );
                }
            }
        }

        let (pins, pin_count) = self.overview_pins();
        let pinned_top = self.overview_pinned_top();
        let grid_top = self.overview_grid_top(pin_count);
        // Tips section when no recent activity
        if self.query_length == 0 && self.recent_count == 0 {
            let tips_top = if pin_count > 0 {
                pinned_top + pin_count.div_ceil(self.overview_cols()) as i32 * (OVERVIEW_CELL_HEIGHT + OVERVIEW_CELL_GAP) + 20
            } else {
                pinned_top
            };
            if tips_top + 40 < grid_top {
                canvas.draw_text_system(search.x, tips_top - 16, "Tips", theme_accent());
                canvas.draw_text_system(search.x, tips_top, "Press F2 to switch themes", theme_muted());
                canvas.draw_text_system(search.x, tips_top + 16, "Type '>' for command mode", theme_muted());
                canvas.draw_text_system(search.x, tips_top + 32, "Press 'V' to toggle view", theme_muted());
            }
        }
        if self.query_length == 0 && pin_count > 0 {
            canvas.draw_text_system(
                search.x,
                pinned_top - 24,
                catalog.lookup("pinned", "Pinned"),
                theme_accent(),
            );
            for (index, &app) in pins[..pin_count].iter().enumerate() {
                let cell = self.overview_cell_area(pinned_top, index);
                if !visible.intersect(cell).is_empty() {
                    self.paint_overview_app(canvas, cell, app, false);
                }
            }
        }

        // Continue working: recent apps
        if self.query_length == 0 && self.recent_count > 0 {
            let recent_top = if pin_count > 0 {
                pinned_top
                    + pin_count.div_ceil(self.overview_cols()) as i32
                        * (OVERVIEW_CELL_HEIGHT + OVERVIEW_CELL_GAP)
                    + 20
            } else {
                pinned_top
            };
            if recent_top + 20 < grid_top {
                canvas.draw_text_system(search.x, recent_top - 16, "Recent", theme_accent());
                for (i, &app_idx) in self.recent_apps[..self.recent_count].iter().enumerate() {
                    if app_idx >= self.app_count { continue; }
                    if self.apps[app_idx].is_none() { continue; }
                    let cell = self.overview_cell_area(recent_top, i);
                    if !visible.intersect(cell).is_empty() {
                        self.paint_overview_app(canvas, cell, app_idx, false);
                    }
                }
            }
        }
        // Show last opened file
        if self.query_length == 0 && self.recent_file_len > 0 {
            let y = panel.y + panel.height - 40;
            canvas.draw_text_system(search.x, y, "Last file:", theme_muted());
            if let Ok(path) = core::str::from_utf8(&self.recent_file[..self.recent_file_len]) {
                canvas.draw_text_system(search.x + 70, y, path, theme_text());
            }
        }
        // Show recent files list
        if self.query_length == 0 && self.recent_files_count > 0 {
            let y = panel.y + panel.height - 56;
            canvas.draw_text_system(search.x, y, "Recent files:", theme_muted());
            let mut x = search.x + 90;
            for i in 0..self.recent_files_count.min(4) {
                // find length of this file path
                let mut flen = 0;
                while flen < 128 && self.recent_files[i][flen] != 0 { flen += 1; }
                if flen > 0 {
                    if let Ok(path) = core::str::from_utf8(&self.recent_files[i][..flen]) {
                        // show just filename
                        let name = path.rsplit('/').next().unwrap_or(path);
                        canvas.draw_text_system(x, y, name, theme_text());
                        x += (name.len() as i32 + 2) * 8;
                        if x > panel.x + panel.width - 40 { break; }
                    }
                }
            }
        }
        if self.query_length == 0 && self.search_history_count > 0 {
            let y = panel.y + panel.height - 24;
            canvas.draw_text_system(search.x, y, "Recent searches:", theme_muted());
            let mut x = search.x + 120;
            for i in 0..self.search_history_count.min(4) {
                let len = self.search_history_lens[i];
                if let Ok(q) = core::str::from_utf8(&self.search_history[i][..len]) {
                    canvas.draw_text_system(x, y, q, theme_text());
                    x += (len as i32 + 2) * 8;
                    if x > panel.x + panel.width - 40 { break; }
                }
            }
        }

        let heading = if self.query_length == 0 {
            catalog.lookup("all_apps", "All apps")
        } else {
            "Search results"
        };
        canvas.draw_text_system(search.x, grid_top - 24, heading, theme_text());
        let (found, count) = self.filtered();
        if count == 0 {
            canvas.draw_text_system(
                search.x,
                grid_top + 8,
                catalog.lookup("no_matches", "No matches"),
                theme_text(),
            );
            canvas.draw_text_system(
                search.x,
                grid_top + 28,
                "Try '>files <query>' for file search, or type '>' for commands",
                theme_muted(),
            );
        }
        let page_size = self.overview_page_size(grid_top);
        let start = self.selected / page_size * page_size;
        // Show alphabetical section header when browsing all apps
        if self.query_length == 0 && count > 0 && start == 0 {
            let first_app = found[0];
            if let Some(app) = self.apps[first_app] {
                let name = app.name();
                if !name.is_empty() {
                    let letter = name[0].to_ascii_uppercase();
                    let mut buf = [0u8; 1];
                    buf[0] = letter;
                    let letter_str = core::str::from_utf8(&buf).unwrap_or("A");
                    canvas.draw_text_system(search.x, grid_top - 14, letter_str, theme_muted());
                }
            }
        }
        if self.compact_view {
            // Compact list view: one row per app
            for (i, &app) in found[..count].iter().enumerate().skip(start).take(page_size) {
                let row_y = grid_top + (i - start) as i32 * 24;
                let cell = Area::new(search.x, row_y, search.width, 22);
                if !visible.intersect(cell).is_empty() {
                    if let Some(a) = self.apps[app] {
                        let icon = app_icon(a.name());
                        draw_app_icon(canvas, cell.x + 4, cell.y + 3, icon, 16, i == self.selected);
                        let name = core::str::from_utf8(a.name()).unwrap_or("?");
                        canvas.draw_text_system(cell.x + 28, cell.y + 6, name, if i == self.selected { theme_accent() } else { theme_text() });
                    }
                }
            }
        } else {
            for (index, &app) in found[..count]
                .iter()
                .enumerate()
                .skip(start)
                .take(page_size)
            {
                let cell = self.overview_cell_area(grid_top, index - start);
                if !visible.intersect(cell).is_empty() {
                    self.paint_overview_app(canvas, cell, app, index == self.selected);
                }
            }
        }

        let (previous, next) = self.overview_page_controls();
        let paging = count > page_size;
        let divider = previous.y - 5;
        canvas.blend_rect(
            search.x,
            divider,
            search.width.max(0) as usize,
            1,
            theme_stroke(),
            32,
        );
        if !paging {
            if let Some(account) = self.session.and_then(|index| self.accounts[index]) {
                let mut buffer = [0; 32];
                let limit = (search.width / (2 * OVERVIEW_TEXT_ADVANCE)).max(0) as usize;
                let length = label(account.name(), limit, &mut buffer);
                let name = core::str::from_utf8(&buffer[..length]).unwrap_or("");
                canvas.draw_text_system(search.x, previous.y + 6, name, theme_muted());
            }
            let hint = if count == 0 {
                "Esc to close"
            } else {
                "Enter to open   Esc to close"
            };
            let width = font::text_width(hint) as i32 * font::SCALE as i32;
            if width <= search.width / 2 + 32 {
                canvas.draw_text_system(
                    search.x + search.width - width,
                    previous.y + 6,
                    hint,
                    theme_muted(),
                );
            }
        }
        for (area, text, enabled) in [
            (previous, "Previous", start > 0),
            (next, "Next", start + page_size < count),
        ] {
            if enabled && !visible.intersect(area).is_empty() {
                fill_rounded(canvas, area, CHROME_RADIUS_SMALL, theme_taskbar());
                canvas.draw_text_system(area.x + 4, area.y + 6, text, theme_text());
            }
        }
        // Shortcut hints footer
        let panel = self.overview_area();
        let footer_y = panel.y + panel.height - 16;
        canvas.draw_text_system(
            search.x,
            footer_y,
            "Enter: Open  F1: Toggle  F2: Theme  P: Pin  Esc: Close  '>': Commands",
            theme_muted(),
        );
        // App count
        let mut buf = [0u8; 8];
        let count_str = libwoven::format_u64(self.app_count as u64, &mut buf);
        let count_text = core::str::from_utf8(count_str).unwrap_or("0");
        let label = "Apps: ";
        // Draw "Apps: N" at right side of footer
        let right_x = panel.x + panel.width - 80;
        canvas.draw_text_system(right_x, footer_y, label, theme_muted());
        canvas.draw_text_system(right_x + 36, footer_y, count_text, theme_muted());
        // Show recent count
        if self.recent_count > 0 {
            let mut rbuf = [0u8; 8];
            let recent_str = libwoven::format_u64(self.recent_count as u64, &mut rbuf);
            let recent_text = core::str::from_utf8(recent_str).unwrap_or("0");
            canvas.draw_text_system(right_x - 60, footer_y, "Recent:", theme_muted());
            canvas.draw_text_system(right_x - 24, footer_y, recent_text, theme_muted());
        }
        // Show search latency
        if self.last_search_latency > 0 {
            let mut lbuf = [0u8; 8];
            let lat_str = libwoven::format_u64(self.last_search_latency, &mut lbuf);
            let lat_text = core::str::from_utf8(lat_str).unwrap_or("0");
            canvas.draw_text_system(search.x + 200, footer_y, "Latency:", theme_muted());
            canvas.draw_text_system(search.x + 260, footer_y, lat_text, theme_muted());
        }
    }

    fn paint_overview_app(&self, canvas: &mut Canvas<'_>, cell: Area, app: usize, selected: bool) {
        let Some(app) = self.apps[app] else { return };
        let hovered = cell.contains(self.pointer.0, self.pointer.1);
        let fill = if selected {
            blend(theme_accent(), theme_taskbar(), 55)
        } else if hovered {
            theme_entry(false)
        } else {
            theme_taskbar()
        };
        fill_rounded(canvas, cell, 9, fill);
        if selected {
            fill_rounded(
                canvas,
                Area::new(cell.x + 3, cell.y + 10, 3, cell.height - 20),
                1,
                theme_accent(),
            );
            // Focus ring for accessibility (stroke via fill_rect)
            canvas.fill_rect(cell.x, cell.y, cell.width as usize, 1, theme_accent());
            canvas.fill_rect(cell.x, cell.y + cell.height - 1, cell.width as usize, 1, theme_accent());
            canvas.fill_rect(cell.x, cell.y, 1, cell.height as usize, theme_accent());
            canvas.fill_rect(cell.x + cell.width - 1, cell.y, 1, cell.height as usize, theme_accent());
        }
        let icon = app_icon(app.name());
        draw_app_icon(
            canvas,
            cell.x + 8,
            cell.y + (cell.height - OVERVIEW_APP_ICON_SIZE) / 2,
            icon,
            OVERVIEW_APP_ICON_SIZE,
            false,
        );
        let name = app.name().strip_prefix(b"Woven").unwrap_or(app.name());
        let mut buffer = [0; 32];
        let text_x = cell.x + 42;
        let capacity = ((cell.width - 50) / OVERVIEW_TEXT_ADVANCE).max(0) as usize;
        let length = label(name, capacity, &mut buffer);
        let text = core::str::from_utf8(&buffer[..length]).unwrap_or("");
        canvas.draw_text_system(
            text_x,
            cell.y + (cell.height - OVERVIEW_TEXT_HEIGHT) / 2,
            text,
            theme_text(),
        );
    }
    /// Separate hit targets within the status group, ordered right to left.
    fn status_area(&self, index: usize) -> Area {
        let x = self.clock_area().x - 6 - (index as i32 + 1) * TASKBAR_STATUS_SLOT;
        self.taskbar_control(x, TASKBAR_STATUS_SLOT)
    }

    fn status_icons_area(&self) -> Area {
        self.status_area(0)
            .union(self.status_area(STATUS_ICONS - 1))
    }

    fn qs_button(&self) -> Area {
        self.status_area(STATUS_ICONS)
    }

    /// Quick Settings: a title row and one row per toggle, above the
    /// taskbar's right end; empty while closed.
    fn qs_action_active(&self, action: QsAction) -> bool {
        match action {
            QsAction::Wifi
            | QsAction::Bluetooth
            | QsAction::Airplane
            | QsAction::BatterySaver
            | QsAction::NightLight => false,
            QsAction::TaskbarAlign => self.taskbar.alignment == taskbar_prefs::Alignment::Left,
            QsAction::FocusAssist => self.dnd,
            QsAction::TaskbarIconSize => self.taskbar.icon_size != taskbar_prefs::IconSize::Medium,
            QsAction::Accessibility => self.reduced_motion,
            QsAction::DisplayScale => self.scale == 2,
            QsAction::Tiling => self.tiled,
            QsAction::ThreeD => self.three_d,
            QsAction::Language => true,
            QsAction::ChangePin => false,
        }
    }

    fn qs_action_label(&self, action: QsAction) -> &'static str {
        match action {
            QsAction::Wifi => "Wi-Fi",
            QsAction::Bluetooth => "Bluetooth",
            QsAction::Airplane => "Airplane mode",
            QsAction::BatterySaver => "Battery saver",
            QsAction::TaskbarAlign => "Taskbar align",
            QsAction::FocusAssist => "Focus assist",
            QsAction::NightLight => "Night light",
            QsAction::TaskbarIconSize => "Icon size",
            QsAction::Accessibility => "Accessibility",
            QsAction::DisplayScale => "Scale",
            QsAction::Tiling => "Tiling",
            QsAction::ThreeD => "3D Desktop",
            QsAction::Language => "Language",
            QsAction::ChangePin => "Change PIN",
        }
    }

    fn qs_action_subtitle(&self, action: QsAction) -> &'static str {
        match action {
            QsAction::Wifi
            | QsAction::Bluetooth
            | QsAction::Airplane
            | QsAction::BatterySaver
            | QsAction::NightLight => "Unavailable",
            QsAction::TaskbarAlign => match self.taskbar.alignment {
                taskbar_prefs::Alignment::Center => "Center",
                taskbar_prefs::Alignment::Left => "Left",
            },
            QsAction::FocusAssist => {
                if self.dnd {
                    "On"
                } else {
                    "Off"
                }
            }
            QsAction::TaskbarIconSize => match self.taskbar.icon_size {
                taskbar_prefs::IconSize::Small => "Small",
                taskbar_prefs::IconSize::Medium => "Medium",
                taskbar_prefs::IconSize::Large => "Large",
            },
            QsAction::Accessibility => {
                if self.reduced_motion {
                    "On"
                } else {
                    "Off"
                }
            }
            QsAction::DisplayScale => {
                if self.scale == 2 {
                    "200%"
                } else {
                    "100%"
                }
            }
            QsAction::Tiling => {
                if self.tiled {
                    "On"
                } else {
                    "Off"
                }
            }
            QsAction::ThreeD => {
                if self.three_d {
                    "On"
                } else {
                    "Off"
                }
            }
            QsAction::Language => match self.language {
                libwoven::i18n::Language::English => "English",
                libwoven::i18n::Language::Chichewa => "Chichewa",
                libwoven::i18n::Language::Arabic => "Arabic",
            },
            QsAction::ChangePin => "Security",
        }
    }

    fn qs_panel_height(&self) -> i32 {
        let grid_h =
            QS_GRID_ROWS as i32 * QS_BUTTON_HEIGHT + (QS_GRID_ROWS as i32 - 1) * QS_GRID_GAP;
        // header + grid + sliders(2) + footer + paddings/gaps
        16 + 24
            + QS_PADDING
            + grid_h
            + QS_SECTION_GAP
            + QS_SLIDER_HEIGHT * 2
            + QS_SLIDER_GAP
            + QS_SECTION_GAP
            + QS_FOOTER_HEIGHT
            + QS_PADDING
    }

    fn qs_area(&self) -> Area {
        if !self.qs_open {
            return Area::new(0, 0, 0, 0);
        }
        let height = self.qs_panel_height().min(self.taskbar_top() - 8).max(0);
        let y = (self.taskbar_top() - height - 8).max(0);
        Area::new(self.width - QS_WIDTH - 8, y, QS_WIDTH, height)
    }

    /// The lock screen: the wallpaper dimmed, "Locked", the time, the
    /// prompt, and a masked dot per digit typed, all centred.
    fn lock(&mut self) -> Area {
        let _ = self.close_panels();
        if let Some(session) = self.kernel_session {
            if libwoven::identity::session_lock(session).is_err() {
                log(&[b"woven-shell: kernel identity lock failed"]);
                return self.screen();
            }
        }
        self.cancel_pointer_gesture();
        self.locked = true;
        self.mode = LockMode::Lock;
        self.forget_entry();
        self.prompt = LockPrompt::Enter;
        log(&[b"woven-shell: locked"]);
        self.screen()
    }

    /// End the authenticated desktop transaction. Descendants receive an
    /// uncatchable termination request before the kernel session is closed;
    /// closing revokes inherited credentials immediately, even while a child
    /// is completing scheduler-owned teardown.
    fn logout(&mut self) -> Area {
        let _ = self.close_panels();
        self.cancel_pointer_gesture();
        for child in self.children.iter().flatten() {
            if libwoven::kill(
                libwoven::process::SignalTarget::Process(child.pid),
                9,
            )
            .is_err()
            {
                log(&[b"woven-shell: logout child termination failed"]);
            }
        }
        if let Some(session) = self.kernel_session {
            if libwoven::identity::session_close(session).is_err() {
                log(&[b"woven-shell: kernel identity close failed"]);
                return self.screen();
            }
        }
        self.wipe_change_pin_old();
        for byte in &mut self.change_pin_new {
            // SAFETY: a valid byte of our own array; volatile so logout does
            // not leave credential material for the next session.
            unsafe { core::ptr::write_volatile(byte, 0) };
        }
        self.change_pin_new_length = 0;
        self.change_pin = None;
        self.kernel_session = None;
        self.session = None;
        self.chosen = 0;
        self.locked = true;
        self.mode = LockMode::SignIn;
        self.failures = 0;
        self.lockout_until = 0;
        self.forget_entry();
        self.prompt = LockPrompt::Enter;
        log(&[b"woven-shell: logged out"]);
        self.screen()
    }

    /// Enter `LockMode::ChangePin` for the signed-in account, from Quick
    /// Settings. A toast, not the lock screen, reports the `--pin`-only case
    /// (no persistent account to update) since there is nothing to prompt
    /// for.
    fn start_change_pin(&mut self) -> Area {
        let dirty = self.close_panels();
        if self.session.is_none() {
            let mut text = [0u8; TOAST_CHARS];
            let length = label(b"No account signed in", TOAST_CHARS, &mut text);
            self.toast = Some(Toast {
                text,
                length,
                until: libwoven::ticks() + TOAST_TICKS,
            });
            return dirty.union(self.toast_area());
        }
        self.locked = true;
        self.mode = LockMode::ChangePin;
        self.change_pin = Some(ChangePinStep::Current);
        self.forget_entry();
        self.prompt = LockPrompt::Enter;
        log(&[b"woven-shell: change pin started"]);
        self.screen()
    }

    /// Wipe the typed digits.
    fn forget_entry(&mut self) {
        for byte in &mut self.entry {
            // SAFETY: a valid, aligned byte of our own array; volatile so the
            // wipe is not optimised away.
            unsafe { core::ptr::write_volatile(byte, 0) };
        }
        self.entry_length = 0;
        self.login_reveal_until = 0;
    }

    /// Check the legacy `--pin`-only mode. Account-backed authentication is
    /// always delegated to the kernel identity authority; WovenShell never
    /// receives verifier material with which to check it locally.
    fn pin_matches(&self) -> bool {
        let Some((stored, length)) = &self.pin else {
            return true;
        };
        // Constant time over the whole buffer: no early exit on a mismatch.
        let mut difference = u8::from(*length != self.entry_length);
        for (stored, typed) in stored.iter().zip(&self.entry) {
            difference |= stored ^ typed;
        }
        difference == 0
    }

    /// A key at the lock screen. Returns the area to repaint.
    fn lock_key(&mut self, key: Key) -> Area {
        match key {
            Key::F2 if self.mode == LockMode::SignIn => self.power(false),
            Key::F3 if self.mode == LockMode::SignIn => self.power(true),
            Key::F4 if self.mode == LockMode::SignIn => self.toggle_login_contrast(),
            Key::Char(_) | Key::Backspace if self.login_picker_open => {
                self.login_picker_open = false;
                self.login_panel().union(self.lock_key(key))
            }
            Key::Char(digit) if digit.is_ascii_digit() => {
                if self.entry_length < MAX_PIN {
                    self.entry[self.entry_length] = digit as u8;
                    self.entry_length += 1;
                }
                self.login_field()
            }
            Key::Backspace => {
                if self.entry_length > 0 {
                    self.entry_length -= 1;
                    self.entry[self.entry_length] = 0;
                } else if self.mode == LockMode::ChangePin {
                    // Backspace on an empty entry cancels: there is no other
                    // key bound to "leave this screen without changing
                    // anything", and the alternative is simply leaving it
                    // through a successful step instead.
                    return self.cancel_change_pin();
                }
                self.login_field()
            }
            Key::Tab if self.mode == LockMode::SignIn => {
                let count = self.accounts.iter().flatten().count().max(1);
                self.chosen = (self.chosen + 1) % count;
                self.login_picker_open = false;
                self.forget_entry();
                self.prompt = LockPrompt::Enter;
                self.login_panel()
            }
            Key::Escape | Key::Enter if self.login_picker_open => {
                self.login_picker_open = false;
                self.login_panel()
            }
            Key::Enter if self.mode == LockMode::ChangePin => self.change_pin_enter(),
            Key::Enter if self.mode == LockMode::SignIn && self.entry_length == 0 => self.login_field(),
            Key::Enter => {
                if libwoven::ticks() < self.lockout_until {
                    self.prompt = LockPrompt::LockedOut;
                } else if match self.mode {
                    LockMode::SignIn | LockMode::Lock
                        if self.accounts.iter().any(Option::is_some) =>
                    {
                        true
                    }
                    _ => self.pin_matches(),
                } {
                    // TEMPORARY P0 DIAGNOSTIC: bracket the bounded kernel
                    // identity verification without adding per-key serial work.
                    let identity_started = libwoven::ticks();
                    let mut identity_begin_digits = [0u8; 20];
                    log(&[
                        b"woven-shell: diagnostics identity begin ticks=",
                        libwoven::format_u64(identity_started, &mut identity_begin_digits),
                    ]);
                    let kernel_authenticated = match self.mode {
                        LockMode::SignIn => match self.accounts[self.chosen] {
                            Some(account) => {
                                match libwoven::identity::session_open(
                                    account.name(),
                                    &self.entry[..self.entry_length],
                                ) {
                                    Ok(session) => {
                                        self.kernel_session = Some(session);
                                        true
                                    }
                                    Err(_) => false,
                                }
                            }
                            None => false,
                        },
                        LockMode::Lock => match (
                            self.kernel_session,
                            self.session.and_then(|index| self.accounts[index]),
                        ) {
                            (Some(session), Some(_account)) => {
                                libwoven::identity::session_unlock(
                                    session,
                                    &self.entry[..self.entry_length],
                                )
                                .is_ok()
                            }
                            // No account ever signed in: this is the legacy
                            // `--pin`-only mode, which has no kernel session
                            // to re-verify against. `pin_matches()` already
                            // checked the entry above against `self.pin`.
                            (None, None) => true,
                            _ => false,
                        },
                        LockMode::ChangePin => true,
                    };
                    // TEMPORARY P0 DIAGNOSTIC: measure the bounded kernel
                    // identity verification separately from input delivery.
                    let identity_ticks = libwoven::ticks().saturating_sub(identity_started);
                    let mut identity_digits = [0u8; 20];
                    log(&[
                        b"woven-shell: diagnostics identity end elapsed_ticks=",
                        libwoven::format_u64(identity_ticks, &mut identity_digits),
                    ]);
                    if !kernel_authenticated {
                        self.failures += 1;
                        self.prompt = LockPrompt::Wrong;
                        log(&[b"woven-shell: kernel identity rejected PIN"]);
                        self.forget_entry();
                        return self.login_field();
                    }
                    self.locked = false;
                    self.failures = 0;
                    if self.mode == LockMode::SignIn {
                        self.session = Some(self.chosen);
                        let name = self.accounts[self.chosen];
                        log(&[
                            b"woven-shell: signed in: ",
                            name.as_ref().map_or(&b"?"[..], |account| account.name()),
                        ]);
                    } else {
                        log(&[b"woven-shell: unlocked"]);
                    }
                } else {
                    self.failures += 1;
                    self.prompt = LockPrompt::Wrong;
                    log(&[b"woven-shell: wrong PIN"]);
                    if self.failures >= PIN_ATTEMPTS {
                        self.failures = 0;
                        self.lockout_until = libwoven::ticks() + PIN_LOCKOUT;
                        self.prompt = LockPrompt::LockedOut;
                    }
                }
                self.forget_entry();
                if self.locked {
                    self.login_field()
                } else {
                    self.screen()
                }
            }
            _ => Area::new(0, 0, 0, 0),
        }
    }

    fn toggle_login_contrast(&mut self) -> Area {
        let next = u8::from(!high_contrast());
        THEME_MODE.store(next, Ordering::Relaxed);
        log(if next != 0 {
            &[b"woven-shell: login high contrast on"]
        } else {
            &[b"woven-shell: login high contrast off"]
        });
        self.screen()
    }

    /// Securely wipe the stashed current PIN.
    fn wipe_change_pin_old(&mut self) {
        for byte in &mut self.change_pin_old {
            // SAFETY: a valid, aligned byte of our own array; volatile so the
            // wipe is not optimised away.
            unsafe { core::ptr::write_volatile(byte, 0) };
        }
        self.change_pin_old_length = 0;
    }

    /// Securely wipe the stashed new PIN.
    fn wipe_change_pin_new(&mut self) {
        for byte in &mut self.change_pin_new {
            // SAFETY: as `wipe_change_pin_old`.
            unsafe { core::ptr::write_volatile(byte, 0) };
        }
        self.change_pin_new_length = 0;
    }

    /// Leave `LockMode::ChangePin` without changing anything.
    fn cancel_change_pin(&mut self) -> Area {
        self.wipe_change_pin_old();
        self.wipe_change_pin_new();
        self.change_pin = None;
        self.locked = false;
        self.mode = LockMode::Lock;
        log(&[b"woven-shell: pin change cancelled"]);
        self.screen()
    }

    /// Enter at the active `ChangePin` step: verify the current PIN, collect
    /// the new one, collect it again, and on a matching confirmation, call
    /// `libwoven::accounts::change_pin` and report the result as a toast.
    fn change_pin_enter(&mut self) -> Area {
        match self.change_pin {
            Some(ChangePinStep::Current) => {
                if libwoven::ticks() < self.lockout_until {
                    self.prompt = LockPrompt::LockedOut;
                    self.forget_entry();
                    return self.login_field();
                }
                if self.pin_matches() {
                    self.failures = 0;
                    self.change_pin_old[..self.entry_length]
                        .copy_from_slice(&self.entry[..self.entry_length]);
                    self.change_pin_old_length = self.entry_length;
                    self.change_pin = Some(ChangePinStep::New);
                    self.prompt = LockPrompt::Enter;
                } else {
                    self.failures += 1;
                    self.prompt = LockPrompt::Wrong;
                    if self.failures >= PIN_ATTEMPTS {
                        self.failures = 0;
                        self.lockout_until = libwoven::ticks() + PIN_LOCKOUT;
                        self.prompt = LockPrompt::LockedOut;
                    }
                }
                self.forget_entry();
                self.login_field()
            }
            Some(ChangePinStep::New) => {
                // An empty new PIN is refused silently rather than accepted
                // as "no PIN": Enter on nothing just does nothing here.
                if self.entry_length == 0 {
                    return self.login_field();
                }
                self.change_pin_new[..self.entry_length]
                    .copy_from_slice(&self.entry[..self.entry_length]);
                self.change_pin_new_length = self.entry_length;
                self.change_pin = Some(ChangePinStep::Confirm);
                self.prompt = LockPrompt::Enter;
                self.forget_entry();
                self.login_field()
            }
            Some(ChangePinStep::Confirm) => {
                let matches = self.entry_length == self.change_pin_new_length
                    && self.entry[..self.entry_length]
                        == self.change_pin_new[..self.change_pin_new_length];
                self.forget_entry();
                if !matches {
                    // Does not match: back to entering the new PIN, keeping
                    // the already-verified current one.
                    self.wipe_change_pin_new();
                    self.change_pin = Some(ChangePinStep::New);
                    self.prompt = LockPrompt::Wrong;
                    return self.login_field();
                }
                let name = self.session.and_then(|index| self.accounts[index]);
                let session_name = name.map(|account| {
                    let mut value = [0u8; libwoven::accounts::MAX_NAME];
                    let length = account.name().len();
                    value[..length].copy_from_slice(account.name());
                    (value, length)
                });
                let result = name.map(|account| {
                    let mut buffer = [0u8; libwoven::accounts::MAX_NAME];
                    let length = account.name().len();
                    buffer[..length].copy_from_slice(account.name());
                    libwoven::accounts::change_pin(
                        &buffer[..length],
                        &self.change_pin_old[..self.change_pin_old_length],
                        &self.change_pin_new[..self.change_pin_new_length],
                    )
                });
                self.wipe_change_pin_old();
                self.wipe_change_pin_new();
                self.change_pin = None;
                self.locked = false;
                self.mode = LockMode::Lock;
                let succeeded = matches!(result, Some(Ok(())));
                if succeeded {
                    self.accounts = [None; MAX_ACCOUNTS];
                    load_accounts("/etc/wovenhat/users", &mut self.accounts);
                    self.session = session_name.and_then(|(value, length)| {
                        self.accounts.iter().position(|account| {
                            account.is_some_and(|account| account.name() == &value[..length])
                        })
                    });
                }
                let message: &[u8] = match result {
                    Some(Ok(())) => b"PIN changed",
                    Some(Err(_)) => b"Could not change PIN",
                    None => b"No account signed in",
                };
                let mut text = [0u8; TOAST_CHARS];
                let length = label(message, TOAST_CHARS, &mut text);
                self.toast = Some(Toast {
                    text,
                    length,
                    until: libwoven::ticks() + TOAST_TICKS,
                });
                log(&[
                    b"woven-shell: pin change ",
                    if succeeded { b"succeeded" } else { b"failed" },
                ]);
                self.screen()
            }
            None => self.login_field(),
        }
    }

    /// The Quick Settings panel's content -- border, title fill, title text,
    /// and every row -- drawn at `area`'s own position in `canvas`. Used
    /// both for the ordinary flat 2D panel and, rendered once at local
    /// origin into an offscreen texture, as the source the 3D mode's
    /// perspective projection samples.
    fn qs_activate_action(&mut self, action: QsAction) -> Area {
        let panel = self.qs_area();
        match action {
            QsAction::Wifi | QsAction::Bluetooth | QsAction::Airplane => {
                // No radio or airplane backend exists on this device. Say so
                // instead of toggling a state that changes nothing.
                log(&[b"woven-shell: radio unavailable"]);
                panel.union(self.toast_message("No wireless hardware is available"))
            }
            QsAction::BatterySaver => {
                // There is no ACPI battery driver and no power policy backend,
                // so this control cannot change anything. Say so honestly.
                log(&[b"woven-shell: battery saver unavailable"]);
                panel.union(self.toast_message("No battery or power policy is available"))
            }
            QsAction::FocusAssist => {
                self.dnd = !self.dnd;
                log(if self.dnd {
                    &[b"woven-shell: do not disturb on"]
                } else {
                    &[b"woven-shell: do not disturb off"]
                });
                panel
            }
            QsAction::NightLight => {
                // No display colour-temperature backend exists; do not toggle
                // a state that changes no pixels.
                log(&[b"woven-shell: night light unavailable"]);
                panel.union(self.toast_message("Night light needs a display colour policy backend"))
            }
            QsAction::Accessibility => {
                self.reduced_motion = !self.reduced_motion;
                log(if self.reduced_motion {
                    &[b"woven-shell: reduced motion on"]
                } else {
                    &[b"woven-shell: reduced motion off"]
                });
                panel
            }
            QsAction::DisplayScale => self.toggle_scale().union(self.qs_area()),
            QsAction::Tiling => self.toggle_tiling().union(self.qs_area()),
            QsAction::ThreeD => {
                self.three_d = !self.three_d;
                log(if self.three_d {
                    &[b"woven-shell: 3D desktop on"]
                } else {
                    &[b"woven-shell: 3D desktop off"]
                });
                panel.union(self.screen())
            }
            QsAction::Language => {
                self.language = match self.language {
                    libwoven::i18n::Language::English => libwoven::i18n::Language::Chichewa,
                    libwoven::i18n::Language::Chichewa => libwoven::i18n::Language::Arabic,
                    libwoven::i18n::Language::Arabic => libwoven::i18n::Language::English,
                };
                log(&[b"woven-shell: language toggled"]);
                panel
            }
            QsAction::ChangePin => self.start_change_pin(),
            QsAction::TaskbarAlign => {
                self.taskbar.alignment = match self.taskbar.alignment {
                    taskbar_prefs::Alignment::Center => taskbar_prefs::Alignment::Left,
                    taskbar_prefs::Alignment::Left => taskbar_prefs::Alignment::Center,
                };
                let label = match self.taskbar.alignment {
                    taskbar_prefs::Alignment::Center => "Taskbar alignment: Center (session)",
                    taskbar_prefs::Alignment::Left => "Taskbar alignment: Left (session)",
                };
                log(&[b"woven-shell: ", label.as_bytes()]);
                panel.union(self.taskbar()).union(self.toast_message(label))
            }
            QsAction::TaskbarIconSize => {
                self.taskbar.icon_size = match self.taskbar.icon_size {
                    taskbar_prefs::IconSize::Small => taskbar_prefs::IconSize::Medium,
                    taskbar_prefs::IconSize::Medium => taskbar_prefs::IconSize::Large,
                    taskbar_prefs::IconSize::Large => taskbar_prefs::IconSize::Small,
                };
                let label = match self.taskbar.icon_size {
                    taskbar_prefs::IconSize::Small => "Taskbar icon size: Small (session)",
                    taskbar_prefs::IconSize::Medium => "Taskbar icon size: Medium (session)",
                    taskbar_prefs::IconSize::Large => "Taskbar icon size: Large (session)",
                };
                log(&[b"woven-shell: ", label.as_bytes()]);
                panel.union(self.taskbar()).union(self.toast_message(label))
            }
        }
    }

    fn qs_grid_area_at(&self, panel: Area) -> Area {
        let top = panel.y + 16 + 24 + QS_PADDING;
        let grid_h =
            QS_GRID_ROWS as i32 * QS_BUTTON_HEIGHT + (QS_GRID_ROWS as i32 - 1) * QS_GRID_GAP;
        Area::new(
            panel.x + QS_PADDING,
            top,
            panel.width - QS_PADDING * 2,
            grid_h,
        )
    }

    fn qs_action_area_at(&self, panel: Area, index: usize) -> Area {
        let grid = self.qs_grid_area_at(panel);
        let col = (index % QS_GRID_COLS) as i32;
        let row = (index / QS_GRID_COLS) as i32;
        let cell_w = (grid.width - QS_GRID_GAP * (QS_GRID_COLS as i32 - 1)) / QS_GRID_COLS as i32;
        Area::new(
            grid.x + col * (cell_w + QS_GRID_GAP),
            grid.y + row * (QS_BUTTON_HEIGHT + QS_GRID_GAP),
            cell_w,
            QS_BUTTON_HEIGHT,
        )
    }

    fn qs_slider_area_at(&self, panel: Area, which: i32) -> Area {
        let grid = self.qs_grid_area_at(panel);
        let top =
            grid.y + grid.height + QS_SECTION_GAP + which * (QS_SLIDER_HEIGHT + QS_SLIDER_GAP);
        Area::new(
            panel.x + QS_PADDING,
            top,
            panel.width - QS_PADDING * 2,
            QS_SLIDER_HEIGHT,
        )
    }

    fn qs_footer_area_at(&self, panel: Area) -> Area {
        Area::new(
            panel.x,
            panel.y + panel.height - QS_FOOTER_HEIGHT - QS_PADDING,
            panel.width,
            QS_FOOTER_HEIGHT + QS_PADDING,
        )
    }

    fn qs_sign_out_area_at(&self, panel: Area) -> Option<Area> {
        self.session.map(|_| {
            let footer = self.qs_footer_area_at(panel);
            Area::new(panel.x + QS_PADDING, footer.y + 8, 64, 24)
        })
    }

    fn qs_summary<'a>(&self, buf: &'a mut [u8; 32]) -> &'a str {
        let mut len = 0usize;
        let net: &[u8] = match self.status.network {
            NetworkStatus::Online { .. } => b"Online",
            NetworkStatus::Offline => b"Offline",
            NetworkStatus::Unavailable => b"No net",
        };
        for b in net.iter().take(buf.len()) {
            buf[len] = *b;
            len += 1;
        }
        if len < buf.len() {
            buf[len] = b' ';
            len += 1;
        }
        let (pct, muted) = match self.status.volume {
            VolumeStatus::Level { percent, muted } => (percent, muted),
            VolumeStatus::Unavailable => (0, true),
        };
        let mut pbuf = [0u8; 3];
        let plen = status::format_percent(pct, &mut pbuf);
        for b in pbuf[..plen].iter().take(buf.len().saturating_sub(len)) {
            buf[len] = *b;
            len += 1;
        }
        if len < buf.len() {
            buf[len] = b'%';
            len += 1;
        }
        if muted && len < buf.len() {
            buf[len] = b' ';
            len += 1;
            if len < buf.len() {
                buf[len] = b'M';
                len += 1;
            }
        }
        core::str::from_utf8(&buf[..len]).unwrap_or("")
    }

    fn qs_footer_status<'a>(&self, buf: &'a mut [u8; 32]) -> &'a str {
        let mut len = 0usize;
        let prefix: &[u8] = b"Battery: ";
        for b in prefix {
            if len < buf.len() {
                buf[len] = *b;
                len += 1;
            }
        }
        let text: &[u8] = match self.status.battery {
            BatteryStatus::Unavailable => b"N/A",
        };
        for b in text {
            if len < buf.len() {
                buf[len] = *b;
                len += 1;
            }
        }
        core::str::from_utf8(&buf[..len]).unwrap_or("Battery: N/A")
    }

    fn draw_qs_footer_button(&self, canvas: &mut Canvas<'_>, area: Area, label: &str) {
        fill_rounded(canvas, area, 6, blend(theme_stroke(), theme_panel(), 20));
        outline(canvas, area, blend(theme_stroke(), theme_panel(), 34));
        // Draw icon instead of text for power/restart/lock
        let cx = area.x + area.width / 2;
        let cy = area.y + area.height / 2;
        if label == "Power" {
            // Power icon: circle with gap at top
            fill_rounded(canvas, Area::new(cx - 4, cy - 6, 8, 8), 4, theme_text());
            canvas.fill_rect(cx - 1, cy - 8, 2, 6, theme_text());
        } else if label == "Restart" {
            // Restart icon: circular arrow
            fill_rounded(canvas, Area::new(cx - 5, cy - 5, 10, 10), 5, theme_text());
            fill_rounded(canvas, Area::new(cx - 3, cy - 3, 6, 6), 3, blend(theme_stroke(), theme_panel(), 20));
            canvas.fill_rect(cx + 2, cy - 6, 3, 3, theme_text());
        } else if label == "Lock" {
            // Lock icon: padlock
            fill_rounded(canvas, Area::new(cx - 4, cy - 2, 8, 6), 2, theme_text());
            fill_rounded(canvas, Area::new(cx - 3, cy - 6, 6, 4), 3, theme_text());
            canvas.fill_rect(cx - 1, cy, 2, 2, blend(theme_stroke(), theme_panel(), 20));
        } else if label == "Settings" {
            // Gear icon
            fill_rounded(canvas, Area::new(cx - 5, cy - 5, 10, 10), 5, theme_text());
            fill_rounded(canvas, Area::new(cx - 2, cy - 2, 4, 4), 2, blend(theme_stroke(), theme_panel(), 20));
        } else {
            let tw = font::text_width(label) as i32;
            let tx = area.x + (area.width - tw).max(0) / 2;
            let ty = area.y + (area.height - font::LINE_HEIGHT).max(0) / 2;
            canvas.draw_text_system(tx, ty, label, theme_text());
        }
    }

    fn draw_qs_slider(
        &self,
        canvas: &mut Canvas<'_>,
        area: Area,
        label: &str,
        value: u8,
        active: bool,
    ) {
        let value = value.min(100);
        fill_rounded(canvas, area, 8, blend(theme_stroke(), theme_panel(), 14));
        outline(canvas, area, blend(theme_stroke(), theme_panel(), 24));

        // Icon box
        let icon_area = Area::new(area.x + 8, area.y + 7, 20, 20);
        let icon_fg = if active { theme_text() } else { theme_muted() };
        if label.starts_with("Brightness") {
            // sun icon
            fill_rounded(
                canvas,
                Area::new(icon_area.x + 6, icon_area.y + 6, 8, 8),
                4,
                icon_fg,
            );
            for (dx, dy, w, h) in [(9, 0, 2, 3), (9, 17, 2, 3), (0, 9, 3, 2), (17, 9, 3, 2)] {
                canvas.fill_rect(
                    icon_area.x + dx,
                    icon_area.y + dy,
                    w as usize,
                    h as usize,
                    icon_fg,
                );
            }
        } else {
            // speaker icon
            let c = icon_fg;
            canvas.fill_rect(icon_area.x + 2, icon_area.y + 7, 3, 6, c);
            canvas.fill_rect(icon_area.x + 5, icon_area.y + 5, 2, 10, c);
            canvas.fill_rect(icon_area.x + 7, icon_area.y + 4, 2, 12, c);
            if !active {
                canvas.fill_rect(icon_area.x + 12, icon_area.y + 7, 1, 1, c);
                canvas.fill_rect(icon_area.x + 13, icon_area.y + 8, 1, 1, c);
                canvas.fill_rect(icon_area.x + 14, icon_area.y + 9, 1, 1, c);
                canvas.fill_rect(icon_area.x + 13, icon_area.y + 10, 1, 1, c);
                canvas.fill_rect(icon_area.x + 12, icon_area.y + 11, 1, 1, c);
            } else {
                canvas.fill_rect(icon_area.x + 11, icon_area.y + 7, 1, 6, c);
                canvas.fill_rect(icon_area.x + 13, icon_area.y + 5, 1, 10, c);
            }
        }

        let track_x = area.x + 36;
        let track_w = area.width - 44;
        let track_y = area.y + area.height / 2 - 2;
        let track_h = 4i32;
        fill_rounded(
            canvas,
            Area::new(track_x, track_y, track_w, track_h),
            2,
            blend(theme_stroke(), theme_panel(), 44),
        );
        let fill_w = (track_w * value as i32) / 100;
        if fill_w > 0 {
            let fill_color = if active {
                theme_accent()
            } else {
                theme_muted()
            };
            fill_rounded(
                canvas,
                Area::new(track_x, track_y, fill_w.max(4), track_h),
                2,
                fill_color,
            );
            let thumb_x = track_x + fill_w - 5;
            let thumb_y = area.y + area.height / 2 - 6;
            fill_rounded(canvas, Area::new(thumb_x, thumb_y, 10, 12), 5, theme_text());
            outline(
                canvas,
                Area::new(thumb_x, thumb_y, 10, 12),
                blend(theme_panel(), theme_text(), 60),
            );
        }
        let _ = label;
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_qs_action_icon(
        &self,
        canvas: &mut Canvas<'_>,
        action: QsAction,
        x: i32,
        y: i32,
        fg: u32,
        bg: u32,
        active: bool,
    ) {
        let a = Area::new(x, y, 20, 20);
        fill_rounded(canvas, a, 6, bg);
        let c = fg;
        match action {
            QsAction::Wifi => KitIcon::Network.draw(canvas, x + 2, y + 2, 16),
            QsAction::Bluetooth => {
                canvas.fill_rect(x + 9, y + 3, 2, 14, c);
                canvas.fill_rect(x + 11, y + 5, 2, 2, c);
                canvas.fill_rect(x + 13, y + 7, 2, 2, c);
                canvas.fill_rect(x + 11, y + 9, 2, 2, c);
                canvas.fill_rect(x + 13, y + 11, 2, 2, c);
                canvas.fill_rect(x + 11, y + 13, 2, 2, c);
                canvas.fill_rect(x + 7, y + 5, 2, 2, c);
                canvas.fill_rect(x + 5, y + 7, 2, 2, c);
                canvas.fill_rect(x + 7, y + 13, 2, 2, c);
                canvas.fill_rect(x + 5, y + 11, 2, 2, c);
            }
            QsAction::Airplane => {
                canvas.fill_rect(x + 9, y + 2, 2, 16, c);
                canvas.fill_rect(x + 4, y + 7, 12, 2, c);
                canvas.fill_rect(x + 6, y + 14, 8, 2, c);
            }
            QsAction::BatterySaver => {
                canvas.fill_rect(x + 4, y + 5, 10, 10, c);
                canvas.fill_rect(x + 14, y + 8, 2, 4, c);
                let inner = if active {
                    bg
                } else {
                    blend(theme_panel(), theme_stroke(), 8)
                };
                canvas.fill_rect(x + 5, y + 6, 8, 8, inner);
                canvas.fill_rect(x + 8, y + 7, 2, 6, c);
                canvas.fill_rect(x + 7, y + 9, 4, 2, c);
            }
            QsAction::FocusAssist => {
                // moon
                fill_rounded(canvas, Area::new(x + 4, y + 4, 12, 12), 6, c);
                let cut = if active {
                    bg
                } else {
                    blend(theme_stroke(), theme_panel(), 18)
                };
                fill_rounded(canvas, Area::new(x + 8, y + 2, 10, 10), 5, cut);
            }
            QsAction::NightLight => {
                fill_rounded(canvas, Area::new(x + 5, y + 5, 10, 10), 5, c);
                for (dx, dy) in [(2, 2), (16, 2), (2, 16), (16, 16)] {
                    canvas.fill_rect(x + dx, y + dy, 2, 2, c);
                }
            }
            QsAction::Accessibility => {
                canvas.fill_rect(x + 9, y + 3, 2, 2, c);
                canvas.fill_rect(x + 9, y + 6, 2, 6, c);
                canvas.fill_rect(x + 6, y + 7, 8, 2, c);
                canvas.fill_rect(x + 7, y + 12, 2, 5, c);
                canvas.fill_rect(x + 11, y + 12, 2, 5, c);
            }
            QsAction::DisplayScale => {
                canvas.fill_rect(x + 3, y + 4, 14, 10, c);
                let inner = if active {
                    bg
                } else {
                    blend(theme_stroke(), theme_panel(), 18)
                };
                canvas.fill_rect(x + 4, y + 5, 12, 8, inner);
                canvas.fill_rect(x + 8, y + 14, 4, 2, c);
                canvas.fill_rect(x + 6, y + 16, 8, 1, c);
            }
            QsAction::Tiling => {
                let inner = if active {
                    bg
                } else {
                    blend(theme_stroke(), theme_panel(), 18)
                };
                for (dx, dy, w, h) in [(3, 3, 6, 6), (11, 3, 6, 6), (3, 11, 6, 6), (11, 11, 6, 6)] {
                    canvas.fill_rect(x + dx, y + dy, w as usize, h as usize, c);
                    canvas.fill_rect(
                        x + dx + 1,
                        y + dy + 1,
                        (w - 2) as usize,
                        (h - 2) as usize,
                        inner,
                    );
                }
            }
            QsAction::ThreeD => {
                canvas.fill_rect(x + 4, y + 6, 8, 8, c);
                let inner = if active {
                    bg
                } else {
                    blend(theme_stroke(), theme_panel(), 18)
                };
                canvas.fill_rect(x + 5, y + 7, 6, 6, inner);
                canvas.fill_rect(x + 7, y + 3, 8, 1, c);
                canvas.fill_rect(x + 14, y + 4, 1, 8, c);
            }
            QsAction::Language => {
                canvas.fill_rect(x + 3, y + 9, 14, 2, c);
                canvas.fill_rect(x + 9, y + 3, 2, 14, c);
                fill_rounded(canvas, Area::new(x + 3, y + 3, 14, 14), 7, c);
                let inner = if active {
                    bg
                } else {
                    blend(theme_stroke(), theme_panel(), 18)
                };
                fill_rounded(canvas, Area::new(x + 4, y + 4, 12, 12), 6, inner);
                canvas.fill_rect(x + 4, y + 9, 12, 1, c);
                canvas.fill_rect(x + 9, y + 4, 1, 12, c);
            }
            QsAction::ChangePin => {
                fill_rounded(canvas, Area::new(x + 5, y + 9, 10, 8), 2, c);
                let inner = if active {
                    bg
                } else {
                    blend(theme_stroke(), theme_panel(), 18)
                };
                canvas.fill_rect(x + 7, y + 4, 6, 6, c);
                canvas.fill_rect(x + 8, y + 5, 4, 4, inner);
                canvas.fill_rect(x + 9, y + 12, 2, 3, inner);
            }
            QsAction::TaskbarAlign => {
                // bar with centered/left group indicator
                canvas.fill_rect(x + 2, y + 14, 16, 3, c);
                let inner = if active {
                    bg
                } else {
                    blend(theme_stroke(), theme_panel(), 18)
                };
                if self.taskbar.alignment == taskbar_prefs::Alignment::Left {
                    canvas.fill_rect(x + 3, y + 15, 3, 1, inner);
                    canvas.fill_rect(x + 7, y + 15, 3, 1, inner);
                } else {
                    canvas.fill_rect(x + 7, y + 15, 2, 1, inner);
                    canvas.fill_rect(x + 10, y + 15, 2, 1, inner);
                }
                canvas.fill_rect(x + 4, y + 5, 12, 7, c);
                canvas.fill_rect(x + 5, y + 6, 10, 5, inner);
            }
            QsAction::TaskbarIconSize => {
                let inner = if active {
                    bg
                } else {
                    blend(theme_stroke(), theme_panel(), 18)
                };
                for (dx, size) in [(3i32, 3i32), (8, 4), (14, 5)] {
                    let dy = y + 16 - size;
                    canvas.fill_rect(x + dx, dy, size as usize, size as usize, c);
                    if size > 2 {
                        canvas.fill_rect(
                            x + dx + 1,
                            dy + 1,
                            (size - 2) as usize,
                            (size - 2) as usize,
                            inner,
                        );
                    }
                }
            }
        }
        let _ = (a, active);
    }

    fn paint_qs_content(&self, canvas: &mut Canvas<'_>, area: Area, _background: bool) {
        let (x, y) = (area.x, area.y);
        fill_rounded_blended(canvas, area, 12, theme_panel(), 238);
        outline(canvas, area, blend(theme_stroke(), theme_panel(), 30));

        // Header
        canvas.draw_text_system(x + QS_PADDING, y + 12, QS_TITLE, theme_text());
        let mut summary_buf = [0u8; 32];
        let summary = self.qs_summary(&mut summary_buf);
        let summary_w = font::text_width(summary) as i32;
        canvas.draw_text_system(
            x + area.width - QS_PADDING - summary_w,
            y + 12,
            summary,
            theme_muted(),
        );

        // Quick-action grid
        for (index, action) in QS_ACTION_ORDER.iter().enumerate() {
            let cell = self.qs_action_area_at(area, index);
            let active = self.qs_action_active(*action);
            let fill = if active {
                blend(theme_accent(), theme_panel(), 210)
            } else {
                blend(theme_stroke(), theme_panel(), 18)
            };
            let border = if active {
                blend(theme_accent(), theme_text(), 40)
            } else {
                blend(theme_stroke(), theme_panel(), 28)
            };
            fill_rounded(canvas, cell, QS_BUTTON_RADIUS, fill);
            outline(canvas, cell, border);

            let icon_x = cell.x + 10;
            let icon_y = cell.y + 8;
            let icon_fg = if active {
                rgb(20, 28, 38)
            } else {
                theme_text()
            };
            let icon_bg = if active {
                theme_accent()
            } else {
                blend(theme_stroke(), theme_panel(), 40)
            };
            self.draw_qs_action_icon(canvas, *action, icon_x, icon_y, icon_fg, icon_bg, active);

            let label = self.qs_action_label(*action);
            let sub = self.qs_action_subtitle(*action);
            let text_x = cell.x + 10;
            let label_y = cell.y + 30;
            let max_w = cell.width - 14;
            let mut lbuf = [0u8; 64];
            let llen = truncate_to_width(label.as_bytes(), max_w, &mut lbuf);
            let ltext = core::str::from_utf8(&lbuf[..llen]).unwrap_or(label);
            let label_color = if active {
                rgb(20, 28, 38)
            } else {
                theme_text()
            };
            let sub_color = if active {
                blend(rgb(20, 28, 38), theme_accent(), 140)
            } else {
                theme_muted()
            };
            canvas.draw_text_system(text_x, label_y, ltext, label_color);
            let mut sbuf = [0u8; 64];
            let slen = truncate_to_width(sub.as_bytes(), max_w, &mut sbuf);
            let stext = core::str::from_utf8(&sbuf[..slen]).unwrap_or(sub);
            canvas.draw_text_system(text_x, cell.y + cell.height - 12, stext, sub_color);
        }

        // Sliders
        let brightness_area = self.qs_slider_area_at(area, 0);
        let volume_area = self.qs_slider_area_at(area, 1);
        self.draw_qs_slider(canvas, brightness_area, "Brightness", self.brightness, true);
        let (vol_percent, muted) = match self.status.volume {
            VolumeStatus::Level { percent, muted } => (percent, muted),
            VolumeStatus::Unavailable => (0, true),
        };
        let vol_label = if muted { "Volume (muted)" } else { "Volume" };
        self.draw_qs_slider(canvas, volume_area, vol_label, vol_percent, !muted);

        // Footer
        let footer = self.qs_footer_area_at(area);
        canvas.fill_rect(
            x + QS_PADDING,
            footer.y,
            (area.width - QS_PADDING * 2).max(0) as usize,
            1,
            blend(theme_stroke(), theme_panel(), 24),
        );
        let mut bat_buf = [0u8; 32];
        let bat_text = self.qs_footer_status(&mut bat_buf);
        if let Some(sign_out) = self.qs_sign_out_area_at(area) {
            canvas.draw_text_system(x + QS_PADDING, y + 26, bat_text, theme_muted());
            self.draw_qs_footer_button(canvas, sign_out, "Sign out");
        } else {
            canvas.draw_text_system(x + QS_PADDING, footer.y + 14, bat_text, theme_muted());
        }

        let btn_y = footer.y + 8;
        let btn_h = 24;
        let power_w = 32;
        let restart_w = 32;
        let lock_w = 32;
        let settings_w = 32;
        let gap = 6;
        let power_x = x + area.width - QS_PADDING - power_w;
        let restart_x = power_x - gap - restart_w;
        let lock_x = restart_x - gap - lock_w;
        let settings_x = lock_x - gap - settings_w;
        self.draw_qs_footer_button(
            canvas,
            Area::new(settings_x, btn_y, settings_w, btn_h),
            "Settings",
        );
        self.draw_qs_footer_button(canvas, Area::new(lock_x, btn_y, lock_w, btn_h), "Lock");
        self.draw_qs_footer_button(
            canvas,
            Area::new(restart_x, btn_y, restart_w, btn_h),
            "Restart",
        );
        self.draw_qs_footer_button(canvas, Area::new(power_x, btn_y, power_w, btn_h), "Power");
    }

    fn render_qs(&self, canvas: &mut Canvas<'_>) {
        let area = self.qs_area();
        if self.three_d {
            self.render_qs_3d(canvas, area);
        } else {
            self.paint_qs_content(canvas, area, false);
        }
    }

    /// The Quick Settings panel, perspective-projected as a card tilted back
    /// in 3D (its bottom edge stays put; its top edge recedes and narrows)
    /// instead of blitted flat. The flat content is rendered once into
    /// `QS_PANEL_TEXTURE` at local origin, then sampled by two
    /// `textured_triangle_3d` calls per tile `canvas` this is invoked for
    /// (the Quick Settings area spans several `TILE_HEIGHT`-tall tiles);
    /// each call clips to its own `canvas`/depth bounds, so painting the
    /// full projected quad on every tile is safe and only the tile's own
    /// pixels are touched.
    fn render_qs_3d(&self, canvas: &mut Canvas<'_>, area: Area) {
        // SAFETY: single-threaded; this is the only live reference, and it
        // does not outlive this call.
        let texture_pixels = unsafe { &mut *QS_PANEL_TEXTURE.0.get() };
        let Some(mut texture) = Canvas::new(
            texture_pixels,
            0,
            0,
            area.width as usize,
            area.height as usize,
        ) else {
            return self.paint_qs_content(canvas, area, true);
        };
        texture.shade(|x, y| {
            blend(
                theme_panel(),
                wallpaper(area.x + x, area.y + y, self.height),
                PANEL_OPACITY,
            )
        });
        self.paint_qs_content(&mut texture, Area::new(0, 0, area.width, area.height), true);
        // The projected quad is narrower than the flat panel's footprint at
        // its receded top edge, so the corners it no longer covers would
        // otherwise still show whatever the previous frame drew there (the
        // flat panel, if 3D mode was just switched on) rather than the real
        // desktop background underneath -- itself 3D-projected, since 3D
        // mode is already on here. Painted before the depth buffer below
        // is (re-)cleared: `render_desktop_background` clears and uses
        // that same shared buffer for its own projection, so calling it
        // after this function's own clear would corrupt the depth test
        // this function's own triangles depend on.
        self.render_desktop_background(canvas);

        let half_width = (area.width / 2) << 16;
        // `area.height - 1`, not `area.height`: the bottom edge is meant to
        // land exactly on the panel's last pixel row (an inclusive bound),
        // not one row past it (the exclusive size `area.height` would give).
        let half_height = ((area.height - 1) << 16) / 2;
        const DISTANCE: i32 = 200 << 16;
        const TILT_DEPTH: i32 = 70 << 16;
        let camera = Camera::new(
            DISTANCE, // focal_length == distance: the (closest) bottom edge
            // keeps its original flat scale; only the receding top edge
            // narrows.
            DISTANCE,
            area.x + area.width / 2,
            area.y + area.height / 2,
        );
        let (Some(top_left), Some(top_right), Some(bottom_left), Some(bottom_right)) = (
            camera.project(-half_width, -half_height, TILT_DEPTH),
            camera.project(half_width, -half_height, TILT_DEPTH),
            camera.project(-half_width, half_height, 0),
            camera.project(half_width, half_height, 0),
        ) else {
            return self.paint_qs_content(canvas, area, true);
        };
        let vertex =
            |(x, y, depth): (i32, i32, u16), u: u8, v: u8| Vertex3Tex::new(x, y, depth, u, v);

        // SAFETY: single-threaded; this is the only live reference, and it
        // does not outlive this call.
        let depth_values = unsafe { &mut *TILE_DEPTH_3D.0.get() };
        let Some(mut depth) = DepthBuffer::new(
            depth_values,
            canvas.x(),
            canvas.y(),
            canvas.width(),
            canvas.height(),
        ) else {
            return self.paint_qs_content(canvas, area, true);
        };
        depth.clear(u16::MAX);
        let mut renderer = Renderer::new(canvas);
        renderer.textured_triangle_3d(
            &mut depth,
            vertex(top_left, 0, 0),
            vertex(top_right, 255, 0),
            vertex(bottom_left, 0, 255),
            &texture,
        );
        renderer.textured_triangle_3d(
            &mut depth,
            vertex(top_right, 255, 0),
            vertex(bottom_right, 255, 255),
            vertex(bottom_left, 0, 255),
            &texture,
        );
    }

    /// Close whichever panel is open. Returns the area to repaint.
    fn close_panels(&mut self) -> Area {
        let mut dirty = Area::new(0, 0, 0, 0);
        if self.launcher_open {
            dirty = dirty.union(self.toggle_launcher());
        }
        if self.center_open {
            dirty = dirty.union(self.center_area());
            self.center_open = false;
        }
        if self.qs_open {
            dirty = dirty.union(self.qs_area()).union(self.qs_button());
            self.qs_open = false;
        }
        dirty
    }

    fn toggle_qs(&mut self) -> Area {
        let opening = !self.qs_open;
        let mut dirty = self.close_panels();
        if opening {
            self.qs_open = true;
            dirty = dirty.union(self.qs_area()).union(self.qs_button());
        }
        dirty
    }

    /// Click one of the tray status glyphs. Network and battery open Quick
    /// Settings for their detail row; volume toggles the real output mute via
    /// the existing audio ABI. No new capability or client surface is involved.
    fn status_click(&mut self, index: usize) -> Area {
        let icon = self.status_area(index);
        if index != 1 {
            return self.toggle_qs().union(icon);
        }
        let Some(level) = self.status.toggle_mute() else {
            log(&[b"woven-shell: volume unavailable"]);
            return icon;
        };
        let mut digits = [0u8; 3];
        let length = status::format_percent(level, &mut digits);
        log(&[b"woven-shell: volume ", &digits[..length]]);
        icon.union(self.qs_area())
    }

    /// Show a short informational toast and return its damage area.
    fn toast_message(&mut self, text: &str) -> Area {
        let mut buffer = [0u8; TOAST_CHARS];
        let length = label(text.as_bytes(), TOAST_CHARS, &mut buffer);
        self.toast = Some(Toast {
            text: buffer,
            length,
            until: libwoven::ticks() + TOAST_TICKS,
        });
        self.toast_area()
    }

    /// Power off, or restart. Returns only if the machine is still
    /// running; a toast says why.
    fn power(&mut self, restart: bool) -> Area {
        log(if restart {
            &[b"woven-shell: restart"]
        } else {
            &[b"woven-shell: power off"]
        });
        let result = if restart {
            libwoven::restart()
        } else {
            libwoven::power_off()
        };
        let reason: &[u8] = match result {
            Err(_) => b"Not allowed to turn the machine off",
            Ok(1) => b"This machine has no ACPI power-off",
            Ok(2) => b"The firmware refused ACPI power-off",
            Ok(_) => b"The machine ignored the request",
        };
        let mut text = [0u8; TOAST_CHARS];
        let length = label(reason, TOAST_CHARS, &mut text);
        self.toast = Some(Toast {
            text,
            length,
            until: libwoven::ticks() + TOAST_TICKS,
        });
        self.close_panels().union(self.toast_area())
    }

    fn toggle_tiling(&mut self) -> Area {
        self.tiled = !self.tiled;
        log(if self.tiled {
            &[b"woven-shell: tiling on"]
        } else {
            &[b"woven-shell: tiling off"]
        });
        self.retile().union(self.qs_area())
    }

    /// Switch between display scales 2 and 1: the compositor surface is
    /// reallocated at the new geometry, every window is kept on screen (and
    /// tiled again if tiling is on), and the whole desktop is repainted.
    fn toggle_scale(&mut self) -> Area {
        let target = if self.scale == 2 { 1 } else { 2 };
        let Ok(info) = libwoven::compositor_set_scale(target) else {
            return Area::new(0, 0, 0, 0);
        };
        self.scale = info.scale;
        // The monitors scale together; the first stays the primary.
        let (outputs, monitors) =
            libwoven::compositor_outputs().unwrap_or(([libwoven::Output::default(); 4], 0));
        self.desktop_width = info.width as i32;
        self.width = if monitors > 0 {
            (outputs[0].width as i32).clamp(1, self.desktop_width)
        } else {
            self.desktop_width
        };
        self.height = info.height as i32;
        let (area_top, area_height) = self.usable_band();
        for window in self.windows.iter_mut().flatten() {
            window.x = window
                .x
                .clamp(0, (self.desktop_width - window.width).max(0));
            window.y = window.y.clamp(
                area_top + TITLE_HEIGHT,
                (area_top + area_height - window.height).max(area_top + TITLE_HEIGHT),
            );
        }
        self.pointer = (
            self.pointer.0.min(self.desktop_width - 1),
            self.pointer.1.min(self.height - 1),
        );
        log(if target == 1 {
            &[b"woven-shell: display scale 1x"]
        } else {
            &[b"woven-shell: display scale 2x"]
        });
        let _ = self.retile();
        self.screen()
    }

    fn badge_area(&self) -> Area {
        let clock = self.clock_area();
        Area::new(clock.x + clock.width - 26, clock.y + 7, 22, 22)
    }

    /// The Notification Center, sized to its rows, sits above the bottom
    /// taskbar's right end; empty while closed.
    fn center_area(&self) -> Area {
        if !self.center_open {
            return Area::new(0, 0, 0, 0);
        }
        let count = self.notes.iter().flatten().count();
        let height = (1 + count.max(1) as i32) * PANEL_ROW + 2;
        let y = (self.taskbar_top() - height - 4).max(0);
        Area::new(self.width - 4 - CENTER_WIDTH, y, CENTER_WIDTH, height)
    }

    /// The Notification Center's overlay: border, title row with Clear, and
    /// one row per remembered notification, drawn at `area`'s own position
    /// in `canvas`. Used both for the ordinary flat 2D panel and, rendered
    /// once at local origin into an offscreen texture, as the source the 3D
    /// mode's perspective projection samples.
    fn paint_center_content(&self, canvas: &mut Canvas<'_>, area: Area, _background: bool) {
        let (x, y) = (area.x, area.y);
        // Same rounded, near-opaque card treatment as the Quick Settings
        // panel and the lock screen, instead of a hard-edged square outline
        // with a flat header block.
        fill_rounded_blended(canvas, area, CHROME_RADIUS, theme_panel(), 235);
        outline(canvas, area, blend(theme_stroke(), theme_panel(), 34));
        canvas.draw_text_system(x + 6, y + 5, CENTER_TITLE, theme_accent());
        let clear_x = x + area.width - 6 - font::text_width(CENTER_CLEAR) as i32;
        canvas.draw_text_system(clear_x, y + 5, CENTER_CLEAR, theme_text());
        canvas.fill_rect(
            x + CHROME_RADIUS as i32,
            y + PANEL_ROW,
            (area.width - 2 * CHROME_RADIUS as i32).max(0) as usize,
            1,
            theme_accent(),
        );
        let mut any = false;
        for (row, note) in self.notes.iter().flatten().enumerate() {
            any = true;
            let row_y = y + 1 + (1 + row as i32) * PANEL_ROW;
            let row_bg = Area::new(x + 4, row_y + 1, area.width - 8, PANEL_ROW - 2);
            fill_rounded(canvas, row_bg, 4, blend(theme_stroke(), theme_panel(), 14));
            let text = core::str::from_utf8(&note.text[..note.length]).unwrap_or("");
            canvas.draw_text_system(x + 8, row_y + 4, text, theme_text());
        }
        if !any {
            canvas.draw_text_system(
                x + 8,
                y + 1 + PANEL_ROW + 4,
                "No notifications",
                theme_muted(),
            );
        }
    }

    fn render_center(&self, canvas: &mut Canvas<'_>) {
        let area = self.center_area();
        if self.three_d {
            self.render_center_3d(canvas, area);
        } else {
            self.paint_center_content(canvas, area, false);
        }
    }

    /// The Notification Center, perspective-projected as a card tilted back
    /// in 3D, the same technique as [`Self::render_qs_3d`]: the flat
    /// content is rendered once into `CENTER_TEXTURE` at local origin, then
    /// sampled by two `textured_triangle_3d` calls per tile `canvas` this
    /// is invoked for.
    fn render_center_3d(&self, canvas: &mut Canvas<'_>, area: Area) {
        // SAFETY: single-threaded; this is the only live reference, and it
        // does not outlive this call.
        let texture_pixels = unsafe { &mut *CENTER_TEXTURE.0.get() };
        let Some(mut texture) = Canvas::new(
            texture_pixels,
            0,
            0,
            area.width as usize,
            area.height as usize,
        ) else {
            return self.paint_center_content(canvas, area, true);
        };
        texture.shade(|x, y| {
            blend(
                theme_panel(),
                wallpaper(area.x + x, area.y + y, self.height),
                PANEL_OPACITY,
            )
        });
        self.paint_center_content(&mut texture, Area::new(0, 0, area.width, area.height), true);
        // As in `render_qs_3d`: paint the (3D-projected) desktop background
        // before the depth buffer below is (re-)cleared, since
        // `render_desktop_background` clears and uses that same shared
        // buffer for its own projection and would otherwise corrupt the
        // depth test this function's own triangles depend on.
        self.render_desktop_background(canvas);

        let half_width = (area.width / 2) << 16;
        let half_height = ((area.height - 1) << 16) / 2;
        const DISTANCE: i32 = 200 << 16;
        const TILT_DEPTH: i32 = 70 << 16;
        let camera = Camera::new(
            DISTANCE,
            DISTANCE,
            area.x + area.width / 2,
            area.y + area.height / 2,
        );
        let (Some(top_left), Some(top_right), Some(bottom_left), Some(bottom_right)) = (
            camera.project(-half_width, -half_height, TILT_DEPTH),
            camera.project(half_width, -half_height, TILT_DEPTH),
            camera.project(-half_width, half_height, 0),
            camera.project(half_width, half_height, 0),
        ) else {
            return self.paint_center_content(canvas, area, true);
        };
        let vertex =
            |(x, y, depth): (i32, i32, u16), u: u8, v: u8| Vertex3Tex::new(x, y, depth, u, v);

        // SAFETY: single-threaded; this is the only live reference, and it
        // does not outlive this call.
        let depth_values = unsafe { &mut *TILE_DEPTH_3D.0.get() };
        let Some(mut depth) = DepthBuffer::new(
            depth_values,
            canvas.x(),
            canvas.y(),
            canvas.width(),
            canvas.height(),
        ) else {
            return self.paint_center_content(canvas, area, true);
        };
        depth.clear(u16::MAX);
        let mut renderer = Renderer::new(canvas);
        renderer.textured_triangle_3d(
            &mut depth,
            vertex(top_left, 0, 0),
            vertex(top_right, 255, 0),
            vertex(bottom_left, 0, 255),
            &texture,
        );
        renderer.textured_triangle_3d(
            &mut depth,
            vertex(top_right, 255, 0),
            vertex(bottom_right, 255, 255),
            vertex(bottom_left, 0, 255),
            &texture,
        );
    }

    /// Open or close the Notification Center. Opening it closes the
    /// launcher and marks every notification read. Returns the area to
    /// repaint.
    fn toggle_center(&mut self) -> Area {
        let opening = !self.center_open;
        let mut dirty = self.close_panels();
        self.center_open = opening;
        if self.center_open && self.unread > 0 {
            self.unread = 0;
            dirty = dirty.union(self.taskbar());
        }
        dirty.union(self.center_area())
    }

    /// Remember a notification from `sender`. Returns the area to repaint.
    fn remember(&mut self, sender: process::Id, text: &[u8]) -> Area {
        // The sender's window title names it; a sender without a window is
        // "app".
        let window = self
            .windows
            .iter()
            .flatten()
            .find(|window| window.owner == sender);
        let source = window.map_or(&b"app"[..], |window| &window.title[..window.title_length]);
        let mut row = [0u8; 64];
        let mut length = 0;
        for part in [source, b": ", text] {
            let take = part.len().min(row.len() - length);
            row[length..length + take].copy_from_slice(&part[..take]);
            length += take;
        }
        let mut note = Note {
            text: [0; 32],
            length: 0,
        };
        note.length = label(&row[..length], CENTER_CHARS, &mut note.text);
        let before = self.center_area();
        self.notes.rotate_right(1);
        self.notes[0] = Some(note);
        if !self.center_open {
            self.unread += 1;
        }
        before.union(self.center_area()).union(self.taskbar())
    }

    /// Forget every notification. Returns the area to repaint.
    fn clear_notes(&mut self) -> Area {
        let before = self.center_area();
        self.notes = [None; MAX_NOTES];
        self.unread = 0;
        log(&[b"woven-shell: notifications cleared"]);
        before.union(self.center_area()).union(self.taskbar())
    }

    fn render_title(
        window: &Window,
        focused: bool,
        canvas: &mut Canvas<'_>,
        three_d: bool,
        height: i32,
        close_hovered: bool,
    ) {
        let area = window.title_area();
        let fill = theme_title(focused);
        if three_d {
            Self::render_title_3d(area, fill, canvas);
        } else {
            // Rounded top corners, square bottom: the standard modern
            // window shape (Windows, macOS, GNOME all use it) -- the title
            // bar's bottom edge sits flush against the square body below
            // it, while its top corners read as a floating card rather
            // than a flat slab. The rounded fill below leaves the handful
            // of corner pixels outside the curve untouched, and `draw`
            // presents this canvas opaquely from a reused scratch buffer
            // (no transparent-key compositing here, unlike the floating
            // panels), so those pixels must be given real content -- the
            // desktop wallpaper, the common case for what is behind a
            // window's top corners -- rather than left holding whatever an
            // earlier, unrelated draw call put in the shared scratch tile.
            canvas.shade(|x, y| wallpaper(x, y, height));
            Renderer::new(canvas).rounded_rect_top_gradient(
                rect_of(area),
                CHROME_RADIUS_SMALL,
                color_of(lighten(fill, 40)),
                color_of(fill),
            );
        }
        let close = window.close_area();
        if !close.is_empty() {
            let close_fill = if close_hovered {
                lighten(CLOSE_FILL, 28)
            } else {
                CLOSE_FILL
            };
            fill_rounded(canvas, close, CHROME_RADIUS_SMALL, close_fill);
            canvas.draw_ui_text(close.x + 2, close.y - 1, "x", theme_text(), BODY_TEXT);
        }
        let reserved = if close.is_empty() {
            8
        } else {
            8 + CLOSE_SIZE + 4
        };
        let available = (window.width - reserved).max(0);
        let mut buffer = [0u8; 64];
        let length =
            truncate_to_width(&window.title[..window.title_length], available, &mut buffer);
        let text = core::str::from_utf8(&buffer[..length]).unwrap_or("");
        canvas.draw_ui_text(area.x + 8, area.y + 2, text, theme_text(), BODY_TEXT);
    }

    /// A window's title-bar fill, perspective-projected as a card tilted
    /// back in 3D (bottom edge anchored, top edge receded and narrowed),
    /// instead of flat. Flat-colour, not textured -- unlike the Quick
    /// Settings panel, there is no bounded-size offscreen render to sample,
    /// since a title bar's width is the window's own and windows can be
    /// much wider than `QS_PANEL_TEXTURE` is sized for. The flat colour is
    /// filled first so any gap between the narrowed top edge and the
    /// original flat footprint still shows a sensible colour (the window's
    /// own fill) rather than whatever this tile's shared scratch buffer
    /// held from an unrelated previous repaint.
    fn render_title_3d(area: Area, fill: u32, canvas: &mut Canvas<'_>) {
        canvas.fill_rect(
            area.x,
            area.y,
            area.width as usize,
            area.height as usize,
            fill,
        );
        let half_width = (area.width / 2) << 16;
        let half_height = ((area.height - 1) << 16) / 2;
        const DISTANCE: i32 = 200 << 16;
        const TILT_DEPTH: i32 = 20 << 16;
        let camera = Camera::new(
            DISTANCE,
            DISTANCE,
            area.x + area.width / 2,
            area.y + area.height / 2,
        );
        let (Some(top_left), Some(top_right), Some(bottom_left), Some(bottom_right)) = (
            camera.project(-half_width, -half_height, TILT_DEPTH),
            camera.project(half_width, -half_height, TILT_DEPTH),
            camera.project(-half_width, half_height, 0),
            camera.project(half_width, half_height, 0),
        ) else {
            return;
        };
        let color =
            libwoven::graphics::Color::rgb((fill >> 16) as u8, (fill >> 8) as u8, fill as u8);
        let vertex = |(x, y, depth): (i32, i32, u16)| Vertex3::new(x, y, depth, color);

        // SAFETY: single-threaded; this is the only live reference, and it
        // does not outlive this call.
        let depth_values = unsafe { &mut *TILE_DEPTH_3D.0.get() };
        let Some(mut depth) = DepthBuffer::new(
            depth_values,
            canvas.x(),
            canvas.y(),
            canvas.width(),
            canvas.height(),
        ) else {
            return;
        };
        depth.clear(u16::MAX);
        let mut renderer = Renderer::new(canvas);
        renderer.triangle_3d(
            &mut depth,
            vertex(top_left),
            vertex(top_right),
            vertex(bottom_left),
        );
        renderer.triangle_3d(
            &mut depth,
            vertex(top_right),
            vertex(bottom_right),
            vertex(bottom_left),
        );
    }

    /// The toast's overlay: border and text over its blended background,
    /// drawn at `area`'s own position in `canvas`. Used both for the
    /// ordinary flat 2D toast and, rendered once at local origin into an
    /// offscreen texture, as the source the 3D mode's perspective
    /// projection samples.
    fn paint_toast_content(
        &self,
        toast: &Toast,
        canvas: &mut Canvas<'_>,
        area: Area,
        background: bool,
    ) {
        // Rounded, near-opaque card, matching the rest of the floating
        // chrome, instead of a hard-edged square outline.
        if background {
            fill_rounded_blended(canvas, area, CHROME_RADIUS_SMALL, theme_toast(), 235);
        }
        let text = core::str::from_utf8(&toast.text[..toast.length]).unwrap_or("");
        canvas.draw_text_system(area.x + 6, area.y + 8, text, theme_text());
    }

    fn render_toast(&self, toast: &Toast, canvas: &mut Canvas<'_>) {
        let area = self.toast_area();
        if self.three_d {
            self.render_toast_3d(toast, canvas, area);
        } else {
            self.paint_toast_content(toast, canvas, area, false);
        }
    }

    /// The toast, perspective-projected as a card tilted back in 3D, the
    /// same technique as [`Self::render_qs_3d`]: the flat content is
    /// rendered once into `TOAST_TEXTURE` at local origin, then sampled by
    /// two `textured_triangle_3d` calls per tile `canvas` this is invoked
    /// for.
    fn render_toast_3d(&self, toast: &Toast, canvas: &mut Canvas<'_>, area: Area) {
        // SAFETY: single-threaded; this is the only live reference, and it
        // does not outlive this call.
        let texture_pixels = unsafe { &mut *TOAST_TEXTURE.0.get() };
        let Some(mut texture) = Canvas::new(
            texture_pixels,
            0,
            0,
            area.width as usize,
            area.height as usize,
        ) else {
            return self.paint_toast_content(toast, canvas, area, true);
        };
        texture.shade(|x, y| {
            blend(
                theme_toast(),
                wallpaper(area.x + x, area.y + y, self.height),
                TOAST_OPACITY,
            )
        });
        self.paint_toast_content(
            toast,
            &mut texture,
            Area::new(0, 0, area.width, area.height),
            true,
        );
        // As in `render_qs_3d`: paint the (3D-projected) desktop background
        // before the depth buffer below is (re-)cleared, since
        // `render_desktop_background` clears and uses that same shared
        // buffer for its own projection and would otherwise corrupt the
        // depth test this function's own triangles depend on.
        self.render_desktop_background(canvas);

        let half_width = (area.width / 2) << 16;
        let half_height = ((area.height - 1) << 16) / 2;
        const DISTANCE: i32 = 200 << 16;
        const TILT_DEPTH: i32 = 30 << 16;
        let camera = Camera::new(
            DISTANCE,
            DISTANCE,
            area.x + area.width / 2,
            area.y + area.height / 2,
        );
        let (Some(top_left), Some(top_right), Some(bottom_left), Some(bottom_right)) = (
            camera.project(-half_width, -half_height, TILT_DEPTH),
            camera.project(half_width, -half_height, TILT_DEPTH),
            camera.project(-half_width, half_height, 0),
            camera.project(half_width, half_height, 0),
        ) else {
            return self.paint_toast_content(toast, canvas, area, true);
        };
        let vertex =
            |(x, y, depth): (i32, i32, u16), u: u8, v: u8| Vertex3Tex::new(x, y, depth, u, v);

        // SAFETY: single-threaded; this is the only live reference, and it
        // does not outlive this call.
        let depth_values = unsafe { &mut *TILE_DEPTH_3D.0.get() };
        let Some(mut depth) = DepthBuffer::new(
            depth_values,
            canvas.x(),
            canvas.y(),
            canvas.width(),
            canvas.height(),
        ) else {
            return self.paint_toast_content(toast, canvas, area, true);
        };
        depth.clear(u16::MAX);
        let mut renderer = Renderer::new(canvas);
        renderer.textured_triangle_3d(
            &mut depth,
            vertex(top_left, 0, 0),
            vertex(top_right, 255, 0),
            vertex(bottom_left, 0, 255),
            &texture,
        );
        renderer.textured_triangle_3d(
            &mut depth,
            vertex(top_right, 255, 0),
            vertex(bottom_right, 255, 255),
            vertex(bottom_left, 0, 255),
            &texture,
        );
    }

    /// The pointer, as an overlay: its transparent cells stay on the key.
    fn render_cursor(&self, canvas: &mut Canvas<'_>) {
        let (left, top) = self.pointer;
        for (row, line) in CURSOR.iter().enumerate() {
            for (column, cell) in line.iter().enumerate() {
                let color = match cell {
                    b'B' => rgb(0, 0, 0),
                    b'W' => theme_text(),
                    _ => continue,
                };
                let x = left + column as i32 * 2;
                let y = top + row as i32 * 2;
                canvas.fill_rect(x, y, 2, 2, color);
            }
        }
    }

    /// Recompose `area` completely, bottom to top.
    fn repaint(&mut self, painter: &mut Painter<'_>, mut area: Area) {
        // A client can release its surface between check_clients and a blit.
        // Recover before presenting the frame, using the same teardown as the
        // liveness path. Each retry removes one window, so work is bounded.
        for _ in 0..=MAX_WINDOWS {
            let Some(slot) = self.repaint_once(painter, area) else {
                return;
            };
            let Some(window) = self.windows[slot] else {
                fail(8);
            };
            if libwoven::compositor_blit_damage(window.token, window.x, window.y).is_ok() {
                // The surface is still valid: retain the unexpected failure
                // diagnostic rather than classifying any blit error as exit.
                log(&[
                    b"woven-shell: shared surface compose failed: ",
                    &window.title[..window.title_length],
                ]);
                fail(8);
            }
            log(&[b"woven-shell: released surface removed before present"]);
            self.close(slot);
            // Closing can change focus, tiling and the taskbar outside area.
            // Rebuild the complete frame after this rare lifetime race.
            area = self.screen();
        }
        fail(8);
    }

    /// Return a client that vanished while composing this frame.
    fn repaint_once(&self, painter: &mut Painter<'_>, area: Area) -> Option<usize> {
        let area = area.intersect(self.screen());
        if area.is_empty() {
            return None;
        }
        // A single repaint can take many ticks in software; snapshot once so a
        // slow compose does not burn through a resize grace window by itself.
        let now = libwoven::ticks();
        // Recompose the lock scene inside the requested damage. Account
        // selection invalidates the card, while PIN edits invalidate only
        // the prompt and dots. Cursor movement damages its old and new bounds.
        if self.locked {
            painter.draw(area, |canvas| self.render_lock(canvas));
            let cursor = self.cursor_area().intersect(area);
            if !cursor.is_empty() {
                painter.overlay(cursor, |canvas| self.render_cursor(canvas));
            }
            return None;
        }
        painter.draw(area, |canvas| self.render_desktop(canvas));

        for (index, icon) in self.tray.iter().enumerate() {
            let Some(icon) = icon else { continue };
            let place = self.tray_area(index);
            let part = place.intersect(area);
            if !part.is_empty() {
                // A failure means the icon's surface is gone; the next
                // liveness check removes it.
                let region = part.relative_to(place.x, place.y);
                let _ = libwoven::compositor_blit_region_shared(icon.token, region, part.x, part.y);
            }
        }

        let focused = self.focused();
        // Windows may sit on any monitor; only the bar's own band is excluded.
        let (band_top, band_height) = self.usable_band();
        let above_taskbar = Area::new(0, band_top, self.desktop_width, band_height);
        for (stack_index, &slot) in self.stack[..self.stacked].iter().enumerate() {
            let Some(window) = &self.windows[slot] else {
                continue;
            };
            // Window bodies are submitted with an opaque blit. If a fully
            // opaque higher window contains this entire footprint, neither
            // the lower title/body nor its shadow can affect final pixels.
            // Skip it before issuing any client blits. The stack is capped by
            // MAX_WINDOWS, so this bounded scan cannot turn repaint into an
            // unbounded scene walk.
            if self.frame_is_fully_occluded(stack_index, window.footprint()) {
                continue;
            }
            let bands = if Some(slot) == focused {
                FOCUSED_SHADOW
            } else {
                UNFOCUSED_SHADOW
            };
            let frame = window.frame();
            // Everything about a fading window, its shadow included, is
            // composed at its current opacity.
            let alpha = window.alpha();
            if alpha == 0 {
                continue;
            }
            // Shadow bands are offset down/right of the frame, so only the
            // ring outside the frame is visible: the title, client surface
            // and border below overwrite the interior. Blending the whole
            // frame three times per window made a band-filling window issue
            // millions of per-pixel blends on the software compositor. Clip
            // to the visible ring first; the remaining present_region_blended
            // work is bounded by the shadow reach times the window perimeter.
            for (offset, opacity) in bands {
                let band = Area::new(
                    frame.x + offset,
                    frame.y + offset,
                    frame.width,
                    frame.height,
                );
                let opacity = (u32::from(opacity) * u32::from(alpha) / 255) as u8;
                if opacity == 0 {
                    continue;
                }
                for piece in band.subtract(frame) {
                    let part = piece.intersect(area).intersect(above_taskbar);
                    if !part.is_empty() {
                        painter.blend(part, SHADOW, opacity);
                    }
                }
            }
            let active = Some(slot) == focused;
            let title = window.title_area().intersect(area);
            if !title.is_empty() {
                let close_hovered = window.close_area().contains(self.pointer.0, self.pointer.1);
                if alpha == u8::MAX {
                    painter.draw(title, |canvas| {
                        Self::render_title(
                            window,
                            active,
                            canvas,
                            self.three_d,
                            self.height,
                            close_hovered,
                        )
                    });
                } else {
                    painter.draw_blended(title, alpha, |canvas| {
                        Self::render_title(
                            window,
                            active,
                            canvas,
                            self.three_d,
                            self.height,
                            close_hovered,
                        )
                    });
                }
            }
            let surface = Area::new(window.x, window.y, window.surface_w, window.surface_h);
            let body = window.body().intersect(surface).intersect(area);
            if !body.is_empty() {
                let region = body.relative_to(window.x, window.y);
                let result = if alpha == u8::MAX {
                    libwoven::compositor_blit_region_shared(window.token, region, body.x, body.y)
                } else {
                    libwoven::compositor_blend_region_shared(
                        window.token,
                        region,
                        body.x,
                        body.y,
                        alpha,
                    )
                };
                // A resize deliberately permits a bounded gap between the
                // old surface's release and the replacement WRSZ message.
                if result.is_err() && now >= window.resizing_until {
                    return Some(slot);
                }
            }
            // A client may clamp a maximize WSIZ to a smaller surface; fill the
            // uncovered body so desktop background never shows through the frame.
            let full_body = window.body().intersect(above_taskbar).intersect(area);
            if full_body.width > window.surface_w || full_body.height > window.surface_h {
                let sw = window.surface_w.max(0);
                let sh = window.surface_h.max(0);
                let right = Area::new(window.x + sw, window.y, window.width - sw, window.height);
                let bottom = Area::new(window.x, window.y + sh, sw, window.height - sh);
                for gap in [right, bottom] {
                    let part = gap.intersect(area).intersect(above_taskbar);
                    if !part.is_empty() {
                        painter.blend(part, theme_panel(), 255);
                    }
                }
            }
            // Subtle Win11-style window border: accent for focused, muted for inactive.
            let border_color = if active {
                blend(theme_accent(), theme_stroke(), 90)
            } else {
                blend(theme_stroke(), theme_panel(), 72)
            };
            let frame = window.frame().intersect(above_taskbar);
            for edge in [
                Area::new(frame.x, frame.y, frame.width, 1),
                Area::new(frame.x, frame.y + frame.height - 1, frame.width, 1),
                Area::new(frame.x, frame.y, 1, frame.height),
                Area::new(frame.x + frame.width - 1, frame.y, 1, frame.height),
            ] {
                let part = edge.intersect(area);
                if !part.is_empty() {
                    // Keyed overlay: only the border pixels land, so body blits
                    // already on screen are preserved.
                    painter.overlay(part, |canvas| {
                        canvas.fill_rect(
                            part.x,
                            part.y,
                            part.width as usize,
                            part.height as usize,
                            border_color,
                        );
                    });
                }
            }
        }

        if let Some(toast) = &self.toast {
            let toast_area = self.toast_area();
            let part = toast_area.intersect(area);
            if !part.is_empty() {
                if self.three_d {
                    painter.blend(part, theme_toast(), TOAST_OPACITY);
                } else {
                    painter.blend_rounded(
                        toast_area,
                        theme_toast(),
                        TOAST_OPACITY,
                        CHROME_RADIUS_SMALL,
                    );
                }
                painter.overlay(part, |canvas| self.render_toast(toast, canvas));
            }
        }

        let overview = self.overview_area().intersect(area);
        if !overview.is_empty() {
            // Floating Start panel: draw desktop behind it, then the rounded
            // panel content so corners blend correctly over wallpaper/icons.
            painter.draw(overview, |canvas| {
                self.render_desktop(canvas);
                self.paint_overview_content(canvas);
            });
        }

        let qs = self.qs_area().intersect(area);
        if !qs.is_empty() {
            if self.three_d {
                painter.blend(qs, theme_panel(), PANEL_OPACITY);
            } else {
                painter.blend_rounded(self.qs_area(), theme_panel(), PANEL_OPACITY, CHROME_RADIUS);
            }
            painter.overlay(qs, |canvas| self.render_qs(canvas));
        }

        let center = self.center_area().intersect(area);
        if !center.is_empty() {
            if self.three_d {
                painter.blend(center, theme_panel(), PANEL_OPACITY);
            } else {
                painter.blend_rounded(
                    self.center_area(),
                    theme_panel(),
                    PANEL_OPACITY,
                    CHROME_RADIUS,
                );
            }
            painter.overlay(center, |canvas| self.render_center(canvas));
        }

        let cursor = self.cursor_area().intersect(area);
        if !cursor.is_empty() {
            painter.overlay(cursor, |canvas| self.render_cursor(canvas));
        }
        None
    }

    fn frame_is_fully_occluded(&self, stack_index: usize, footprint: Area) -> bool {
        self.stack[stack_index + 1..self.stacked]
            .iter()
            .filter_map(|&higher_slot| self.windows[higher_slot].as_ref())
            .any(|higher| {
                higher.alpha() == u8::MAX && higher.frame().intersect(footprint) == footprint
            })
    }

    fn raise(&mut self, slot: usize) {
        let Some(position) = self.stack[..self.stacked].iter().position(|&s| s == slot) else {
            return;
        };
        self.stack[position..self.stacked].rotate_left(1);
    }

    /// Focus window `slot`, raising it. Returns the area to repaint.
    fn focus(&mut self, slot: usize) -> Area {
        if self.focused() == Some(slot) {
            return Area::new(0, 0, 0, 0);
        }
        let previous = self
            .focused()
            .and_then(|old| self.windows[old])
            .map(|w| w.footprint());
        self.raise(slot);
        let current = self.windows[slot]
            .map(|w| w.footprint())
            .unwrap_or(Area::new(0, 0, 0, 0));
        current
            .union(previous.unwrap_or(Area::new(0, 0, 0, 0)))
            .union(self.taskbar())
    }

    /// Switch focus within the current workspace's bounded visible stack.
    /// Forward selects the next-most-recent window; reverse selects the
    /// opposite end. Minimized and other-workspace windows are absent from
    /// this stack, so they cannot be restored or crossed accidentally.
    fn cycle_window_focus(&mut self, reverse: bool) -> Area {
        self.cancel_pointer_gesture();
        let panels = self.close_panels();
        let Some(target) = window_switcher::target(&self.stack[..self.stacked], reverse) else {
            return panels;
        };
        log(&[if reverse {
            b"woven-shell: Shift+Alt+Tab window focus"
        } else {
            b"woven-shell: Alt+Tab window focus"
        }]);
        panels.union(self.focus(target))
    }

    /// A window is minimized while its slot is outside the visual stack: it
    /// is then never painted, focused or hit-tested, but it keeps its taskbar
    /// entry so it can be restored.
    fn is_minimized(&self, slot: usize) -> bool {
        self.windows[slot].is_some() && !self.stack[..self.stacked].contains(&slot)
    }

    /// Minimize `slot`, handing focus to the next window down the stack.
    fn minimize(&mut self, slot: usize) -> Area {
        let Some(position) = self.stack[..self.stacked].iter().position(|&s| s == slot) else {
            return Area::new(0, 0, 0, 0);
        };
        self.cancel_pointer_gesture();
        let hidden = self.windows[slot]
            .map(|w| w.footprint())
            .unwrap_or(Area::new(0, 0, 0, 0));
        self.stack[position..self.stacked].rotate_left(1);
        self.stacked -= 1;
        let next = self
            .focused()
            .and_then(|top| self.windows[top])
            .map(|w| w.footprint())
            .unwrap_or(Area::new(0, 0, 0, 0));
        log(&[b"woven-shell: window minimized"]);
        hidden.union(next).union(self.taskbar())
    }

    /// Restore a minimized window to the top of the stack and focus it.
    fn restore(&mut self, slot: usize) -> Area {
        if !self.is_minimized(slot) || self.stacked >= self.stack.len() {
            return Area::new(0, 0, 0, 0);
        }
        let previous = self
            .focused()
            .and_then(|top| self.windows[top])
            .map(|w| w.footprint())
            .unwrap_or(Area::new(0, 0, 0, 0));
        self.stack[self.stacked] = slot;
        self.stacked += 1;
        log(&[b"woven-shell: window restored"]);
        let current = self.windows[slot]
            .map(|w| w.footprint())
            .unwrap_or(Area::new(0, 0, 0, 0));
        previous.union(current).union(self.taskbar())
    }

    /// Taskbar button policy: the focused window's button minimizes it, a
    /// minimized window's button restores it, and any other focuses it.
    fn taskbar_activate(&mut self, slot: usize) -> Area {
        if self.focused() == Some(slot) {
            self.minimize(slot)
        } else if self.is_minimized(slot) {
            self.restore(slot)
        } else {
            self.focus(slot)
        }
    }

    /// Maximize or restore window `slot`, from a right-click on its title
    /// bar. A maximized window's frame fills the usable band -- the title
    /// bar at the very top, the client area below it to the band's bottom;
    /// the exact pre-maximize geometry is remembered and returned verbatim
    /// on restore. Returns the areas to repaint.
    fn toggle_maximize(&mut self, slot: usize) -> Area {
        let (_, band_height) = self.usable_band();
        let Some(window) = self.windows[slot].as_mut() else {
            return Area::new(0, 0, 0, 0);
        };
        let before = window.footprint();
        let (next_x, next_y, next_w, next_h, next_maximized) = if window.maximized {
            let [x, y, width, height] = window.restore;
            (x, y, width, height, false)
        } else {
            (
                0,
                TITLE_HEIGHT,
                self.width,
                (band_height - TITLE_HEIGHT).max(0),
                true,
            )
        };
        if !window.maximized {
            window.restore = [window.x, window.y, window.width, window.height];
        }
        window.x = next_x;
        window.y = next_y;
        window.width = next_w;
        window.height = next_h;
        window.maximized = next_maximized;
        if (window.surface_w, window.surface_h) != (next_w, next_h) {
            let mut request = [0u8; 8];
            request[..4].copy_from_slice(b"WSIZ");
            request[4..6].copy_from_slice(&(next_w as u16).to_le_bytes());
            request[6..].copy_from_slice(&(next_h as u16).to_le_bytes());
            window.resizing_until = libwoven::ticks() + RESIZE_GRACE;
            if libwoven::message_send(window.owner, &request).is_err() {
                log(&[
                    b"woven-shell: WSIZ send failed: ",
                    &window.title[..window.title_length],
                ]);
            }
        }
        if next_maximized {
            log(&[
                b"woven-shell: window maximized: ",
                &window.title[..window.title_length],
            ]);
        } else {
            log(&[
                b"woven-shell: window restored: ",
                &window.title[..window.title_length],
            ]);
        }
        let after = self
            .windows
            .get(slot)
            .and_then(|window| window.as_ref())
            .map(Window::footprint)
            .unwrap_or(before);
        before.union(after)
    }

    /// Pin or unpin the app behind a taskbar entry, and say which happened
    /// in a toast. The whole strip repaints because the group re-flows
    /// around its pins. In-session state only: the shell process holds
    /// `FileRead` and no settings-write path exists, so pins reset to the
    /// installed record's list on the next boot, and no message here
    /// promises otherwise.
    fn toggle_pin(&mut self, entry: TaskbarEntry) -> Area {
        let Some((name, length)) = self.entry_app_name(entry) else {
            return self.toast_message("No app for this window");
        };
        let Ok(name) = core::str::from_utf8(&name[..length]) else {
            return self.toast_message("Cannot pin");
        };
        if self.pinned.contains(name) {
            self.pinned.unpin(name);
            let mut buffer = [0u8; 48];
            let text = pin_text(b"Unpinned ", name.as_bytes(), &mut buffer);
            log(&[b"woven-shell: ", text.as_bytes()]);
            // Persist pins (best-effort; requires FileWrite)
            self.save_pins();
            let toast = self.toast_message(text);
            return self.taskbar().union(toast);
        }
        let mut buffer = [0u8; 48];
        let text = pin_text(b"Pinned ", name.as_bytes(), &mut buffer);
        log(&[b"woven-shell: ", text.as_bytes()]);
        let toast = self.toast_message(text);
        match self.pinned.pin(name) {
            Ok(()) => {
                self.save_pins();
                self.taskbar().union(toast)
            }
            Err(PinError::Full) => self.taskbar().union(self.toast_message("Pin list full")),
            Err(PinError::Invalid) => self.taskbar().union(self.toast_message("Cannot pin")),
            // `contains` just said otherwise; report without changing.
            Err(PinError::Duplicate) => self.taskbar().union(self.toast_message("Already pinned")),
        }
    }

    /// Persist the current pinned list to a settings file (best-effort).
    fn save_pins(&self) {
        // Build comma-separated pin list
        let mut buf = [0u8; 256];
        let mut len = 0;
        for i in 0..self.pinned.len() {
            if let Some(name) = self.pinned.get(i) {
                if len > 0 && len < buf.len() {
                    buf[len] = b',';
                    len += 1;
                }
                let name_bytes = name.as_bytes();
                let nlen = name_bytes.len().min(buf.len() - len);
                buf[len..len + nlen].copy_from_slice(&name_bytes[..nlen]);
                len += nlen;
            }
        }
        if let Ok(f) = libwoven::open_access("/tmp/.wovenhat_pins", 2 | 4) {
            let _ = libwoven::write_file_all(f, &buf[..len]);
            let _ = libwoven::close(f);
        }
    }

    /// borrows the catalog. Windows whose owner the shell did not launch
    /// have no app, so they have no name.
    fn entry_app_name(&self, entry: TaskbarEntry) -> Option<([u8; MAX_APP_NAME], usize)> {
        let app = match entry {
            TaskbarEntry::PinnedApp(app) => self.apps[app],
            TaskbarEntry::Window(slot) => self.window_app(slot).and_then(|app| self.apps[app]),
        }?;
        let name = app.name();
        if name.is_empty() || name.len() > MAX_APP_NAME {
            return None;
        }
        let mut buffer = [0u8; MAX_APP_NAME];
        buffer[..name.len()].copy_from_slice(name);
        Some((buffer, name.len()))
    }

    /// Right-click on an empty part of the strip: flip the auto-hide
    /// preference in-session, with a toast saying which way it went.
    /// Enabling hides the bar immediately; disabling reveals it. Like
    /// pins, the preference resets on the next boot to whatever the
    /// installed settings record says; no write path is pretended.
    fn toggle_auto_hide(&mut self) -> Area {
        let changed = self.auto_hide.toggle();
        let text = if self.auto_hide.enabled() {
            "Taskbar auto-hide on"
        } else {
            "Taskbar auto-hide off"
        };
        log(&[b"woven-shell: ", text.as_bytes()]);
        let toast = self.toast_message(text);
        let strip = if changed {
            self.taskbar()
        } else {
            Area::new(0, 0, 0, 0)
        };
        strip.union(toast)
    }

    /// Open a window for `owner`. Returns the areas to repaint.
    fn open(&mut self, owner: process::Id, message: &[u8]) -> Dirty {
        if message.len() < 16 {
            return Dirty::new();
        }
        let token = u64::from_le_bytes(message[4..12].try_into().unwrap_or([0; 8]));
        let width = i32::from(u16::from_le_bytes([message[12], message[13]]));
        let height = i32::from(u16::from_le_bytes([message[14], message[15]]));
        // `work_area()` expresses the same usable band as a `Frame`;
        // `usable_band()` gives it as plain bounds, what this validation
        // and placement arithmetic need.
        let (area_top, area_height) = self.usable_band();
        if libwoven::surface_owner(token) != owner
            || !(1..=self.width).contains(&width)
            || !(1..=area_height - TITLE_HEIGHT).contains(&height)
        {
            log(&[b"woven-shell: window open rejected"]);
            return Dirty::new();
        }
        let Some(slot) = self.windows.iter().position(Option::is_none) else {
            return Dirty::new();
        };
        let offset = CASCADE_ORIGIN + (self.opened % 6) * CASCADE_STEP;
        self.opened += 1;
        // Keep the whole frame inside the usable band and on screen.
        let x = offset.min((self.width - width).max(0));
        let y = offset.min((area_top + area_height - height).max(area_top + TITLE_HEIGHT));
        let mut title = [0u8; MAX_TITLE];
        let title_length = (message.len() - 16).min(MAX_TITLE);
        title[..title_length].copy_from_slice(&message[16..16 + title_length]);
        let identity = title;
        // Reduced motion: appear at full opacity immediately rather than
        // animate in, matching libwoven::accessibility::Settings's own
        // "duration 0" convention for this preference.
        let mut fade = Spring::new(if self.reduced_motion {
            i32::from(u8::MAX)
        } else {
            0
        });
        fade.set_target(i32::from(u8::MAX));
        let window = Window {
            owner,
            token,
            x,
            y,
            width,
            height,
            identity,
            identity_length: title_length,
            title,
            title_length,
            fade,
            workspace: self.workspace,
            resizing_until: 0,
            cancellation_protocol: false,
            keyboard_v2: false,
            maximized: false,
            restore: [0; 4],
            surface_w: width,
            surface_h: height,
        };
        self.windows[slot] = Some(window);
        let previous = self
            .focused()
            .and_then(|old| self.windows[old])
            .map(|w| w.footprint());
        self.stack[self.stacked] = slot;
        self.stacked += 1;
        log(&[b"woven-shell: window opened: ", &title[..title_length]]);
        // Apart: the new window, the one it unfocused, the taskbar and any
        // retiled windows, rather than one box over most of the screen.
        let mut dirty = Dirty::of(window.footprint());
        dirty.add(previous.unwrap_or(Area::new(0, 0, 0, 0)));
        dirty.add(self.taskbar());
        dirty.add(self.retile());
        // Opening a client changes the composition order across the newly
        // focused surface. Keep the first frame conservative so an exposed
        // tile cannot retain pixels from the pre-open desktop.
        dirty.add(self.screen());
        dirty
    }

    /// Where windows may go: the screen above the taskbar.
    fn work_area(&self) -> Frame {
        let (top, height) = self.usable_band();
        Frame::new(0, top, self.width, height)
    }

    /// Put window `slot` in `frame`, title bar included: move it now, and if
    /// its client area changes size, ask the owner for a surface of the new
    /// size. Returns the area to repaint.
    fn place(&mut self, slot: usize, frame: Frame) -> Area {
        let Some(window) = self.windows[slot].as_mut() else {
            return Area::new(0, 0, 0, 0);
        };
        let before = window.footprint();
        let client = frame.client(TITLE_HEIGHT);
        window.x = client.x;
        window.y = client.y;
        // An explicit re-placement (snap, tiling) ends maximization: the
        // window is where the user put it, not filling the band.
        window.maximized = false;
        if (client.width, client.height) != (window.width, window.height) {
            let mut request = [0u8; 8];
            request[..4].copy_from_slice(b"WSIZ");
            request[4..6].copy_from_slice(&(client.width as u16).to_le_bytes());
            request[6..].copy_from_slice(&(client.height as u16).to_le_bytes());
            window.resizing_until = libwoven::ticks() + RESIZE_GRACE;
            let _ = libwoven::message_send(window.owner, &request);
        }
        before.union(window.footprint())
    }

    /// Lay every window out again, if tiling is on. Returns the area to
    /// repaint.
    fn retile(&mut self) -> Area {
        let mut dirty = Area::new(0, 0, 0, 0);
        if !self.tiled {
            return dirty;
        }
        let mut slots = [0usize; MAX_WINDOWS];
        let mut count = 0;
        for (slot, _) in self.entries() {
            slots[count] = slot;
            count += 1;
        }
        let (frames, placed) = layout::tile(count, self.work_area());
        for index in 0..placed {
            dirty = dirty.union(self.place(slots[index], frames[index]));
        }
        dirty
    }

    /// `WRSZ`: the owner replaced a window's surface with one of a new size.
    /// Returns the area to repaint.
    fn resized(&mut self, owner: process::Id, message: &[u8]) -> Area {
        let empty = Area::new(0, 0, 0, 0);
        if message.len() != 16 {
            return empty;
        }
        let token = u64::from_le_bytes(message[4..12].try_into().unwrap_or([0; 8]));
        let width = i32::from(u16::from_le_bytes([message[12], message[13]]));
        let height = i32::from(u16::from_le_bytes([message[14], message[15]]));
        let (_, area_height) = self.usable_band();
        if libwoven::surface_owner(token) != owner
            || !(1..=self.width).contains(&width)
            || !(1..=area_height - TITLE_HEIGHT).contains(&height)
        {
            log(&[b"woven-shell: WRSZ rejected: token or geometry"]);
            return empty;
        }
        let Some(window) = self
            .windows
            .iter_mut()
            .flatten()
            .find(|window| window.owner == owner)
        else {
            log(&[b"woven-shell: WRSZ rejected: owner window missing"]);
            return empty;
        };
        let before = window.footprint();
        window.token = token;
        window.surface_w = width;
        window.surface_h = height;
        window.resizing_until = 0;
        let size_changed = (width, height) != (window.width, window.height);
        if window.maximized && size_changed {
            // A maximized client may clamp to a smaller surface than the
            // band-filling frame (e.g. a fixed max buffer). Keep the frame
            // maximized and blit the smaller surface inside it; the client
            // can still reflow later by sending another WRSZ.
            log(&[
                b"woven-shell: window resized (maximized, clamped): ",
                &window.identity[..window.identity_length],
            ]);
            return before.union(window.footprint());
        }
        window.width = width;
        window.height = height;
        // A client-driven resize ends maximization: the client owns its new
        // canvas, and the flag must never describe a stale band-filling
        // frame. Ignore the echo of a maximize/restore WSIZ we just sent,
        // where the client reports back the size the shell already asked for.
        if size_changed {
            window.maximized = false;
        }
        log(&[
            b"woven-shell: window resized: ",
            &window.identity[..window.identity_length],
        ]);
        before.union(window.footprint())
    }

    /// Remove window `slot`. Returns the area to repaint.
    fn close(&mut self, slot: usize) -> Dirty {
        let Some(window) = self.windows[slot].take() else {
            return Dirty::new();
        };
        if window.workspace == self.workspace {
            if let Some(position) = self.stack[..self.stacked].iter().position(|&s| s == slot) {
                self.stack[position..self.stacked].rotate_left(1);
                self.stacked -= 1;
            }
        } else {
            let (stack, count) = &mut self.saved[window.workspace];
            if let Some(position) = stack[..*count].iter().position(|&s| s == slot) {
                stack[position..*count].rotate_left(1);
                *count -= 1;
            }
        }
        if self.drag.is_some_and(|(dragged, _, _)| dragged == slot) {
            self.drag = None;
        }
        // A reused window slot must never inherit a dead client's capture.
        if self.pointer_capture == Some(slot) {
            self.pointer_capture = None;
        }
        log(&[
            b"woven-shell: window closed: ",
            &window.identity[..window.identity_length],
        ]);
        // The newly focused window's title and shadow change too.
        let next = self
            .focused()
            .and_then(|top| self.windows[top])
            .map(|w| w.footprint());
        let mut dirty = Dirty::of(window.footprint());
        dirty.add(next.unwrap_or(Area::new(0, 0, 0, 0)));
        dirty.add(self.taskbar());
        dirty.add(self.retile());
        dirty
    }

    fn handle_message(&mut self, sender: process::Id, message: &[u8]) -> Dirty {
        let empty = Dirty::new();
        match message.get(..4) {
            Some(b"WCAP") if message == b"WCAP\x01" => {
                if let Some(window) = self
                    .windows
                    .iter_mut()
                    .flatten()
                    .find(|window| window.owner == sender)
                {
                    window.cancellation_protocol = true;
                }
                empty
            }
            Some(b"WKV2") if message == gui_protocol::OPT_IN => {
                if let Some(window) = self
                    .windows
                    .iter_mut()
                    .flatten()
                    .find(|window| window.owner == sender)
                {
                    window.keyboard_v2 = true;
                    log(&[b"woven-shell: keyboard protocol v2 enabled"]);
                }
                empty
            }
            Some(b"WREQ") => {
                let Some((action, payload)) = gui_protocol::decode_request(message) else {
                    return empty;
                };
                let Some(index) = self.windows.iter().position(|window| {
                    window.is_some_and(|window| window.owner == sender && window.keyboard_v2)
                }) else {
                    return empty;
                };
                match action {
                    gui_protocol::request::SET_TITLE => {
                        let Some(window) = self.windows[index].as_mut() else {
                            return empty;
                        };
                        let mut title = [0u8; MAX_TITLE];
                        let length = label(payload, MAX_TITLE, &mut title);
                        window.title = title;
                        window.title_length = length;
                        log(&[b"woven-shell: window titled: ", &title[..length]]);
                        Dirty::of(window.title_area())
                    }
                    gui_protocol::request::FOCUS => Dirty::of(self.focus(index)),
                    _ => empty,
                }
            }
            Some(b"WOPN") => self.open(sender, message),
            Some(b"WRSZ") => Dirty::of(self.resized(sender, message)),
            Some(b"TRAY") if message.len() == 12 => {
                let token = u64::from_le_bytes(message[4..12].try_into().unwrap_or([0; 8]));
                if libwoven::surface_owner(token) != sender {
                    return empty;
                }
                let Some(index) = self.tray.iter().position(Option::is_none) else {
                    return empty;
                };
                self.tray[index] = Some(TrayIcon { token });
                log(&[b"woven-shell: tray icon added"]);
                Dirty::of(self.taskbar())
            }
            Some(b"NOTE") => {
                let mut text = [0u8; TOAST_CHARS];
                let length = label(&message[4..], TOAST_CHARS, &mut text);
                log(&[b"woven-shell: notification: ", &text[..length]]);
                let remembered = self.remember(sender, &message[4..]);
                // Do Not Disturb, or the lock screen, keeps the notification
                // but raises no toast.
                if self.dnd || self.locked {
                    return Dirty::of(remembered);
                }
                self.toast = Some(Toast {
                    text,
                    length,
                    until: libwoven::ticks() + TOAST_TICKS,
                });
                let mut dirty = Dirty::of(self.toast_area());
                dirty.add(remembered);
                dirty
            }
            _ => empty,
        }
    }

    /// Send one versioned key event to a v2 client. The caller has already
    /// checked that the focused window opted in.
    fn send_v2_key(&self, owner: process::Id, code: u8, ascii: Option<u8>) {
        let mut bytes = [0u8; 7];
        let length = gui_protocol::encode_key(code, ascii, &mut bytes);
        let _ = libwoven::message_send(owner, &bytes[..length]);
    }

    fn handle_input(&mut self, event: InputEvent) -> Area {
        let empty = Area::new(0, 0, 0, 0);
        if matches!(event, InputEvent::PointerButton { pressed: true, .. }) {
            let mut x = [0u8; 20];
            let mut y = [0u8; 20];
            log(&[
                b"woven-shell: absolute press ",
                libwoven::format_u64(self.pointer.0.max(0) as u64, &mut x),
                b",",
                libwoven::format_u64(self.pointer.1.max(0) as u64, &mut y),
            ]);
        }
        // Motion changes state immediately, but painting is deferred until the
        // bounded input batch completes. Absolute devices use the same hit tests
        // and pointer capture as the relative PS/2 path.
        match event {
            InputEvent::PointerMove { dx, dy } => {
                return self.move_pointer_to(
                    self.pointer.0 + i32::from(dx),
                    self.pointer.1 + i32::from(dy),
                );
            }
            InputEvent::PointerAbsolute { x, y } => {
                return self.move_pointer_to(
                    absolute_pointer_axis(x, self.desktop_width),
                    absolute_pointer_axis(y, self.height),
                );
            }
            _ => {}
        }
        if self.locked {
            return match event {
                InputEvent::Key(key) => self.lock_key(key),
                InputEvent::PointerButton {
                    button: 0,
                    pressed: true,
                } => self.login_pointer_press(),
                InputEvent::PointerButton { button: 0, pressed: false } => self.login_pointer_release(),
                _ => empty,
            };
        }
        match event {
            InputEvent::PointerButton {
                button: 0,
                pressed: false,
            } => {
                if let Some(slot) = self.pointer_capture.take() {
                    self.forward_pointer_button(slot, false);
                }
                // Dropped on the left or right edge: snap to that half.
                let Some((slot, _, _)) = self.drag.take() else {
                    return empty;
                };
                let (x, _) = self.pointer;
                // The desktop's outer edges: the left snaps on the primary,
                // the right on the last monitor (monitors are the same size).
                if x <= 0 || x >= self.desktop_width - 1 {
                    let mut half = layout::half(self.work_area(), x > 0);
                    if x > 0 {
                        half.x += self.desktop_width - self.width;
                    }
                    log(&[b"woven-shell: window snapped"]);
                    return self.place(slot, half);
                }
                empty
            }
            InputEvent::PointerButton {
                button: 0,
                pressed: true,
            } => {
                let (x, y) = self.pointer;
                // The strip's controls exist only while the bar is painted.
                // Hidden, none of them may capture: the reveal happens on
                // pointer motion, not on a press.
                if !self.auto_hide.is_hidden() {
                    if let Some(index) =
                        (0..WORKSPACES).find(|&index| self.workspace_area(index).contains(x, y))
                    {
                        return self.switch_workspace(index);
                    }
                    let (taskbar_entries, count) = self.taskbar_entries();
                    let (start, width, visible) = self.taskbar_app_geometry(count);
                    if start.contains(x, y) {
                        return self.toggle_launcher();
                    }
                    let entry_hit = (0..visible)
                        .find(|&index| self.taskbar_entry_area(start, width, index).contains(x, y))
                        .map(|index| taskbar_entries[index]);
                    if let Some(entry) = entry_hit {
                        return match entry {
                            // A window entry behaves as before: focus, minimize
                            // when already focused, restore when minimized.
                            TaskbarEntry::Window(slot) => self.taskbar_activate(slot),
                            // A pinned app with no window on this workspace
                            // starts one, like a Dash icon. This does not open
                            // the launcher.
                            TaskbarEntry::PinnedApp(app) => self.start_app(app),
                        };
                    }
                    // The three status glyphs own their own slots; they are not
                    // client tray surfaces and cannot be hit-tested as one.
                    if let Some(index) =
                        (0..STATUS_ICONS).find(|&index| self.status_area(index).contains(x, y))
                    {
                        return self.status_click(index);
                    }
                    // The Quick Settings button, and its panel's rows.
                    if self.qs_button().contains(x, y) {
                        return self.toggle_qs();
                    }
                }
                if self.qs_open {
                    let panel = self.qs_area();
                    if !panel.contains(x, y) {
                        return self.close_panels();
                    }
                    // Footer buttons are painted over the lower rows on short
                    // screens, so their hit targets must also win.
                    let footer = self.qs_footer_area_at(panel);
                    let btn_y = footer.y + 8;
                    let btn_h = 24;
                    let power_w = 54;
                    let restart_w = 58;
                    let lock_w = 40;
                    let settings_w = 60;
                    let gap = 6;
                    let power_x = panel.x + panel.width - QS_PADDING - power_w;
                    let restart_x = power_x - gap - restart_w;
                    let lock_x = restart_x - gap - lock_w;
                    let settings_x = lock_x - gap - settings_w;
                    let settings = Area::new(settings_x, btn_y, settings_w, btn_h);
                    let lock = Area::new(lock_x, btn_y, lock_w, btn_h);
                    let restart = Area::new(restart_x, btn_y, restart_w, btn_h);
                    let power = Area::new(power_x, btn_y, power_w, btn_h);
                    if self
                        .qs_sign_out_area_at(panel)
                        .is_some_and(|area| area.contains(x, y))
                    {
                        return self.logout();
                    }
                    if settings.contains(x, y) {
                        if let Some(index) = (0..self.app_count)
                            .find(|&i| self.apps[i].is_some_and(|a| a.name() == b"WovenSettings"))
                        {
                            return panel.union(self.launch(index));
                        }
                        return panel.union(self.toast_message("Settings unavailable"));
                    }
                    if lock.contains(x, y) {
                        return self.lock();
                    }
                    if restart.contains(x, y) {
                        return self.power(true);
                    }
                    if power.contains(x, y) {
                        return self.power(false);
                    }
                    // Grid actions
                    for (index, &action) in QS_ACTION_ORDER.iter().enumerate().take(QS_ACTIONS) {
                        let cell = self.qs_action_area_at(panel, index);
                        if cell.contains(x, y) {
                            return self.qs_activate_action(action);
                        }
                    }
                    // Brightness slider
                    let bslider = self.qs_slider_area_at(panel, 0);
                    if bslider.contains(x, y) {
                        let track_x = bslider.x + 36;
                        let track_w = (bslider.width - 44).max(1);
                        let pct =
                            ((x - track_x).clamp(0, track_w) * 100 / track_w).clamp(0, 100) as u8;
                        self.brightness = pct;
                        return panel;
                    }
                    // Volume slider
                    let vslider = self.qs_slider_area_at(panel, 1);
                    if vslider.contains(x, y) {
                        let track_x = vslider.x + 36;
                        let track_w = (vslider.width - 44).max(1);
                        let pct =
                            ((x - track_x).clamp(0, track_w) * 100 / track_w).clamp(0, 100) as u8;
                        let _ = self.status.set_volume(pct);
                        return panel.union(self.status_icons_area());
                    }
                    return empty;
                }
                // The clock opens and closes the Notification Center; it is a
                // strip control, so it exists only while the bar is painted.
                if !self.auto_hide.is_hidden()
                    && (self.clock_area().contains(x, y)
                        || (self.unread > 0 && self.badge_area().contains(x, y)))
                {
                    return self.toggle_center();
                }
                if self.center_open {
                    let center = self.center_area();
                    if !center.contains(x, y) {
                        return self.toggle_center();
                    }
                    // Clear, at the right of the title row.
                    if y < center.y + 1 + PANEL_ROW && x >= center.x + center.width - 40 {
                        return self.clear_notes();
                    }
                    return empty;
                }
                if self.launcher_open {
                    // Anywhere outside the overview closes it.
                    let overview = self.overview_area();
                    if !overview.contains(x, y) {
                        return self.toggle_launcher();
                    }
                    let (pins, pin_count) = self.overview_pins();
                    if self.query_length == 0 {
                        let top = self.overview_pinned_top();
                        if let Some(index) = (0..pin_count)
                            .find(|&index| self.overview_cell_area(top, index).contains(x, y))
                        {
                            return self.launch(pins[index]);
                        }
                    }
                    let (found, count) = self.filtered();
                    let top = self.overview_grid_top(pin_count);
                    let page_size = self.overview_page_size(top);
                    let start = self.selected / page_size * page_size;
                    if let Some(index) = (start..count.min(start + page_size))
                        .find(|&index| self.overview_cell_area(top, index - start).contains(x, y))
                    {
                        return self.launch(found[index]);
                    }
                    let (previous, next) = self.overview_page_controls();
                    if start > 0 && previous.contains(x, y) {
                        self.selected = start - page_size;
                        return overview;
                    }
                    if start + page_size < count && next.contains(x, y) {
                        self.selected = start + page_size;
                        return overview;
                    }
                    // Click on recent file display opens WEX
                    if self.recent_file_len > 0 {
                        let panel = self.overview_area();
                        let recent_y = panel.y + panel.height - 40;
                        if y >= recent_y && y < recent_y + 16 && x >= panel.x {
                            let mut buf = [0u8; 128];
                            let prefix = b"woven-files --gui ";
                            let mut l = prefix.len();
                            buf[..prefix.len()].copy_from_slice(prefix);
                            let mut digits = [0u8; 20];
                            let pid_str = libwoven::format_u64(libwoven::current_pid().0, &mut digits);
                            let pid_len = pid_str.len().min(buf.len() - l);
                            buf[l..l + pid_len].copy_from_slice(&pid_str[..pid_len]);
                            l += pid_len;
                            if let Ok(spawn_cmd) = core::str::from_utf8(&buf[..l]) {
                                let _ = libwoven::spawn(spawn_cmd);
                            }
                            return self.toggle_launcher();
                        }
                    }
                    // Click on recent files list opens WEX
                    if self.recent_files_count > 0 {
                        let panel = self.overview_area();
                        let rf_y = panel.y + panel.height - 56;
                        if y >= rf_y && y < rf_y + 16 && x >= panel.x {
                            // Determine which file was clicked based on x position
                            let mut x_pos = panel.x + 90;
                            for i in 0..self.recent_files_count.min(4) {
                                let mut flen = 0;
                                while flen < 128 && self.recent_files[i][flen] != 0 { flen += 1; }
                                if flen == 0 { continue; }
                                let name = core::str::from_utf8(&self.recent_files[i][..flen]).unwrap_or("");
                                let name_only = name.rsplit('/').next().unwrap_or(name);
                                let item_width = (name_only.len() as i32 + 2) * 8;
                                if x >= x_pos && x < x_pos + item_width {
                                    // Open WEX
                                    let mut buf = [0u8; 128];
                                    let prefix = b"woven-files --gui ";
                                    let mut l = prefix.len();
                                    buf[..prefix.len()].copy_from_slice(prefix);
                                    let mut digits = [0u8; 20];
                                    let pid_str = libwoven::format_u64(libwoven::current_pid().0, &mut digits);
                                    let pid_len = pid_str.len().min(buf.len() - l);
                                    buf[l..l + pid_len].copy_from_slice(&pid_str[..pid_len]);
                                    l += pid_len;
                                    if let Ok(spawn_cmd) = core::str::from_utf8(&buf[..l]) {
                                        let _ = libwoven::spawn(spawn_cmd);
                                    }
                                    return self.toggle_launcher();
                                }
                                x_pos += item_width;
                            }
                        }
                    }
                    return empty;
                }
                // Desktop shortcuts are below windows in the visual stack;
                // only activate one when no window frame covers the click.
                if let Some(index) = (0..DESKTOP_ICON_NAMES.len()).find(|&index| {
                    self.desktop_icon_area(index).contains(x, y)
                        && !self.stack[..self.stacked].iter().rev().any(|&slot| {
                            self.windows[slot].is_some_and(|window| window.frame().contains(x, y))
                        })
                }) {
                    if let Some(app) = self.desktop_icon_app(index) {
                        return self.launch(app);
                    }
                }
                // Otherwise the topmost window under the pointer: its close
                // control asks the owner to close; anywhere else focuses it,
                // and its title bar also starts a drag.
                let mut pointer_x = [0u8; 20];
                let mut pointer_y = [0u8; 20];
                let pointer_x = libwoven::format_u64(self.pointer.0.max(0) as u64, &mut pointer_x);
                let pointer_y = libwoven::format_u64(self.pointer.1.max(0) as u64, &mut pointer_y);
                log(&[
                    b"woven-shell: pointer press x=",
                    pointer_x,
                    b" y=",
                    pointer_y,
                ]);
                let hit = self.stack[..self.stacked]
                    .iter()
                    .rev()
                    .copied()
                    .find(|&slot| {
                        self.windows[slot].is_some_and(|window| window.frame().contains(x, y))
                    });
                let Some(slot) = hit else { return empty };
                let Some(window) = self.windows[slot] else {
                    return empty;
                };
                if window.close_area().contains(x, y) {
                    let _ = libwoven::message_send(window.owner, b"WCLS");
                    log(&[
                        b"woven-shell: close requested: ",
                        &window.title[..window.title_length],
                    ]);
                    return empty;
                }
                if window.title_area().contains(x, y) {
                    // Dragging a maximized window restores it first, so the
                    // drag moves a normally-shaped window rather than a
                    // full-band frame under the pointer's original offset.
                    let restored = if window.maximized {
                        self.toggle_maximize(slot)
                    } else {
                        Area::new(0, 0, 0, 0)
                    };
                    if let Some(current) = self.windows[slot] {
                        self.drag = Some((slot, x - current.x, y - current.y));
                    }
                    return restored.union(self.focus(slot));
                } else if window.body().contains(x, y) {
                    self.pointer_capture = Some(slot);
                    self.forward_pointer_button(slot, true);
                }
                self.focus(slot)
            }
            // Right-click a taskbar entry to pin or unpin its app for this
            // session. The PS/2 decoder and the HID ABI both deliver
            // button 1; no other desktop control consumes it yet.
            InputEvent::PointerButton {
                button: 1,
                pressed: true,
            } => {
                let (x, y) = self.pointer;
                // A right-click on a window's title bar maximizes or
                // restores that window, Win11-style. The title bar is
                // shell-owned chrome (left-click drags it), so this never
                // reaches the client.
                let title_hit = self.stack[..self.stacked]
                    .iter()
                    .rev()
                    .copied()
                    .find(|&slot| {
                        self.windows[slot].is_some_and(|window| window.frame().contains(x, y))
                    })
                    .filter(|&slot| {
                        self.windows[slot].is_some_and(|window| window.title_area().contains(x, y))
                    });
                if let Some(slot) = title_hit {
                    return self.toggle_maximize(slot);
                }
                let (taskbar_entries, count) = self.taskbar_entries();
                let (start, width, visible) = self.taskbar_app_geometry(count);
                let Some(entry) = (0..visible)
                    .find(|&index| self.taskbar_entry_area(start, width, index).contains(x, y))
                    .map(|index| taskbar_entries[index])
                else {
                    // An empty part of the strip flips the auto-hide
                    // preference; the toast says which way it went.
                    if self.taskbar().contains(x, y) && !self.auto_hide.is_hidden() {
                        return self.toggle_auto_hide();
                    }
                    return empty;
                };
                self.toggle_pin(entry)
            }
            // The kernel decoders consume the modifier state and deliver
            // semantic shortcuts, so plain Tab remains available to clients.
            InputEvent::Key(Key::WindowNext) => self.cycle_window_focus(false),
            InputEvent::Key(Key::WindowPrevious) => self.cycle_window_focus(true),
            InputEvent::Key(key) if self.launcher_open => self.launcher_key(key),
            InputEvent::Key(Key::F1) => {
                log(&[b"woven-shell: F1 received"]);
                self.toggle_launcher()
            }
            InputEvent::Key(Key::Super) => {
                log(&[b"woven-shell: Super/Windows key received"]);
                self.toggle_launcher()
            }
            InputEvent::Key(Key::Escape) => {
                self.cancel_pointer_gesture();
                let Some(slot) = self.focused() else {
                    return empty;
                };
                let Some(window) = self.windows[slot] else {
                    return empty;
                };
                let _ = libwoven::message_send(window.owner, b"WCLS");
                log(&[b"woven-shell: keyboard close requested"]);
                empty
            }
            // Tab is shell-owned outside the sign-in/launcher paths. Cycle
            // the bounded workspace stack without requiring a pointer.
            InputEvent::Key(Key::Tab) => {
                if let Some(window) = self.focused().and_then(|slot| self.windows[slot]) {
                    if window.keyboard_v2 {
                        self.send_v2_key(window.owner, gui_protocol::key::TAB, None);
                        return empty;
                    }
                }
                self.cancel_pointer_gesture();
                let panels = self.close_panels();
                let focused = self.stack[..self.stacked]
                    .first()
                    .copied()
                    .map_or(empty, |slot| self.focus(slot));
                panels.union(focused)
            }
            InputEvent::Key(Key::F2) => self.toggle_tiling(),
            InputEvent::Key(Key::F3) => self.switch_workspace((self.workspace + 1) % WORKSPACES),
            InputEvent::Key(Key::F4) => self.move_focused_to_next_workspace(),
            InputEvent::Key(Key::Enter) => {
                if let Some(window) = self.focused().and_then(|slot| self.windows[slot]) {
                    if window.keyboard_v2 {
                        self.send_v2_key(window.owner, gui_protocol::key::ENTER, None);
                    } else {
                        let _ = libwoven::message_send(
                            window.owner,
                            &[b'W', b'K', b'E', b'Y', KEY_ENTER],
                        );
                    }
                }
                empty
            }
            InputEvent::Key(Key::Backspace) => {
                if let Some(window) = self.focused().and_then(|slot| self.windows[slot]) {
                    if window.keyboard_v2 {
                        self.send_v2_key(window.owner, gui_protocol::key::BACKSPACE, None);
                    } else {
                        let _ = libwoven::message_send(
                            window.owner,
                            &[b'W', b'K', b'E', b'Y', KEY_BACKSPACE],
                        );
                    }
                }
                empty
            }
            InputEvent::Key(Key::ArrowUp) => {
                if let Some(window) = self.focused().and_then(|slot| self.windows[slot]) {
                    if window.keyboard_v2 {
                        self.send_v2_key(window.owner, gui_protocol::key::ARROW_UP, None);
                        return window.body();
                    }
                }
                empty
            }
            InputEvent::Key(Key::ArrowDown) => {
                if let Some(window) = self.focused().and_then(|slot| self.windows[slot]) {
                    if window.keyboard_v2 {
                        self.send_v2_key(window.owner, gui_protocol::key::ARROW_DOWN, None);
                        return window.body();
                    }
                }
                empty
            }
            InputEvent::Key(Key::ArrowLeft) => {
                if let Some(window) = self.focused().and_then(|slot| self.windows[slot]) {
                    if window.keyboard_v2 {
                        self.send_v2_key(window.owner, gui_protocol::key::ARROW_LEFT, None);
                        return window.body();
                    }
                }
                empty
            }
            InputEvent::Key(Key::ArrowRight) => {
                if let Some(window) = self.focused().and_then(|slot| self.windows[slot]) {
                    if window.keyboard_v2 {
                        self.send_v2_key(window.owner, gui_protocol::key::ARROW_RIGHT, None);
                        return window.body();
                    }
                }
                empty
            }
            InputEvent::Key(Key::PageUp) => {
                if let Some(window) = self.focused().and_then(|slot| self.windows[slot]) {
                    if window.keyboard_v2 {
                        self.send_v2_key(window.owner, gui_protocol::key::PAGE_UP, None);
                        return window.body();
                    }
                }
                empty
            }
            InputEvent::Key(Key::PageDown) => {
                if let Some(window) = self.focused().and_then(|slot| self.windows[slot]) {
                    if window.keyboard_v2 {
                        self.send_v2_key(window.owner, gui_protocol::key::PAGE_DOWN, None);
                        return window.body();
                    }
                }
                empty
            }
            InputEvent::Key(Key::Home) => {
                if let Some(window) = self.focused().and_then(|slot| self.windows[slot]) {
                    if window.keyboard_v2 {
                        self.send_v2_key(window.owner, gui_protocol::key::HOME, None);
                    }
                }
                empty
            }
            InputEvent::Key(Key::End) => {
                if let Some(window) = self.focused().and_then(|slot| self.windows[slot]) {
                    if window.keyboard_v2 {
                        self.send_v2_key(window.owner, gui_protocol::key::END, None);
                    }
                }
                empty
            }
            InputEvent::Key(Key::Char(character)) if character.is_ascii() => {
                if let Some(window) = self.focused().and_then(|slot| self.windows[slot]) {
                    if window.keyboard_v2 {
                        self.send_v2_key(
                            window.owner,
                            gui_protocol::key::ASCII,
                            Some(character as u8),
                        );
                    } else {
                        let _ = libwoven::message_send(window.owner, &[character as u8]);
                    }
                    log(&[b"woven-shell: key forwarded"]);
                }
                empty
            }
            _ => empty,
        }
    }

    /// Update pointer state without painting a bounding box across its path.
    /// The event loop damages the old/new cursor rectangles separately.
    fn move_pointer_to(&mut self, x: i32, y: i32) -> Area {
        self.pointer = (
            x.clamp(0, self.desktop_width - 1),
            y.clamp(0, self.height - 1),
        );
        self.pointer_visible = true;
        if self.locked {
            return self.login_pointer_moved();
        }
        self.pointer_visible = true;
        let mut moved = self.drag_to_pointer();
        if self.drag.is_none() {
            self.forward_pointer_move();
        }
        // Auto-hide: the screen's bottom row reveals a hidden bar, and any
        // position inside the strip refreshes the hold on a revealed one.
        let (_, pointer_y) = self.pointer;
        if self.auto_hide.pointer(
            pointer_y,
            self.height - 1,
            self.taskbar_top(),
            libwoven::ticks(),
            AUTO_HIDE_HOLD,
        ) {
            log(&[b"woven-shell: taskbar revealed"]);
            moved = moved.union(self.taskbar());
        }
        moved
    }

    /// End the current gesture before hiding its workspace or locking.
    /// Deliver exactly one release while the owner is still visible; a later
    /// physical release must not reach a hidden client or a reused slot.
    fn cancel_pointer_gesture(&mut self) {
        if let Some(slot) = self.pointer_capture.take() {
            if let Some(window) = self.windows[slot] {
                // Both messages use the same FIFO. If cancellation cannot be
                // queued, do not turn an aborted gesture into a client action.
                if !window.cancellation_protocol
                    || libwoven::message_send(window.owner, b"WCAN").is_ok()
                {
                    self.forward_pointer_button(slot, false);
                }
            }
        }
        self.drag = None;
    }

    /// Captured motion stays with its owner even outside the window. Without
    /// capture, the topmost frame (including chrome) blocks windows below.
    fn forward_pointer_move(&self) {
        let (x, y) = self.pointer;
        let captured = self.pointer_capture.filter(|&slot| {
            self.windows[slot].is_some_and(|window| window.workspace == self.workspace)
        });
        let slot = if let Some(slot) = captured {
            Some(slot)
        } else if self.overview_area().contains(x, y)
            || self.qs_area().contains(x, y)
            || self.center_area().contains(x, y)
        {
            None
        } else {
            self.stack[..self.stacked]
                .iter()
                .rev()
                .copied()
                .find(|&slot| {
                    self.windows[slot].is_some_and(|window| window.frame().contains(x, y))
                })
                .filter(|&slot| {
                    self.windows[slot].is_some_and(|window| window.body().contains(x, y))
                })
        };
        let Some(slot) = slot else { return };
        let Some(window) = self.windows[slot] else {
            return;
        };
        let local_x = (x - window.x).clamp(0, window.width.saturating_sub(1)) as u16;
        let local_y = (y - window.y).clamp(0, window.height.saturating_sub(1)) as u16;
        let mut message = [0u8; 8];
        message[..4].copy_from_slice(b"WPMV");
        message[4..6].copy_from_slice(&local_x.to_le_bytes());
        message[6..8].copy_from_slice(&local_y.to_le_bytes());
        let _ = libwoven::message_send(window.owner, &message);
    }

    /// Forward a bounded primary-button edge to a client that owns the
    /// pointer capture. Coordinates are clamped to the shared surface.
    fn forward_pointer_button(&self, slot: usize, pressed: bool) {
        let (x, y) = self.pointer;
        let Some(window) = self.windows[slot] else {
            return;
        };
        let local_x = (x - window.x).clamp(0, window.width.saturating_sub(1)) as u16;
        let local_y = (y - window.y).clamp(0, window.height.saturating_sub(1)) as u16;
        let mut message = [0u8; 10];
        message[..4].copy_from_slice(b"WPBT");
        message[4] = 0;
        message[5] = u8::from(pressed);
        message[6..8].copy_from_slice(&local_x.to_le_bytes());
        message[8..10].copy_from_slice(&local_y.to_le_bytes());
        let _ = libwoven::message_send(window.owner, &message);
    }

    /// Move the dragged window under the pointer, keeping its frame on screen
    /// and above the taskbar. Returns the area to repaint.
    fn drag_to_pointer(&mut self) -> Area {
        let empty = Area::new(0, 0, 0, 0);
        let Some((slot, grab_x, grab_y)) = self.drag else {
            return empty;
        };
        // Computed before borrowing `window` mutably below.
        let (area_top, area_height) = self.usable_band();
        let desktop_width = self.desktop_width;
        let pointer = self.pointer;
        let Some(window) = self.windows[slot].as_mut() else {
            return empty;
        };
        let before = window.footprint();
        window.x = (pointer.0 - grab_x).clamp(0, (desktop_width - window.width).max(0));
        window.y = (pointer.1 - grab_y).clamp(
            area_top + TITLE_HEIGHT,
            (area_top + area_height - window.height).max(area_top + TITLE_HEIGHT),
        );
        let after = window.footprint();
        if after == before {
            empty
        } else {
            before.union(after)
        }
    }

    /// Composite client damage, and drop windows and icons whose surface is
    /// gone. Returns the area to repaint.
    fn check_clients(&mut self) -> Dirty {
        let mut dirty = Dirty::new();
        for slot in 0..MAX_WINDOWS {
            let Some(window) = self.windows[slot] else {
                continue;
            };
            // A damage blit may draw over windows stacked above; repainting
            // the region afterwards, before presenting, puts them back.
            match libwoven::compositor_blit_damage(window.token, window.x, window.y) {
                Ok(Some(region)) => {
                    let changed = Area::new(
                        window.x + i32::from(region.x),
                        window.y + i32::from(region.y),
                        i32::from(region.width),
                        i32::from(region.height),
                    );
                    // Recompose the complete client body after a client-side
                    // update. The damage blit has already copied the changed
                    // pixels into the compositor, but a full body repaint
                    // restores stacking order and guarantees the next
                    // present cannot retain a stale tile behind overlays.
                    dirty.add(changed.union(window.body()));
                }
                Ok(None) => {}
                // While a resize is outstanding the owner may have released
                // the old surface before its new one arrives.
                Err(_) if libwoven::ticks() < window.resizing_until => {}
                Err(_) => {
                    // Recompose the released footprint, newly focused window,
                    // taskbar and tiling changes as separate regions. Painting
                    // an enclosing full-screen box delays close feedback.
                    for &area in self.close(slot).areas() {
                        dirty.add(area);
                    }
                }
            }
        }
        for index in 0..MAX_TRAY {
            let Some(icon) = self.tray[index] else {
                continue;
            };
            let place = self.tray_area(index);
            match libwoven::compositor_blit_damage(icon.token, place.x, place.y) {
                Ok(Some(_)) => dirty.add(place),
                Ok(None) => {}
                Err(_) => {
                    self.tray[index] = None;
                    log(&[b"woven-shell: tray icon removed"]);
                    dirty.add(self.taskbar());
                }
            }
        }
        dirty
    }

    /// Whether any window is still fading.
    fn animating(&self) -> bool {
        self.windows
            .iter()
            .flatten()
            .any(|window| !window.fade.is_settled())
    }

    /// Advance every animation by `frames`. Returns the area to repaint.
    fn animate(&mut self, frames: u64) -> Area {
        let mut dirty = Area::new(0, 0, 0, 0);
        for window in self.windows.iter_mut().flatten() {
            if !window.fade.is_settled() {
                window.fade.step(frames);
                dirty = dirty.union(window.footprint());
            }
        }
        dirty
    }

    /// Advance the clock and the toast timer, and reap exited
    /// applications. Returns the area to repaint.
    fn tick(&mut self) -> Area {
        self.reap();
        let mut dirty = Area::new(0, 0, 0, 0);
        // Re-sample on a slow, bounded cadence. Only the status glyphs and an
        // open Quick Settings panel are dirtied, so this never triggers a
        // full-screen recompose just to update a tray icon.
        let now = libwoven::ticks();
        if self.login_reveal_until != 0 && now >= self.login_reveal_until {
            dirty = dirty.union(self.login_pointer_release());
        }
        if now >= self.status_next_sample {
            self.status_next_sample = now.saturating_add(STATUS_SAMPLE_PERIOD);
            let before = self.status;
            self.status.refresh();
            if before != self.status {
                dirty = dirty.union(if self.locked {
                    self.login_footer()
                } else {
                    self.status_icons_area().union(self.qs_area())
                });
            }
        }
        // Live settings propagation: re-read the bounded installed record on
        // the same slow cadence and apply it only when its digest changes.
        // The shell has FileRead, never FileWrite, so this is observation
        // only; the Settings app remains the sole writer.
        if self.settings_path_len > 0 && now >= self.settings_next_sample {
            self.settings_next_sample = now.saturating_add(STATUS_SAMPLE_PERIOD);
            let mut path_buf = [0u8; 256];
            let path_len = self.settings_path_len;
            path_buf[..path_len].copy_from_slice(&self.settings_path[..path_len]);
            if let Ok(path) = core::str::from_utf8(&path_buf[..path_len]) {
                if let Some(hash) = current_settings_digest(path) {
                    if hash != self.settings_hash {
                        self.settings_hash = hash;
                        load_accessibility_settings(path, self);
                        let _ = libwoven::print("woven-shell: settings reloaded\n");
                        dirty = dirty.union(self.screen());
                    }
                }
            }
        }
        if now >= self.clock_next_sample {
            let seconds = self.seconds && !self.locked;
            // Animation frames do not need an RTC read. Keep quarter-second
            // sampling for a clock with seconds and one-second sampling otherwise.
            let period = if seconds {
                FRAME_PERIOD
            } else {
                libwoven::time::TICKS_PER_SECOND
            };
            self.clock_next_sample = now.saturating_add(period);
            let time = libwoven::clock().ok();
            let changed = if self.locked && self.mode == LockMode::SignIn {
                date_text(time) != date_text(self.time) || clock_text(time, false) != clock_text(self.time, false)
            } else {
                clock_text(time, seconds) != clock_text(self.time, seconds)
            };
            if changed {
                dirty = dirty.union(if self.locked {
                    self.login_footer()
                } else {
                    self.clock_area()
                });
            }
            self.time = time;
        }
        if self
            .toast
            .as_ref()
            .is_some_and(|toast| libwoven::ticks() >= toast.until)
        {
            self.toast = None;
            dirty = dirty.union(self.toast_area());
        }
        // Auto-hide: past the hold, the bar goes back down. Panels that hang
        // off the strip (Quick Settings, Notification Center, the overview)
        // hold it up until they close.
        let panel_open = self.qs_open || self.center_open || self.launcher_open;
        if self.auto_hide.tick(now, panel_open) {
            log(&[b"woven-shell: taskbar hidden"]);
            dirty = dirty.union(self.taskbar());
        }
        dirty
    }
}

/// Read up to [`MAX_ACCOUNTS`] accounts from an accounts file into
/// `accounts`, which starts empty; malformed lines are skipped.
fn load_accounts(path: &str, accounts: &mut [Option<PublicAccount>; MAX_ACCOUNTS]) {
    let Ok(descriptor) = libwoven::open(path) else {
        return;
    };
    let mut text = [0u8; 1024];
    let read = libwoven::read(descriptor, &mut text);
    let _ = libwoven::close(descriptor);
    let Ok(length) = read else { return };
    let mut count = 0;
    for line in text[..length].split(|byte| *byte == b'\n') {
        if count == MAX_ACCOUNTS {
            break;
        }
        if let Some(account) = PublicAccount::parse(line) {
            accounts[count] = Some(account);
            count += 1;
        }
    }
}

fn load_accessibility_settings(path: &str, desktop: &mut Desktop) {
    let Ok(descriptor) = libwoven::open(path) else {
        return;
    };
    let mut bytes = [0u8; 512];
    let read = libwoven::read(descriptor, &mut bytes);
    let _ = libwoven::close(descriptor);
    let Ok(length) = read else { return };
    let data = &bytes[..length.min(bytes.len())];
    if let Some(locale) = json_string(data, b"locale").and_then(libwoven::i18n::Locale::parse_tag) {
        desktop.language = locale.language;
    }
    desktop.taskbar = TaskbarPrefs::from_values(
        json_string(data, b"taskbar_alignment"),
        json_string(data, b"taskbar_icon_size"),
    );
    desktop.auto_hide = AutoHide::from_setting(json_string(data, b"taskbar_auto_hide"));
    desktop.pinned = PinnedApps::from_setting(json_string(data, b"pinned_apps"));
    // Load persisted pins from file (if available)
    if let Ok(desc) = libwoven::open("/tmp/.wovenhat_pins") {
        let mut pbuf = [0u8; 256];
        if let Ok(n) = libwoven::read(desc, &mut pbuf) {
            if n > 0 {
                if let Ok(pins_str) = core::str::from_utf8(&pbuf[..n]) {
                    desktop.pinned = PinnedApps::from_setting(Some(pins_str));
                }
            }
        }
        let _ = libwoven::close(desc);
    }
    let mut settings = libwoven::accessibility::Settings::new();
    settings.apply_json(data);
    // Both fields are applied absolutely so a later record that turns them
    // off takes effect immediately, not just on the next boot.
    let theme_mode = if settings.high_contrast {
        1
    } else if libwoven::settings_policy::read_light_theme(data) == Some(true) {
        2
    } else {
        0
    };
    THEME_MODE.store(theme_mode, Ordering::Relaxed);
    desktop.reduced_motion = settings.reduced_motion;
}

/// FNV-1a digest over a bounded settings record, used only to detect changes
/// between the shell's periodic re-reads.
fn settings_digest(bytes: &[u8]) -> u64 {
    let mut hash = 0xcbf2_9ce4_8422_2325u64;
    for byte in bytes {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}

fn current_settings_digest(path: &str) -> Option<u64> {
    let descriptor = libwoven::open(path).ok()?;
    let mut bytes = [0u8; 512];
    let read = libwoven::read(descriptor, &mut bytes);
    let _ = libwoven::close(descriptor);
    let length = read.ok()?;
    Some(settings_digest(&bytes[..length.min(bytes.len())]))
}

/// Read one bounded JSON string field from the installed settings envelope.
/// This is intentionally narrower than a general JSON parser: settings are a
/// kernel-provisioned record and malformed or escaped values are ignored.
fn json_string<'a>(data: &'a [u8], key: &[u8]) -> Option<&'a str> {
    let mut needle = [0u8; 32];
    let length = 2usize.checked_add(key.len())?;
    if length > needle.len() {
        return None;
    }
    needle[0] = b'\"';
    needle[1..1 + key.len()].copy_from_slice(key);
    needle[1 + key.len()] = b'\"';
    let start = data
        .windows(length)
        .position(|window| window == &needle[..length])?;
    let rest = &data[start + length..];
    let colon = rest.iter().position(|byte| *byte == b':')?;
    let quoted = &rest[colon + 1..];
    if quoted.first().copied()? != b'\"' {
        return None;
    }
    let end = quoted[1..].iter().position(|byte| *byte == b'\"')? + 1;
    core::str::from_utf8(&quoted[1..end]).ok()
}

mod input;
use input::{absolute_pointer_axis, EVENT_BATCH};

fn main(args: Args) -> ! {
    // SAFETY: the only reference to the desktop's state, taken once.
    let desktop = unsafe { &mut *DESKTOP.0.get() };
    let mut index = 1;
    while let Some(argument) = args.get(index) {
        match argument {
            b"--seconds" => desktop.seconds = true,
            b"--reduced-motion" => desktop.reduced_motion = true,
            // The Stage 20.5 contract isolates the flat compositor's window
            // depth/shadow behavior. Production remains 3D by default; this
            // explicit switch keeps that acceptance independent of the later
            // 3D presentation stages.
            b"--no-3d" => desktop.three_d = false,
            b"--high-contrast" => THEME_MODE.store(1, Ordering::Relaxed),
            b"--settings" => {
                index += 1;
                if let Some(path) = args
                    .get(index)
                    .and_then(|path| core::str::from_utf8(path).ok())
                {
                    load_accessibility_settings(path, desktop);
                    let length = path.len().min(desktop.settings_path.len());
                    desktop.settings_path[..length].copy_from_slice(&path.as_bytes()[..length]);
                    desktop.settings_path_len = length;
                    desktop.settings_hash = current_settings_digest(path).unwrap_or(0);
                    desktop.settings_next_sample = libwoven::ticks().saturating_add(STATUS_SAMPLE_PERIOD);
                } else {
                    fail(1);
                }
            }
            b"--pin" => {
                index += 1;
                match args.get(index) {
                    Some(digits)
                        if (1..=MAX_PIN).contains(&digits.len())
                            && digits.iter().all(u8::is_ascii_digit) =>
                    {
                        let mut stored = [0u8; MAX_PIN];
                        stored[..digits.len()].copy_from_slice(digits);
                        desktop.pin = Some((stored, digits.len()));
                    }
                    _ => fail(1),
                }
            }
            b"--accounts" => {
                index += 1;
                let path = args
                    .get(index)
                    .and_then(|path| core::str::from_utf8(path).ok());
                desktop.accounts = [None; MAX_ACCOUNTS];
                if let Some(path) = path {
                    load_accounts(path, &mut desktop.accounts);
                }
                // Asked to sign users in but none can be read: refuse to start
                // rather than open the desktop to anyone.
                if desktop.accounts.iter().all(Option::is_none) {
                    fail(9);
                }
            }
            b"--taskbar-alignment" => {
                index += 1;
                let Some(value) = args
                    .get(index)
                    .and_then(|value| core::str::from_utf8(value).ok())
                    .and_then(Alignment::parse)
                else {
                    fail(1);
                };
                desktop.taskbar.alignment = value;
            }
            b"--taskbar-icon-size" => {
                index += 1;
                let Some(value) = args
                    .get(index)
                    .and_then(|value| core::str::from_utf8(value).ok())
                    .and_then(IconSize::parse)
                else {
                    fail(1);
                };
                desktop.taskbar.icon_size = value;
            }
            b"--taskbar-auto-hide" => {
                index += 1;
                let Some(value) = args
                    .get(index)
                    .and_then(|value| core::str::from_utf8(value).ok())
                else {
                    fail(1);
                };
                desktop.auto_hide = AutoHide::from_setting(Some(value));
            }
            _ => fail(1),
        }
        index += 1;
    }
    // SAFETY: the only reference to the tile buffer, taken once.
    let tile = unsafe { &mut *TILE.0.get() };

    log(&[b"woven-shell: compositor claim begin"]);
    if libwoven::compositor_claim().is_err() {
        log(&[b"woven-shell: compositor claim failed"]);
        fail(2);
    }
    log(&[b"woven-shell: compositor claim complete"]);
    let mut info = match libwoven::compositor_info() {
        Ok(info) => info,
        Err(_) => fail(3),
    };
    if info.width >= 2560 && info.height >= 1600 {
        match libwoven::compositor_set_scale(2) {
            Ok(scaled) => info = scaled,
            Err(_) => {
                log(&[b"woven-shell: startup scale unavailable; using current display geometry"]);
                // Query again to confirm the lease and get the actual
                // geometry before allocating or painting the first frame.
                info = match libwoven::compositor_info() {
                    Ok(current) => current,
                    Err(_) => fail(4),
                };
            }
        }
    }
    let staging = match GraphicsSurface::create(TILE_WIDTH as u32, TILE_HEIGHT as u32) {
        Ok(surface) => surface,
        Err(_) => fail(5),
    };
    let mut painter = Painter { staging, tile };

    let (width, height) = (info.width as i32, info.height as i32);
    // The first monitor is the primary; the desktop spans them all.
    let (outputs, monitors) =
        libwoven::compositor_outputs().unwrap_or(([libwoven::Output::default(); 4], 0));
    desktop.width = if monitors > 0 {
        (outputs[0].width as i32).clamp(1, width)
    } else {
        width
    };
    desktop.desktop_width = width;
    if monitors > 1 {
        let count = [b'0' + monitors as u8];
        log(&[b"woven-shell: monitors ", &count]);
    }
    desktop.height = height;
    desktop.time = libwoven::clock().ok();
    desktop.scale = info.scale;
    // Sample the indicators before the first frame so no boot paints a
    // placeholder "Unavailable" set of glyphs. `refresh` only calls existing
    // read-only status syscalls and copies their results into local storage.
    desktop.status = StatusSnapshot::new();
    desktop.status_next_sample = libwoven::ticks().saturating_add(STATUS_SAMPLE_PERIOD);
    // A real observation, not a guess: the read-only status syscall either
    // returned a version-1 link record or it did not. Serial evidence can
    // distinguish "offline" from "shell cannot observe the link".
    match desktop.status.network {
        NetworkStatus::Online { ipv4 } => {
            let mut ip = [0u8; 15];
            let len = status::format_ipv4(ipv4, &mut ip);
            log(&[b"woven-shell: network online ", &ip[..len]]);
        }
        NetworkStatus::Offline => log(&[b"woven-shell: network offline"]),
        NetworkStatus::Unavailable => log(&[b"woven-shell: network unavailable"]),
    }
    log(&[b"woven-shell: status indicators initialized"]);
    // With accounts, the desktop starts at the sign-in screen.
    desktop.locked = desktop.accounts.iter().any(Option::is_some);
    desktop.pointer = (width / 2, height / 2);
    desktop.app_count = load_catalog(&mut desktop.apps);
    let mut catalog_digits = [0u8; 20];
    let catalog_count = libwoven::format_u64(desktop.app_count as u64, &mut catalog_digits);
    log(&[b"woven-shell: catalog entries=", catalog_count]);
    // Typography diagnostics: report whether the staged system face is
    // reachable from this process, so a bitmap fallback is visible in serial
    // evidence instead of only in screenshots.
    match libwoven::graphics::load_system_font_mapping() {
        Ok(bytes) => {
            let mut length_digits = [0u8; 20];
            let length = libwoven::format_u64(bytes.len() as u64, &mut length_digits);
            match libwoven::graphics::TrueTypeFace::from_bytes(bytes) {
                Ok(face) => {
                    let mut unit_digits = [0u8; 20];
                    let units =
                        libwoven::format_u64(u64::from(face.units_per_em()), &mut unit_digits);
                    log(&[
                        b"woven-shell: system font parsed bytes=",
                        length,
                        b" units_per_em=",
                        units,
                    ]);
                }
                Err(_) => log(&[b"woven-shell: system font failed to parse"]),
            }
        }
        Err(_) => log(&[b"woven-shell: system font mapping unavailable"]),
    }
    // M6: a real, measured full-recompose frame time (not assumed). This
    // first paint is a genuine full-screen recompose by construction, so
    // no extra bookkeeping is needed to pick that case out, unlike the
    // general repaint() entry point this session chose not to instrument
    // internally (multiple early-return paths; measuring from outside a
    // single known-full-screen call avoided touching that control flow).
    desktop.login_artwork = sign_in::load_artwork();
    if desktop.login_artwork.is_some() {
        log(&[b"woven-shell: full-color sign-in artwork loaded"]);
    } else {
        log(&[b"woven-shell: sign-in artwork decode failed"]);
    }
    let recompose_start = libwoven::ticks();
    desktop.repaint(&mut painter, desktop.screen());
    let recompose_ticks = libwoven::ticks().saturating_sub(recompose_start);
    let mut recompose_digits = [0u8; 20];
    let recompose_text = libwoven::format_u64(recompose_ticks, &mut recompose_digits);
    log(&[b"woven-shell: full recompose ticks=", recompose_text]);
    // The first present takes the display from the text terminal.
    if libwoven::compositor_present().is_err() {
        fail(6);
    }
    let mut pid = [0u8; 20];
    let pid = libwoven::format_u64(libwoven::current_pid().0, &mut pid);
    log(&[b"woven-shell: desktop ready pid=", pid]);
    let alignment = match desktop.taskbar.alignment {
        taskbar_prefs::Alignment::Center => b"center" as &[u8],
        taskbar_prefs::Alignment::Left => b"left",
    };
    let icon_size = match desktop.taskbar.icon_size {
        taskbar_prefs::IconSize::Small => b"small" as &[u8],
        taskbar_prefs::IconSize::Medium => b"medium",
        taskbar_prefs::IconSize::Large => b"large",
    };
    let auto_hide = if desktop.auto_hide.enabled() {
        b"on" as &[u8]
    } else {
        b"off"
    };
    log(&[
        b"woven-shell: taskbar layout alignment=",
        alignment,
        b" icon_size=",
        icon_size,
        b" auto_hide=",
        auto_hide,
    ]);

    // The overview draws every app label on its first F1 paint. Warm the fixed
    // glyph cache with that bounded label set now so cold outline rasterisation
    // cannot consume the input-to-frame budget.
    let mut warm: [&[u8]; MAX_APPS + 2] = [b""; MAX_APPS + 2];
    let mut warm_count = 0;
    for app in desktop.apps[..desktop.app_count].iter().flatten() {
        let name = app.name();
        warm[warm_count] = name.strip_prefix(b"Woven").unwrap_or(name);
        warm_count += 1;
    }
    warm[warm_count] = b"Type to search";
    warm[warm_count + 1] = b"No open windows on this workspace";
    libwoven::warm_system_glyphs(&warm[..warm_count + 2], BODY_TEXT);

    let mut clock = libwoven::FrameClock::new(FRAME_PERIOD);
    // Applications reach the shell over IPC. Without the Ipc capability the
    // kernel refuses a wait on messages; the desktop then runs without
    // applications rather than not at all.
    let mut sources = wait::INPUT | wait::MESSAGE | wait::DAMAGE;
    // Large enough for any message: one that did not fit would stay queued
    // and keep the mailbox ready forever.
    let mut message = [0u8; 256];
    // Whether the clock is running at the animation rate.
    let mut fast = false;
    // Published once the first unlocked frame is actually on the scanout, so
    // harnesses can stop guessing when the sign-in transition has settled.
    let mut desktop_frame_ready = false;
    let mut frame_trace_samples = 0u64;
    let mut overview_frame_ready = false;
    loop {
        // Switch frame rate as animations start and finish.
        if desktop.animating() != fast {
            fast = !fast;
            clock = libwoven::FrameClock::new(if fast { ANIMATION_PERIOD } else { FRAME_PERIOD });
        }
        let mut dirty = Dirty::new();
        match clock.wait(sources) {
            Ok(FrameEvent::Frame { skipped }) => {
                dirty.add(desktop.animate(skipped + 1));
                dirty.add(desktop.tick());
            }
            Ok(FrameEvent::Ready(_)) => {}
            Err(_) if sources & wait::MESSAGE != 0 => {
                sources &= !wait::MESSAGE;
                let _ = libwoven::print("woven-shell: no Ipc capability; applications disabled\n");
                continue;
            }
            Err(_) => fail(8),
        }
        // Bound each source so an application flooding its mailbox cannot
        // indefinitely postpone keyboard input, pointer edges or presentation.
        for _ in 0..EVENT_BATCH {
            let Ok((length, sender)) = libwoven::message_receive(&mut message) else {
                break;
            };
            log(&[b"woven-shell: application message received"]);
            for &area in desktop.handle_message(sender, &message[..length]).areas() {
                dirty.add(area);
            }
        }
        for _ in 0..EVENT_BATCH {
            let Ok(Some(event)) = libwoven::input_poll_event() else {
                break;
            };
            let pointer_before = (desktop.pointer, desktop.pointer_visible);
            let cursor_before = desktop.cursor_area();
            dirty.add(desktop.handle_input(event));
            if pointer_before != (desktop.pointer, desktop.pointer_visible) {
                dirty.add(cursor_before);
                dirty.add(desktop.cursor_area());
                let (px, py) = desktop.pointer;
                let taskbar = desktop.taskbar();
                if taskbar.contains(px, py)
                    || taskbar.contains(pointer_before.0 .0, pointer_before.0 .1)
                {
                    dirty.add(taskbar);
                }
                if desktop.launcher_open {
                    dirty.add(desktop.overview_area());
                }
            }
        }
        for &area in desktop.check_clients().areas() {
            dirty.add(area);
        }
        // M7 follow-up (flagged in docs/graphics/overview-desktop-2026-11-03.md's
        // M6 section as a known gap): a real, measured steady-state interactive
        // recompose time, not just the one-off first-paint number M6 captured.
        // Every non-empty dirty batch this loop produces is a genuine
        // input-driven recompose (a keystroke, pointer move, window drag,
        // workspace switch, animation tick, ...), so timing the repaint+present
        // step here gives a real distribution across actual interaction types
        // rather than one cherry-picked scenario, with no new instrumentation
        // point needed per interaction kind.
        let timed = !dirty.areas().is_empty();
        let recompose_start = if timed { libwoven::ticks() } else { 0 };
        for &area in dirty.areas() {
            desktop.repaint(&mut painter, area);
        }
        let repaint_ticks = if timed {
            libwoven::ticks().saturating_sub(recompose_start)
        } else {
            0
        };
        let present_start = if timed { libwoven::ticks() } else { 0 };
        let Ok(presented_pixels) = libwoven::compositor_present() else {
            fail(7);
        };
        let present_ticks = if timed {
            libwoven::ticks().saturating_sub(present_start)
        } else {
            0
        };
        if timed && option_env!("WOVENHAT_G0_FRAME_TRACE").is_some() && frame_trace_samples < 128 {
            frame_trace_samples += 1;
            let dirty_pixels: u64 = dirty
                .areas()
                .iter()
                .map(|area| (area.width as u64) * (area.height as u64))
                .sum();
            let (mut seq, mut start, mut rects, mut pixels, mut submitted) =
                ([0; 20], [0; 20], [0; 20], [0; 20], [0; 20]);
            log(&[
                b"woven-shell: g0 frame seq=",
                libwoven::format_u64(frame_trace_samples, &mut seq),
                b" start_tick=",
                libwoven::format_u64(recompose_start, &mut start),
                b" dirty_rects=",
                libwoven::format_u64(dirty.areas().len() as u64, &mut rects),
                b" dirty_area_sum=",
                libwoven::format_u64(dirty_pixels, &mut pixels),
                b" present_pixels=",
                libwoven::format_u64(presented_pixels, &mut submitted),
            ]);
        }
        if !desktop_frame_ready && !desktop.locked {
            desktop_frame_ready = true;
            log(&[b"woven-shell: desktop frame ready"]);
        }
        // Publish the first presented overview frame so harnesses can wait for
        // the real state instead of racing a slow cold-cache paint.
        if desktop.launcher_open && !overview_frame_ready {
            overview_frame_ready = true;
            log(&[b"woven-shell: overview frame ready"]);
        } else if !desktop.launcher_open {
            overview_frame_ready = false;
        }
        if timed {
            let elapsed = repaint_ticks.saturating_add(present_ticks);
            let mut digits = [0u8; 20];
            log(&[
                b"woven-shell: interactive recompose ticks=",
                libwoven::format_u64(elapsed, &mut digits),
            ]);
            let mut repaint_digits = [0u8; 20];
            log(&[
                b"woven-shell: repaint ticks=",
                libwoven::format_u64(repaint_ticks, &mut repaint_digits),
            ]);
            let mut present_digits = [0u8; 20];
            log(&[
                b"woven-shell: present ticks=",
                libwoven::format_u64(present_ticks, &mut present_digits),
            ]);
            if let Ok(frame) = libwoven::frame_metrics() {
                let mut last_digits = [0u8; 20];
                let mut skipped_digits = [0u8; 20];
                let mut missed_digits = [0u8; 20];
                log(&[
                    b"woven-shell: frame telemetry abi=",
                    libwoven::format_u64(frame.abi as u64, &mut last_digits),
                    b" last_present=",
                    libwoven::format_u64(frame.last_present_tick, &mut skipped_digits),
                    b" skipped=",
                    libwoven::format_u64(frame.skipped_frames, &mut missed_digits),
                ]);
                let mut missed_digits = [0u8; 20];
                let mut interval_digits = [0u8; 20];
                log(&[
                    b"woven-shell: frame telemetry missed=",
                    libwoven::format_u64(frame.missed_vblanks, &mut missed_digits),
                    b" swap_interval=",
                    libwoven::format_u64(frame.swap_interval as u64, &mut interval_digits),
                    b" physical_present=unavailable",
                ]);
                let mut submit_digits = [0u8; 20];
                let mut complete_digits = [0u8; 20];
                let mut damage_digits = [0u8; 20];
                let mut count_digits = [0u8; 20];
                let mut path_digits = [0u8; 20];
                let mut gen_digits = [0u8; 20];
                let mut cap_digits = [0u8; 20];
                log(&[
                    b"woven-shell: frame telemetry submit=",
                    libwoven::format_u64(frame.last_submit_tick, &mut submit_digits),
                    b" complete=",
                    libwoven::format_u64(frame.last_complete_tick, &mut complete_digits),
                    b" damage=",
                    libwoven::format_u64(frame.last_damage_pixels, &mut damage_digits),
                ]);
                log(&[
                    b"woven-shell: frame telemetry count=",
                    libwoven::format_u64(frame.frame_count, &mut count_digits),
                    b" path=",
                    libwoven::format_u64(frame.presentation_path as u64, &mut path_digits),
                    b" gpu_generation=",
                    libwoven::format_u64(frame.gpu_generation as u64, &mut gen_digits),
                    b" capabilities=",
                    libwoven::format_u64(frame.capabilities as u64, &mut cap_digits),
                ]);
            }
            if let Ok(metrics) = libwoven::process_metrics() {
                let mut abi_digits = [0u8; 20];
                let mut cpu_digits = [0u8; 20];
                let mut cpus_digits = [0u8; 20];
                let mut runtime_digits = [0u8; 20];
                let mut mapped_digits = [0u8; 20];
                log(&[
                    b"woven-shell: process metrics abi=",
                    libwoven::format_u64(metrics.abi_version as u64, &mut abi_digits),
                    b" cpu=",
                    libwoven::format_u64(metrics.cpu as u64, &mut cpu_digits),
                    b" cpus=",
                    libwoven::format_u64(metrics.cpu_count as u64, &mut cpus_digits),
                    b" runtime_ticks=",
                    libwoven::format_u64(metrics.runtime_ticks, &mut runtime_digits),
                    b" mapped_bytes=",
                    libwoven::format_u64(metrics.mapped_bytes, &mut mapped_digits),
                ]);
            }
            if let Ok(metrics) = libwoven::system_metrics() {
                let mut abi_digits = [0u8; 20];
                let mut cpus_digits = [0u8; 20];
                let mut timer_digits = [0u8; 20];
                let mut runtime_digits = [0u8; 20];
                let mut frames_digits = [0u8; 20];
                let mut remaining_digits = [0u8; 20];
                let mut heap_digits = [0u8; 20];
                log(&[
                    b"woven-shell: system metrics abi=",
                    libwoven::format_u64(metrics.abi_version as u64, &mut abi_digits),
                    b" cpus=",
                    libwoven::format_u64(metrics.cpu_count as u64, &mut cpus_digits),
                    b" timer_ticks=",
                    libwoven::format_u64(metrics.timer_ticks, &mut timer_digits),
                    b" cpu_runtime_ticks=",
                    libwoven::format_u64(metrics.cpu_runtime_ticks, &mut runtime_digits),
                    b" allocated_frames=",
                    libwoven::format_u64(metrics.allocated_frames, &mut frames_digits),
                    b" remaining_frames=",
                    libwoven::format_u64(metrics.remaining_frames, &mut remaining_digits),
                    b" heap_bytes=",
                    libwoven::format_u64(metrics.heap_allocated_bytes, &mut heap_digits),
                ]);
            }
        }
    }
}

#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    // A silent `exit(101)` left a crashed shell indistinguishable from an
    // idle one: the compositor keeps scanning out the last frame, so the
    // desktop simply freezes with no serial evidence. Report the location
    // and payload first; the code is still 101 so existing gates that look
    // for an abnormal exit keep working.
    let _ = libwoven::print("woven-shell: panic: ");
    if let Some(message) = info.message().as_str() {
        let _ = libwoven::print(message);
    } else {
        let _ = libwoven::print("<non-literal panic message>");
    }
    if let Some(location) = info.location() {
        let _ = libwoven::print(" at ");
        let _ = libwoven::print(location.file());
        let _ = libwoven::print(":");
        let mut digits = [0u8; 20];
        let _ = libwoven::write(
            libwoven::syscall::STDOUT,
            libwoven::format_u64(u64::from(location.line()), &mut digits),
        );
    }
    let _ = libwoven::print("\n");
    libwoven::exit(101)
}
