use libwoven::layout::Frame;
use libwoven::ui::{Button, Label, TextField, Theme};
use libwoven::{Canvas, GraphicsSurface, InputEvent, Key, rgb};

const WIDTH: u32 = 640;
const HEIGHT: u32 = 480;
const BACKGROUND: u32 = rgb(16, 19, 23);
const POINTER_MARKER: u32 = rgb(255, 80, 80);
const THEME: Theme = Theme::DARK;
const BUTTON_X: i32 = 250;
const BUTTON_Y: i32 = 145;
const BUTTON_WIDTH: usize = 80;
const BUTTON_HEIGHT: usize = 20;
const PANEL_X: i32 = 12;
const PANEL_Y: i32 = 12;
const PANEL_WIDTH: usize = 336;
const PANEL_HEIGHT: usize = 216;
const PATH_X: i32 = 22;
const PATH_Y: i32 = 170;
const PATH_WIDTH: usize = 130;
const ACTION_Y: i32 = 190;
const ACTION_WIDTH: usize = 74;
const MAX_PATH: usize = 240;
const MAX_ENTRIES: usize = 64;
const MAX_SURFACE_WIDTH: usize = 1280;
const MAX_SURFACE_HEIGHT: usize = 800;

struct PixelBuffer(core::cell::UnsafeCell<[u32; MAX_SURFACE_WIDTH * MAX_SURFACE_HEIGHT]>);

// SAFETY: the update GUI is single-threaded and owns this buffer exclusively.
unsafe impl Sync for PixelBuffer {}

static CANVAS_PIXELS: PixelBuffer = PixelBuffer(core::cell::UnsafeCell::new(
    [0; MAX_SURFACE_WIDTH * MAX_SURFACE_HEIGHT],
));

fn fail(code: u64) -> ! {
    let _ = libwoven::print("WovenUpdate: failure\n");
    libwoven::exit(code)
}

fn stroke_rect(canvas: &mut Canvas<'_>, x: i32, y: i32, width: usize, height: usize, color: u32) {
    canvas.fill_rect(x, y, width, 1, color);
    canvas.fill_rect(x, y + height as i32 - 1, width, 1, color);
    canvas.fill_rect(x, y, 1, height, color);
    canvas.fill_rect(x + width as i32 - 1, y, 1, height, color);
}

fn update_count() -> usize {
    let mut name = [0u8; libwoven::MAX_NAME];
    let mut count = 0usize;
    for index in 0..MAX_ENTRIES {
        match libwoven::read_dir("/updates", index, &mut name) {
            Ok((_, directory)) if !directory => count += 1,
            Ok(_) => {}
            Err(_) => break,
        }
    }
    count
}

struct UpdateView<'a, 'b> {
    refresh: &'a Button<'b>,
    path: &'a TextField<MAX_PATH>,
    query: &'a Button<'b>,
    stage: &'a Button<'b>,
    activate_a: &'a Button<'b>,
    activate_b: &'a Button<'b>,
    status: &'a str,
}

fn draw_update(
    canvas: &mut Canvas<'_>,
    pointer: Option<(u16, u16)>,
    pressed: bool,
    refresh_count: u32,
    view: &UpdateView<'_, '_>,
) {
    canvas.fill_rect(0, 0, canvas.width(), canvas.height(), BACKGROUND);
    canvas.fill_rect(PANEL_X, PANEL_Y, PANEL_WIDTH, PANEL_HEIGHT, THEME.surface);
    stroke_rect(canvas, PANEL_X, PANEL_Y, PANEL_WIDTH, PANEL_HEIGHT, THEME.accent);
    Label::new(
        Frame::new(PANEL_X + 10, PANEL_Y + 8, 180, 16),
        "WovenUpdate",
    )
    .draw(canvas, THEME);
    Label::new(
        Frame::new(PANEL_X + 10, PANEL_Y + 38, 180, 16),
        "Update preflight",
    )
    .draw(
        canvas,
        Theme {
            text: THEME.accent,
            ..THEME
        },
    );
    canvas.draw_text_system(PANEL_X + 10, PANEL_Y + 58, "Candidate packages", THEME.text);
    let mut digits = [0u8; 20];
    let count_text = libwoven::format_u64(update_count() as u64, &mut digits);
    if let Ok(text) = core::str::from_utf8(count_text) {
        canvas.draw_text_system(PANEL_X + 130, PANEL_Y + 58, text, THEME.accent);
    }
    canvas.draw_text_system(PANEL_X + 10, PANEL_Y + 92, "/updates", THEME.text);
    canvas.draw_text_system(PANEL_X + 10, PANEL_Y + 124, view.status, THEME.accent);
    canvas.draw_text_system(PANEL_X + 10, PANEL_Y + 158, "Candidate path", THEME.text);
    view.path.draw(canvas, THEME);
    let _ = refresh_count;
    view.refresh.draw(canvas, THEME);
    view.query.draw(canvas, THEME);
    view.stage.draw(canvas, THEME);
    view.activate_a.draw(canvas, THEME);
    view.activate_b.draw(canvas, THEME);
    if let Some((x, y)) = pointer {
        canvas.fill_rect(
            i32::from(x).saturating_sub(2),
            i32::from(y).saturating_sub(2),
            5,
            5,
            if pressed { THEME.text } else { POINTER_MARKER },
        );
    }
}

fn render(
    window: &GraphicsSurface,
    pointer: Option<(u16, u16)>,
    pressed: bool,
    refresh_count: u32,
    view: &UpdateView<'_, '_>,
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
    draw_update(&mut canvas, pointer, pressed, refresh_count, view);
    window.write_canvas(&canvas).is_ok()
}

macro_rules! render_update {
    ($window:expr, $pointer:expr, $pressed:expr, $count:expr, $refresh:expr, $path:expr, $query:expr, $stage:expr, $a:expr, $b:expr, $status:expr) => {{
        let view = UpdateView {
            refresh: $refresh,
            path: $path,
            query: $query,
            stage: $stage,
            activate_a: $a,
            activate_b: $b,
            status: $status,
        };
        render($window, $pointer, $pressed, $count, &view)
    }};
}

fn send_resize(window: &GraphicsSurface, shell: libwoven::process::Id) -> bool {
    let mut response = [0u8; 16];
    response[..4].copy_from_slice(b"WRSZ");
    response[4..12].copy_from_slice(&window.handle().to_le_bytes());
    response[12..14].copy_from_slice(&(window.width() as u16).to_le_bytes());
    response[14..].copy_from_slice(&(window.height() as u16).to_le_bytes());
    libwoven::message_send(shell, &response).is_ok()
}

/// Open a bounded update console through WovenShell. Privileged work is
/// delegated to the `woven.update` service; this window holds no storage
/// authority.
pub fn run(shell: Option<&[u8]>) -> ! {
    let Some(shell) = shell.and_then(parse_u64).map(libwoven::process::Id) else {
        fail(7)
    };
    let mut window = GraphicsSurface::create(WIDTH, HEIGHT).unwrap_or_else(|_| fail(1));
    let mut refresh = Button::new(
        Frame::new(
            BUTTON_X,
            BUTTON_Y,
            BUTTON_WIDTH as i32,
            BUTTON_HEIGHT as i32,
        ),
        "Refresh",
    );
    let mut path = TextField::<MAX_PATH>::new(Frame::new(PATH_X, PATH_Y, PATH_WIDTH as i32, 20));
    let mut query = Button::new(
        Frame::new(PATH_X, ACTION_Y, ACTION_WIDTH as i32, BUTTON_HEIGHT as i32),
        "Query",
    );
    let mut stage = Button::new(
        Frame::new(PATH_X + 82, ACTION_Y, ACTION_WIDTH as i32, BUTTON_HEIGHT as i32),
        "Stage",
    );
    let mut activate_a = Button::new(
        Frame::new(PATH_X + 164, ACTION_Y, ACTION_WIDTH as i32, BUTTON_HEIGHT as i32),
        "Activate A",
    );
    let mut activate_b = Button::new(
        Frame::new(PATH_X + 246, ACTION_Y, ACTION_WIDTH as i32, BUTTON_HEIGHT as i32),
        "Activate B",
    );
    let mut status = "Service status unknown";
    if !render_update!(&window, None, false, 0, &refresh, &path, &query, &stage, &activate_a, &activate_b, status) {
        fail(3)
    }
    if window.share_with(shell).is_err() {
        fail(4)
    }
    const TITLE: &[u8] = b"Update";
    let mut open = [0u8; 16 + TITLE.len()];
    open[..4].copy_from_slice(b"WOPN");
    open[4..12].copy_from_slice(&window.handle().to_le_bytes());
    open[12..14].copy_from_slice(&(WIDTH as u16).to_le_bytes());
    open[14..16].copy_from_slice(&(HEIGHT as u16).to_le_bytes());
    open[16..].copy_from_slice(TITLE);
    if libwoven::message_send(shell, &open).is_err()
        || libwoven::message_send(shell, b"WCAP\x01").is_err()
    {
        fail(5)
    }
    let _ = libwoven::print("WovenUpdate: window opened\n");
    let mut message = [0u8; 64];
    let mut pointer = None;
    let mut pointer_pressed = false;
    let mut refresh_count = 0u32;
    loop {
        if libwoven::wait_any(libwoven::wait::MESSAGE, None).is_err() {
            fail(6)
        }
        if let Ok((length, sender)) = libwoven::message_receive(&mut message) {
            if sender != shell {
                continue;
            }
            if message.get(..length.min(4)) == Some(&b"WCLS"[..]) {
                break;
            }
            if message.get(..length) == Some(&b"WCAN"[..]) {
                refresh.cancel_pointer();
                pointer_pressed = false;
                if !render_update!(&window, pointer, pointer_pressed, refresh_count, &refresh, &path, &query, &stage, &activate_a, &activate_b, status) {
                    fail(8)
                }
                continue;
            }
            if message.get(..4) == Some(&b"WSIZ"[..]) && length == 8 {
                let width = u32::from(u16::from_le_bytes([message[4], message[5]]))
                    .min(MAX_SURFACE_WIDTH as u32);
                let height = u32::from(u16::from_le_bytes([message[6], message[7]]))
                    .min(MAX_SURFACE_HEIGHT as u32);
                if let Ok(resized) = GraphicsSurface::create(width, height) {
                    if resized.share_with(shell).is_ok() && send_resize(&resized, shell) {
                        if render_update!(&resized, pointer, pointer_pressed, refresh_count, &refresh, &path, &query, &stage, &activate_a, &activate_b, status) {
                            let previous = core::mem::replace(&mut window, resized);
                            drop(previous);
                            let _ = libwoven::print("WovenUpdate: window resized\n");
                        } else {
                            drop(resized);
                        }
                    } else {
                        drop(resized);
                    }
                }
            } else if message.get(..4) == Some(&b"WPMV"[..]) && length == 8 {
                pointer = Some((
                    u16::from_le_bytes([message[4], message[5]]),
                    u16::from_le_bytes([message[6], message[7]]),
                ));
                if let Some((x, y)) = pointer {
                    refresh.pointer_move(i32::from(x), i32::from(y));
                    query.pointer_move(i32::from(x), i32::from(y));
                    stage.pointer_move(i32::from(x), i32::from(y));
                    activate_a.pointer_move(i32::from(x), i32::from(y));
                    activate_b.pointer_move(i32::from(x), i32::from(y));
                    path.pointer(i32::from(x), i32::from(y), false);
                }
                if !render_update!(&window, pointer, pointer_pressed, refresh_count, &refresh, &path, &query, &stage, &activate_a, &activate_b, status) {
                    fail(8)
                }
                let _ = libwoven::print("WovenUpdate: pointer updated\n");
            } else if message.get(..4) == Some(&b"WPBT"[..]) && length == 10 && message[4] == 0 {
                pointer_pressed = message[5] != 0;
                let local_x = u16::from_le_bytes([message[6], message[7]]);
                let local_y = u16::from_le_bytes([message[8], message[9]]);
                pointer = Some((local_x, local_y));
                let _ = path.pointer(i32::from(local_x), i32::from(local_y), pointer_pressed);
                if refresh.pointer(i32::from(local_x), i32::from(local_y), pointer_pressed) {
                    refresh_count = refresh_count.saturating_add(1);
                    let _ = libwoven::print("WovenUpdate: pointer refreshed\n");
                }
                if query.pointer(i32::from(local_x), i32::from(local_y), pointer_pressed) {
                    apply(&mut status, libwoven::update_ipc::Operation::Query, "", crate::client::no_slot());
                }
                if stage.pointer(i32::from(local_x), i32::from(local_y), pointer_pressed) {
                    apply(&mut status, libwoven::update_ipc::Operation::Stage, path.as_str(), crate::client::no_slot());
                }
                if activate_a.pointer(i32::from(local_x), i32::from(local_y), pointer_pressed) {
                    apply(&mut status, libwoven::update_ipc::Operation::Activate, "", 0);
                }
                if activate_b.pointer(i32::from(local_x), i32::from(local_y), pointer_pressed) {
                    apply(&mut status, libwoven::update_ipc::Operation::Activate, "", 1);
                }
                if !render_update!(&window, pointer, pointer_pressed, refresh_count, &refresh, &path, &query, &stage, &activate_a, &activate_b, status) {
                    fail(8)
                }
                let _ = libwoven::print("WovenUpdate: pointer updated\n");
            } else if message.get(..4) == Some(&b"WKEY"[..]) && length >= 5 && message[4] == 2 {
                if path.handle(InputEvent::Key(Key::Backspace)) {
                    let _ = render_update!(&window, pointer, pointer_pressed, refresh_count, &refresh, &path, &query, &stage, &activate_a, &activate_b, status);
                }
            } else if length == 1
                && message[0].is_ascii_graphic()
                && path.handle(InputEvent::Key(Key::Char(message[0] as char)))
            {
                let _ = render_update!(&window, pointer, pointer_pressed, refresh_count, &refresh, &path, &query, &stage, &activate_a, &activate_b, status);
            }
        }
    }
    drop(window);
    libwoven::exit(0)
}

fn apply(
    status: &mut &str,
    operation: libwoven::update_ipc::Operation,
    source: &str,
    slot: u8,
) {
    match crate::client::call(operation, source, slot, 1) {
        Ok(value) => {
            *status = "Transaction accepted";
            let _ = libwoven::print("WovenUpdate: transaction accepted value=");
            let mut digits = [0u8; 20];
            if let Ok(text) = core::str::from_utf8(libwoven::format_u64(value, &mut digits)) {
                let _ = libwoven::print(text);
            }
            let _ = libwoven::print("\n");
        }
        Err(code) => {
            *status = crate::client::status_text(code);
            let _ = libwoven::print("WovenUpdate: transaction failed: ");
            let _ = libwoven::print(status);
            let _ = libwoven::print("\n");
        }
    }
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
