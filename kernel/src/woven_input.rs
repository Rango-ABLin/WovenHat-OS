// Keyboard, pointer, scroll, touch, pen and game-controller events are
// production (Stage 13.16); the device-kind table belongs to the Stage 13.7
// probe.
use core::sync::atomic::{AtomicBool, AtomicU64, Ordering};

use crate::irq_lock::IrqMutex as Mutex;

const INPUT_QUEUE_CAPACITY: usize = 128;

/// Sticky latch: once an absolute pointing device (a USB tablet, typically)
/// has reported a position, relative `PointerMove` events are dropped at
/// `publish`. A relative PS/2 mouse and an absolute USB tablet both exist as
/// independent, uncoordinated event sources for the same physical host
/// mouse movement when both are attached (QEMU's `usb-tablet` does not
/// disable the emulated PS/2 mouse), so without this, every host movement
/// produces both a relative delta and an absolute report, interleaved in
/// publish order, and the cursor visibly jitters/jumps between the two
/// positions. The absolute device wins once seen, matching the documented
/// intent of attaching it ("aligns host and guest pointer positions", see
/// `RUN-DESKTOP.ps1`) -- it is the one device whose position cannot drift
/// from the host's.
static ABSOLUTE_POINTER_ACTIVE: AtomicBool = AtomicBool::new(false);
/// Bounded diagnostics for mixed-source input: absolute reports observed,
/// relative reports swallowed by the latch, and explicit latch retirements.
static ABSOLUTE_REPORTS: AtomicU64 = AtomicU64::new(0);
static RELATIVE_SWALLOWED: AtomicU64 = AtomicU64::new(0);
#[cfg_attr(
    not(feature = "stage13-16-test"),
    allow(dead_code, reason = "diagnostics read by the stage13-16 self-test")
)]
static LATCH_RETIREMENTS: AtomicU64 = AtomicU64::new(0);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PointerSourceTelemetry {
    pub absolute_reports: u64,
    pub relative_swallowed: u64,
    pub latch_active: bool,
    pub latch_retirements: u64,
}

#[cfg_attr(
    not(feature = "stage13-16-test"),
    allow(dead_code, reason = "diagnostics read by the stage13-16 self-test")
)]
pub fn pointer_source_telemetry() -> PointerSourceTelemetry {
    PointerSourceTelemetry {
        absolute_reports: ABSOLUTE_REPORTS.load(Ordering::Acquire),
        relative_swallowed: RELATIVE_SWALLOWED.load(Ordering::Acquire),
        latch_active: ABSOLUTE_POINTER_ACTIVE.load(Ordering::Acquire),
        latch_retirements: LATCH_RETIREMENTS.load(Ordering::Acquire),
    }
}

/// Retire the absolute-source latch. A device-detach path must call this so a
/// removed tablet cannot keep swallowing a still-attached relative mouse.
#[cfg_attr(
    not(any(feature = "stage13-12-test", feature = "stage13-16-test")),
    allow(dead_code, reason = "used by USB detach and the stage13-16 self-test")
)]
pub fn retire_absolute_pointer_source() -> bool {
    let was_active = ABSOLUTE_POINTER_ACTIVE.swap(false, Ordering::AcqRel);
    if was_active {
        LATCH_RETIREMENTS.fetch_add(1, Ordering::Relaxed);
    }
    was_active
}

#[cfg(feature = "stage13-7-test")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DeviceKind {
    Keyboard,
    Mouse,
    Touchpad,
    Touchscreen,
    Pen,
    GameController,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    Char(char),
    Enter,
    Backspace,
    Tab,
    /// Shell-owned semantic shortcut produced by Alt+Tab.
    WindowNext,
    /// Shell-owned semantic shortcut produced by Shift+Alt+Tab.
    WindowPrevious,
    Escape,
    F1,
    F2,
    F3,
    F4,
    F5,
    F6,
    F7,
    F8,
    F9,
    F10,
    F11,
    /// Switches between the desktop and the diagnostic console; handled by
    /// the kernel and never delivered (Stage 20.15).
    F12,
    /// Super/Windows key.
    Super,
    /// Arrow keys.
    ArrowUp,
    ArrowDown,
    ArrowLeft,
    ArrowRight,
    Home,
    End,
    PageUp,
    PageDown,
    Delete,
    Insert,
    /// Numpad keys.
    Numpad0,
    Numpad1,
    Numpad2,
    Numpad3,
    Numpad4,
    Numpad5,
    Numpad6,
    Numpad7,
    Numpad8,
    Numpad9,
    NumpadEnter,
    NumpadAdd,
    NumpadSubtract,
    NumpadMultiply,
    NumpadDivide,
    NumpadDecimal,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    Key(Key),
    /// Relative pointer motion in screen orientation (Y grows downwards).
    PointerMove {
        dx: i16,
        dy: i16,
    },
    /// Button 0 is left, 1 right, 2 middle.
    PointerButton {
        button: u8,
        pressed: bool,
    },
    /// An absolute pointer position (tablets), each axis 0..=32767 across
    /// the device's range.
    PointerAbsolute {
        x: u16,
        y: u16,
    },
    /// Wheel motion; positive is away from the user.
    Scroll {
        vertical: i16,
    },
    /// A touch contact, positions 0..=32767; `active` false is its lift.
    Touch {
        contact: u8,
        x: u16,
        y: u16,
        active: bool,
    },
    /// Pen position 0..=32767 and pressure 0..=1023.
    Pen {
        x: u16,
        y: u16,
        pressure: u16,
        touching: bool,
    },
    /// A game-controller button (its number, value 0 or 1), axis
    /// (0x100 + axis, value -32768..=32767) or hat (0x200, position or -1).
    GameController {
        control: u16,
        value: i16,
    },
}

#[derive(Clone, Copy)]
struct Queue {
    events: [Option<Event>; INPUT_QUEUE_CAPACITY],
    read: usize,
    write: usize,
    count: usize,
    dropped: u64,
}

impl Queue {
    const fn new() -> Self {
        Self {
            events: [None; INPUT_QUEUE_CAPACITY],
            read: 0,
            write: 0,
            count: 0,
            dropped: 0,
        }
    }

    fn push(&mut self, event: Event) -> bool {
        // Pointer motion is a lossy stream: when several moves are waiting,
        // retaining their sum is equivalent to delivering them individually
        // and prevents a busy compositor from starving keys and buttons.
        if let Event::PointerMove { dx, dy } = event {
            if self.count != 0 {
                let last = (self.write + INPUT_QUEUE_CAPACITY - 1) % INPUT_QUEUE_CAPACITY;
                if let Some(Event::PointerMove {
                    dx: queued_dx,
                    dy: queued_dy,
                }) = self.events[last].as_mut()
                {
                    *queued_dx = queued_dx.saturating_add(dx);
                    *queued_dy = queued_dy.saturating_add(dy);
                    return true;
                }
            }
        }
        if self.count == INPUT_QUEUE_CAPACITY {
            // Motion must never consume the last available slot for a key or
            // button. Evict the oldest queued motion before rejecting a
            // critical event. The queue is bounded at 128 entries, so this
            // short in-place shift is deterministic and does not allocate.
            if !matches!(event, Event::PointerMove { .. }) {
                if let Some(offset) = (0..self.count).find(|&offset| {
                    let index = (self.read + offset) % INPUT_QUEUE_CAPACITY;
                    matches!(self.events[index], Some(Event::PointerMove { .. }))
                }) {
                    for shift in offset..self.count - 1 {
                        let from = (self.read + shift + 1) % INPUT_QUEUE_CAPACITY;
                        let to = (self.read + shift) % INPUT_QUEUE_CAPACITY;
                        self.events[to] = self.events[from];
                    }
                    let last = (self.write + INPUT_QUEUE_CAPACITY - 1) % INPUT_QUEUE_CAPACITY;
                    self.events[last] = None;
                    self.write = last;
                    self.count -= 1;
                }
            }
        }
        if self.count == INPUT_QUEUE_CAPACITY {
            self.dropped = self.dropped.saturating_add(1);
            return false;
        }
        self.events[self.write] = Some(event);
        self.write = (self.write + 1) % INPUT_QUEUE_CAPACITY;
        self.count += 1;
        true
    }

    fn pop(&mut self) -> Option<Event> {
        if self.count == 0 {
            return None;
        }
        let event = self.events[self.read].take();
        self.read = (self.read + 1) % INPUT_QUEUE_CAPACITY;
        self.count -= 1;
        event
    }
}

static QUEUE: Mutex<Queue> = Mutex::with_rank(Queue::new(), 10);

/// Input focus: while a process holds it, every event goes to its private
/// queue instead of the terminal's. The compositor grants focus to its lease
/// holder when that holder takes the display, and withdraws it on release.
///
/// An IRQ mutex because the keyboard interrupt path publishes through it.
/// Lock order: FOCUS before QUEUE; callers holding the compositor lock or the
/// keyboard decoder lock (both rank 10) may take it.
///
/// One task of the owner may sleep in [`wait_for`]; `waiter` names it so
/// [`publish`] can wake it. Waking happens after FOCUS is released, never
/// under it: the task-exit path reaches FOCUS while holding the scheduler
/// lock, so FOCUS must never be held while taking the scheduler lock.
struct Focus {
    owner: Option<u64>,
    queue: Queue,
    waiter: Option<crate::task::TaskId>,
}

static FOCUS: Mutex<Focus> = Mutex::with_rank(
    Focus {
        owner: None,
        queue: Queue::new(),
        waiter: None,
    },
    10,
);

/// The caller does not hold input focus, or another of the owner's tasks is
/// already waiting.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NotFocused;

pub fn publish(event: Event) -> bool {
    // F12 belongs to the kernel: it switches between the desktop session
    // and the diagnostic console, whoever holds focus.
    if event == Event::Key(Key::F12) {
        crate::session::toggle_console();
        return true;
    }
    if crate::session::console_active() {
        return QUEUE.lock().push(event);
    }
    if let Event::PointerAbsolute { x, y } = event {
        ABSOLUTE_POINTER_ACTIVE.store(true, Ordering::Relaxed);
        let count = ABSOLUTE_REPORTS.fetch_add(1, Ordering::Relaxed) + 1;
        #[cfg(feature = "pointer-mixed-test")]
        crate::serial::write_line(format_args!("[PTR] absolute x={x} y={y} count={count}"));
        #[cfg(not(feature = "pointer-mixed-test"))]
        let _ = (x, y, count);
    } else if let Event::PointerMove { dx, dy } = event {
        if ABSOLUTE_POINTER_ACTIVE.load(Ordering::Relaxed) {
            // Swallowed, not a capacity drop: intentionally discarded so it
            // cannot fight the absolute device's position for the same motion.
            let count = RELATIVE_SWALLOWED.fetch_add(1, Ordering::Relaxed) + 1;
            #[cfg(feature = "pointer-mixed-test")]
            crate::serial::write_line(format_args!(
                "[PTR] relative swallowed dx={dx} dy={dy} count={count}"
            ));
            #[cfg(not(feature = "pointer-mixed-test"))]
            let _ = (dx, dy, count);
            return true;
        }
        #[cfg(feature = "pointer-mixed-test")]
        crate::serial::write_line(format_args!("[PTR] relative delivered dx={dx} dy={dy}"));
        #[cfg(not(feature = "pointer-mixed-test"))]
        let _ = (dx, dy);
    }
    let mut focus = FOCUS.lock();
    if focus.owner.is_some() {
        let pushed = focus.queue.push(event);
        let waiter = focus.waiter.take();
        drop(focus);
        if let Some(waiter) = waiter {
            crate::task::signal_event(waiter);
        }
        return pushed;
    }
    // Held across the terminal push so focus cannot be granted between the
    // check and the push, which would send one event to the wrong reader.
    // The push is bound and FOCUS dropped explicitly: as a tail expression the
    // QUEUE guard would be dropped after `focus`, out of nesting order.
    let pushed = QUEUE.lock().push(event);
    drop(focus);
    pushed
}

#[cfg(feature = "stage13-16-test")]
pub fn pointer_source_self_test() -> bool {
    // The test owns the focus queue for this check: no desktop is running in
    // the isolated input gate.
    let before = pointer_source_telemetry();
    let _ = publish(Event::PointerAbsolute { x: 100, y: 100 });
    let armed = pointer_source_telemetry();
    if !armed.latch_active || armed.absolute_reports <= before.absolute_reports {
        return false;
    }
    let _ = publish(Event::PointerMove { dx: 5, dy: -3 });
    let swallowed = pointer_source_telemetry();
    if swallowed.relative_swallowed <= armed.relative_swallowed {
        return false;
    }
    if !retire_absolute_pointer_source() {
        return false;
    }
    let retired = pointer_source_telemetry();
    if retired.latch_active || retired.latch_retirements <= before.latch_retirements {
        return false;
    }
    // After retirement the relative source must be delivered again.
    let _ = publish(Event::PointerMove { dx: 7, dy: 7 });
    let resumed = pointer_source_telemetry();
    crate::serial::write_line(format_args!(
        "[S13.16P] absolute={} swallowed={} retired={} latch_active={}",
        resumed.absolute_reports,
        resumed.relative_swallowed,
        resumed.latch_retirements,
        resumed.latch_active
    ));
    resumed.relative_swallowed == swallowed.relative_swallowed && !resumed.latch_active
}

/// Grant input focus to `owner`, or return it to the terminal with `None`.
///
/// The focus queue is discarded on every change: events typed for one owner
/// are never delivered to the next, nor leaked to the terminal.
///
/// A registered waiter is forgotten, not woken. Focus is withdrawn only when
/// its owner exits, which tears down every task that could be waiting, and
/// this runs under the scheduler lock on that path, where waking is illegal.
pub fn set_focus(owner: Option<u64>) {
    let mut focus = FOCUS.lock();
    focus.owner = owner;
    focus.queue = Queue::new();
    focus.waiter = None;
}

/// Withdraw focus only if `owner` holds it.
pub fn release_focus(owner: u64) {
    let mut focus = FOCUS.lock();
    if focus.owner == Some(owner) {
        focus.owner = None;
        focus.queue = Queue::new();
        focus.waiter = None;
    }
}

/// Register `task` as `owner`'s focus waiter without sleeping, for a combined
/// wait over several sources. Returns the other task already registered, if
/// any, without replacing it.
pub fn register_waiter(
    owner: u64,
    task: crate::task::TaskId,
) -> Result<Option<crate::task::TaskId>, NotFocused> {
    let mut focus = FOCUS.lock();
    if focus.owner != Some(owner) {
        return Err(NotFocused);
    }
    match focus.waiter {
        Some(other) if other != task => Ok(Some(other)),
        _ => {
            focus.waiter = Some(task);
            Ok(None)
        }
    }
}

/// Drop `task`'s waiter registration if it is the one registered.
pub fn clear_waiter(task: crate::task::TaskId) {
    let mut focus = FOCUS.lock();
    if focus.waiter == Some(task) {
        focus.waiter = None;
    }
}

/// Whether `owner` holds focus and has an event queued.
pub fn pending(owner: u64) -> bool {
    let focus = FOCUS.lock();
    focus.owner == Some(owner) && focus.queue.count != 0
}

/// Block task `task` of process `owner` until an event arrives or the timer
/// reaches `deadline` (`u64::MAX` waits indefinitely). Returns `Ok(None)` on
/// timeout.
///
/// The task registers as the waiter under FOCUS, then sleeps with no lock
/// held. A publish between the two is not lost: `signal_event` latches a
/// pending permit for a task that is not yet blocked, and the sleep consumes
/// it. Wakeups for other reasons simply re-check.
pub fn wait_for(
    owner: u64,
    task: crate::task::TaskId,
    deadline: u64,
) -> Result<Option<Event>, NotFocused> {
    loop {
        let other_waiter = {
            let mut focus = FOCUS.lock();
            if focus.owner != Some(owner) {
                return Err(NotFocused);
            }
            if let Some(event) = focus.queue.pop() {
                if focus.waiter == Some(task) {
                    focus.waiter = None;
                }
                return Ok(Some(event));
            }
            match focus.waiter {
                Some(waiter) if waiter != task => Some(waiter),
                _ => {
                    focus.waiter = Some(task);
                    None
                }
            }
        };
        if let Some(waiter) = other_waiter {
            // Another task of the owner is registered. If it still exists the
            // slot is taken; if it died without unregistering, take over. The
            // liveness check runs with FOCUS released (lock order above).
            if crate::task::task_live(waiter) {
                return Err(NotFocused);
            }
            let mut focus = FOCUS.lock();
            if focus.waiter == Some(waiter) {
                focus.waiter = None;
            }
            continue;
        }
        if deadline != u64::MAX && crate::timer::ticks() >= deadline {
            let mut focus = FOCUS.lock();
            if focus.waiter == Some(task) {
                focus.waiter = None;
            }
            // An event may have landed after the check above.
            return Ok(focus.queue.pop());
        }
        crate::task::wait_for_event_until(deadline);
    }
}

/// Current focus owner.
#[cfg_attr(not(feature = "stage19-5-test"), allow(dead_code))]
pub fn focus() -> Option<u64> {
    (!crate::session::console_active())
        .then(|| FOCUS.lock().owner)
        .flatten()
}

/// Take the next event for `owner`, which must hold focus.
pub fn poll_for(owner: u64) -> Result<Option<Event>, NotFocused> {
    let mut focus = FOCUS.lock();
    if focus.owner != Some(owner) {
        return Err(NotFocused);
    }
    Ok(focus.queue.pop())
}

pub fn publish_key(key: Key) -> bool {
    publish(Event::Key(key))
}

pub fn poll() -> Option<Event> {
    QUEUE.lock().pop()
}

/// Next key for the terminal, skipping pointer and other events, which only a
/// focus holder consumes.
pub fn poll_key() -> Option<Key> {
    loop {
        if let Event::Key(key) = poll()? {
            return Some(key);
        }
    }
}

pub fn read_bytes(buffer: &mut [u8]) -> usize {
    let mut count = 0;
    while count < buffer.len() {
        let Some(key) = poll_key() else { break };
        // Convert special keys to ANSI escape sequences for terminal apps
        let sequence: &[u8] = match key {
            Key::Char(character) if character.is_ascii() => {
                let byte = character as u8;
                // Ctrl+C handling
                let termios = crate::terminal::termios();
                if byte == termios.control_chars[0] {
                    if let Some(group) = crate::terminal::foreground_pid() {
                        let _ = crate::task::kill_process(0u64.wrapping_sub(group), 2);
                    }
                    continue;
                }
                if count < buffer.len() {
                    buffer[count] = byte;
                    count += 1;
                }
                continue;
            }
            Key::Enter => b"\n",
            Key::Backspace => &[8],
            Key::Tab => b"\t",
            Key::ArrowUp => b"\x1b[A",
            Key::ArrowDown => b"\x1b[B",
            Key::ArrowRight => b"\x1b[C",
            Key::ArrowLeft => b"\x1b[D",
            Key::Home => b"\x1b[H",
            Key::End => b"\x1b[F",
            Key::PageUp => b"\x1b[5~",
            Key::PageDown => b"\x1b[6~",
            Key::Delete => b"\x1b[3~",
            Key::Insert => b"\x1b[2~",
            Key::Escape => b"\x1b",
            Key::WindowNext
            | Key::WindowPrevious
            | Key::F1
            | Key::F2
            | Key::F3
            | Key::F4
            | Key::F5
            | Key::F6
            | Key::F7
            | Key::F8
            | Key::F9
            | Key::F10
            | Key::F11
            | Key::F12
            | Key::Super
            | Key::Numpad0
            | Key::Numpad1
            | Key::Numpad2
            | Key::Numpad3
            | Key::Numpad4
            | Key::Numpad5
            | Key::Numpad6
            | Key::Numpad7
            | Key::Numpad8
            | Key::Numpad9
            | Key::NumpadEnter
            | Key::NumpadAdd
            | Key::NumpadSubtract
            | Key::NumpadMultiply
            | Key::NumpadDivide
            | Key::NumpadDecimal
            | Key::Char(_) => continue,
        };
        // Copy the sequence to the buffer
        if count + sequence.len() <= buffer.len() {
            buffer[count..count + sequence.len()].copy_from_slice(sequence);
            count += sequence.len();
        } else {
            break;
        }
    }
    count
}

#[cfg(feature = "stage13-7-test")]
pub fn dropped_events() -> u64 {
    QUEUE.lock().dropped
}

#[cfg(feature = "stage13-7-test")]
pub fn self_test() -> bool {
    let mut local = Queue::new();
    if !local.push(Event::PointerMove { dx: 120, dy: 120 })
        || !local.push(Event::PointerMove { dx: 120, dy: -120 })
        || local.pop() != Some(Event::PointerMove { dx: 240, dy: 0 })
    {
        return false;
    }
    for _ in 0..INPUT_QUEUE_CAPACITY / 2 {
        let _ = local.push(Event::PointerMove { dx: 1, dy: 0 });
        let _ = local.push(Event::Key(Key::Char('x')));
    }
    if !local.push(Event::Key(Key::Char('k'))) || local.pop() != Some(Event::Key(Key::Char('x'))) {
        return false;
    }
    {
        let mut q = QUEUE.lock();
        *q = Queue::new();
    }
    let ok = publish_key(Key::Char('a'))
        && publish(Event::PointerMove { dx: 3, dy: -2 })
        && poll() == Some(Event::Key(Key::Char('a')))
        && poll() == Some(Event::PointerMove { dx: 3, dy: -2 })
        && poll().is_none();
    {
        let mut q = QUEUE.lock();
        *q = Queue::new();
    }
    ok
}

/// Focus routing checks for the Stage 19.5 gate.
#[cfg(feature = "stage19-5-test")]
pub fn focus_self_test() -> bool {
    *QUEUE.lock() = Queue::new();
    set_focus(None);

    // Without focus, events reach the terminal's queue.
    if !publish_key(Key::Char('a')) || poll() != Some(Event::Key(Key::Char('a'))) {
        return false;
    }
    // With focus, they reach only the owner.
    set_focus(Some(55));
    if !publish_key(Key::Char('b'))
        || poll().is_some()
        || poll_for(56) != Err(NotFocused)
        || poll_for(55) != Ok(Some(Event::Key(Key::Char('b'))))
        || poll_for(55) != Ok(None)
    {
        return false;
    }
    // The focus queue is bounded; overflow is refused, not wrapped.
    for _ in 0..INPUT_QUEUE_CAPACITY {
        if !publish_key(Key::Enter) {
            return false;
        }
    }
    if publish_key(Key::Tab) {
        return false;
    }
    // A non-owner releasing has no effect; changing focus discards pending
    // events instead of handing them to the next reader or the terminal.
    release_focus(56);
    if focus() != Some(55) {
        return false;
    }
    release_focus(55);
    if focus().is_some() || poll().is_some() || poll_for(55) != Err(NotFocused) {
        return false;
    }
    *QUEUE.lock() = Queue::new();
    true
}
