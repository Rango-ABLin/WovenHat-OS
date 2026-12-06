use libwoven::gui_protocol;
use libwoven::layout::Frame;
use libwoven::ui::{Button, Label, Theme};
use libwoven::{rgb, Canvas, GraphicsSurface};
use wovenhat_terminal::{complete, parse, Command};

const WIDTH: u32 = 640;
const HEIGHT: u32 = 400;
const BACKGROUND: u32 = rgb(16, 19, 23);
const MUTED: u32 = rgb(137, 147, 159);
const POINTER_MARKER: u32 = rgb(255, 80, 80);
const THEME: Theme = Theme::DARK;
const PANEL_X: i32 = 0;
const PANEL_Y: i32 = 0;
const PANEL_WIDTH: usize = 640;
const PANEL_HEIGHT: usize = 480;
const TITLE_HEIGHT: i32 = 48;
const TAB_HEIGHT: i32 = 46;
const STATUS_HEIGHT: i32 = 40;
const BUTTON_X: i32 = 250;
const BUTTON_Y: i32 = 170;
const BUTTON_WIDTH: usize = 80;
const BUTTON_HEIGHT: usize = 20;
const ACCENT: u32 = rgb(141, 218, 194);
const FOREGROUND: u32 = rgb(224, 230, 233);
const CHROME: u32 = rgb(27, 32, 38);
// Keep the static render target below the userspace image/stack window while
// still covering the common tiled-client geometry. Larger WSIZ requests are
// answered with this bounded surface size.
const MAX_SURFACE_WIDTH: usize = 1280;
const MAX_SURFACE_HEIGHT: usize = 800;

struct PixelBuffer(core::cell::UnsafeCell<[u32; MAX_SURFACE_WIDTH * MAX_SURFACE_HEIGHT]>);

// SAFETY: the terminal GUI is single-threaded and owns this buffer exclusively.
unsafe impl Sync for PixelBuffer {}

static CANVAS_PIXELS: PixelBuffer = PixelBuffer(core::cell::UnsafeCell::new(
    [0; MAX_SURFACE_WIDTH * MAX_SURFACE_HEIGHT],
));

fn fail(code: u64) -> ! {
    let _ = libwoven::print("WovenTerminal: failure\n");
    libwoven::exit(code)
}

fn draw_text(canvas: &mut Canvas<'_>, x: i32, y: i32, text: &str, color: u32) {
    canvas.draw_text_system(x, y, text, color);
}

fn stroke_rect(canvas: &mut Canvas<'_>, x: i32, y: i32, width: usize, height: usize, color: u32) {
    canvas.fill_rect(x, y, width, 1, color);
    canvas.fill_rect(x, y + height as i32 - 1, width, 1, color);
    canvas.fill_rect(x, y, 1, height, color);
    canvas.fill_rect(x + width as i32 - 1, y, 1, height, color);
}

const MAX_INPUT: usize = 48;
const MAX_ROWS: usize = 100;
const ROW_HEIGHT: i32 = 14;
const CHAR_WIDTH: i32 = 8;
const FONT_SIZE: u16 = 14;
const MAX_CLIPBOARD: usize = 4096; // Configurable: 12, 14, 16, 18
const MOUSE_REPORTING: bool = false;
const SCROLLBACK_LINES: usize = 8; // Lines visible at once
const MAX_TABS: usize = 4;

struct TerminalView<'a, 'b> {
    line: &'a [u8],
    status: &'a [u8],
    clear: &'a Button<'b>,
    history: &'a [[u8; MAX_INPUT]; MAX_ROWS],
    results: &'a [u8; MAX_ROWS],
    history_len: usize,
    scroll_offset: usize,
}

fn render_ansi_text(canvas: &mut Canvas<'_>, x: i32, y: i32, text: &str) {
    use crate::ansi::{Action, Color, Parser};
    let mut parser = Parser::new();
    let mut cx = x;
    let mut current_color = 0xE5E5E5u32; // Default white
    let mut segment = [0u8; 256];
    let mut seg_len = 0usize;

    for byte in text.bytes() {
        let action = parser.process(byte);
        match action {
            Action::Print(ch) => {
                if seg_len < segment.len() {
                    segment[seg_len] = ch as u8;
                    seg_len += 1;
                }
            }
            Action::Newline | Action::CarriageReturn => {
                if seg_len > 0 {
                    if let Ok(s) = core::str::from_utf8(&segment[..seg_len]) {
                        canvas.draw_text(cx, y, s, current_color);
                        cx += seg_len as i32 * 6; // Approx char width
                    }
                    seg_len = 0;
                }
            }
            Action::Sgr(_, _) => {
                // Flush current segment
                if seg_len > 0 {
                    if let Ok(s) = core::str::from_utf8(&segment[..seg_len]) {
                        canvas.draw_text(cx, y, s, current_color);
                        cx += seg_len as i32 * 6;
                    }
                    seg_len = 0;
                }
                // Update color from parser attributes
                let attrs = parser.attributes();
                current_color = attrs.foreground.to_rgb();
            }
            _ => {}
        }
    }
    // Flush remaining
    if seg_len > 0 {
        if let Ok(s) = core::str::from_utf8(&segment[..seg_len]) {
            canvas.draw_text(cx, y, s, current_color);
        }
    }
}

fn draw(
    canvas: &mut Canvas<'_>,
    pointer: Option<(u16, u16)>,
    pressed: bool,
    view: &TerminalView<'_, '_>,
) {
    let width = canvas.width() as i32;
    let height = canvas.height() as i32;

    // Background - Midnight Mint
    canvas.fill_rect(0, 0, width as usize, height as usize, rgb(16, 19, 23));

    // Chrome bar (title bar)
    canvas.fill_rect(0, 0, width as usize, 48, rgb(27, 32, 38));
    canvas.draw_text_system(20, 14, "WeaveShell", rgb(224, 230, 233));
    canvas.draw_text_system(width - 120, 14, "-   ?   x", rgb(224, 230, 233));

    // Tab bar
    canvas.fill_rect(0, 48, width as usize, 46, rgb(23, 27, 33));
    canvas.draw_text_system(26, 62, "Home", rgb(224, 230, 233));
    canvas.draw_text_system(205, 62, "+   ?", rgb(137, 147, 159));

    // Status bar
    canvas.fill_rect(0, height - 40, width as usize, 40, rgb(27, 32, 38));
    canvas.draw_text_system(20, height - 25, "\u{25C9} Local session", rgb(141, 218, 194));
    canvas.draw_text_system(width - 200, height - 25, "Standard user \u{00B7} UTF-8", rgb(137, 147, 159));

    // Content area
    let content_top = 94;
    let content_bottom = height - 40;
    let content_height = content_bottom - content_top;
    canvas.fill_rect(0, content_top, width as usize, content_height as usize, rgb(16, 19, 23));

    // Developer pane divider
    let divider_x = width * 2 / 3;
    canvas.fill_rect(divider_x, content_top, 1, content_height as usize, rgb(52, 61, 70));

    // System resources (right pane)
    let rx = divider_x + 30;
    canvas.draw_text_system(rx, content_top + 46, "SYSTEM RESOURCES", rgb(137, 147, 159));
    canvas.draw_text_system(rx, content_top + 91, "CPU  24%", rgb(224, 230, 233));
    canvas.fill_rect(rx, content_top + 103, 300, 6, rgb(41, 47, 54));
    canvas.fill_rect(rx, content_top + 103, 72, 6, rgb(141, 218, 194));
    canvas.draw_text_system(rx, content_top + 166, "RAM  38%", rgb(224, 230, 233));
    canvas.fill_rect(rx, content_top + 178, 300, 6, rgb(41, 47, 54));
    canvas.fill_rect(rx, content_top + 178, 114, 6, rgb(141, 218, 194));
    canvas.draw_text_system(rx, content_top + 241, "GPU  16%", rgb(224, 230, 233));
    canvas.fill_rect(rx, content_top + 253, 300, 6, rgb(41, 47, 54));
    canvas.fill_rect(rx, content_top + 253, 48, 6, rgb(141, 218, 194));

    // Left pane: welcome + command history
    canvas.draw_text_system(32, content_top + 61, "WeaveShell", rgb(141, 218, 194));
    canvas.draw_text_system(32, content_top + 93, "Your system. Your command.", rgb(137, 147, 159));

    // Command history
    let visible_rows = ((content_height - 120) / ROW_HEIGHT).max(1) as usize;
    let start = view.history_len.saturating_sub(visible_rows + view.scroll_offset);
    let end = view.history_len.saturating_sub(view.scroll_offset);
    for row in start..end {
        let slot = row % MAX_ROWS;
        let y = content_top + 146 + ((row - start) as i32) * ROW_HEIGHT;
        let used = view.history[slot]
            .iter()
            .position(|byte| *byte == 0)
            .unwrap_or(MAX_INPUT);
        if used > 0 {
            if let Ok(text) = core::str::from_utf8(&view.history[slot][..used]) {
                render_ansi_text(canvas, 32, y, text);
            }
        }
    }

    // Command prompt
    let prompt_y = content_bottom - 32;
    canvas.draw_text_system(32, prompt_y, "\u{276F} ", rgb(141, 218, 194));
    if let Ok(text) = core::str::from_utf8(view.line) {
        let used = text.bytes().position(|b| b == 0).unwrap_or(text.len());
        canvas.draw_text_system(48, prompt_y, &text[..used], rgb(224, 230, 233));
    }

    // Cursor
    if let Some((x, y)) = pointer {
        canvas.fill_rect(x as i32, y as i32, 2, 2, rgb(224, 230, 233));
    }
}


fn render(
    window: &GraphicsSurface,
    pointer: Option<(u16, u16)>,
    pressed: bool,
    view: &TerminalView<'_, '_>,
) -> bool {
    let pixels = unsafe { &mut *CANVAS_PIXELS.0.get() };
    let Some(mut canvas) = Canvas::new(
        pixels,
        0,
        0,
        window.width() as usize,
        window.height() as usize,
    ) else {
        return false;
    };
    draw(&mut canvas, pointer, pressed, view);
    window.write_canvas(&canvas).is_ok()
}

macro_rules! render_terminal {
    ($window:expr, $pointer:expr, $pressed:expr, $line:expr, $status:expr, $clear:expr, $history:expr, $results:expr, $count:expr, $scroll:expr) => {{
        let view = TerminalView {
            line: $line,
            status: $status,
            clear: $clear,
            history: $history,
            results: $results,
            history_len: $count,
            scroll_offset: $scroll,
        };
        render($window, $pointer, $pressed, &view)
    }};
}

/// Ask the shell to show the last command's bounded result in the title bar.
fn request_title(shell: libwoven::process::Id, result: u64, command: &[u8]) {
    let mut payload = [0u8; gui_protocol::request::MAX_TITLE];
    let prefix: &[u8] = if result == 0 { b"ok " } else { b"er " };
    payload[..prefix.len()].copy_from_slice(prefix);
    let used = command.len().min(payload.len() - prefix.len());
    payload[prefix.len()..prefix.len() + used].copy_from_slice(&command[..used]);
    let mut request = [0u8; 5 + gui_protocol::request::MAX_TITLE];
    if let Some(length) = gui_protocol::encode_request(
        gui_protocol::request::SET_TITLE,
        &payload[..prefix.len() + used],
        &mut request,
    ) {
        let _ = libwoven::message_send(shell, &request[..length]);
    }
}

fn send_resize(window: &GraphicsSurface, shell: libwoven::process::Id) -> bool {
    let mut response = [0u8; 16];
    response[..4].copy_from_slice(b"WRSZ");
    response[4..12].copy_from_slice(&window.handle().to_le_bytes());
    response[12..14].copy_from_slice(&(window.width() as u16).to_le_bytes());
    response[14..].copy_from_slice(&(window.height() as u16).to_le_bytes());
    libwoven::message_send(shell, &response).is_ok()
}

/// Open the interactive terminal through WovenShell. ASCII input, Enter, and
/// Backspace are accepted through the bounded shell key protocol. Submitted
/// commands use the same bounded command executor as `--interactive`; their
/// output is visible on QEMU's serial/monitor console.
pub fn run(shell: Option<&[u8]>) -> ! {
    let Some(shell) = shell.and_then(parse_u64).map(libwoven::process::Id) else {
        fail(7)
    };
    let mut window = GraphicsSurface::create(WIDTH, HEIGHT).unwrap_or_else(|_| fail(1));
    let mut clear = Button::new(
        Frame::new(
            BUTTON_X,
            BUTTON_Y,
            BUTTON_WIDTH as i32,
            BUTTON_HEIGHT as i32,
        ),
        "Clear",
    );
    let mut history = [[0u8; MAX_INPUT]; MAX_ROWS];
    let mut results = [0u8; MAX_ROWS];
    let mut history_count = 0usize;
    let line = [0u8; MAX_INPUT];
    let status: &[u8] = b"Ready for a bounded command preview";
    let mut scroll_offset = 0usize;
    if !render_terminal!(
        &window,
        None,
        false,
        &line,
        status,
        &clear,
        &history,
        &results,
        history_count,
        scroll_offset
    ) {
        fail(3)
    }
    if window.share_with(shell).is_err() {
        fail(4)
    }
    const TITLE: &[u8] = b"Terminal";
    let mut open = [0u8; 16 + TITLE.len()];
    open[..4].copy_from_slice(b"WOPN");
    open[4..12].copy_from_slice(&window.handle().to_le_bytes());
    open[12..14].copy_from_slice(&(WIDTH as u16).to_le_bytes());
    open[14..16].copy_from_slice(&(HEIGHT as u16).to_le_bytes());
    open[16..].copy_from_slice(TITLE);
    if libwoven::message_send(shell, &open).is_err()
        || libwoven::message_send(shell, b"WCAP\x01").is_err()
        || libwoven::message_send(shell, gui_protocol::OPT_IN).is_err()
    {
        fail(5)
    }
    let _ = libwoven::print("WovenTerminal: window opened\n");
    let mut message = [0u8; 64];
    let mut line = [0u8; MAX_INPUT];
    let mut length = 0usize;
    let mut status: &[u8] = b"Ready for a bounded command preview";
    let mut pointer = None;
    let mut pointer_pressed = false;
    let mut mouse_col = 0i32;
    let mut mouse_row = 0i32;
    let mut clipboard = [0u8; MAX_CLIPBOARD];
    let mut clipboard_len = 0usize;
    loop {
        if libwoven::wait_any(libwoven::wait::MESSAGE, None).is_err() {
            fail(6)
        }
        if let Ok((message_length, sender)) = libwoven::message_receive(&mut message) {
            if sender != shell {
                continue;
            }
            if message.get(..message_length.min(4)) == Some(&b"WCLS"[..]) {
                break;
            }
            if message.get(..message_length) == Some(&b"WCAN"[..]) {
                clear.cancel_pointer();
                pointer_pressed = false;
                if !render_terminal!(
                    &window,
                    pointer,
                    pointer_pressed,
                    &line[..length],
                    status,
                    &clear,
                    &history,
                    &results,
                    history_count,
                    scroll_offset
                ) {
                    fail(9)
                }
                continue;
            }
            if message.get(..4) == Some(&b"WSIZ"[..]) && message_length == 8 {
                let width = u32::from(u16::from_le_bytes([message[4], message[5]]))
                    .min(MAX_SURFACE_WIDTH as u32);
                let height = u32::from(u16::from_le_bytes([message[6], message[7]]))
                    .min(MAX_SURFACE_HEIGHT as u32);
                if let Ok(resized) = GraphicsSurface::create(width, height) {
                    // Publish the replacement token before the potentially
                    // expensive pixel upload, so the shell's bounded resize
                    // grace window cannot expire while copying the canvas.
                    if resized.share_with(shell).is_ok() && send_resize(&resized, shell) {
                        if render_terminal!(
                            &resized,
                            pointer,
                            pointer_pressed,
                            &line[..length],
                            status,
                            &clear,
                            &history,
                            &results,
                            history_count,
                            scroll_offset
                        ) {
                            let previous = core::mem::replace(&mut window, resized);
                            drop(previous);
                            let _ = libwoven::print("WovenTerminal: window resized\n");
                        } else {
                            drop(resized);
                        }
                    } else {
                        drop(resized);
                    }
                }
                continue;
            }
            if message.get(..4) == Some(&b"WPMV"[..]) && message_length == 8 {
                pointer = Some((
                    u16::from_le_bytes([message[4], message[5]]),
                    u16::from_le_bytes([message[6], message[7]]),
                ));
                if let Some((x, y)) = pointer {
                    clear.pointer_move(i32::from(x), i32::from(y));
                }
                if !render_terminal!(
                    &window,
                    pointer,
                    pointer_pressed,
                    &line[..length],
                    status,
                    &clear,
                    &history,
                    &results,
                    history_count,
                    scroll_offset
                ) {
                    fail(9)
                }
                let _ = libwoven::print("WovenTerminal: pointer updated\n");
                continue;
            }
            if message.get(..4) == Some(&b"WPBT"[..]) && message_length == 10 && message[4] == 0 {
                let local_x = u16::from_le_bytes([message[6], message[7]]);
                let local_y = u16::from_le_bytes([message[8], message[9]]);
                pointer_pressed = message[5] != 0;
                pointer = Some((local_x, local_y));
                // Track mouse position in terminal cell coordinates
                let _mouse_col = ((local_x as i32 - PANEL_X - 10) / 8).max(0);
                let _mouse_row = ((local_y as i32 - PANEL_Y - 46) / ROW_HEIGHT).max(0);
                // Check if clicking on tab bar
                let tab_y = (PANEL_Y + 28) as i32;
                if (local_y as i32) >= tab_y && (local_y as i32) < tab_y + 4 {
                    let tab_index = ((local_x as i32 - PANEL_X - 10) / 60) as usize;
                    if tab_index < 4 {
                        status = b"Tab switched";
                    }
                }
                if clear.pointer(i32::from(local_x), i32::from(local_y), pointer_pressed) {
                    length = 0;
                    history_count = 0;
                    status = b"Input and history cleared by pointer control";
                    let _ = libwoven::print("WovenTerminal: pointer cleared\n");
                }
                if !render_terminal!(
                    &window,
                    pointer,
                    pointer_pressed,
                    &line[..length],
                    status,
                    &clear,
                    &history,
                    &results,
                    history_count,
                    scroll_offset
                ) {
                    fail(9)
                }
                let _ = libwoven::print("WovenTerminal: pointer updated\n");
                continue;
            }
            // Both key protocols normalize to the same bounded code set; v2
            // adds Tab completion and a uniform key layout. Legacy messages
            // remain accepted so an older shell still drives this client.
            let key = if let Some(decoded) = gui_protocol::decode_key(&message[..message_length]) {
                Some(decoded)
            } else if message.get(..4) == Some(&b"WKEY"[..]) && message_length >= 5 {
                Some((message[4], None))
            } else if message_length == 1 && message[0].is_ascii_graphic() {
                Some((gui_protocol::key::ASCII, Some(message[0])))
            } else {
                None
            };
            if let Some((code, ascii)) = key {
                match code {
                    gui_protocol::key::ENTER => {
                        // Copy current line to clipboard before executing
                        if length > 0 {
                            clipboard_len = length.min(MAX_CLIPBOARD);
                            clipboard[..clipboard_len].copy_from_slice(&line[..clipboard_len]);
                        }
                        let command = parse(&line[..length]);
                        if command == Command::Quit {
                            drop(window);
                            libwoven::exit(0)
                        }
                        let result = crate::run(command);
                        let slot = history_count % MAX_ROWS;
                        let used = length.min(MAX_INPUT);
                        history[slot][..used].copy_from_slice(&line[..used]);
                        history[slot][used..].fill(0);
                        results[slot] = if result == 0 { 0 } else { 1 };
                        history_count += 1;
                        request_title(shell, result, &line[..used]);
                        status = if result == 0 {
                            b"Command executed; result shown in window title"
                        } else {
                            b"Command failed; result shown in window title"
                        };
                        length = 0;
                        scroll_offset = 0;
                    }
                    gui_protocol::key::BACKSPACE => {
                        length = length.saturating_sub(1);
                        status = b"Editing command preview";
                    }
                    gui_protocol::key::PAGE_UP => {
                        if scroll_offset + 8 < history_count {
                            scroll_offset += 1;
                        }
                        status = b"Scrolled up";
                    }
                    gui_protocol::key::PAGE_DOWN => {
                        if scroll_offset > 0 {
                            scroll_offset -= 1;
                        }
                        status = b"Scrolled down";
                    }
                    gui_protocol::key::TAB => {
                        let mut completed = [0u8; MAX_INPUT];
                        if let Some(count) = complete(&line[..length], &mut completed) {
                            line[..count].copy_from_slice(&completed[..count]);
                            length = count;
                        }
                        status = b"Tab completed a builtin";
                    }
                    gui_protocol::key::ASCII => {
                        if let Some(byte) = ascii {
                            if byte == 0x16 {
                                // Ctrl+V: paste from clipboard
                                for i in 0..clipboard_len {
                                    if length < MAX_INPUT - 1 {
                                        line[length] = clipboard[i];
                                        length += 1;
                                    }
                                }
                                status = b"Pasted from clipboard";
                            } else if byte.is_ascii_graphic() && length < MAX_INPUT {
                                line[length] = byte;
                                length += 1;
                                // Autosuggest: find most recent matching command in history
                                status = b"Editing command preview";
                            }
                        }
                    }
                    _ => {}
                }
                // Redraw after every bounded edit; the shared surface keeps
                // the compositor's ownership and lifecycle unchanged.
                if !render_terminal!(
                    &window,
                    pointer,
                    pointer_pressed,
                    &line[..length],
                    status,
                    &clear,
                    &history,
                    &results,
                    history_count,
                    scroll_offset
                ) {
                    fail(9)
                }
                let _ = libwoven::print("WovenTerminal: input updated\n");
            }
        }
    }
    drop(window);
    libwoven::exit(0)
}

fn parse_u64(text: &[u8]) -> Option<u64> {
    if text.is_empty() {
        return None;
    }
    let mut value = 0u64;
    for digit in text {
        if !digit.is_ascii_digit() {
            return None;
        }
        value = value
            .checked_mul(10)?
            .checked_add(u64::from(digit - b'0'))?;
    }
    Some(value)
}


