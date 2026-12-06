pub use crate::woven_input::Key;
use crate::{irq_lock::IrqMutex as Mutex, woven_input};

use core::{
    arch::asm,
    cell::UnsafeCell,
    sync::atomic::{AtomicUsize, Ordering},
};

pub const IRQ: u8 = 1;

const DATA_PORT: u16 = 0x60;
const STATUS_PORT: u16 = 0x64;
const SCANCODE_QUEUE_CAPACITY: usize = 64;

static SCANCODES: ScancodeQueue = ScancodeQueue::new();
static DECODER: Mutex<Keyboard> = Mutex::with_rank(Keyboard::new(), 10);

struct ScancodeQueue {
    buffer: UnsafeCell<[u8; SCANCODE_QUEUE_CAPACITY]>,
    read_index: AtomicUsize,
    write_index: AtomicUsize,
}

// SAFETY: single-producer (keyboard IRQ) / single-consumer (service) ring. The
// producer writes only the `write_index` slot and publishes it with a Release
// store; the consumer reads only slots below `write_index` (Acquire). The
// atomic indices guarantee producer and consumer never touch the same
// `UnsafeCell` slot concurrently, so sharing it across threads is sound.
unsafe impl Sync for ScancodeQueue {}

impl ScancodeQueue {
    const fn new() -> Self {
        Self {
            buffer: UnsafeCell::new([0; SCANCODE_QUEUE_CAPACITY]),
            read_index: AtomicUsize::new(0),
            write_index: AtomicUsize::new(0),
        }
    }

    fn push(&self, scancode: u8) {
        let write_index = self.write_index.load(Ordering::Relaxed);
        let next_index = (write_index + 1) % SCANCODE_QUEUE_CAPACITY;
        if next_index == self.read_index.load(Ordering::Acquire) {
            return;
        }
        // SAFETY: SPSC ring — the sole producer owns `write_index`, which is not
        // yet published, so the consumer cannot be reading this slot; the Release
        // store below publishes it.
        unsafe { (*self.buffer.get())[write_index] = scancode };
        self.write_index.store(next_index, Ordering::Release);
    }

    fn pop(&self) -> Option<u8> {
        let read_index = self.read_index.load(Ordering::Relaxed);
        if read_index == self.write_index.load(Ordering::Acquire) {
            return None;
        }
        // SAFETY: SPSC ring — `read_index != write_index` (checked), so the
        // producer has fully published this slot and the sole consumer owns it.
        let scancode = unsafe { (*self.buffer.get())[read_index] };
        self.read_index.store(
            (read_index + 1) % SCANCODE_QUEUE_CAPACITY,
            Ordering::Release,
        );
        Some(scancode)
    }
}

pub struct Keyboard {
    shift: bool,
    control: bool,
    alt: bool,
    caps_lock: bool,
    extended: bool,
}

impl Keyboard {
    pub const fn new() -> Self {
        Self {
            shift: false,
            control: false,
            alt: false,
            caps_lock: false,
            extended: false,
        }
    }

    fn poll(&mut self) -> Option<Key> {
        if let Some(scancode) = SCANCODES.pop() {
            return self.decode(scancode);
        }
        // Never read from i8042 directly - the IRQ handler is the sole reader.
        // This prevents stealing scancodes from the interrupt-driven path.
        None
    }

    fn decode(&mut self, scancode: u8) -> Option<Key> {
        // Extended scancode prefix (arrow keys, Home, End, etc.)
        if scancode == 0xE0 {
            self.extended = true;
            return None;
        }
        let extended = self.extended;
        self.extended = false;

        if scancode & 0x80 != 0 {
            let released = scancode & 0x7F;
            // Clear modifier state on release
            match released {
                0x2A | 0x36 => { self.shift = false; }
                0x1D => { self.control = false; }
                0x38 => { self.alt = false; }
                _ => {}
            }
            return None;
        }
        // Modifier presses
        match scancode {
            0x2A | 0x36 => { self.shift = true; return None; }
            0x1D => { self.control = true; return None; }
            0x38 => { self.alt = true; return None; }
            0x3A => { self.caps_lock = !self.caps_lock; return None; }
            _ => {}
        }
        // Numpad keys (non-extended scancodes)
        if !extended {
            match scancode {
                0x47 => return Some(Key::Numpad7),
                0x48 => return Some(Key::Numpad8),
                0x49 => return Some(Key::Numpad9),
                0x4A => return Some(Key::NumpadSubtract),
                0x4B => return Some(Key::Numpad4),
                0x4C => return Some(Key::Numpad5),
                0x4D => return Some(Key::Numpad6),
                0x4E => return Some(Key::NumpadAdd),
                0x4F => return Some(Key::Numpad1),
                0x50 => return Some(Key::Numpad2),
                0x51 => return Some(Key::Numpad3),
                0x52 => return Some(Key::Numpad0),
                0x53 => return Some(Key::NumpadDecimal),
                0x37 => return Some(Key::NumpadMultiply),
                _ => {}
            }
        }
        // Extended keys
        if extended {
            return match scancode {
                0x48 => Some(Key::ArrowUp),
                0x50 => Some(Key::ArrowDown),
                0x4B => Some(Key::ArrowLeft),
                0x4D => Some(Key::ArrowRight),
                0x47 => Some(Key::Home),
                0x4F => Some(Key::End),
                0x49 => Some(Key::PageUp),
                0x51 => Some(Key::PageDown),
                0x52 => Some(Key::Insert),
                0x53 => Some(Key::Delete),
                0x5B => Some(Key::Super),
                0x5C => Some(Key::Super),
                0x1C => Some(Key::NumpadEnter),
                0x35 => Some(Key::NumpadDivide),
                _ => None,
            };
        }
        match scancode {
            0x1C => Some(Key::Enter),
            0x0E => Some(Key::Backspace),
            0x0F if self.alt && self.shift => Some(Key::WindowPrevious),
            0x0F if self.alt => Some(Key::WindowNext),
            0x0F => Some(Key::Tab),
            0x01 => Some(Key::Escape),
            0x3B => Some(Key::F1),
            0x3C => Some(Key::F2),
            0x3D => Some(Key::F3),
            0x3E => Some(Key::F4),
            0x3F => Some(Key::F5),
            0x40 => Some(Key::F6),
            0x41 => Some(Key::F7),
            0x42 => Some(Key::F8),
            0x43 => Some(Key::F9),
            0x44 => Some(Key::F10),
            0x57 => Some(Key::F11),
            0x58 => Some(Key::F12),
            code => decode_scancode(code, self.shift, self.caps_lock).map(|character| {
                if self.control && character.is_ascii_alphabetic() {
                    Key::Char((character.to_ascii_lowercase() as u8 - b'a' + 1) as char)
                } else {
                    Key::Char(character)
                }
            }),
        }
    }
}

fn drain_scancodes() {
    // Collect decoded keys first, releasing DECODER before publishing.
    // This avoids holding DECODER (rank 10) while acquiring FOCUS/QUEUE (rank 10),
    // reducing lock hold time and nested acquisition depth from IRQ context.
    let mut keys = [None; SCANCODE_QUEUE_CAPACITY];
    let mut count = 0;
    {
        let mut decoder = DECODER.lock();
        while count < keys.len() {
            match decoder.poll() {
                Some(key) => {
                    keys[count] = Some(key);
                    count += 1;
                }
                None => break,
            }
        }
    }
    // Publish all collected keys with DECODER released.
    for key in keys[..count].iter().flatten() {
        let _ = woven_input::publish_key(*key);
    }
}

pub fn service() {
    // Only drain the scancode queue. Never read from i8042 directly.
    // The keyboard IRQ handler is the sole reader of the hardware port.
    // This prevents stealing scancodes from the interrupt-driven path.
    drain_scancodes();
}

pub fn poll() -> Option<Key> {
    service();
    woven_input::poll_key()
}

pub fn read_bytes(buffer: &mut [u8]) -> usize {
    service();
    woven_input::read_bytes(buffer)
}

pub fn inject_validation_input(count: usize) {
    for _ in 0..count {
        SCANCODES.push(0x1e);
    }
}

pub fn self_test() -> bool {
    let mut keyboard = Keyboard::new();
    keyboard
        .decode(0x1e)
        .is_some_and(|key| matches!(key, Key::Char('a')))
        && keyboard.decode(0x2a).is_none()
        && keyboard
            .decode(0x1e)
            .is_some_and(|key| matches!(key, Key::Char('A')))
        && keyboard.decode(0xaa).is_none()
        && keyboard
            .decode(0x1c)
            .is_some_and(|key| matches!(key, Key::Enter))
        && keyboard
            .decode(0x01)
            .is_some_and(|key| matches!(key, Key::Escape))
        && keyboard.decode(0x1d).is_none()
        && keyboard
            .decode(0x2e)
            .is_some_and(|key| matches!(key, Key::Char('\u{3}')))
        && keyboard.decode(0x9d).is_none()
        && keyboard.decode(0x38).is_none()
        && keyboard.decode(0x0f) == Some(Key::WindowNext)
        && keyboard.decode(0x2a).is_none()
        && keyboard.decode(0x0f) == Some(Key::WindowPrevious)
        && keyboard.decode(0xaa).is_none()
        && keyboard.decode(0xb8).is_none()
        && keyboard.decode(0x0f) == Some(Key::Tab)
}

pub fn handle_interrupt() {
    // SAFETY: read of the fixed i8042 status port.
    let status = unsafe { inb(STATUS_PORT) };
    if status & 0x01 == 0 || status & 0x20 != 0 {
        return;
    }
    // SAFETY: read of the fixed i8042 data port; a keyboard byte is pending per
    // the status check above.
    let scancode = unsafe { inb(DATA_PORT) };
    SCANCODES.push(scancode);
    // Decode and publish now. Waiting for a consumer to call `service` left
    // keystrokes undelivered to a focus holder asleep in `InputWait`, which
    // polls nothing. Every lock on this path is an IRQ mutex at rank 10, so
    // the interrupted code cannot hold one on this CPU.
    drain_scancodes();
}

/// # Safety
/// `port` must be a valid x86 I/O port (callers pass the fixed i8042
/// STATUS_PORT/DATA_PORT).
unsafe fn inb(port: u16) -> u8 {
    let value: u8;
    // SAFETY: `in al, dx` reads one byte from the valid I/O port in `dx`.
    unsafe {
        asm!(
            "in al, dx",
            out("al") value,
            in("dx") port,
            options(nomem, nostack, preserves_flags)
        );
    }
    value
}

fn decode_scancode(code: u8, shift: bool, caps_lock: bool) -> Option<char> {
    let normal = match code {
        0x02 => '1',
        0x03 => '2',
        0x04 => '3',
        0x05 => '4',
        0x06 => '5',
        0x07 => '6',
        0x08 => '7',
        0x09 => '8',
        0x0A => '9',
        0x0B => '0',
        0x10 => 'q',
        0x11 => 'w',
        0x12 => 'e',
        0x13 => 'r',
        0x14 => 't',
        0x15 => 'y',
        0x16 => 'u',
        0x17 => 'i',
        0x18 => 'o',
        0x19 => 'p',
        0x1E => 'a',
        0x1F => 's',
        0x20 => 'd',
        0x21 => 'f',
        0x22 => 'g',
        0x23 => 'h',
        0x24 => 'j',
        0x25 => 'k',
        0x26 => 'l',
        0x2C => 'z',
        0x2D => 'x',
        0x2E => 'c',
        0x2F => 'v',
        0x30 => 'b',
        0x31 => 'n',
        0x32 => 'm',
        0x39 => ' ',
        0x29 => '`',
        0x1A => '[',
        0x1B => ']',
        0x27 => ';',
        0x28 => '\'',
        0x2B => '\\',
        0x0C => '-',
        0x0D => '=',
        0x33 => ',',
        0x34 => '.',
        0x35 => '/',
        _ => return None,
    };
    // Caps lock toggles case for letters; combined with shift it inverts.
    let effective_shift = shift ^ (caps_lock && normal.is_ascii_alphabetic());
    if !effective_shift {
        return Some(normal);
    }
    Some(match normal {
        'a'..='z' => normal.to_ascii_uppercase(),
        '1' => '!',
        '2' => '@',
        '3' => '#',
        '4' => '$',
        '5' => '%',
        '6' => '^',
        '7' => '&',
        '8' => '*',
        '9' => '(',
        '0' => ')',
        '`' => '~',
        '[' => '{',
        ']' => '}',
        ';' => ':',
        '\'' => '"',
        '\\' => '|',
        '-' => '_',
        '=' => '+',
        ',' => '<',
        '.' => '>',
        '/' => '?',
        other => other,
    })
}
