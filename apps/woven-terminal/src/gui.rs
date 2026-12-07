use libwoven::desktop_services::{self, CLIPBOARD_SERVICE, MAX_MESSAGE_BYTES};
use libwoven::gui_protocol;
use libwoven::layout::Frame;
use libwoven::ui::{Button, Theme};
use libwoven::{rgb, Canvas, GraphicsSurface};
use wovenhat_terminal::{complete, parse, Command};

const WIDTH: u32 = 640;
const HEIGHT: u32 = 400;
const BACKGROUND: u32 = rgb(16, 19, 23);
const THEME: Theme = Theme::DARK;
const BUTTON_X: i32 = 250;
const BUTTON_Y: i32 = 170;
const BUTTON_WIDTH: usize = 80;
const BUTTON_HEIGHT: usize = 20;
const ACCENT: u32 = rgb(141, 218, 194);
const FOREGROUND: u32 = rgb(224, 230, 233);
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

struct ScreenStorage(core::cell::UnsafeCell<crate::screen::Screen>);

// SAFETY: the one GUI entry owns the screen for the lifetime of the process.
unsafe impl Sync for ScreenStorage {}

static ALTERNATE_SCREEN: ScreenStorage =
    ScreenStorage(core::cell::UnsafeCell::new(crate::screen::Screen::new()));

fn fail(code: u64) -> ! {
    let _ = libwoven::print("WovenTerminal: failure\n");
    libwoven::exit(code)
}

const MAX_INPUT: usize = 128;
const MAX_ROWS: usize = 100;
const ROW_HEIGHT: i32 = 14;
const COPY_X: u16 = 100;
const PASTE_X: u16 = 170;
const CLIPBOARD_BUTTON_WIDTH: u16 = 64;

fn clipboard_endpoint() -> Option<(u64, libwoven::process::Id)> {
    let endpoint = libwoven::ipc_service_discover(CLIPBOARD_SERVICE).ok()?;
    Some((endpoint, libwoven::ipc_endpoint_owner(endpoint).ok()?))
}

fn clipboard_request(endpoint: u64, id: u64, operation: u8, input: &[u8]) -> Option<u64> {
    let mut request = [0; MAX_MESSAGE_BYTES];
    let count = desktop_services::encode_clipboard_request(operation, id, input, &mut request).ok()?;
    libwoven::ipc_message_send(endpoint, &request[..count]).ok()?;
    Some(id)
}

struct TerminalView<'a, 'b> {
    line: &'a [u8],
    cursor: usize,
    status: &'a [u8],
    clear: &'a Button<'b>,
    history: &'a [[u8; MAX_INPUT]; MAX_ROWS],
    history_len: usize,
    screen: &'a crate::screen::Screen,
    scroll_offset: usize,
}

fn render_ansi_text(canvas: &mut Canvas<'_>, x: i32, y: i32, text: &str) {
    use crate::ansi::{Action, Parser};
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
            Action::Sgr(_, _) | Action::Reset => {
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

fn draw_metric(canvas: &mut Canvas<'_>, x: i32, y: i32, label: &str, value: u64) {
    let mut digits = [0u8; 20];
    canvas.draw_text_system(x, y, label, FOREGROUND);
    if let Ok(value) = core::str::from_utf8(libwoven::format_u64(value, &mut digits)) {
        canvas.draw_text_system(x, y + 20, value, ACCENT);
    }
}

fn draw(
    canvas: &mut Canvas<'_>,
    pointer: Option<(u16, u16)>,
    view: &TerminalView<'_, '_>,
) {
    let width = canvas.width() as i32;
    let height = canvas.height() as i32;

    // Background - Midnight Mint
    canvas.fill_rect(0, 0, width as usize, height as usize, BACKGROUND);

    if view.screen.draw(canvas) {
        return;
    }

    // Tab bar (no redundant title bar - OS provides window chrome)
    canvas.fill_rect(0, 0, width as usize, 46, rgb(23, 27, 33));
    canvas.draw_text_system(26, 14, "Home", rgb(224, 230, 233));
    canvas.draw_text_system(i32::from(COPY_X) + 6, 14, "Copy", ACCENT);
    canvas.draw_text_system(i32::from(PASTE_X) + 6, 14, "Paste", ACCENT);
    canvas.fill_rect(0, 46, width as usize, 1, rgb(40, 40, 60));

    // Status bar
    canvas.fill_rect(0, height - 40, width as usize, 40, rgb(27, 32, 38));
    canvas.draw_text_system(20, height - 25, "\u{25C9} Local session", rgb(141, 218, 194));
    if let Ok(status) = core::str::from_utf8(view.status) {
        canvas.draw_text_system(135, height - 25, status, FOREGROUND);
    }

    // Content area
    let content_top = 46;
    let content_bottom = height - 40;
    let content_height = content_bottom - content_top;
    canvas.fill_rect(0, content_top, width as usize, content_height as usize, BACKGROUND);

    // Developer pane divider
    let divider_x = width * 2 / 3;
    canvas.fill_rect(divider_x, content_top, 1, content_height as usize, rgb(52, 61, 70));

    // System resources (right pane)
    let rx = divider_x + 30;
    canvas.draw_text_system(rx, content_top + 46, "SYSTEM RESOURCES", rgb(137, 147, 159));
    if let Ok(metrics) = libwoven::system_metrics() {
        draw_metric(canvas, rx, content_top + 78, "Logical CPUs", u64::from(metrics.cpu_count));
        draw_metric(canvas, rx, content_top + 125, "RAM used (MiB)", metrics.allocated_frames / 256);
    } else {
        canvas.draw_text_system(rx, content_top + 78, "Metrics unavailable", FOREGROUND);
    }
    if let Ok(metrics) = libwoven::frame_metrics() {
        let path = if metrics.presentation_path == 1 { "VirtIO display" } else { "Framebuffer display" };
        canvas.draw_text_system(rx, content_top + 172, path, FOREGROUND);
    }

    // Left pane: welcome + command history
    canvas.draw_text_system(32, content_top + 61, "WeaveShell", rgb(141, 218, 194));
    canvas.draw_text_system(32, content_top + 93, "Your system. Your command.", rgb(137, 147, 159));
    view.clear.draw(canvas, THEME);

    // Command history
    let visible_rows = ((content_height - 184) / ROW_HEIGHT).max(1) as usize;
    let oldest = view.history_len.saturating_sub(MAX_ROWS);
    let end = view.history_len.saturating_sub(view.scroll_offset).max(oldest);
    let start = end.saturating_sub(visible_rows).max(oldest);
    for row in start..end {
        let slot = row % MAX_ROWS;
        let y = content_top + 146 + ((row - start) as i32) * ROW_HEIGHT;
        let used = view.history[slot]
            .iter()
            .position(|byte| *byte == 0)
            .unwrap_or(MAX_INPUT);
        if used > 0 {
            if let Ok(text) = core::str::from_utf8(&view.history[slot][..used]) {
                let columns = ((divider_x - 32) / 8).max(1) as usize;
                render_ansi_text(canvas, 32, y, &text[..text.len().min(columns)]);
            }
        }
    }

    // Command prompt
    let prompt_y = content_bottom - 32;
    canvas.draw_text_system(32, prompt_y, "\u{276F} ", rgb(141, 218, 194));
    if let Ok(text) = core::str::from_utf8(view.line) {
        let used = text.bytes().position(|b| b == 0).unwrap_or(text.len());
        let columns = ((divider_x - 48) / 8).max(1) as usize;
        let cursor = view.cursor.min(used);
        let start = cursor.saturating_sub(columns - 1);
        let end = used.min(start + columns);
        canvas.draw_text(48, prompt_y, &text[start..end], FOREGROUND);
        canvas.fill_rect(48 + (cursor - start) as i32 * 8, prompt_y + 12, 7, 1, ACCENT);
    }

    // Cursor
    if let Some((x, y)) = pointer {
        canvas.fill_rect(x as i32, y as i32, 2, 2, rgb(224, 230, 233));
    }
}


fn render(
    window: &GraphicsSurface,
    pointer: Option<(u16, u16)>,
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
    draw(&mut canvas, pointer, view);
    window.write_canvas(&canvas).is_ok()
}

macro_rules! render_terminal {
    ($window:expr, $pointer:expr, $line:expr, $cursor:expr, $status:expr, $clear:expr, $history:expr, $count:expr, $scroll:expr, $screen:expr) => {{
        let view = TerminalView {
            line: $line,
            cursor: $cursor,
            status: $status,
            clear: $clear,
            history: $history,
            history_len: $count,
            scroll_offset: $scroll,
            screen: $screen,
        };
        render($window, $pointer, &view)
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
    let mut history_count = 0usize;
    let mut jobs = crate::Jobs::desktop();
    // SAFETY: run is entered once, and child execution never enters the GUI.
    let screen = unsafe { &mut *ALTERNATE_SCREEN.0.get() };
    screen.resize(WIDTH as usize, HEIGHT as usize);
    let line = [0u8; MAX_INPUT];
    let status: &[u8] = b"Ready for a bounded command preview";
    let mut scroll_offset = 0usize;
    if !render_terminal!(
        &window,
        None,
        &line,
        0,
        status,
        &clear,
        &history,
        history_count,
        scroll_offset, &screen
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
    let mut message = [0u8; MAX_MESSAGE_BYTES];
    let mut line = [0u8; MAX_INPUT];
    let mut cursor = 0;
    let mut commands = [[0u8; MAX_INPUT]; 16];
    let mut command_count = 0usize;
    let mut recall = None;
    let mut draft = [0u8; MAX_INPUT];
    let mut length = 0usize;
    let mut status: &[u8] = b"Ready for a bounded command preview";
    let mut pointer = None;
    let mut clipboard = None;
    let mut clipboard_sequence = 0u64;
    let mut clipboard_pending = None;
    let mut clipboard_press = None;
    let mut job_column = 0usize;
    loop {
        let deadline = jobs.pending().then(|| libwoven::ticks().saturating_add(1));
        if libwoven::wait_any(libwoven::wait::MESSAGE, deadline).is_err() {
            fail(6)
        }
        let was_running = jobs.foreground_pending();
        let mut changed = false;
        let foreground_status = jobs.poll(&mut |foreground, bytes| {
            for &byte in bytes {
                let control = foreground && (screen.control_pending() || byte == 0x1b);
                if foreground && screen.feed(byte) {
                    changed = true;
                    continue;
                }
                if control || byte == b'\r' {
                    continue;
                }
                if job_column == 0 {
                    history[history_count % MAX_ROWS].fill(0);
                    history_count += 1;
                }
                changed = true;
                if byte == b'\n' {
                    job_column = 0;
                    continue;
                }
                let row = (history_count - 1) % MAX_ROWS;
                history[row][job_column] = match byte {
                    b' '..=b'~' => byte,
                    b'\t' => b' ',
                    _ => b'?',
                };
                job_column = (job_column + 1) % MAX_INPUT;
            }
        });
        if was_running && !jobs.foreground_pending() {
            screen.leave();
            status = if foreground_status.is_some_and(|status| status != 0) {
                b"Foreground command failed"
            } else {
                b"Foreground command finished"
            };
            changed = true;
        }
        if changed {
            scroll_offset = 0;
            if !render_terminal!(&window, pointer, &line[..length], cursor, status, &clear,
                &history, history_count, scroll_offset, &screen) {
                fail(9)
            }
        }
        if let Ok((message_length, sender)) = libwoven::message_receive(&mut message) {
            if sender != shell {
                if let Some((request, operation, owner)) = clipboard_pending {
                    if owner != sender {
                        continue;
                    }
                    if let Ok(text) = desktop_services::clipboard_response(&message[..message_length], request) {
                        clipboard_pending = None;
                        if operation == 2 {
                            for byte in text.iter().copied().filter(|byte| (b' '..=b'~').contains(byte)) {
                                if length == MAX_INPUT {
                                    break;
                                }
                                line.copy_within(cursor..length, cursor + 1);
                                line[cursor] = byte;
                                cursor += 1;
                                length += 1;
                            }
                            status = b"Pasted from desktop clipboard";
                        } else {
                            status = b"Copied to desktop clipboard";
                        }
                        if !render_terminal!(&window, pointer, &line[..length], cursor, status,
                            &clear, &history, history_count, scroll_offset, &screen) {
                            fail(9)
                        }
                    }
                }
                continue;
            }
            if message.get(..message_length.min(4)) == Some(&b"WCLS"[..]) {
                break;
            }
            if message.get(..message_length) == Some(&b"WCAN"[..]) {
                clear.cancel_pointer();
                clipboard_press = None;
                if !render_terminal!(
                    &window,
                    pointer,
                    &line[..length],
                    cursor,
                    status,
                    &clear,
                    &history,
                    history_count,
                    scroll_offset, &screen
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
                            &line[..length],
                            cursor,
                            status,
                            &clear,
                            &history,
                            history_count,
                            scroll_offset, &screen
                        ) {
                            let previous = core::mem::replace(&mut window, resized);
                            screen.resize(window.width() as usize, window.height() as usize);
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
                    &line[..length],
                    cursor,
                    status,
                    &clear,
                    &history,
                    history_count,
                    scroll_offset, &screen
                ) {
                    fail(9)
                }
                let _ = libwoven::print("WovenTerminal: pointer updated\n");
                continue;
            }
            if message.get(..4) == Some(&b"WPBT"[..]) && message_length == 10 && message[4] == 0 {
                let local_x = u16::from_le_bytes([message[6], message[7]]);
                let local_y = u16::from_le_bytes([message[8], message[9]]);
                let pointer_pressed = message[5] != 0;
                pointer = Some((local_x, local_y));
                let clipboard_control = if (6..38).contains(&local_y) {
                    if (COPY_X..COPY_X + CLIPBOARD_BUTTON_WIDTH).contains(&local_x) {
                        Some(1)
                    } else if (PASTE_X..PASTE_X + CLIPBOARD_BUTTON_WIDTH).contains(&local_x) {
                        Some(2)
                    } else {
                        None
                    }
                } else {
                    None
                };
                if screen.active() {
                    continue;
                }
                if pointer_pressed {
                    clipboard_press = clipboard_control;
                } else if let Some(operation) = clipboard_press.take().filter(|id| Some(*id) == clipboard_control) {
                    if clipboard.is_none() {
                        clipboard = clipboard_endpoint();
                    }
                    let input = if operation == 1 { &line[..length] } else { &[] };
                    clipboard_sequence = clipboard_sequence.wrapping_add(1);
                    clipboard_pending = clipboard.and_then(|(endpoint, owner)| {
                        clipboard_request(endpoint, clipboard_sequence, operation, input)
                            .map(|request| (request, operation, owner))
                    });
                    status = if clipboard_pending.is_some() {
                        b"Waiting for desktop clipboard"
                    } else {
                        b"Clipboard unavailable"
                    };
                }
                if clear.pointer(i32::from(local_x), i32::from(local_y), pointer_pressed) {
                    length = 0;
                    cursor = 0;
                    recall = None;
                    history_count = 0;
                    job_column = 0;
                    scroll_offset = 0;
                    status = b"Input and history cleared by pointer control";
                    let _ = libwoven::print("WovenTerminal: pointer cleared\n");
                }
                if !render_terminal!(
                    &window,
                    pointer,
                    &line[..length],
                    cursor,
                    status,
                    &clear,
                    &history,
                    history_count,
                    scroll_offset, &screen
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
            } else if message_length == 1 && (b' '..=b'~').contains(&message[0]) {
                Some((gui_protocol::key::ASCII, Some(message[0])))
            } else {
                None
            };
            if let Some((code, ascii)) = key {
                if screen.active() && jobs.foreground_pending() {
                    use gui_protocol::key;
                    let ascii = [ascii.unwrap_or(0)];
                    let input: &[u8] = match code {
                        key::ASCII if ascii[0] == 3 => {
                            jobs.interrupt();
                            continue;
                        }
                        key::ASCII if ascii[0] != 0 => &ascii,
                        key::ENTER => b"\r",
                        key::BACKSPACE => b"\x7f",
                        key::TAB => b"\t",
                        key::ARROW_UP => b"\x1b[A",
                        key::ARROW_DOWN => b"\x1b[B",
                        key::ARROW_RIGHT => b"\x1b[C",
                        key::ARROW_LEFT => b"\x1b[D",
                        key::HOME => b"\x1b[H",
                        key::END => b"\x1b[F",
                        key::PAGE_UP => b"\x1b[5~",
                        key::PAGE_DOWN => b"\x1b[6~",
                        key::DELETE => b"\x1b[3~",
                        _ => continue,
                    };
                    jobs.send_input(input);
                    continue;
                }
                let mut presented_output = false;
                match code {
                    gui_protocol::key::ENTER => {
                        if jobs.foreground_pending() || length == 0 {
                            continue;
                        }
                        job_column = 0;
                        let slot = command_count % commands.len();
                        commands[slot].fill(0);
                        commands[slot][..length].copy_from_slice(&line[..length]);
                        command_count += 1;
                        recall = None;
                        let command = parse(&line[..length]);
                        if command == Command::Quit {
                            jobs.shutdown();
                            drop(window);
                            libwoven::exit(0)
                        }
                        let used = length;
                        let slot = history_count % MAX_ROWS;
                        history[slot].copy_from_slice(&line);
                        history[slot][used..].fill(0);
                        history_count += 1;

                        let first_output_row = history_count;
                        let mut column = 0usize;
                        history[history_count % MAX_ROWS].fill(0);
                        let mut escape = crate::ansi::Parser::new();
                        let mut sequence = [0; 32];
                        let mut sequence_len = 0;
                        let mut append = |bytes: &[u8]| {
                            use crate::ansi::Action;
                            for &byte in bytes {
                                if screen.feed(byte) {
                                    continue;
                                }
                                if byte == 0x1b {
                                    sequence_len = 1;
                                    sequence[0] = byte;
                                } else if sequence_len != 0 && sequence_len < sequence.len() {
                                    sequence[sequence_len] = byte;
                                    sequence_len += 1;
                                }
                                let action = escape.process(byte);
                                let row = &mut history[history_count % MAX_ROWS];
                                match action {
                                    Action::ClearScreen(2 | 3) => {
                                        history.fill([0; MAX_INPUT]);
                                        history_count = 0;
                                        column = 0;
                                    }
                                    Action::Newline | Action::NextLine | Action::Index => {
                                        history_count += 1;
                                        history[history_count % MAX_ROWS].fill(0);
                                        column = 0;
                                    }
                                    Action::CarriageReturn | Action::CursorHome(_, _) => column = 0,
                                    Action::Backspace | Action::CursorLeft(1) => {
                                        column = column.saturating_sub(1);
                                    }
                                    Action::ClearLine(0) => row[column..].fill(0),
                                    Action::ClearLine(2) => {
                                        row.fill(0);
                                        column = 0;
                                    }
                                    Action::Print(_) | Action::Tab | Action::Sgr(_, _) | Action::Reset => {
                                        let single = [match byte {
                                            b' '..=b'~' => byte,
                                            b'\t' => b' ',
                                            _ => b'?',
                                        }];
                                        let text = if matches!(action, Action::Sgr(_, _) | Action::Reset) {
                                            &sequence[..sequence_len]
                                        } else {
                                            &single
                                        };
                                        if column + text.len() > MAX_INPUT {
                                            history_count += 1;
                                            history[history_count % MAX_ROWS].fill(0);
                                            column = 0;
                                        }
                                        history[history_count % MAX_ROWS][column..column + text.len()]
                                            .copy_from_slice(text);
                                        column += text.len();
                                    }
                                    _ => {}
                                }
                                if !matches!(action, Action::None) {
                                    sequence_len = 0;
                                }
                            }
                        };
                        let result = crate::run_with_jobs(command, &mut jobs, &mut append);
                        if result != 0 && history_count == first_output_row && column == 0 {
                            let text = b"Command failed";
                            history[history_count % MAX_ROWS][..text.len()].copy_from_slice(text);
                            column = text.len();
                        }
                        if column != 0 || history[history_count % MAX_ROWS][0] != 0 {
                            history_count += 1;
                        }
                        presented_output = result == 0 && history_count > first_output_row;
                        request_title(shell, result, &line[..used]);
                        status = if jobs.foreground_pending() {
                            b"Foreground command running"
                        } else if result == 0 {
                            b"Command executed; result shown in window title"
                        } else {
                            b"Command failed; result shown in window title"
                        };
                        length = 0;
                        cursor = 0;
                        scroll_offset = 0;
                    }
                    gui_protocol::key::BACKSPACE => {
                        if cursor > 0 {
                            line.copy_within(cursor..length, cursor - 1);
                            cursor -= 1;
                            length -= 1;
                        }
                        status = b"Editing command";
                    }
                    gui_protocol::key::DELETE if cursor < length => {
                        line.copy_within(cursor + 1..length, cursor);
                        length -= 1;
                    }
                    gui_protocol::key::ARROW_LEFT => cursor = cursor.saturating_sub(1),
                    gui_protocol::key::ARROW_RIGHT => cursor = (cursor + 1).min(length),
                    gui_protocol::key::HOME => cursor = 0,
                    gui_protocol::key::END => cursor = length,
                    gui_protocol::key::ARROW_UP | gui_protocol::key::ARROW_DOWN => {
                        if command_count != 0 && (recall.is_some() || code == gui_protocol::key::ARROW_UP) {
                            if recall.is_none() {
                                draft.fill(0);
                                draft[..length].copy_from_slice(&line[..length]);
                            }
                            let position = recall.unwrap_or(command_count);
                            let position = if code == gui_protocol::key::ARROW_UP {
                                position.saturating_sub(1).max(command_count.saturating_sub(commands.len()))
                            } else {
                                (position + 1).min(command_count)
                            };
                            recall = (position < command_count).then_some(position);
                            line = recall.map_or(draft, |index| commands[index % commands.len()]);
                            length = command_length(&line);
                            cursor = length;
                        }
                    }
                    gui_protocol::key::PAGE_UP => {
                        if scroll_offset + 1 < history_count.min(MAX_ROWS) {
                            scroll_offset += 1;
                        }
                        status = b"Scrolled up";
                    }
                    gui_protocol::key::PAGE_DOWN => {
                        scroll_offset = scroll_offset.saturating_sub(1);
                        status = b"Scrolled down";
                    }
                    gui_protocol::key::TAB => {
                        let mut completed = [0u8; MAX_INPUT];
                        if let Some(count) = complete(&line[..length], &mut completed) {
                            line[..count].copy_from_slice(&completed[..count]);
                            length = count;
                            cursor = length;
                        }
                        status = b"Tab completed a builtin";
                    }
                    gui_protocol::key::ASCII => {
                        if let Some(byte) = ascii {
                            if byte == 0x03 {
                                jobs.interrupt();
                            } else if byte == 0x16 {
                                if clipboard.is_none() {
                                    clipboard = clipboard_endpoint();
                                }
                                clipboard_sequence = clipboard_sequence.wrapping_add(1);
                                clipboard_pending = clipboard.and_then(|(endpoint, owner)| {
                                    clipboard_request(endpoint, clipboard_sequence, 2, &[])
                                        .map(|request| (request, 2, owner))
                                });
                                status = if clipboard_pending.is_some() {
                                    b"Waiting for desktop clipboard"
                                } else {
                                    b"Clipboard unavailable"
                                };
                            } else if (b' '..=b'~').contains(&byte) && length < MAX_INPUT {
                                line.copy_within(cursor..length, cursor + 1);
                                line[cursor] = byte;
                                cursor += 1;
                                length += 1;
                                status = b"Editing command";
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
                    &line[..length],
                    cursor,
                    status,
                    &clear,
                    &history,
                    history_count,
                    scroll_offset, &screen
                ) {
                    fail(9)
                }
                if presented_output {
                    let _ = libwoven::print("WovenTerminal: output presented\n");
                }
                let _ = libwoven::print("WovenTerminal: input updated\n");
            }
        }
    }
    jobs.shutdown();
    drop(window);
    libwoven::exit(0)
}

fn command_length(line: &[u8; MAX_INPUT]) -> usize {
    line.iter().position(|byte| *byte == 0).unwrap_or(MAX_INPUT)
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


