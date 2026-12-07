use crate::ansi::{Action, Parser};

const MAX_COLUMNS: usize = 100;
const MAX_ROWS: usize = 40;
const CELL_WIDTH: usize = 8;
const CELL_HEIGHT: usize = 14;

pub(crate) struct Screen {
    parser: Parser,
    cells: [[u32; MAX_COLUMNS]; MAX_ROWS],
    columns: usize,
    rows: usize,
    row: usize,
    column: usize,
    saved: (usize, usize),
    active: bool,
}

impl Screen {
    pub(crate) const fn new() -> Self {
        Self {
            parser: Parser::new(),
            cells: [[0; MAX_COLUMNS]; MAX_ROWS],
            columns: MAX_COLUMNS,
            rows: MAX_ROWS,
            row: 0,
            column: 0,
            saved: (0, 0),
            active: false,
        }
    }

    pub(crate) fn resize(&mut self, width: usize, height: usize) {
        self.columns = (width / CELL_WIDTH).clamp(1, MAX_COLUMNS);
        self.rows = (height / CELL_HEIGHT).clamp(1, MAX_ROWS);
        self.row = self.row.min(self.rows - 1);
        self.column = self.column.min(self.columns - 1);
    }

    /// Feed one output byte. Returns whether the alternate screen consumed it.
    pub(crate) fn feed(&mut self, byte: u8) -> bool {
        let action = self.parser.process(byte);
        if let Action::AlternateScreen(active) = action {
            if active && !self.active {
                self.reset_screen();
                self.active = true;
            } else if !active {
                self.active = false;
            }
            return true;
        }
        if !self.active {
            return false;
        }

        match action {
            Action::Print(ch) => {
                let byte = if ch.is_ascii_graphic() || ch == ' ' { ch as u8 } else { b'?' };
                if self.column == self.columns {
                    self.column = 0;
                    self.next_row();
                }
                self.cells[self.row][self.column] =
                    (u32::from(byte) << 24) | self.parser.attributes().foreground.to_rgb();
                self.column += 1;
            }
            Action::Newline | Action::Index => self.next_row(),
            Action::NextLine => {
                self.column = 0;
                self.next_row();
            }
            Action::CarriageReturn => self.column = 0,
            Action::Backspace => self.column = self.column.saturating_sub(1),
            Action::Tab => self.column = ((self.column / 8 + 1) * 8).min(self.columns - 1),
            Action::CursorUp(n) => self.row = self.row.saturating_sub(usize::from(n)),
            Action::CursorDown(n) => self.row = (self.row + usize::from(n)).min(self.rows - 1),
            Action::CursorLeft(n) => self.column = self.column.min(self.columns - 1).saturating_sub(usize::from(n)),
            Action::CursorRight(n) => self.column = (self.column + usize::from(n)).min(self.columns - 1),
            Action::CursorHome(x, y) => {
                self.column = usize::from(x.saturating_sub(1)).min(self.columns - 1);
                self.row = usize::from(y.saturating_sub(1)).min(self.rows - 1);
            }
            Action::ClearLine(mode) => self.clear_line(mode),
            Action::ClearScreen(mode) => match mode {
                0 => {
                    self.clear_line(0);
                    self.cells[self.row + 1..self.rows].fill([0; MAX_COLUMNS]);
                }
                1 => {
                    self.cells[..self.row].fill([0; MAX_COLUMNS]);
                    self.clear_line(1);
                }
                2 | 3 => self.cells.fill([0; MAX_COLUMNS]),
                _ => {}
            },
            Action::ScrollUp(n) => self.scroll_up(usize::from(n)),
            Action::ScrollDown(n) => self.scroll_down(usize::from(n)),
            Action::ReverseIndex if self.row == 0 => self.scroll_down(1),
            Action::ReverseIndex => self.row -= 1,
            Action::SaveCursor => self.saved = (self.row, self.column),
            Action::RestoreCursor => {
                self.row = self.saved.0.min(self.rows - 1);
                self.column = self.saved.1.min(self.columns - 1);
            }
            _ => {}
        }
        true
    }

    pub(crate) fn active(&self) -> bool {
        self.active
    }

    pub(crate) fn control_pending(&self) -> bool {
        self.parser.control_pending()
    }

    pub(crate) fn leave(&mut self) {
        self.active = false;
        self.parser = Parser::new();
    }

    fn reset_screen(&mut self) {
        self.cells.fill([0; MAX_COLUMNS]);
        self.row = 0;
        self.column = 0;
        self.saved = (0, 0);
    }

    fn next_row(&mut self) {
        if self.row + 1 == self.rows {
            self.scroll_up(1);
        } else {
            self.row += 1;
        }
    }

    fn clear_line(&mut self, mode: u16) {
        let row = &mut self.cells[self.row];
        match mode {
            0 => row[self.column..self.columns].fill(0),
            1 => row[..=self.column.min(self.columns - 1)].fill(0),
            2 => row.fill(0),
            _ => {}
        }
    }

    fn scroll_up(&mut self, count: usize) {
        let count = count.min(self.rows);
        self.cells.copy_within(count..self.rows, 0);
        self.cells[self.rows - count..self.rows].fill([0; MAX_COLUMNS]);
    }

    fn scroll_down(&mut self, count: usize) {
        let count = count.min(self.rows);
        self.cells.copy_within(..self.rows - count, count);
        self.cells[..count].fill([0; MAX_COLUMNS]);
    }

    pub(crate) fn draw(&self, canvas: &mut libwoven::Canvas<'_>) -> bool {
        if !self.active {
            return false;
        }
        for (y, row) in self.cells[..self.rows].iter().enumerate() {
            for (x, &cell) in row[..self.columns].iter().enumerate() {
                let byte = [(cell >> 24) as u8];
                if byte[0] != 0 {
                    if let Ok(text) = core::str::from_utf8(&byte) {
                        canvas.draw_text((x * CELL_WIDTH) as i32, (y * CELL_HEIGHT) as i32, text, cell & 0x00ff_ffff);
                    }
                }
            }
        }
        canvas.fill_rect(
            (self.column.min(self.columns - 1) * CELL_WIDTH) as i32,
            (self.row * CELL_HEIGHT + CELL_HEIGHT - 2) as i32,
            CELL_WIDTH - 1, 1, 0xe0e6e9,
        );
        true
    }
}

#[cfg(test)]
mod tests {
    use super::Screen;

    #[test]
    fn alternate_screen_positions_and_erases_cells() {
        let mut screen = Screen::new();
        screen.resize(32, 42);
        assert!(!screen.feed(0x1b) && screen.control_pending());
        for &byte in b"[?1049h\x1b[2;3Hxy\x1b[2;4H\x1b[K" {
            screen.feed(byte);
        }
        assert!(screen.active());
        assert_eq!(screen.cells[1][2] >> 24, u32::from(b'x'));
        assert_eq!(screen.cells[1][3], 0);
        let mut pixels = [0; 32 * 42];
        let mut canvas = libwoven::Canvas::new(&mut pixels, 0, 0, 32, 42).unwrap();
        assert!(screen.draw(&mut canvas));
        for &byte in b"\x1b[?1049l" {
            screen.feed(byte);
        }
        assert!(!screen.active());
        screen.leave();
        assert!(!screen.draw(&mut canvas));
    }
}
