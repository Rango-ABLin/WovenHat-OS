//! ANSI escape sequence parser for terminal rendering.
//!
//! Supports:
//! - SGR (Select Graphic Rendition): colors, bold, italic, underline
//! - Cursor movement: up, down, left, right, home, end
//! - Clear screen/line
//! - 256-color and 24-bit true color

/// ANSI color codes
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Color {
    Black,
    Red,
    Green,
    Yellow,
    Blue,
    Magenta,
    Cyan,
    White,
    BrightBlack,
    BrightRed,
    BrightGreen,
    BrightYellow,
    BrightBlue,
    BrightMagenta,
    BrightCyan,
    BrightWhite,
    Rgb(u8, u8, u8),
    Indexed(u8),
}

impl Color {
    pub fn to_rgb(self) -> u32 {
        match self {
            Color::Black => 0x000000,
            Color::Red => 0xCD3131,
            Color::Green => 0x0DBC79,
            Color::Yellow => 0xE5E510,
            Color::Blue => 0x2472C8,
            Color::Magenta => 0xBC3FBC,
            Color::Cyan => 0x11A8CD,
            Color::White => 0xE5E5E5,
            Color::BrightBlack => 0x666666,
            Color::BrightRed => 0xF14C4C,
            Color::BrightGreen => 0x23D18B,
            Color::BrightYellow => 0xF5F543,
            Color::BrightBlue => 0x3B8EEA,
            Color::BrightMagenta => 0xD670D6,
            Color::BrightCyan => 0x29B8DB,
            Color::BrightWhite => 0xFFFFFF,
            Color::Rgb(r, g, b) => (r as u32) << 16 | (g as u32) << 8 | (b as u32),
            Color::Indexed(i) => {
                // 256-color palette
                if i < 16 {
                    // Standard colors (already covered above)
                    0x000000
                } else if i < 232 {
                    // 216 color cube
                    let i = i - 16;
                    let r = (i / 36) * 51;
                    let g = ((i / 6) % 6) * 51;
                    let b = (i % 6) * 51;
                    (r as u32) << 16 | (g as u32) << 8 | (b as u32)
                } else {
                    // Grayscale
                    let gray = (i - 232) * 10 + 8;
                    (gray as u32) * 0x010101
                }
            }
        }
    }
}

/// Text attributes
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Attributes {
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
    pub strikethrough: bool,
    pub foreground: Color,
    pub background: Color,
}

impl Attributes {
    pub const fn new() -> Self {
        Self {
            bold: false,
            italic: false,
            underline: false,
            strikethrough: false,
            foreground: Color::White,
            background: Color::Black,
        }
    }

    pub fn reset(&mut self) {
        *self = Self::new();
    }
}

/// Parser state
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    Normal,
    Escape,
    Csi,
    Osc,
}

/// ANSI parser
pub struct Parser {
    state: State,
    params: [u16; 16],
    param_count: usize,
    intermediate: u8,
    attrs: Attributes,
    pub bracketed_paste: bool,
}

impl Parser {
    pub const fn new() -> Self {
        Self {
            state: State::Normal,
            params: [0; 16],
            param_count: 0,
            intermediate: 0,
            attrs: Attributes::new(),
            bracketed_paste: false,
        }
    }

    /// Process a byte. Returns (consumed, action).
    pub fn process(&mut self, byte: u8) -> Action {
        match self.state {
            State::Normal => {
                if byte == 0x1b {
                    self.state = State::Escape;
                    self.param_count = 0;
                    self.intermediate = 0;
                    Action::None
                } else if byte == b'\n' {
                    Action::Newline
                } else if byte == b'\r' {
                    Action::CarriageReturn
                } else if byte == b'\t' {
                    Action::Tab
                } else if byte == 0x08 {
                    Action::Backspace
                } else {
                    Action::Print(byte as char)
                }
            }
            State::Escape => {
                match byte {
                    b'[' => {
                        self.state = State::Csi;
                        Action::None
                    }
                    b']' => {
                        self.state = State::Osc;
                        Action::None
                    }
                    b'(' | b')' | b'*' | b'+' => {
                        self.intermediate = byte;
                        Action::None
                    }
                    _ => {
                        self.state = State::Normal;
                        // Handle single-char escape sequences
                        match byte {
                            b'7' => Action::SaveCursor,
                            b'8' => Action::RestoreCursor,
                            b'M' => Action::ReverseIndex,
                            b'D' => Action::Index,
                            b'E' => Action::NextLine,
                            _ => Action::None,
                        }
                    }
                }
            }
            State::Csi => {
                if byte == b'?' {
                    self.intermediate = b'?';
                    Action::None
                } else if byte.is_ascii_digit() {
                    if self.param_count < 16 {
                        self.params[self.param_count] =
                            self.params[self.param_count].saturating_mul(10).saturating_add((byte - b'0') as u16);
                    }
                    Action::None
                } else if byte == b';' {
                    self.param_count += 1;
                    Action::None
                } else if byte == b':' {
                    // Sub-parameter (for 24-bit color)
                    self.param_count += 1;
                    Action::None
                } else {
                    // Final byte
                    self.param_count += 1;
                    let action = self.handle_csi(byte);
                    self.state = State::Normal;
                    action
                }
            }
            State::Osc => {
                if byte == 0x07 || byte == 0x9c {
                    self.state = State::Normal;
                    Action::None
                } else {
                    Action::None
                }
            }
        }
    }

    fn handle_csi(&mut self, final_byte: u8) -> Action {
        let param0 = if self.param_count > 0 { self.params[0] } else { 0 };
        // Private mode set/reset (DECSET/DECRST)
        if self.intermediate == b'?' {
            if param0 == 2004 {
                match final_byte {
                    b'h' => {
                        self.bracketed_paste = true;
                        return Action::None;
                    }
                    b'l' => {
                        self.bracketed_paste = false;
                        return Action::None;
                    }
                    _ => {}
                }
            }
            return Action::None;
        }
        match final_byte {
            b'm' => {
                // SGR
                if self.param_count == 0 || (self.param_count == 1 && param0 == 0) {
                    // Reset
                    return Action::Reset;
                }
                // Handle color codes
                // 38;5;n = 256 color foreground
                // 38;2;r;g;b = 24-bit foreground
                // 48;5;n = 256 color background
                // 48;2;r;g;b = 24-bit background
                Action::Sgr(self.params, self.param_count)
            }
            b'A' => Action::CursorUp(param0.max(1)),
            b'B' => Action::CursorDown(param0.max(1)),
            b'C' => Action::CursorRight(param0.max(1)),
            b'D' => Action::CursorLeft(param0.max(1)),
            b'H' | b'f' => Action::CursorHome(
                if self.param_count >= 2 { self.params[1] } else { 1 },
                param0.max(1),
            ),
            b'J' => Action::ClearScreen(param0),
            b'K' => Action::ClearLine(param0),
            b'S' => Action::ScrollUp(param0.max(1)),
            b'T' => Action::ScrollDown(param0.max(1)),
            _ => Action::None,
        }
    }

    pub fn attributes(&self) -> &Attributes {
        &self.attrs
    }

    pub fn bracketed_paste_enabled(&self) -> bool {
        self.bracketed_paste
    }
}

/// Actions produced by the parser
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    None,
    Print(char),
    Newline,
    CarriageReturn,
    Tab,
    Backspace,
    Reset,
    Sgr([u16; 16], usize),
    CursorUp(u16),
    CursorDown(u16),
    CursorLeft(u16),
    CursorRight(u16),
    CursorHome(u16, u16), // (col, row)
    ClearScreen(u16),
    ClearLine(u16),
    ScrollUp(u16),
    ScrollDown(u16),
    SaveCursor,
    RestoreCursor,
    ReverseIndex,
    Index,
    NextLine,
}
