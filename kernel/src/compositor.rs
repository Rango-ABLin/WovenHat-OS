//! Kernel-held compositor surface for client surfaces.
//!
//! Phase 5 of the recovery plan calls for a compositor that places client
//! surfaces on the screen. The honest shape of that compositor is a userspace
//! process whose authority is the one capability that can hand drawing to the
//! real framebuffer, with per-client surfaces delivered as capabilities. This
//! module is the kernel-side primitive that makes such a process possible: a
//! single screen-sized compositor surface, blit and pixel-read operations, and
//! damage tracking the display stack can honour at presentation time.
//!
//! No stacking policy is in here. A client that calls [`blit`] places its
//! surface exactly where it asked, so this is not a window manager; it is the
//! primitive the window manager will drive. A policy layer belongs above this,
//! in userspace, once there is a compositor process that owns it.
//!
//! The compositor surface's dimensions are fixed at [`init`] time rather than
//! derived from the framebuffer, so acceptance tests can target a known
//! screen without depending on real display geometry.

use crate::display::{Damage, Rect, Surface};
use crate::irq_lock::PreemptMutex as Mutex;
use crate::timer::ticks;
use crate::user_graphics;

#[cfg(feature = "stage20-14-recovery-test")]
use core::sync::atomic::AtomicBool;

#[cfg(any(
    not(feature = "qemu-test"),
    feature = "native-panel",
    feature = "stage20-14-test",
    feature = "stage20-14b-test"
))]
use core::sync::atomic::{AtomicU64, Ordering};

#[cfg(feature = "stage20-14-recovery-test")]
static INJECT_GPU_FAILURE: AtomicBool = AtomicBool::new(false);

/// Fixed geometry used by the self-tests that reset and re-initialise the
/// compositor, and as the fallback when no framebuffer exists.
pub const DEFAULT_WIDTH: u32 = 640;
pub const DEFAULT_HEIGHT: u32 = 480;

/// Upper bound on the boot-time surface. The compositor follows the
/// framebuffer, but a 4K display would otherwise cost a 33 MB kernel
/// allocation; 1920×1200 bounds it near 9 MB. A larger display shows the
/// compositor in its top-left corner.
/// Two 1280-pixel monitors side by side (Stage 20.14b).
pub const MAX_WIDTH: u32 = 2560;
pub const MAX_HEIGHT: u32 = 1200;

/// The syscall 31 (Getticks) tick rate is 100 Hz, so one tick is 10 ms.
pub const TICKS_PER_SECOND: u64 = 100;

/// Default refresh rate used to compute the minimum present interval when no
/// display mode information is available.
pub const DEFAULT_FPS: u32 = 60;

/// Maximum swap interval allowed. Prevents a misbehaving caller from pacing
/// frames so slowly the desktop appears frozen.
pub const MAX_SWAP_INTERVAL: u32 = 8;

const MAX_GPU_OUTPUT_WIDTH: u32 = 1920;
const MAX_GPU_OUTPUT_HEIGHT: u32 = 1080;

/// Largest integer display scale. At 4 a 1920×1200 framebuffer gives a
/// 480×300 surface, about as coarse as a usable desktop gets.
pub const MAX_SCALE: u32 = 4;

/// Error returned by compositor operations.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    /// Compositor has not been initialised yet.
    NotReady,
    /// The named client surface does not exist, is stale, or is owned by a
    /// different process.
    InvalidClient,
    /// The requested pixel is outside the compositor surface.
    OutOfRange,
    /// There is no framebuffer to present to.
    NoDisplay,
    /// The compositor does not currently own the display.
    NotPresenting,
    /// Another process holds the compositor lease.
    Busy,
    /// The caller does not hold the compositor lease.
    NotHolder,
    /// The display scale is outside `1..=MAX_SCALE`.
    InvalidScale,
    /// The new surface could not be allocated; the display keeps its
    /// previous scale and geometry.
    OutOfMemory,
    /// A GPU is already attached; call detach_gpu() first.
    AlreadyAttached,
}

struct State {
    surface: Surface,
    damage: Damage,
    /// Whether the compositor owns the display. While false, damage keeps
    /// accumulating but nothing reaches the framebuffer.
    presenting: bool,
    /// The diagnostic console is showing (Stage 20.15): the holder's frames
    /// are held back and the terminal owns the display.
    console: bool,
    /// The one process allowed to drive the compositor from userspace.
    holder: Option<u64>,
    /// Integer display scale: each surface pixel is presented as a
    /// `scale`×`scale` block. The surface is the framebuffer divided by this.
    scale: u32,
    /// Tick count at the last successful presentation; 0 if none yet.
    /// Combined with input-event timestamps this yields input-to-present
    /// latency (the P2 / Phase 7 metrics boundary).
    last_present_tick: u64,
    /// How many refresh intervals to wait between presentations. 0 means no
    /// pacing (present as fast as possible); 1 means present at most once per
    /// refresh interval (vsync on); higher values throttle to every Nth frame.
    swap_interval: u32,
    /// Minimum tick count between presentations when `swap_interval` is 1.
    /// Derived from the display refresh rate; defaults to a 60 Hz budget over
    /// the 100 Hz tick clock.
    min_present_interval_ticks: u64,
    /// The tick at or after which the next presentation is allowed. Zero means
    /// present immediately.
    next_present_tick: u64,
    /// Count of frames skipped because a presentation was not yet due.
    /// Saturating — never wraps.
    skipped_frames: u64,
    /// Count of presentations that occurred after the deadline elapsed (a
    /// missed VBlank). Saturating - never wraps.
    missed_vblanks: u64,
    /// Tick at which the last presentation's software submission began.
    last_submit_tick: u64,
    /// Tick at which the last presentation's virtual completion returned.
    last_complete_tick: u64,
    /// Pixels written by the last successful presentation.
    last_damage_pixels: u64,
    /// Successful presentations since the compositor was initialised.
    frame_count: u64,
    /// Which backend produced the last presentation: 0 framebuffer, 1 GPU.
    presentation_path: u32,
    /// Increments whenever a virtio-gpu attachment is (re)built. A detach
    /// without a reattach leaves it unchanged, so a stale generation is
    /// visible to telemetry.
    gpu_generation: u32,
    /// Monitors on a virtio-gpu, side by side, when one has several heads
    /// (Stage 20.14b); otherwise the boot framebuffer is the one output.
    #[cfg(any(
        not(feature = "qemu-test"),
        feature = "stage20-14-test",
        feature = "stage20-14b-test"
    ))]
    gpu: Option<alloc::boxed::Box<GpuOutputs>>,
    #[cfg(any(not(feature = "qemu-test"), feature = "stage20-14-test", feature = "stage20-14b-test"))]
    gpu_worker: Option<crate::task::TaskId>,
    #[cfg(any(not(feature = "qemu-test"), feature = "stage20-14-test", feature = "stage20-14b-test"))]
    gpu_job: Option<GpuPresentJob>,
    #[cfg(any(not(feature = "qemu-test"), feature = "stage20-14-test", feature = "stage20-14b-test"))]
    gpu_in_flight: Option<(u32, u32, usize)>,
    #[cfg(any(not(feature = "qemu-test"), feature = "stage20-14-test", feature = "stage20-14b-test"))]
    gpu_ticket: u64,
    #[cfg(any(not(feature = "qemu-test"), feature = "stage20-14-test", feature = "stage20-14b-test"))]
    gpu_completion: Option<(u64, Result<usize, Error>)>,
    #[cfg(any(not(feature = "qemu-test"), feature = "stage20-14-test", feature = "stage20-14b-test"))]
    display_epoch: u64,
    #[cfg(any(
        not(feature = "qemu-test"),
        feature = "stage20-14-test",
        feature = "stage20-14b-test"
    ))]
    gpu_recovery_attempted: bool,
    #[cfg(any(
        not(feature = "qemu-test"),
        feature = "stage20-14-test",
        feature = "stage20-14b-test"
    ))]
    gpu_readd_pending: bool,
    #[cfg(any(not(feature = "qemu-test"), feature = "stage20-14-test", feature = "stage20-14b-test"))]
    gpu_removed_endpoint: Option<crate::hal::pci::Device>,
}

/// The heads of a multi-scanout virtio-gpu, each `width` x `height`
/// physical pixels, placed left to right.
#[cfg(any(
    not(feature = "qemu-test"),
    feature = "stage20-14-test",
    feature = "stage20-14b-test"
))]
/// Owned GPU outputs attached to the compositor surface.
///
/// This struct takes ownership of the following resources:
/// - `gpu`: The VirtIO GPU device, including its control queue, command
///   buffers, and scanout backing DMA pages. Released via `detach_gpu()`.
/// - `heads`: Scanout head configuration count.
/// - `width`, `height`: Framebuffer dimensions in pixels.
struct GpuOutputs {
    gpu: crate::virtio_gpu::Gpu,
    heads: usize,
    width: u32,
    height: u32,
}

#[cfg(any(not(feature = "qemu-test"), feature = "stage20-14-test", feature = "stage20-14b-test"))]
type ScanoutDamage = alloc::vec::Vec<(usize, Rect)>;

#[cfg(any(not(feature = "qemu-test"), feature = "stage20-14-test", feature = "stage20-14b-test"))]
struct GpuPresentJob {
    outputs: alloc::boxed::Box<GpuOutputs>,
    damage: ScanoutDamage,
    ticket: u64,
    epoch: u64,
    holder: u64,
    waiter: crate::task::TaskId,
}

/// Monitors the compositor drives at most.
pub const MAX_OUTPUTS: usize = 4;

/// A monitor's area of the surface: x, y, width, height.
pub type OutputRect = (u32, u32, u32, u32);

impl State {
    fn new(width: usize, height: usize) -> Self {
        let mut state = Self {
            surface: Surface::new(width, height),
            damage: Damage::new(),
            presenting: false,
            console: false,
            holder: None,
            scale: 1,
            last_present_tick: 0,
            swap_interval: 1,
            min_present_interval_ticks: TICKS_PER_SECOND.div_ceil(DEFAULT_FPS as u64),
            next_present_tick: 0,
            skipped_frames: 0,
            missed_vblanks: 0,
            last_submit_tick: 0,
            last_complete_tick: 0,
            last_damage_pixels: 0,
            frame_count: 0,
            presentation_path: 0,
            gpu_generation: 0,
            #[cfg(any(
                not(feature = "qemu-test"),
                feature = "stage20-14-test",
                feature = "stage20-14b-test"
            ))]
            gpu: None,
            #[cfg(any(not(feature = "qemu-test"), feature = "stage20-14-test", feature = "stage20-14b-test"))]
            gpu_worker: None,
            #[cfg(any(not(feature = "qemu-test"), feature = "stage20-14-test", feature = "stage20-14b-test"))]
            gpu_job: None,
            #[cfg(any(not(feature = "qemu-test"), feature = "stage20-14-test", feature = "stage20-14b-test"))]
            gpu_in_flight: None,
            #[cfg(any(not(feature = "qemu-test"), feature = "stage20-14-test", feature = "stage20-14b-test"))]
            gpu_ticket: 0,
            #[cfg(any(not(feature = "qemu-test"), feature = "stage20-14-test", feature = "stage20-14b-test"))]
            gpu_completion: None,
            #[cfg(any(not(feature = "qemu-test"), feature = "stage20-14-test", feature = "stage20-14b-test"))]
            display_epoch: 0,
            #[cfg(any(
                not(feature = "qemu-test"),
                feature = "stage20-14-test",
                feature = "stage20-14b-test"
            ))]
            gpu_recovery_attempted: false,
            #[cfg(any(
                not(feature = "qemu-test"),
                feature = "stage20-14-test",
                feature = "stage20-14b-test"
            ))]
            gpu_readd_pending: false,
            #[cfg(any(not(feature = "qemu-test"), feature = "stage20-14-test", feature = "stage20-14b-test"))]
            gpu_removed_endpoint: None,
        };
        // A compositor without an initial fill reads as transparent-looking
        // zeros, which the test cannot distinguish from "a client blitted
        // zeros". Fill once at construction so subsequent reads reflect a
        // deliberate state.
        let bounds = state.surface.bounds();
        state.surface.fill_rect(bounds, 0);
        state.damage.add(bounds);
        state
    }
}

/// Rank 10, matching the user-graphics registry it reads from. A preemption
/// mutex rather than an IRQ mutex: presentation copies up to a full frame, and
/// device interrupts must stay live while it does. Nothing takes this lock
/// from interrupt context. Lock order: STATE, then the terminal's lock inside
/// [`present`]; the terminal never calls back into this module.
static STATE: Mutex<Option<State>> = Mutex::with_rank(None, 10);

/// Initialise the compositor surface. Idempotent — the second call is a no-op.
///
/// The acceptance tests call this; a production boot would call it with the
/// framebuffer's own dimensions once a global framebuffer accessor exists.
pub fn init(width: u32, height: u32) {
    let mut guard = STATE.lock();
    if guard.is_none() {
        *guard = Some(State::new(width as usize, height as usize));
    }
}

/// Initialise the compositor at the framebuffer's size, clamped to
/// [`MAX_WIDTH`]×[`MAX_HEIGHT`], or at the default size without a framebuffer.
/// Idempotent, like [`init`].
pub fn init_for_display() {
    let (width, height) = crate::terminal::framebuffer_info()
        .map(|info| {
            (
                (info.width as u32).clamp(1, MAX_WIDTH),
                (info.height as u32).clamp(1, MAX_HEIGHT),
            )
        })
        .unwrap_or((DEFAULT_WIDTH, DEFAULT_HEIGHT));
    if let Some(info) = crate::terminal::framebuffer_info() {
        crate::serial::write_line(format_args!(
            "[DISPLAY] framebuffer {}x{} stride {} {:?}, {} bytes/pixel; compositor {}x{}",
            info.width,
            info.height,
            info.stride,
            info.pixel_format,
            info.bytes_per_pixel,
            width,
            height
        ));
    } else {
        crate::serial::write_line(format_args!(
            "[DISPLAY] no framebuffer; compositor {}x{}",
            width, height
        ));
    }
    init(width, height);
}

/// Blit the client surface named by `handle` onto the compositor at `(x, y)`.
///
/// The lookup is performed through `user_graphics` so the ownership and
/// generation rules the registry enforces also apply here: a client cannot
/// blit another client's surface.
///
/// Kernel-side blit with no lease check, for the kernel's own use; userspace
/// goes through [`blit_for`].
#[cfg_attr(
    not(any(
        feature = "stage19-1-test",
        feature = "stage19-2-test",
        feature = "stage19-3-test"
    )),
    allow(dead_code)
)]
pub fn blit(handle: user_graphics::Handle, x: i32, y: i32) -> Result<Rect, Error> {
    // Snapshot the client surface's pixels under the registry lock, then
    // release that lock before taking the compositor's. Holding both would
    // require a ranking rule for user_graphics vs compositor and open the door
    // to inversions; copying out costs one allocation and keeps the lock
    // dependency single.
    //
    // Readiness is checked first so an uninitialised compositor reports
    // NotReady regardless of the handle, and no snapshot is copied for a blit
    // that has nowhere to land. The check is repeated under the lock below
    // because the state may be reset (tests only) between the two.
    if STATE.lock().is_none() {
        return Err(Error::NotReady);
    }
    let snapshot = user_graphics::snapshot(handle).map_err(|_| Error::InvalidClient)?;
    let mut guard = STATE.lock();
    let state = guard.as_mut().ok_or(Error::NotReady)?;
    let touched = state.surface.blit(&snapshot, x, y);
    state.damage.add(touched);
    Ok(touched)
}

/// Take the display from the text terminal and repaint it from the
/// compositor surface on the next [`present`].
#[cfg_attr(
    not(any(feature = "stage19-3-test", feature = "stage19-10-test")),
    allow(dead_code)
)]
pub fn activate_display() -> Result<(), Error> {
    let mut guard = STATE.lock();
    let state = guard.as_mut().ok_or(Error::NotReady)?;
    if !crate::terminal::set_display_owned(true) && !has_gpu(state) {
        return Err(Error::NoDisplay);
    }
    state.presenting = true;
    // Whatever the terminal drew is now stale; the whole surface is damage.
    let bounds = state.surface.bounds();
    state.damage.add(bounds);
    Ok(())
}

/// Return the display to the text terminal. Damage keeps accumulating so a
/// later [`activate_display`] repaints correctly.
#[cfg_attr(
    not(any(feature = "stage19-3-test", feature = "stage19-10-test")),
    allow(dead_code)
)]
pub fn deactivate_display() {
    let mut guard = STATE.lock();
    if let Some(state) = guard.as_mut() {
        if state.presenting {
            #[cfg(any(not(feature = "qemu-test"), feature = "stage20-14-test", feature = "stage20-14b-test"))]
            {
                state.display_epoch = state.display_epoch.wrapping_add(1);
            }
            state.presenting = false;
            crate::terminal::set_display_owned(false);
        }
    }
}

/// Copy the damaged regions of the compositor surface to the framebuffer and
/// clear the damage. Returns the number of pixels written.
///
/// Damage is cleared only after a successful copy, so a failed presentation
/// loses nothing.
#[cfg_attr(
    not(any(feature = "stage19-3-test", feature = "stage19-10-test")),
    allow(dead_code)
)]
pub fn present() -> Result<usize, Error> {
    // Reconcile device presence before taking the compositor lock: probing a
    // re-added GPU resets the device and must not run under that lock.
    let _ = poll_gpu_hotplug();
    let mut guard = STATE.lock();
    let state = guard.as_mut().ok_or(Error::NotReady)?;
    if !state.presenting {
        return Err(Error::NotPresenting);
    }

    // Frame pacing: when a swap interval is set and the next presentation is
    // not yet due, skip this frame rather than spinning. Damage is retained
    // so the next attempt redraws the same region. A presentation that occurs
    // more than one interval after its deadline counts as a missed VBlank.
    if state.swap_interval > 0 {
        let now = ticks();
        if now < state.next_present_tick {
            state.skipped_frames = state.skipped_frames.saturating_add(1);
            return Ok(0);
        }
        // A late presentation is only observable when the deadline has passed
        // and this call is actually allowed to present. The previous check was
        // inside the `now < next_present_tick` branch and could never fire.
        if state.next_present_tick != 0
            && now
                > state
                    .next_present_tick
                    .saturating_add(state.min_present_interval_ticks)
        {
            state.missed_vblanks = state.missed_vblanks.saturating_add(1);
        }
    }

    state.last_submit_tick = ticks();
    let written = present_state(state)?;
    state.last_complete_tick = ticks();
    state.last_present_tick = state.last_complete_tick;
    state.last_damage_pixels = written as u64;
    if written > 0 {
        state.frame_count = state.frame_count.saturating_add(1);
    }

    // Schedule the next permitted presentation. When pacing is disabled there
    // is no deadline and every present() is allowed immediately.
    if state.swap_interval > 0 {
        state.next_present_tick = state.last_present_tick.saturating_add(
            state
                .min_present_interval_ticks
                .saturating_mul(state.swap_interval as u64),
        );
    } else {
        state.next_present_tick = 0;
    }

    state.damage.clear();
    Ok(written)
}

/// Bounded read-only frame telemetry. Every field is a value copied out at the
/// syscall boundary; no pointer is retained. `last_submit_tick` and
/// `last_complete_tick` bound software submission and virtual completion only;
/// `physical_present_ticks` is always zero and `capabilities` never sets
/// `FRAME_CAPABILITY_PHYSICAL_PRESENT`: QEMU has no measurable physical panel,
/// and claiming one would be dishonest.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FrameTelemetry {
    pub abi: u32,
    pub last_present_tick: u64,
    pub skipped_frames: u64,
    pub missed_vblanks: u64,
    pub swap_interval: u32,
    pub physical_present_ticks: u64,
    /// Tick at which the last presentation's software submission began.
    pub last_submit_tick: u64,
    /// Tick at which the last presentation's virtual completion returned.
    /// This is when the guest finished handing the frame to the device, not
    /// when a physical panel scanned it out.
    pub last_complete_tick: u64,
    /// Pixels written by the last successful presentation.
    pub last_damage_pixels: u64,
    /// Successful presentations since the compositor was initialised.
    pub frame_count: u64,
    /// Backend that produced the last presentation: 0 framebuffer, 1 GPU.
    pub presentation_path: u32,
    /// Generation of the current virtio-gpu attachment. It advances on every
    /// attach/reattach and stays put across a detach, so a stale value exposes
    /// a missing reattach.
    pub gpu_generation: u32,
    /// Explicit capability bits, so a zero timing value is never mistaken for
    /// a measurement. See `FRAME_CAPABILITY_*`.
    pub capabilities: u32,
}

/// `physical_present_ticks` is a real panel measurement (never set under
/// QEMU, which has no VBlank clock).
pub const FRAME_CAPABILITY_PHYSICAL_PRESENT: u32 = 1 << 0;
/// The last presentation used the virtio-gpu path rather than the boot
/// framebuffer.
pub const FRAME_CAPABILITY_GPU_PRESENT: u32 = 1 << 1;
/// A virtio-gpu is currently attached to the compositor.
pub const FRAME_CAPABILITY_GPU_ATTACHED: u32 = 1 << 2;

pub const FRAME_TELEMETRY_ABI: u32 = 2;

fn frame_capabilities(state: &State) -> u32 {
    let mut capabilities = 0;
    if state.presentation_path == 1 {
        capabilities |= FRAME_CAPABILITY_GPU_PRESENT;
    }
    #[cfg(any(
        not(feature = "qemu-test"),
        feature = "stage20-14-test",
        feature = "stage20-14b-test"
    ))]
    if has_gpu(state) {
        capabilities |= FRAME_CAPABILITY_GPU_ATTACHED;
    }
    // Physical presentation is reported only when a real panel/VBlank source
    // has called `record_physical_present_tick`. QEMU never does, so the bit
    // stays clear there.
    if physical_present_tick() != 0 {
        capabilities |= FRAME_CAPABILITY_PHYSICAL_PRESENT;
    }
    capabilities
}

pub fn frame_telemetry() -> FrameTelemetry {
    let guard = STATE.lock();
    let Some(state) = guard.as_ref() else {
        return FrameTelemetry {
            abi: FRAME_TELEMETRY_ABI,
            last_present_tick: 0,
            skipped_frames: 0,
            missed_vblanks: 0,
            swap_interval: 1,
            physical_present_ticks: physical_present_tick(),
            last_submit_tick: 0,
            last_complete_tick: 0,
            last_damage_pixels: 0,
            frame_count: 0,
            presentation_path: 0,
            gpu_generation: 0,
            capabilities: 0,
        };
    };
    FrameTelemetry {
        abi: FRAME_TELEMETRY_ABI,
        last_present_tick: state.last_present_tick,
        skipped_frames: state.skipped_frames,
        missed_vblanks: state.missed_vblanks,
        swap_interval: state.swap_interval,
        physical_present_ticks: physical_present_tick(),
        last_submit_tick: state.last_submit_tick,
        last_complete_tick: state.last_complete_tick,
        last_damage_pixels: state.last_damage_pixels,
        frame_count: state.frame_count,
        presentation_path: state.presentation_path,
        gpu_generation: state.gpu_generation,
        capabilities: frame_capabilities(state),
    }
}

/// Tick count at the last successful presentation; 0 if none yet or the
/// compositor is not initialised. Callers subtract an input-event timestamp
/// to measure input-to-present latency (GUI recommendation P2).
///
/// Not yet wired to any caller; the latency pipeline (Stage 20.x / Phase 7)
/// will consume this. Kept `#[allow(dead_code)]` so the warning-denying
/// build does not reject the foundation before its consumer exists.
#[allow(dead_code)]
pub fn last_present_tick() -> u64 {
    let guard = STATE.lock();
    guard
        .as_ref()
        .map(|state| state.last_present_tick)
        .unwrap_or(0)
}

/// How many refresh intervals to wait between presentations. 0 means no
/// pacing; 1 (the default) means present at most once per refresh interval;
/// higher values throttle to every Nth frame.
///
/// Not yet wired to a syscall; the pacing pipeline (Stage 20.x / Phase 7)
/// will consume this. Kept `#[allow(dead_code)]` so the warning-denying
/// build does not reject the foundation before its consumer exists.
#[allow(dead_code)]
pub fn swap_interval() -> u32 {
    let guard = STATE.lock();
    guard.as_ref().map(|state| state.swap_interval).unwrap_or(1)
}

/// Set the swap interval. Values above [`MAX_SWAP_INTERVAL`] are clamped.
/// A value of 0 disables frame pacing entirely; every `present()` is allowed
/// immediately. The next permitted presentation is scheduled from the last
/// successful presentation tick.
///
/// Not yet wired to a syscall; kept `#[allow(dead_code)]` for the same reason
/// as [`swap_interval`].
#[allow(dead_code)]
pub fn set_swap_interval(interval: u32) {
    let interval = interval.min(MAX_SWAP_INTERVAL);
    let mut guard = STATE.lock();
    if let Some(state) = guard.as_mut() {
        state.swap_interval = interval;
        if interval == 0 {
            state.next_present_tick = 0;
        } else if state.last_present_tick > 0 {
            state.next_present_tick = state.last_present_tick.saturating_add(
                state
                    .min_present_interval_ticks
                    .saturating_mul(interval as u64),
            );
        }
    }
}

/// Count of frames skipped because a presentation was not yet due.
/// Saturating — never wraps.
#[allow(dead_code)]
pub fn skipped_frames() -> u64 {
    let guard = STATE.lock();
    guard
        .as_ref()
        .map(|state| state.skipped_frames)
        .unwrap_or(0)
}

/// Count of presentations that occurred after the deadline elapsed (a missed
/// VBlank). Saturating — never wraps.
#[allow(dead_code)]
pub fn missed_vblanks() -> u64 {
    let guard = STATE.lock();
    guard
        .as_ref()
        .map(|state| state.missed_vblanks)
        .unwrap_or(0)
}

/// The tick at or after which the next presentation is allowed. Zero means
/// present immediately.
#[allow(dead_code)]
pub fn next_present_tick() -> u64 {
    let guard = STATE.lock();
    guard
        .as_ref()
        .map(|state| state.next_present_tick)
        .unwrap_or(0)
}

/// Copy `state`'s damage to the display at its scale: each monitor of a
/// multi-head GPU, or the boot framebuffer.
fn present_state(state: &mut State) -> Result<usize, Error> {
    #[cfg(any(
        not(feature = "qemu-test"),
        feature = "stage20-14-test",
        feature = "stage20-14b-test"
    ))]
    if state.gpu_in_flight.is_some() {
        return Err(Error::Busy);
    }
    #[cfg(any(not(feature = "qemu-test"), feature = "stage20-14-test", feature = "stage20-14b-test"))]
    if state.gpu.is_some() {
        // A transient device/queue failure must not strand the desktop with
        // an owned but unusable scanout. Reprobe and rebuild the bounded
        // resources once, then retry the same damage without clearing it.
        if let Ok(written) = present_gpu(state) {
            state.presentation_path = 1;
            return Ok(written);
        }
        // Backing pages are reclaimed only after the failed device has been
        // quiesced. Allow one automatic rebuild per attachment, then keep
        // using the software fallback.
        if !state.gpu_recovery_attempted {
            state.gpu_recovery_attempted = true;
            if recover_gpu_outputs_in_state(state).is_ok() {
                if let Ok(written) = present_gpu(state) {
                    state.presentation_path = 1;
                    return Ok(written);
                }
            }
        }
        detach_gpu(state);
        state.damage.add(state.surface.bounds());
    }
    state.presentation_path = 0;
    present_framebuffer(state)
}

/// Retire the attachment. Release DMA only after the device acknowledges reset.
#[cfg(any(
    not(feature = "qemu-test"),
    feature = "stage20-14-test",
    feature = "stage20-14b-test"
))]
fn detach_gpu(state: &mut State) {
    if let Some(outputs) = state.gpu.take() {
        if let Some(endpoint) = outputs.gpu.removed_endpoint() {
            // The slot may now name a replacement. Retain the old DMA and
            // avoid writing reset through the old attachment.
            state.gpu_removed_endpoint = Some(endpoint);
            state.gpu_readd_pending = true;
        } else {
            let _ = outputs.gpu.shutdown();
        }
    }
}

#[cfg(any(
    not(feature = "qemu-test"),
    feature = "stage20-14-test",
    feature = "stage20-14b-test"
))]
fn has_gpu(state: &State) -> bool {
    state.gpu.is_some() || state.gpu_in_flight.is_some()
}

#[cfg(not(any(
    not(feature = "qemu-test"),
    feature = "stage20-14-test",
    feature = "stage20-14b-test"
)))]
fn has_gpu(_state: &State) -> bool {
    false
}

/// Scale each damaged region into the heads it covers, then transfer and
/// flush just that rectangle of each.
#[cfg(any(
    not(feature = "qemu-test"),
    feature = "stage20-14-test",
    feature = "stage20-14b-test"
))]
fn present_gpu(state: &mut State) -> Result<usize, Error> {
    let Some(outputs) = state.gpu.as_mut() else {
        return Ok(0);
    };
    if !outputs.gpu.is_present() {
        return Err(Error::NoDisplay);
    }
    #[cfg(feature = "stage20-14-recovery-test")]
    if INJECT_GPU_FAILURE.swap(false, Ordering::AcqRel) {
        return Err(Error::NoDisplay);
    }
    let damage = stage_gpu_damage(outputs, &state.surface, &state.damage, state.scale)?;
    flush_gpu_damage(outputs, &damage, || true)
}

#[cfg(any(not(feature = "qemu-test"), feature = "stage20-14-test", feature = "stage20-14b-test"))]
fn stage_gpu_damage(
    outputs: &mut GpuOutputs,
    surface: &Surface,
    damage: &Damage,
    scale: u32,
) -> Result<ScanoutDamage, Error> {
    let scale = scale.max(1);
    let (head_width, head_height) = (outputs.width, outputs.height);
    let mut staged = alloc::vec::Vec::new();
    staged.try_reserve_exact(damage.len() * outputs.heads).map_err(|_| Error::OutOfMemory)?;
    let mut row = alloc::vec::Vec::new();
    row.try_reserve_exact(head_width as usize).map_err(|_| Error::OutOfMemory)?;
    row.resize(head_width as usize, 0);
    for region in damage.regions() {
        // The region in physical pixels across all heads.
        let x0 = (region.x.max(0) as u32).saturating_mul(scale);
        let y0 = (region.y.max(0) as u32).saturating_mul(scale);
        let x1 = x0
            .saturating_add(region.width as u32 * scale)
            .min(head_width * outputs.heads as u32);
        let y1 = y0
            .saturating_add(region.height as u32 * scale)
            .min(head_height);
        if x1 <= x0 || y1 <= y0 {
            continue;
        }
        for head in 0..outputs.heads {
            let left = head as u32 * head_width;
            let (hx0, hx1) = (x0.max(left), x1.min(left + head_width));
            if hx1 <= hx0 {
                continue;
            }
            let Some(Some(target)) = outputs.gpu.heads.get_mut(head) else {
                continue;
            };
            // Each surface row is scaled once and written to every physical
            // row it covers.
            let width = (hx1 - hx0) as usize;
            let mut py = y0;
            while py < y1 {
                let rows = (scale - py % scale).min(y1 - py);
                surface.scaled_row(
                    (py / scale) as usize,
                    hx0 as usize,
                    scale as usize,
                    &mut row[..width],
                );
                for y in py..py + rows {
                    target.write_row(hx0 - left, y, &row[..width]);
                }
                py += rows;
            }
            staged.push((head, Rect::new((hx0 - left) as i32, y0 as i32, width, (y1 - y0) as usize)));
        }
    }
    Ok(staged)
}

#[cfg(any(not(feature = "qemu-test"), feature = "stage20-14-test", feature = "stage20-14b-test"))]
fn flush_gpu_damage(
    outputs: &mut GpuOutputs,
    staged: &ScanoutDamage,
    mut still_owner: impl FnMut() -> bool,
) -> Result<usize, Error> {
    let mut written = 0;
    for &(head, rect) in staged {
        if !still_owner() {
            return Err(Error::NotPresenting);
        }
        outputs.gpu.present_rect(head, rect.x as u32, rect.y as u32, rect.width as u32, rect.height as u32)
            .map_err(|_| Error::NoDisplay)?;
        written += rect.width * rect.height;
    }
    Ok(written)
}

#[cfg(any(
    not(feature = "qemu-test"),
    feature = "stage20-14-test",
    feature = "stage20-14b-test"
))]
fn configured_gpu_outputs(mut gpu: crate::virtio_gpu::Gpu) -> Result<GpuOutputs, Error> {
    let geometry = (|| {
        if gpu.scanouts == 0 {
            return Err(Error::NoDisplay);
        }
        let modes = gpu.display_info().map_err(|_| Error::NoDisplay)?;
        for (index, mode) in modes.iter().enumerate().filter(|(_, mode)| mode.enabled) {
            crate::serial::write_line(format_args!(
                "[DISPLAY] virtio-gpu mode head={} {}x{}",
                index, mode.width, mode.height
            ));
        }
        let reported = match modes[0] {
            mode if mode.enabled && mode.width > 0 && mode.height > 0 => (
                mode.width.min(MAX_GPU_OUTPUT_WIDTH),
                mode.height.min(MAX_GPU_OUTPUT_HEIGHT),
            ),
            _ => (1024, 768),
        };
        // A virtio-vga device can expose a conservative 640x480 resource mode
        // while UEFI has already established a larger, valid GOP framebuffer.
        // For a single head, retain that firmware geometry so the GPU path does
        // not silently shrink or stretch the desktop during handoff. Multi-head
        // devices keep the reported per-head mode because the boot framebuffer
        // is not a reliable geometry source for each output.
        let (width, height) = if gpu.scanouts == 1 {
            crate::terminal::framebuffer_info()
                .map(|info| {
                    (
                        (info.width as u32).min(MAX_GPU_OUTPUT_WIDTH),
                        (info.height as u32).min(MAX_GPU_OUTPUT_HEIGHT),
                    )
                })
                .filter(|&(width, height)| width > 0 && height > 0)
                .unwrap_or(reported)
        } else {
            reported
        };
        let heads = (gpu.scanouts as usize)
            .min(MAX_OUTPUTS)
            .min((MAX_WIDTH / width) as usize);
        if heads == 0 {
            return Err(Error::NoDisplay);
        }
        for head in 0..heads {
            gpu.set_mode(head, width, height)
                .map_err(|_| Error::NoDisplay)?;
        }
        Ok((heads, width, height))
    })();
    let (heads, width, height) = match geometry {
        Ok(geometry) => geometry,
        Err(error) => {
            let _ = gpu.shutdown();
            return Err(error);
        }
    };
    Ok(GpuOutputs {
        gpu,
        heads,
        width,
        height,
    })
}

#[cfg(any(
    not(feature = "qemu-test"),
    feature = "stage20-14-test",
    feature = "stage20-14b-test"
))]
fn recover_gpu_outputs_in_state(state: &mut State) -> Result<(), Error> {
    // Retire the old queues before configuring a replacement. The old DMA
    // pages stay reserved if the device does not acknowledge reset.
    detach_gpu(state);
    if state.gpu_removed_endpoint.is_some() {
        return Err(Error::NoDisplay);
    }
    let gpu = crate::virtio_gpu::Gpu::probe().map_err(|_| Error::NoDisplay)?;
    state.gpu = Some(alloc::boxed::Box::new(configured_gpu_outputs(gpu)?));
    state.gpu_generation = state.gpu_generation.wrapping_add(1);
    state.damage.add(state.surface.bounds());
    Ok(())
}

/// Use a virtio-gpu as the display, with multiple heads side by side at
/// head 0's mode (bounded to 1920x1080 per head), or with one head at the
/// GPU's native mode. A single-output GPU is a valid production display
/// device; the boot framebuffer remains the fallback when probing or mode
/// setup fails.
#[cfg(any(
    not(feature = "qemu-test"),
    feature = "stage20-14-test",
    feature = "stage20-14b-test"
))]
pub fn attach_gpu_outputs() -> Result<usize, Error> {
    // The compositor mutex serializes hardware initialization with recovery
    // and reset. Verify ownership before the first device register write.
    let mut guard = STATE.lock();
    let state = guard.as_mut().ok_or(Error::NotReady)?;
    if has_gpu(state) {
        return Err(Error::AlreadyAttached);
    }
    let gpu = crate::virtio_gpu::Gpu::probe().map_err(|_| Error::NoDisplay)?;
    install_gpu_outputs(state, gpu)
}

#[cfg(any(not(feature = "qemu-test"), feature = "stage20-14-test", feature = "stage20-14b-test"))]
fn install_gpu_outputs(state: &mut State, gpu: crate::virtio_gpu::Gpu) -> Result<usize, Error> {
    let outputs = configured_gpu_outputs(gpu)?;
    let heads = outputs.heads;
    let width = ((outputs.width * heads as u32) / state.scale).clamp(1, MAX_WIDTH);
    let height = (outputs.height / state.scale).clamp(1, MAX_HEIGHT);
    if state.surface.width() != width as usize || state.surface.height() != height as usize {
        let Some(surface) = Surface::try_new(width as usize, height as usize) else {
            let _ = outputs.gpu.shutdown();
            return Err(Error::OutOfMemory);
        };
        state.surface = surface;
    }
    state.damage.clear();
    state.damage.add(state.surface.bounds());
    state.gpu = Some(alloc::boxed::Box::new(outputs));
    state.gpu_generation = state.gpu_generation.wrapping_add(1);
    state.gpu_recovery_attempted = false;
    state.gpu_readd_pending = false;
    state.gpu_removed_endpoint = None;
    Ok(heads)
}

/// Minimum ticks between live PCI presence checks (10 Hz on a 100 Hz clock).
const GPU_HOTPLUG_INTERVAL_TICKS: u64 = 10;

#[cfg(any(
    not(feature = "qemu-test"),
    feature = "native-panel",
    feature = "stage20-14-test",
    feature = "stage20-14b-test"
))]
static PHYSICAL_PRESENT_TICK: AtomicU64 = AtomicU64::new(0);

#[cfg(any(
    not(feature = "qemu-test"),
    feature = "stage20-14-test",
    feature = "stage20-14b-test"
))]
static LAST_GPU_HOTPLUG_CHECK: AtomicU64 = AtomicU64::new(0);

/// Record a genuine physical presentation (panel scanout / VBlank) tick.
///
/// Only a real display driver on native hardware may call this; QEMU has no
/// panel clock and never does. The capability bit is set only after a
/// measurement exists, so a zero value is never mistaken for a measurement.
#[cfg(any(
    not(feature = "qemu-test"),
    feature = "native-panel",
    feature = "stage20-14-test",
    feature = "stage20-14b-test"
))]
#[allow(dead_code)]
pub fn record_physical_present_tick() {
    PHYSICAL_PRESENT_TICK.store(crate::timer::ticks(), Ordering::Release);
}

/// Read the last genuine physical presentation tick (0 if unmeasured).
#[cfg(any(
    not(feature = "qemu-test"),
    feature = "native-panel",
    feature = "stage20-14-test",
    feature = "stage20-14b-test"
))]
pub fn physical_present_tick() -> u64 {
    PHYSICAL_PRESENT_TICK.load(Ordering::Acquire)
}

/// A no-op stub for builds without a timing source.
#[cfg(not(any(
    not(feature = "qemu-test"),
    feature = "native-panel",
    feature = "stage20-14-test",
    feature = "stage20-14b-test"
)))]
pub fn record_physical_present_tick() {}

#[cfg(not(any(
    not(feature = "qemu-test"),
    feature = "native-panel",
    feature = "stage20-14-test",
    feature = "stage20-14b-test"
)))]
pub fn physical_present_tick() -> u64 {
    0
}

/// Reconcile a guest-visible virtio-gpu detach or re-add with the compositor.
///
/// Runs outside the compositor lock: probing resets and reconfigures the
/// device, which must not happen while the lock is held. A detach marks the
/// whole surface dirty for the boot framebuffer; DMA pages stay reserved if
/// reset cannot be confirmed. A re-add gets one probe attempt. Returns
/// whether the attachment changed.
#[cfg(any(
    not(feature = "qemu-test"),
    feature = "stage20-14-test",
    feature = "stage20-14b-test"
))]
pub fn poll_gpu_hotplug() -> bool {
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

    let mut guard = STATE.lock();
    let Some(state) = guard.as_mut() else {
        return false;
    };
    if state.gpu_in_flight.is_some() {
        return false;
    }
    if let Some(outputs) = state.gpu.as_ref() {
        if outputs.gpu.is_present() {
            return false;
        }
        detach_gpu(state);
        state.gpu_recovery_attempted = true;
        state.damage.add(state.surface.bounds());
        state.gpu_readd_pending = true;
        return true;
    }
    if let Some(previous) = state.gpu_removed_endpoint {
        let Some((device, sizes, handle)) = crate::hal::pci::readmit_endpoint(previous) else {
            return false;
        };
        state.gpu_removed_endpoint = None;
        state.gpu_readd_pending = false;
        let attached = crate::virtio_gpu::Gpu::initialize(device, Some(sizes))
            .is_ok_and(|gpu| install_gpu_outputs(state, gpu).is_ok());
        crate::serial::write_line(format_args!(
            "[DISPLAY] PCI GPU replacement {:02x}:{:02x}.{} generation={} old_bar4={:#x} bar4={:#x} attached={}",
            device.bus, device.device, device.function, handle.generation,
            previous.bars[4].address, device.bars[4].address, attached
        ));
        return attached;
    }
    if !state.gpu_readd_pending || !crate::virtio_gpu::Gpu::device_present() {
        return false;
    }
    // Consume the budget under the state lock before probing. Presence
    // alone must not restart a failed attachment on every subsequent poll.
    state.gpu_readd_pending = false;
    drop(guard);
    attach_gpu_outputs().is_ok()
}

/// A no-op for builds without a virtio-gpu, so `present` has one call site.
#[cfg(not(any(
    not(feature = "qemu-test"),
    feature = "stage20-14-test",
    feature = "stage20-14b-test"
)))]
pub fn poll_gpu_hotplug() -> bool {
    false
}

/// Exercise the production recovery transaction with one injected failed
/// presentation. The failed frame must retain damage, reprobe the GPU, and
/// become visible after one retry; a failed reprobe is covered by the normal
/// UEFI framebuffer fallback in `present_state`.
#[cfg(feature = "stage20-14-recovery-test")]
pub fn recovery_self_test() -> bool {
    reset();
    init(DEFAULT_WIDTH, DEFAULT_HEIGHT);
    if attach_gpu_outputs().is_err() || activate_display().is_err() {
        return false;
    }
    let before = frame_telemetry().gpu_generation;
    let frames = crate::memory::stats().allocated_frames;
    if attach_gpu_outputs() != Err(Error::AlreadyAttached)
        || frame_telemetry().gpu_generation != before
        || crate::memory::stats().allocated_frames != frames
    {
        return false;
    }
    crate::serial::write_line(format_args!("[S20.14R] duplicate attachment refused before reconfiguration"));
    INJECT_GPU_FAILURE.store(true, Ordering::Release);
    let recovered = present().is_ok_and(|pixels| pixels > 0)
        && STATE.lock().as_ref().is_some_and(|state| {
            state.gpu.is_some() && state.gpu_recovery_attempted
        });
    {
        let mut guard = STATE.lock();
        let Some(state) = guard.as_mut() else {
            return false;
        };
        state.next_present_tick = 0;
        state.damage.add(state.surface.bounds());
    }
    INJECT_GPU_FAILURE.store(true, Ordering::Release);
    let fell_back = present().is_ok_and(|pixels| pixels > 0)
        && STATE.lock().as_ref().is_some_and(|state| {
            state.gpu.is_none() && state.gpu_recovery_attempted
        });
    deactivate_display();
    reset();
    recovered && fell_back
        && crate::virtio_gpu::Gpu::completion_fault_self_test()
        && simulated_gpu_removal_self_test()
}

#[cfg(feature = "stage20-14-recovery-test")]
fn simulated_gpu_removal_self_test() -> bool {
    init(DEFAULT_WIDTH, DEFAULT_HEIGHT);
    if attach_gpu_outputs().is_err() || activate_display().is_err() {
        return false;
    }
    let before = frame_telemetry();
    let frames_before = crate::memory::stats().allocated_frames;
    // Keep the emulated PCI function alive so absence cannot imply that DMA
    // stopped. The normal removal path must leave its frames reserved.
    {
        let guard = STATE.lock();
        let Some(outputs) = guard.as_ref().and_then(|state| state.gpu.as_ref()) else {
            return false;
        };
        outputs.gpu.simulate_absence();
    }
    let spare_present = crate::virtio_gpu::Gpu::device_present();
    LAST_GPU_HOTPLUG_CHECK.store(0, Ordering::Release);
    let detached = poll_gpu_hotplug();
    let retained = crate::memory::stats().allocated_frames == frames_before;
    let fallback = present().is_ok_and(|pixels| pixels > 0);
    let removed = frame_telemetry();
    crate::virtio_gpu::Gpu::clear_simulated_absence();

    LAST_GPU_HOTPLUG_CHECK.store(0, Ordering::Release);
    let attached = poll_gpu_hotplug();
    let readded = frame_telemetry();
    let passed = spare_present
        && detached
        && retained
        && fallback
        && removed.presentation_path == 0
        && removed.capabilities & FRAME_CAPABILITY_GPU_ATTACHED == 0
        && removed.gpu_generation == before.gpu_generation
        && attached
        && readded.capabilities & FRAME_CAPABILITY_GPU_ATTACHED != 0
        && readded.gpu_generation != before.gpu_generation
        && [before, removed, readded].iter().all(|frame| {
            frame.physical_present_ticks == 0
                && frame.capabilities & FRAME_CAPABILITY_PHYSICAL_PRESENT == 0
        });
    crate::serial::write_line(format_args!(
        "[S20.14R] simulated removal: spare_present={spare_present} detached={detached} DMA_retained={retained} fallback={fallback} reattached={attached} pass={passed}"
    ));
    deactivate_display();
    let before_reset = crate::memory::stats().allocated_frames;
    reset();
    let reclaimed = crate::memory::stats().allocated_frames < before_reset;
    crate::serial::write_line(format_args!("[S20.14R] acknowledged reset released frames: {reclaimed}"));
    passed && reclaimed
}

/// Stage 20.14S acceptance: exercise the production compositor through a
/// single-output virtio-GPU. The host harness captures the resulting scanout
/// and verifies the quadrant colours independently.
#[cfg(feature = "stage20-14-single-test")]
pub fn single_output_self_test() -> bool {
    use crate::display::rgb;

    fn step(name: &str, ok: bool) -> bool {
        crate::serial::write_line(format_args!(
            "[S20.14S] {} {}",
            name,
            if ok { "PASS" } else { "FAIL" }
        ));
        ok
    }

    let already_attached = STATE
        .lock()
        .as_ref()
        .is_some_and(|state| state.gpu.is_some());
    if !already_attached {
        if let Err(error) = attach_gpu_outputs() {
            crate::serial::write_line(format_args!(
                "[S20.14S] explicit GPU attach failed: {:?}",
                error
            ));
        }
    }
    let Some((heads, width, height)) = STATE.lock().as_ref().and_then(|state| {
        state
            .gpu
            .as_ref()
            .map(|outputs| (outputs.heads, outputs.width, outputs.height))
    }) else {
        return step("single-output GPU attached", false);
    };
    if !step(
        "single-output GPU attached",
        heads == 1 && width > 0 && height > 0,
    ) {
        return false;
    }

    let mid_x = (width / 2) as i32;
    let mid_y = (height / 2) as i32;
    let half_width = width as usize / 2;
    let half_height = height as usize / 2;
    let right_width = width as usize - half_width;
    let bottom_height = height as usize - half_height;
    {
        let mut guard = STATE.lock();
        let Some(state) = guard.as_mut() else {
            return step("compositor state available", false);
        };
        let bounds = state.surface.bounds();
        state.surface.fill_rect(bounds, rgb(16, 20, 28));
        state
            .surface
            .fill_rect(Rect::new(0, 0, half_width, half_height), rgb(208, 64, 64));
        state.surface.fill_rect(
            Rect::new(mid_x, 0, right_width, half_height),
            rgb(64, 208, 112),
        );
        state.surface.fill_rect(
            Rect::new(0, mid_y, half_width, bottom_height),
            rgb(64, 112, 224),
        );
        state.surface.fill_rect(
            Rect::new(mid_x, mid_y, right_width, bottom_height),
            rgb(224, 208, 64),
        );
        state.damage.add(bounds);
    }
    if !step("display ownership acquired", activate_display().is_ok()) {
        return false;
    }
    let presented = present().is_ok();
    crate::serial::write_line(format_args!(
        "[S20.14S] ready for capture width={} height={}",
        width, height
    ));
    let started = crate::timer::ticks();
    while crate::timer::ticks().wrapping_sub(started) <= 100 {
        crate::task::yield_now();
    }
    if !step("single-output frame presented", presented) {
        return false;
    }
    #[cfg(feature = "stage20-14-reinsert-test")]
    if !pcie_reinsert_self_test() {
        return false;
    }
    true
}

#[cfg(feature = "stage20-14-reinsert-test")]
fn pcie_reinsert_self_test() -> bool {
    {
        let mut guard = STATE.lock();
        let Some(outputs) = guard.as_mut().and_then(|state| state.gpu.as_mut()) else {
            return false;
        };
        if !outputs.gpu.prepare_presentation_irq() {
            return false;
        }
    }
    crate::serial::write_line(format_args!("[S20.14H] old GPU MSI-X lease active"));
    let current_device = || {
        STATE.lock().as_ref()?.gpu.as_ref().map(|output| output.gpu.pci_device())
    };
    let Some(old) = current_device() else { return false; };
    let address = crate::hal::pci::Address { segment: old.segment, bus: old.bus, device: old.device, function: old.function };
    let initial_handle = crate::hal::pci::topology_handle(address);
    if initial_handle.is_none() { return false; }
    let before = crate::memory::stats().allocated_frames;
    crate::serial::write_line(format_args!(
        "[S20.14H] remove bus={} device={} bar4={:#x}", old.bus, old.device, old.bars[4].address
    ));
    let wait_until = |condition: &dyn Fn() -> bool| {
        let start = ticks();
        while ticks().wrapping_sub(start) < 3000 {
            poll_gpu_hotplug();
            if condition() { return true; }
            crate::task::yield_now();
        }
        false
    };
    if !wait_until(&|| current_device().is_none())
        || crate::memory::stats().allocated_frames < before
        || present().is_err() || frame_telemetry().presentation_path != 0
    {
        return false;
    }
    crate::serial::write_line(format_args!("[S20.14H] guest observed removal; fallback and DMA retention verified"));
    if !wait_until(&|| current_device().is_some()) { return false; }
    let Some(new) = current_device() else { return false; };
    let handle = crate::hal::pci::topology_handle(address);
    if new.bus != old.bus || new.device != old.device || new.function != old.function
        || new.bars[4].address == old.bars[4].address || handle.is_none() || handle == initial_handle
    {
        return false;
    }
    {
        let mut guard = STATE.lock();
        let Some(state) = guard.as_mut() else { return false; };
        let bounds = state.surface.bounds();
        state.surface.fill_rect(bounds, crate::display::rgb(32, 196, 144));
        state.damage.add(bounds);
        state.next_present_tick = 0;
    }
    if present().is_err() || frame_telemetry().presentation_path != 1 { return false; }
    crate::serial::write_line(format_args!("[S20.14H] replacement ready for capture bar4={:#x}", new.bars[4].address));
    let start = ticks();
    while ticks().wrapping_sub(start) < 200 { crate::task::yield_now(); }
    true
}

#[cfg(any(feature = "stage20-14b-test", feature = "stage24-59-test", feature = "stage20-6-test"))]
fn desktop_frame_complete(state: &State) -> bool {
    #[cfg(any(not(feature = "qemu-test"), feature = "stage20-14-test", feature = "stage20-14b-test"))]
    if state.gpu_in_flight.is_some() {
        return false;
    }
    state.presenting && state.damage.is_empty()
}

/// Whether everything drawn has reached the display.
#[cfg(any(feature = "stage20-14b-test", feature = "stage24-59-test"))]
pub fn presented() -> bool {
    STATE
        .lock()
        .as_ref()
        .is_some_and(desktop_frame_complete)
}

/// Evaluate `check` against the surface only between frames: when everything
/// drawn has been presented, read under the same lock so a frame the holder
/// is still drawing cannot be seen. `None` mid-frame.
#[cfg(any(feature = "stage20-6-test", feature = "stage20-14b-test"))]
pub fn between_frames(check: impl Fn(&dyn Fn(i32, i32) -> Option<u32>) -> bool) -> Option<bool> {
    let guard = STATE.lock();
    let state = guard.as_ref()?;
    if !desktop_frame_complete(state) {
        return None;
    }
    Some(check(&|x, y| state.surface.pixel(x, y)))
}

#[cfg(any(not(feature = "qemu-test"), feature = "stage20-14-test", feature = "stage20-14b-test"))]
fn gpu_geometry(state: &State) -> Option<(u32, u32, usize)> {
    state.gpu.as_ref().map(|gpu| (gpu.width, gpu.height, gpu.heads)).or(state.gpu_in_flight)
}

/// The physical size of the display: all GPU heads, or the framebuffer.
fn display_size() -> Option<(u32, u32)> {
    #[cfg(any(
        not(feature = "qemu-test"),
        feature = "stage20-14-test",
        feature = "stage20-14b-test"
    ))]
    if let Some(size) = STATE
        .lock()
        .as_ref()
        .and_then(gpu_geometry)
        .map(|(width, height, heads)| (width * heads as u32, height))
    {
        return Some(size);
    }
    crate::terminal::framebuffer_info().map(|info| (info.width as u32, info.height as u32))
}

/// The holder's monitors in surface coordinates (x, y, width, height), left
/// to right; one output without a multi-head GPU.
pub fn outputs_for(pid: u64) -> Result<([OutputRect; MAX_OUTPUTS], usize), Error> {
    let guard = STATE.lock();
    let state = guard.as_ref().ok_or(Error::NotReady)?;
    if state.holder != Some(pid) {
        return Err(Error::NotHolder);
    }
    let mut outputs = [(0, 0, 0, 0); MAX_OUTPUTS];
    #[cfg(any(
        not(feature = "qemu-test"),
        feature = "stage20-14-test",
        feature = "stage20-14b-test"
    ))]
    if let Some((width, height, heads)) = gpu_geometry(state) {
        let scale = state.scale.max(1);
        let (width, height) = (width / scale, height / scale);
        for (head, output) in outputs.iter_mut().enumerate().take(heads) {
            *output = (head as u32 * width, 0, width, height);
        }
        return Ok((outputs, heads));
    }
    outputs[0] = (
        0,
        0,
        state.surface.width() as u32,
        state.surface.height() as u32,
    );
    Ok((outputs, 1))
}

fn present_framebuffer(state: &State) -> Result<usize, Error> {
    crate::terminal::with_framebuffer(|buffer, info| {
        crate::display::present_scaled(
            &state.surface,
            &state.damage,
            buffer,
            info,
            state.scale as usize,
        )
    })
    .ok_or(Error::NoDisplay)
}

/// Take the compositor lease for `pid`.
///
/// The lease is exclusive: one process at a time may blit onto, read from and
/// present the compositor surface on behalf of userspace. Claiming again as the
/// current holder succeeds. The syscall layer requires `DisplayIo` before
/// calling this; the lease is what makes that authority single-holder.
///
/// A new holder starts at scale 1, whatever the previous holder chose, so
/// every holder begins from the framebuffer's own geometry.
pub fn claim(pid: u64) -> Result<(), Error> {
    let rescale = {
        let mut guard = STATE.lock();
        let state = guard.as_mut().ok_or(Error::NotReady)?;
        match state.holder {
            Some(holder) if holder != pid => return Err(Error::Busy),
            Some(_) => return Ok(()),
            None => {
                state.holder = Some(pid);
                state.scale != 1
            }
        }
    };
    if rescale {
        // The surface is reallocated with STATE released (see `rescale`).
        // Should that fail, the claim is undone rather than leaving the
        // holder with a geometry it did not ask for.
        if let Err(error) = rescale_to(1, Some(pid)) {
            let mut guard = STATE.lock();
            if let Some(state) = guard.as_mut() {
                if state.holder == Some(pid) {
                    state.holder = None;
                }
            }
            return Err(error);
        }
    }
    Ok(())
}

/// Replace the surface with one sized for `scale`, cleared to black and
/// wholly damaged. With `holder`, only while that process holds the lease.
/// Returns the new surface dimensions.
///
/// The new surface is allocated, and the old one freed, with STATE released:
/// a surface is up to 9 MB, and the allocator is not something to hold the
/// compositor lock across. The lease is re-checked after allocation, since
/// the holder can exit in between.
fn rescale_to(scale: u32, holder: Option<u64>) -> Result<(u32, u32), Error> {
    if !(1..=MAX_SCALE).contains(&scale) {
        return Err(Error::InvalidScale);
    }
    let (display_width, display_height) = display_size().ok_or(Error::NoDisplay)?;
    let width = (display_width / scale).clamp(1, MAX_WIDTH);
    let height = (display_height / scale).clamp(1, MAX_HEIGHT);
    // Fallible: up to 9 MB, and momentarily held alongside the surface this
    // replaces (freed only after the swap below). A scale change the
    // allocator cannot currently satisfy must refuse cleanly, not crash the
    // kernel the way the global allocator's own error handler would.
    let mut surface =
        Surface::try_new(width as usize, height as usize).ok_or(Error::OutOfMemory)?;
    let previous = {
        let mut guard = STATE.lock();
        let state = guard.as_mut().ok_or(Error::NotReady)?;
        if holder.is_some() && state.holder != holder {
            return Err(Error::NotHolder);
        }
        #[cfg(any(not(feature = "qemu-test"), feature = "stage20-14-test", feature = "stage20-14b-test"))]
        if state.gpu_in_flight.is_some() {
            return Err(Error::Busy);
        }
        core::mem::swap(&mut state.surface, &mut surface);
        state.scale = scale;
        state.damage.clear();
        let bounds = state.surface.bounds();
        state.damage.add(bounds);
        surface
    };
    drop(previous);
    Ok((width, height))
}

/// Set the display scale for the kernel's own use; userspace goes through
/// [`set_scale_for`].
#[cfg_attr(not(feature = "stage19-14-test"), allow(dead_code))]
pub fn set_scale(scale: u32) -> Result<(u32, u32), Error> {
    rescale_to(scale, None)
}

/// Set the display scale on behalf of the lease holder. The surface becomes
/// the framebuffer's size divided by `scale` (clamped to the maximum), and
/// starts black: the holder redraws at the new geometry.
pub fn set_scale_for(pid: u64, scale: u32) -> Result<(u32, u32), Error> {
    require_holder(pid)?;
    rescale_to(scale, Some(pid))
}

/// Surface width, height and display scale, for the lease holder.
pub fn info_for(pid: u64) -> Result<(u32, u32, u32), Error> {
    let guard = STATE.lock();
    let state = guard.as_ref().ok_or(Error::NotReady)?;
    if state.holder != Some(pid) {
        return Err(Error::NotHolder);
    }
    Ok((
        state.surface.width() as u32,
        state.surface.height() as u32,
        state.scale,
    ))
}

/// Current display scale, or `None` before [`init`].
#[cfg_attr(not(feature = "stage19-14-test"), allow(dead_code))]
pub fn scale() -> Option<u32> {
    STATE.lock().as_ref().map(|state| state.scale)
}

/// Current lease holder, if any.
#[cfg_attr(not(feature = "stage19-4-test"), allow(dead_code))]
pub fn holder() -> Option<u64> {
    STATE.lock().as_ref().and_then(|state| state.holder)
}

/// Whether the compositor currently owns the display.
#[cfg_attr(not(feature = "stage19-4-test"), allow(dead_code))]
pub fn is_presenting() -> bool {
    STATE.lock().as_ref().is_some_and(|state| state.presenting)
}

/// Drop `pid`'s lease, if it holds one, and hand the display back to the
/// terminal. Called from the task-exit path so a crashed holder cannot keep
/// the screen.
pub fn release_owner(pid: u64) {
    let mut guard = STATE.lock();
    let Some(state) = guard.as_mut() else {
        return;
    };
    if state.holder != Some(pid) {
        return;
    }
    #[cfg(any(not(feature = "qemu-test"), feature = "stage20-14-test", feature = "stage20-14b-test"))]
    {
        state.display_epoch = state.display_epoch.wrapping_add(1);
    }
    state.holder = None;
    crate::woven_input::release_focus(pid);
    if state.presenting {
        state.presenting = false;
        crate::terminal::set_display_owned(false);
    }
}

fn require_holder(pid: u64) -> Result<(), Error> {
    let guard = STATE.lock();
    let state = guard.as_ref().ok_or(Error::NotReady)?;
    if state.holder == Some(pid) {
        Ok(())
    } else {
        Err(Error::NotHolder)
    }
}

/// [`blit`] on behalf of a userspace lease holder.
///
/// The holder check is repeated after the snapshot because the lease can be
/// released by the holder's exit between the two; a blit for a process that
/// no longer holds the lease is refused rather than landing late.
pub fn blit_for(pid: u64, handle: user_graphics::Handle, x: i32, y: i32) -> Result<Rect, Error> {
    require_holder(pid)?;
    let snapshot = user_graphics::snapshot(handle).map_err(|_| Error::InvalidClient)?;
    let mut guard = STATE.lock();
    let state = guard.as_mut().ok_or(Error::NotReady)?;
    if state.holder != Some(pid) {
        return Err(Error::NotHolder);
    }
    let touched = state.surface.blit(&snapshot, x, y);
    state.damage.add(touched);
    Ok(touched)
}

/// Blit another process's surface that its owner has shared with the lease
/// holder `pid`. This is what lets a separate compositor process draw its
/// clients' windows: the client grants, the holder composites.
pub fn blit_shared_for(
    pid: u64,
    handle: user_graphics::Handle,
    x: i32,
    y: i32,
) -> Result<Rect, Error> {
    require_holder(pid)?;
    let snapshot = user_graphics::snapshot_shared(handle, pid).map_err(|_| Error::InvalidClient)?;
    let mut guard = STATE.lock();
    let state = guard.as_mut().ok_or(Error::NotReady)?;
    if state.holder != Some(pid) {
        return Err(Error::NotHolder);
    }
    let touched = state.surface.blit(&snapshot, x, y);
    state.damage.add(touched);
    Ok(touched)
}

/// Copy only `region` (in surface coordinates) of a surface to `(x, y)` on
/// behalf of the lease holder `pid`: one of its own surfaces, or with
/// `shared`, a surface shared with it. This is the exposed-region redraw
/// primitive: a window manager repaints a damaged rectangle by copying just
/// the part of each window inside it, bottom to top, so nothing stacked above
/// is overdrawn outside the rectangle.
pub fn blit_region_for(
    pid: u64,
    handle: user_graphics::Handle,
    region: Rect,
    x: i32,
    y: i32,
    shared: bool,
) -> Result<Rect, Error> {
    require_holder(pid)?;
    // Only the region is copied out of the registry, however large the
    // surface; its clipped origin shifts the destination to match.
    let (clipped, part) = user_graphics::snapshot_region(handle, region, shared.then_some(pid))
        .map_err(|_| Error::InvalidClient)?;
    let mut guard = STATE.lock();
    let state = guard.as_mut().ok_or(Error::NotReady)?;
    if state.holder != Some(pid) {
        return Err(Error::NotHolder);
    }
    let touched = state.surface.blit(
        &part,
        x.saturating_add(clipped.x - region.x),
        y.saturating_add(clipped.y - region.y),
    );
    state.damage.add(touched);
    Ok(touched)
}

/// [`blit_region_for`] on one of the holder's own surfaces, skipping pixels
/// equal to [`TRANSPARENT_KEY`](crate::display::TRANSPARENT_KEY). A window
/// manager draws text, borders and the pointer over what is already composed
/// this way, without reading the screen back.
pub fn blit_region_keyed_for(
    pid: u64,
    handle: user_graphics::Handle,
    region: Rect,
    x: i32,
    y: i32,
) -> Result<Rect, Error> {
    require_holder(pid)?;
    let (clipped, part) =
        user_graphics::snapshot_region(handle, region, None).map_err(|_| Error::InvalidClient)?;
    let mut guard = STATE.lock();
    let state = guard.as_mut().ok_or(Error::NotReady)?;
    if state.holder != Some(pid) {
        return Err(Error::NotHolder);
    }
    let bounds = part.bounds();
    let touched = state.surface.blit_region_keyed(
        &part,
        bounds,
        x.saturating_add(clipped.x - region.x),
        y.saturating_add(clipped.y - region.y),
        crate::display::TRANSPARENT_KEY,
    );
    state.damage.add(touched);
    Ok(touched)
}

/// [`blit_region_for`] with uniform `opacity`: only `region` of the surface is
/// blended. A window manager draws shadows and translucent layers with it,
/// clipped to the rectangle it is recomposing.
#[allow(clippy::too_many_arguments)]
pub fn blend_region_for(
    pid: u64,
    handle: user_graphics::Handle,
    region: Rect,
    x: i32,
    y: i32,
    opacity: u8,
    shared: bool,
) -> Result<Rect, Error> {
    require_holder(pid)?;
    let (clipped, part) = user_graphics::snapshot_region(handle, region, shared.then_some(pid))
        .map_err(|_| Error::InvalidClient)?;
    let mut guard = STATE.lock();
    let state = guard.as_mut().ok_or(Error::NotReady)?;
    if state.holder != Some(pid) {
        return Err(Error::NotHolder);
    }
    let touched = state.surface.blend(
        &part,
        x.saturating_add(clipped.x - region.x),
        y.saturating_add(clipped.y - region.y),
        opacity,
    );
    state.damage.add(touched);
    Ok(touched)
}

/// [`blit_for`] with uniform `opacity`, for translucent windows and shadows
/// drawn from the holder's own surfaces.
pub fn blend_for(
    pid: u64,
    handle: user_graphics::Handle,
    x: i32,
    y: i32,
    opacity: u8,
) -> Result<Rect, Error> {
    require_holder(pid)?;
    let snapshot = user_graphics::snapshot(handle).map_err(|_| Error::InvalidClient)?;
    let mut guard = STATE.lock();
    let state = guard.as_mut().ok_or(Error::NotReady)?;
    if state.holder != Some(pid) {
        return Err(Error::NotHolder);
    }
    let touched = state.surface.blend(&snapshot, x, y, opacity);
    state.damage.add(touched);
    Ok(touched)
}

/// [`blit_shared_for`] with uniform `opacity`: a client's window drawn
/// translucently by the compositor process.
pub fn blend_shared_for(
    pid: u64,
    handle: user_graphics::Handle,
    x: i32,
    y: i32,
    opacity: u8,
) -> Result<Rect, Error> {
    require_holder(pid)?;
    let snapshot = user_graphics::snapshot_shared(handle, pid).map_err(|_| Error::InvalidClient)?;
    let mut guard = STATE.lock();
    let state = guard.as_mut().ok_or(Error::NotReady)?;
    if state.holder != Some(pid) {
        return Err(Error::NotHolder);
    }
    let touched = state.surface.blend(&snapshot, x, y, opacity);
    state.damage.add(touched);
    Ok(touched)
}

/// Composite only what changed: take the pending damage of a surface shared
/// with the lease holder `pid` and blit just that region, at its position
/// within a window placed at `(x, y)`. Returns the source region, or `None`
/// when nothing was pending.
pub fn blit_damage_for(
    pid: u64,
    handle: user_graphics::Handle,
    x: i32,
    y: i32,
) -> Result<Option<Rect>, Error> {
    require_holder(pid)?;
    let Some((region, copy)) =
        user_graphics::take_damage_shared(handle, pid).map_err(|_| Error::InvalidClient)?
    else {
        return Ok(None);
    };
    let mut guard = STATE.lock();
    let state = guard.as_mut().ok_or(Error::NotReady)?;
    if state.holder != Some(pid) {
        return Err(Error::NotHolder);
    }
    let touched = state.surface.blit(
        &copy,
        x.saturating_add(region.x),
        y.saturating_add(region.y),
    );
    state.damage.add(touched);
    Ok(Some(region))
}

/// [`pixel`] on behalf of a userspace lease holder. Reading the screen exposes
/// every client's pixels, so it carries the same authority as drawing on it.
pub fn pixel_for(pid: u64, x: i32, y: i32) -> Result<u32, Error> {
    let guard = STATE.lock();
    let state = guard.as_ref().ok_or(Error::NotReady)?;
    if state.holder != Some(pid) {
        return Err(Error::NotHolder);
    }
    state.surface.pixel(x, y).ok_or(Error::OutOfRange)
}

#[cfg(any(not(feature = "qemu-test"), feature = "stage20-14-test", feature = "stage20-14b-test"))]
fn queue_desktop_gpu(
    state: &mut State,
    holder: u64,
) -> Option<(crate::task::TaskId, u64)> {
    let waiter = crate::task::current_task_id_if_running().filter(|task| task.as_u64() != 0)?;
    state.gpu.as_ref()?;
    if state.damage.is_empty() {
        return None;
    }
    let worker = match state.gpu_worker {
        Some(worker) => worker,
        None => {
            let worker = crate::task::spawn("desktop-gpu", desktop_gpu_worker).ok()?;
            state.gpu_worker = Some(worker);
            worker
        }
    };
    let outputs = state.gpu.as_mut()?;
    let damage = stage_gpu_damage(outputs, &state.surface, &state.damage, state.scale).ok()?;
    let outputs = state.gpu.take()?;
    state.damage.clear();
    state.last_submit_tick = ticks();
    state.gpu_ticket = state.gpu_ticket.wrapping_add(1);
    let ticket = state.gpu_ticket;
    // The worker exclusively owns the GPU and its DMA backing until
    // completion. Keep geometry available to concurrent desktop queries.
    state.gpu_in_flight = Some((outputs.width, outputs.height, outputs.heads));
    state.gpu_job = Some(GpuPresentJob {
        outputs,
        damage,
        ticket,
        epoch: state.display_epoch,
        holder,
        waiter,
    });
    Some((worker, ticket))
}

#[cfg(any(not(feature = "qemu-test"), feature = "stage20-14-test", feature = "stage20-14b-test"))]
fn wait_desktop_gpu(ticket: u64) -> Result<usize, Error> {
    loop {
        {
            let guard = STATE.lock();
            let state = guard.as_ref().ok_or(Error::NotReady)?;
            if let Some((finished, result)) = state.gpu_completion {
                if finished == ticket {
                    return result;
                }
            }
            if state.gpu_ticket != ticket {
                // A concurrent caller has already advanced presentation.
                return Ok(0);
            }
        }
        crate::task::wait_for_event();
    }
}

#[cfg(any(not(feature = "qemu-test"), feature = "stage20-14-test", feature = "stage20-14b-test"))]
fn desktop_gpu_worker() -> ! {
    loop {
        // Only the job handoff takes STATE. The queue's event wait and PCI
        // register accesses are outside the compositor's preemption lock.
        let pending = STATE.lock().as_mut().and_then(|state| state.gpu_job.take());
        let Some(mut job) = pending else {
            crate::task::wait_for_event();
            continue;
        };
        let owns_display = |state: &State| {
            state.presenting && !state.console
                && state.holder == Some(job.holder) && state.display_epoch == job.epoch
        };
        let (result, irq) = if job.outputs.gpu.is_present() {
            let irq = job.outputs.gpu.prepare_presentation_irq();
            let result = flush_gpu_damage(&mut job.outputs, &job.damage, || {
                STATE.lock().as_ref().is_some_and(owns_display)
            });
            (result, irq)
        } else {
            (Err(Error::NoDisplay), false)
        };
        let presented = {
            let mut guard = STATE.lock();
            let state = guard.as_mut().expect("compositor owns the GPU worker");
            state.gpu = Some(job.outputs);
            state.gpu_in_flight = None;
            let result = if !owns_display(state) {
                state.damage.add(state.surface.bounds());
                Ok(0)
            } else if let Ok(written) = result {
                state.presentation_path = 1;
                state.last_complete_tick = ticks();
                state.last_present_tick = state.last_complete_tick;
                state.last_damage_pixels = written as u64;
                if written != 0 {
                    state.frame_count = state.frame_count.saturating_add(1);
                }
                Ok(written)
            } else {
                state.damage.add(state.surface.bounds());
                result
            };
            state.gpu_completion = Some((job.ticket, result));
            irq && result.is_ok_and(|pixels| pixels != 0)
        };
        #[cfg(feature = "stage20-14b-test")]
        {
            static IRQ_FRAME_REPORTED: core::sync::atomic::AtomicBool =
                core::sync::atomic::AtomicBool::new(false);
            if presented && !IRQ_FRAME_REPORTED.swap(true, Ordering::AcqRel) {
                crate::serial::write_line(format_args!("[S20.14B] desktop MSI-X frame presented"));
            }
        }
        #[cfg(not(feature = "stage20-14b-test"))]
        let _ = presented;
        let _ = crate::task::signal_event(job.waiter);
    }
}

/// Present on behalf of the lease holder, taking the display from the terminal
/// on first use. Returns the number of pixels written.
pub fn present_for(pid: u64) -> Result<usize, Error> {
    {
        let guard = STATE.lock();
        let state = guard.as_ref().ok_or(Error::NotReady)?;
        if state.holder != Some(pid) {
            return Err(Error::NotHolder);
        }
        if state.console {
            return Ok(0);
        }
    }
    let _ = poll_gpu_hotplug();
    #[cfg_attr(not(any(not(feature = "qemu-test"), feature = "stage20-14-test", feature = "stage20-14b-test")), allow(unused_labels))]
    let (written, took_display) = 'present: {
        let mut guard = STATE.lock();
        let state = guard.as_mut().ok_or(Error::NotReady)?;
        if state.holder != Some(pid) {
            return Err(Error::NotHolder);
        }
        // The console has the display: draw nothing, keep the damage.
        if state.console {
            return Ok(0);
        }
        let took_display = !state.presenting;
        if took_display {
            if !crate::terminal::set_display_owned(true) && !has_gpu(state) {
                return Err(Error::NoDisplay);
            }
            state.presenting = true;
            let bounds = state.surface.bounds();
            state.damage.add(bounds);
            // The user is now looking at the holder's screen, so keystrokes
            // are meant for it rather than for the hidden terminal.
            crate::woven_input::set_focus(Some(pid));
        }
        #[cfg(any(not(feature = "qemu-test"), feature = "stage20-14-test", feature = "stage20-14b-test"))]
        if state.gpu_in_flight.is_some() {
            return Ok(0);
        }

        #[cfg(any(not(feature = "qemu-test"), feature = "stage20-14-test", feature = "stage20-14b-test"))]
        let queued = queue_desktop_gpu(state, pid);
        #[cfg(any(not(feature = "qemu-test"), feature = "stage20-14-test", feature = "stage20-14b-test"))]
        if let Some((worker, ticket)) = queued {
            drop(guard);
            let _ = crate::task::signal_event(worker);
            match wait_desktop_gpu(ticket) {
                Ok(written) => break 'present (written, took_display),
                Err(Error::NoDisplay) => {
                    let mut guard = STATE.lock();
                    let state = guard.as_mut().ok_or(Error::NotReady)?;
                    if state.gpu_ticket != ticket
                        || state.holder != Some(pid)
                        || !state.presenting
                        || state.console
                    {
                        return Ok(0);
                    }
                    let written = present_state(state)?;
                    if written != 0 {
                        state.last_present_tick = ticks();
                    }
                    state.damage.clear();
                    break 'present (written, took_display);
                }
                Err(error) => return Err(error),
            }
        }
        let written = present_state(state)?;
        if written != 0 {
            state.last_present_tick = ticks();
        }
        state.damage.clear();
        (written, took_display)
    };
    // Serial output can poll a UART. Keep it outside the compositor lock so
    // first-frame evidence cannot extend the display ownership critical
    // section or block another CPU's graphics operation.
    if took_display {
        crate::serial::write_line(format_args!(
            "[PHASE D] display handoff owner=desktop pid={} first_frame_pixels={} tick={}",
            pid,
            written,
            crate::timer::ticks()
        ));
    }
    Ok(written)
}

/// Show the diagnostic console instead of the holder's frames, or return
/// to them (Stage 20.15). Returning damages the whole surface, so the
/// holder's next present takes the display back with a complete frame.
pub fn set_console(active: bool) {
    let mut guard = STATE.lock();
    let Some(state) = guard.as_mut() else { return };
    #[cfg(any(not(feature = "qemu-test"), feature = "stage20-14-test", feature = "stage20-14b-test"))]
    {
        state.display_epoch = state.display_epoch.wrapping_add(1);
    }
    state.console = active;
    if active {
        if state.presenting {
            state.presenting = false;
            crate::terminal::set_display_owned(false);
        }
    } else {
        let bounds = state.surface.bounds();
        state.damage.add(bounds);
    }
}

/// Read one pixel from the compositor surface.
///
/// Kernel-side read with no lease check; userspace goes through [`pixel_for`].
#[cfg_attr(
    not(any(
        feature = "stage19-1-test",
        feature = "stage19-2-test",
        feature = "stage19-3-test"
    )),
    allow(dead_code)
)]
pub fn pixel(x: i32, y: i32) -> Result<u32, Error> {
    let guard = STATE.lock();
    let state = guard.as_ref().ok_or(Error::NotReady)?;
    state.surface.pixel(x, y).ok_or(Error::OutOfRange)
}

/// Dimensions of the compositor surface, or `None` before [`init`].
///
/// Currently used only by the Stage 19.1 self-test; a userspace compositor
/// will reach the same values through its own idempotent `init` call once that
/// process exists.
#[cfg_attr(
    not(any(
        feature = "stage19-1-test",
        feature = "stage19-3-test",
        feature = "stage19-10-test",
        feature = "stage19-14-test"
    )),
    allow(dead_code)
)]
pub fn dimensions() -> Option<(u32, u32)> {
    let guard = STATE.lock();
    guard
        .as_ref()
        .map(|state| (state.surface.width() as u32, state.surface.height() as u32))
}

/// Reset the compositor state. Intended for tests only.
///
/// Dropping and re-initialising is the only way to shrink the surface or clear
/// damage between acceptance runs; a production kernel would never call this.
#[cfg_attr(
    not(any(feature = "stage19-1-test", feature = "stage19-3-test")),
    allow(dead_code)
)]
pub fn reset() {
    // Dropping the state also drops any lease; the display goes back to the
    // terminal below if the compositor held it.
    let mut guard = STATE.lock();
    if let Some(holder) = guard.as_ref().and_then(|state| state.holder) {
        crate::woven_input::release_focus(holder);
    }
    if guard.as_ref().is_some_and(|state| state.presenting) {
        crate::terminal::set_display_owned(false);
    }
    #[cfg(any(
        not(feature = "qemu-test"),
        feature = "stage20-14-test",
        feature = "stage20-14b-test"
    ))]
    if let Some(state) = guard.as_mut() {
        detach_gpu(state);
    }
    *guard = None;
}

#[cfg(feature = "stage19-1-test")]
pub fn structural_self_test() -> bool {
    use crate::display::rgb;

    reset();

    // Operations before init must refuse rather than silently create state.
    let fake = user_graphics::Handle::from_u64(0);
    if blit(fake, 0, 0) != Err(Error::NotReady) || pixel(0, 0) != Err(Error::NotReady) {
        return false;
    }

    init(DEFAULT_WIDTH, DEFAULT_HEIGHT);
    // A second init is a no-op; dimensions do not shift under the caller.
    init(100, 100);
    if dimensions() != Some((DEFAULT_WIDTH, DEFAULT_HEIGHT)) {
        return false;
    }

    // After init the compositor reads as its background fill (0), not as the
    // zeroed heap it just allocated.
    if pixel(0, 0) != Ok(0) || pixel(100, 100) != Ok(0) {
        return false;
    }
    if pixel(DEFAULT_WIDTH as i32, 0) != Err(Error::OutOfRange)
        || pixel(-1, 0) != Err(Error::OutOfRange)
    {
        return false;
    }

    // A real client surface, filled and blitted onto the compositor.
    let owner = 42u64;
    let Ok(client) = user_graphics::create(owner, 32, 16) else {
        return false;
    };
    if user_graphics::fill_rect(client, Rect::new(0, 0, 32, 16), rgb(10, 20, 30)).is_err() {
        return false;
    }
    let touched = match blit(client, 100, 50) {
        Ok(rect) => rect,
        Err(_) => return false,
    };
    if touched != Rect::new(100, 50, 32, 16) {
        return false;
    }
    // The compositor must carry the colour the client wrote, exactly, at the
    // right offset.
    if pixel(100, 50) != Ok(rgb(10, 20, 30))
        || pixel(131, 65) != Ok(rgb(10, 20, 30))
        || pixel(99, 50) != Ok(0)
        || pixel(132, 65) != Ok(0)
    {
        return false;
    }

    // Blit clipped by the compositor's edges: the reported touched region is
    // the on-screen part only.
    let touched = match blit(client, DEFAULT_WIDTH as i32 - 10, DEFAULT_HEIGHT as i32 - 5) {
        Ok(rect) => rect,
        Err(_) => return false,
    };
    if touched.width != 10 || touched.height != 5 {
        return false;
    }

    // A handle that does not belong to any client is refused with
    // InvalidClient rather than being treated as a wildcard.
    if blit(fake, 0, 0) != Err(Error::InvalidClient) {
        return false;
    }

    // After the owning process goes away, the client's handle is stale and
    // another blit must be refused rather than drawing from a reused slot.
    user_graphics::release_owner(owner);
    if blit(client, 0, 0) != Err(Error::InvalidClient) {
        return false;
    }

    reset();
    true
}

#[cfg(feature = "stage19-3-test")]
pub fn presentation_self_test() -> bool {
    use crate::display::rgb;
    use bootloader_api::info::PixelFormat;

    fn step(name: &str, ok: bool) -> bool {
        crate::serial::write_line(format_args!(
            "[S19.3] {} {}",
            name,
            if ok { "PASS" } else { "FAIL" }
        ));
        ok
    }

    /// Read a framebuffer pixel back as 0x00RRGGBB, independently of the
    /// compositor's own state.
    fn screen_pixel(x: usize, y: usize) -> Option<u32> {
        crate::terminal::with_framebuffer(|buffer, info| {
            if x >= info.width || y >= info.height || info.bytes_per_pixel < 3 {
                return None;
            }
            let offset = (y * info.stride + x) * info.bytes_per_pixel;
            let bytes = buffer.get(offset..offset + 3)?;
            match info.pixel_format {
                PixelFormat::Rgb => Some(rgb(bytes[0], bytes[1], bytes[2])),
                PixelFormat::Bgr => Some(rgb(bytes[2], bytes[1], bytes[0])),
                _ => None,
            }
        })
        .flatten()
    }

    /// FNV-1a over the whole framebuffer, to detect any write at all.
    fn screen_checksum() -> Option<u64> {
        crate::terminal::with_framebuffer(|buffer, _| {
            buffer.iter().fold(0xcbf2_9ce4_8422_2325u64, |hash, byte| {
                (hash ^ u64::from(*byte)).wrapping_mul(0x0000_0100_0000_01b3)
            })
        })
    }

    // This sequence asserts exact damage counts from consecutive presents.
    // Frame pacing would legitimately return Ok(0) for the second present, so
    // disable it for the deterministic sequence and restore it on every exit.
    struct PacingGuard(u32);
    impl Drop for PacingGuard {
        fn drop(&mut self) {
            set_swap_interval(self.0);
        }
    }
    let previous_swap_interval = swap_interval();
    reset();
    init(DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let _pacing_guard = PacingGuard(previous_swap_interval);
    set_swap_interval(0);

    let Some((screen_width, screen_height)) =
        crate::terminal::with_framebuffer(|_, info| (info.width, info.height))
    else {
        return step("framebuffer available", false);
    };
    crate::serial::write_line(format_args!(
        "[S19.3] framebuffer {}x{}",
        screen_width, screen_height
    ));
    let visible =
        screen_width.min(DEFAULT_WIDTH as usize) * screen_height.min(DEFAULT_HEIGHT as usize);

    if !step(
        "present refused before taking the display",
        present() == Err(Error::NotPresenting),
    ) {
        return false;
    }
    if !step(
        "display taken from the terminal",
        activate_display().is_ok(),
    ) {
        return false;
    }
    // Taking the display repaints everything the compositor covers. The
    // terminal's background is not black, so reading black proves the
    // compositor wrote it.
    if !step(
        "takeover repaints the visible surface",
        present() == Ok(visible),
    ) || !step(
        "framebuffer shows the compositor background",
        screen_pixel(10, 10) == Some(0),
    ) {
        return false;
    }
    if !step("damage cleared after present", present() == Ok(0)) {
        return false;
    }

    let owner = 77u64;
    let color = rgb(200, 100, 50);
    let Ok(client) = user_graphics::create(owner, 32, 16) else {
        return step("client surface created", false);
    };
    let drawn = user_graphics::fill_rect(client, Rect::new(0, 0, 32, 16), color).is_ok()
        && blit(client, 100, 50) == Ok(Rect::new(100, 50, 32, 16));
    if !step("client blitted", drawn) {
        return false;
    }
    if !step(
        "only the damaged region is presented",
        present() == Ok(32 * 16),
    ) {
        return false;
    }
    let on_screen = screen_pixel(100, 50) == Some(color)
        && screen_pixel(131, 65) == Some(color)
        && screen_pixel(99, 50) == Some(0)
        && screen_pixel(132, 65) == Some(0);
    if !step("framebuffer carries the client at its offset", on_screen) {
        return false;
    }

    // While the compositor owns the display, terminal output must not reach
    // the framebuffer.
    let before = screen_checksum();
    crate::terminal::write_bytes(b"terminal text while compositing\n");
    if !step(
        "terminal suppressed while compositing",
        before.is_some() && screen_checksum() == before,
    ) {
        return false;
    }

    deactivate_display();
    if !step(
        "present refused after returning the display",
        present() == Err(Error::NotPresenting),
    ) {
        return false;
    }
    let before = screen_checksum();
    crate::terminal::write_bytes(b"XXXX");
    if !step(
        "terminal draws again after release",
        before.is_some() && screen_checksum() != before,
    ) {
        return false;
    }

    user_graphics::release_owner(owner);
    reset();
    set_swap_interval(previous_swap_interval);
    true
}

/// Kernel-level checks of the lease rules. The Stage 19.4 gate pairs this with
/// a userspace probe that exercises the same rules through the syscalls.
#[cfg(feature = "stage19-4-test")]
pub fn lease_self_test() -> bool {
    use crate::display::rgb;

    let (first, second) = (1001u64, 1002u64);
    if holder().is_some() {
        return false;
    }
    if claim(first).is_err() || claim(first).is_err() || holder() != Some(first) {
        return false;
    }
    if claim(second) != Err(Error::Busy) {
        return false;
    }
    let Ok(client) = user_graphics::create(second, 4, 4) else {
        return false;
    };
    let _ = user_graphics::fill_rect(client, Rect::new(0, 0, 4, 4), rgb(1, 2, 3));
    if blit_for(second, client, 0, 0) != Err(Error::NotHolder)
        || pixel_for(second, 0, 0) != Err(Error::NotHolder)
        || present_for(second) != Err(Error::NotHolder)
    {
        return false;
    }
    // A process that is not the holder releasing has no effect.
    release_owner(second);
    if holder() != Some(first) {
        return false;
    }
    release_owner(first);
    if holder().is_some() || claim(second).is_err() || pixel_for(second, 0, 0).is_err() {
        return false;
    }
    release_owner(second);
    user_graphics::release_owner(second);
    holder().is_none()
}

/// Stage 19.10: the boot compositor follows the framebuffer, and with every
/// writer behind the terminal lock, taking the display silences the boot
/// console as well as the userspace terminal.
#[cfg(feature = "stage19-10-test")]
pub fn geometry_self_test(console: &mut crate::console::Console) -> bool {
    fn step(name: &str, ok: bool) -> bool {
        crate::serial::write_line(format_args!(
            "[S19.10] {} {}",
            name,
            if ok { "PASS" } else { "FAIL" }
        ));
        ok
    }
    fn screen_checksum() -> Option<u64> {
        crate::terminal::with_framebuffer(|buffer, _| {
            buffer.iter().fold(0xcbf2_9ce4_8422_2325u64, |hash, byte| {
                (hash ^ u64::from(*byte)).wrapping_mul(0x0000_0100_0000_01b3)
            })
        })
    }
    fn screen_pixel(x: usize, y: usize) -> Option<[u8; 3]> {
        crate::terminal::with_framebuffer(|buffer, info| {
            let offset = (y * info.stride + x) * info.bytes_per_pixel;
            buffer
                .get(offset..offset + 3)
                .map(|bytes| [bytes[0], bytes[1], bytes[2]])
        })
        .flatten()
    }

    let Some(info) = crate::terminal::framebuffer_info() else {
        return step("framebuffer available", false);
    };
    let expected = (
        (info.width as u32).min(MAX_WIDTH),
        (info.height as u32).min(MAX_HEIGHT),
    );
    crate::serial::write_line(format_args!(
        "[S19.10] framebuffer {}x{}, compositor {:?}",
        info.width,
        info.height,
        dimensions()
    ));
    if !step(
        "boot compositor matches the framebuffer",
        dimensions() == Some(expected),
    ) {
        return false;
    }

    // Taking the display repaints the whole screen, corner to corner, rather
    // than a fixed 640x480 window in its top-left.
    if !step("display taken", activate_display().is_ok()) {
        return false;
    }
    let covered = (expected.0 as usize) * (expected.1 as usize);
    if !step(
        "takeover repaints the whole framebuffer",
        present() == Ok(covered),
    ) || !step(
        "far corner shows the compositor background",
        screen_pixel(expected.0 as usize - 1, expected.1 as usize - 1) == Some([0, 0, 0]),
    ) {
        deactivate_display();
        return false;
    }

    // The boot console now draws through the terminal lock, so while the
    // compositor owns the display its output is suppressed too.
    let before = screen_checksum();
    console.println("boot console text while compositing");
    let silent = before.is_some() && screen_checksum() == before;
    if !step("boot console suppressed while compositing", silent) {
        deactivate_display();
        return false;
    }
    deactivate_display();
    let before = screen_checksum();
    console.println("boot console text after release");
    step(
        "boot console draws again after release",
        before.is_some() && screen_checksum() != before,
    )
}
