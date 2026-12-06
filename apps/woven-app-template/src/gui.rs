use libwoven::layout::Frame;
use libwoven::ui::{Button, Label, Theme};
use libwoven::{rgb, Canvas, GraphicsSurface, InputEvent, Key};

// ---- Window dimensions ----
const WIDTH: u32 = 640;
const HEIGHT: u32 = 480;
const BACKGROUND: u32 = rgb(10, 10, 18);
const THEME: Theme = Theme::DARK;

// ---- Layout constants ----
const TITLE_BAR_HEIGHT: i32 = 32;
const STATUS_BAR_HEIGHT: i32 = 24;
const SIDEBAR_WIDTH: i32 = 160;
const CONTENT_PADDING: i32 = 16;
const TOOLBAR_HEIGHT: i32 = 36;

// ---- Colors (WovenHat identity) ----
const BG: u32 = rgb(10, 10, 18);
const SIDEBAR_BG: u32 = rgb(16, 16, 28);
const TOOLBAR_BG: u32 = rgb(20, 20, 34);
const PANEL_BG: u32 = rgb(14, 14, 24);
const STATUS_BG: u32 = rgb(12, 12, 22);
const TITLE_BG: u32 = rgb(18, 18, 32);
const SELECTION: u32 = rgb(0, 80, 160);
const HOVER_COLOR: u32 = rgb(32, 32, 52);
const TEXT: u32 = rgb(245, 245, 255);
const TEXT_DIM: u32 = rgb(130, 130, 155);
const ACCENT: u32 = rgb(76, 190, 188);
const SUCCESS: u32 = rgb(80, 200, 120);
const WARNING: u32 = rgb(230, 180, 50);
const ERROR: u32 = rgb(230, 80, 80);
const BORDER: u32 = rgb(45, 45, 70);

// ---- Surface buffer ----
const MAX_SURFACE_WIDTH: usize = 1280;
const MAX_SURFACE_HEIGHT: usize = 800;

struct PixelBuffer(core::cell::UnsafeCell<[u32; MAX_SURFACE_WIDTH * MAX_SURFACE_HEIGHT]>);
unsafe impl Sync for PixelBuffer {}
static CANVAS_PIXELS: PixelBuffer = PixelBuffer(core::cell::UnsafeCell::new(
    [0; MAX_SURFACE_WIDTH * MAX_SURFACE_HEIGHT],
));

pub fn run(shell: Option<&[u8]>) {
    let mut window = match GraphicsSurface::create(WIDTH, HEIGHT) {
        Ok(w) => w,
        Err(_) => return,
    };
    let Some(shell) = shell else { return; };
    if window.share_with(shell).is_err() { return; }
    if libwoven::message_send(shell, b"WOPN").is_err() { return; }
    if libwoven::message_send(shell, b"WCAP\x01").is_err() { return; }
    if libwoven::message_send(shell, libwoven::gui_protocol::OPT_IN).is_err() { return; }

    let mut scratch = [0u8; MAX_SURFACE_WIDTH * MAX_SURFACE_HEIGHT * 4];
    let mut pointer: Option<(u16, u16)> = None;
    let mut pointer_pressed = false;
    let mut status = "Ready";

    // Initial render
    let _ = render(&window, &mut scratch, pointer, pointer_pressed, status);

    loop {
        let mut message = [0u8; 256];
        if let Ok((length, sender)) = libwoven::message_receive(&mut message) {
            if sender != shell { continue; }
            if message.get(..length) == Some(&b"WCLS"[..]) { break; }
            if message.get(..4) == Some(&b"WSIZ"[..]) && length == 8 {
                let width = u32::from(u16::from_le_bytes([message[4], message[5]]));
                let height = u32::from(u16::from_le_bytes([message[6], message[7]]));
                if let Ok(resized) = GraphicsSurface::create(width, height) {
                    if render(&resized, &mut scratch, pointer, pointer_pressed, status)
                        && resized.share_with(shell).is_ok() {
                        window = resized;
                    }
                }
            } else if let Some((code, ascii)) = libwoven::gui_protocol::decode_key(&message[..length]) {
                use libwoven::gui_protocol::key;
                match (code, ascii) {
                    (key::ASCII, Some(b'q' | b'Q')) => break,
                    _ => {}
                }
                if let Some(key) = ascii {
                    match key {
                        _ => {}
                    }
                }
                let _ = render(&window, &mut scratch, pointer, pointer_pressed, status);
            } else if length == 10 && &message[..4] == b"WPBT" && message[4] == 0 {
                let x = u16::from_le_bytes([message[6], message[7]]);
                let y = u16::from_le_bytes([message[8], message[9]]);
                pointer = Some((x, y));
                pointer_pressed = message[5] == 1;
                let _ = render(&window, &mut scratch, pointer, pointer_pressed, status);
            }
        }
    }
    libwoven::exit(0)
}

fn render(window: &GraphicsSurface, scratch: &mut [u8], pointer: Option<(u16, u16)>, pointer_pressed: bool, status: &str) -> bool {
    let width = window.width() as usize;
    let height = window.height() as usize;
    let mut canvas = Canvas::new(scratch, width, height, width);

    // Background
    canvas.fill_rect(0, 0, width, height, BACKGROUND);

    // Title bar
    canvas.fill_rect(0, 0, width, TITLE_BAR_HEIGHT as usize, TITLE_BG);
    canvas.fill_rect(0, TITLE_BAR_HEIGHT as usize, width, 1, BORDER);
    canvas.draw_text_system(12, 8, "App Template", TEXT);

    // Sidebar
    let sidebar_w = SIDEBAR_WIDTH.min(width as i32 / 3);
    canvas.fill_rect(0, TITLE_BAR_HEIGHT, sidebar_w as usize, height as usize - TITLE_BAR_HEIGHT as usize - STATUS_BAR_HEIGHT as usize, SIDEBAR_BG);
    canvas.fill_rect(sidebar_w as usize, TITLE_BAR_HEIGHT as usize, 1, (height as i32 - TITLE_BAR_HEIGHT - STATUS_BAR_HEIGHT) as usize, BORDER);

    // Sidebar items
    let items = ["Home", "Files", "Settings", "Help"];
    let mut sy = TITLE_BAR_HEIGHT + 12;
    for item in &items {
        canvas.fill_rect(8, sy, (sidebar_w - 16) as usize, 24, PANEL_BG);
        canvas.draw_text_system(16, sy + 6, item, TEXT_DIM);
        sy += 28;
    }

    // Toolbar
    let toolbar_y = TITLE_BAR_HEIGHT;
    let toolbar_x = sidebar_w + 8;
    let toolbar_w = width as i32 - sidebar_w - 16;
    canvas.fill_rect(toolbar_x as usize, toolbar_y as usize, toolbar_w as usize, TOOLBAR_HEIGHT as usize, TOOLBAR_BG);
    canvas.draw_text_system(toolbar_x + 8, toolbar_y + 10, "Toolbar", TEXT_DIM);

    // Content area
    let content_x = sidebar_w + 8;
    let content_y = TITLE_BAR_HEIGHT + TOOLBAR_HEIGHT;
    let content_w = width as i32 - sidebar_w - 16;
    let content_h = height as i32 - TITLE_BAR_HEIGHT - TOOLBAR_HEIGHT - STATUS_BAR_HEIGHT;
    canvas.fill_rect(content_x as usize, content_y as usize, content_w as usize, content_h as usize, PANEL_BG);
    canvas.draw_text_system(content_x + 16, content_y + 16, "Welcome to WovenHat!", TEXT);
    canvas.draw_text_system(content_x + 16, content_y + 36, "This is a template app.", TEXT_DIM);
    canvas.draw_text_system(content_x + 16, content_y + 56, "Customize this area for your app.", TEXT_DIM);

    // Status bar
    canvas.fill_rect(0, (height as i32 - STATUS_BAR_HEIGHT) as usize, width, STATUS_BAR_HEIGHT as usize, STATUS_BG);
    canvas.fill_rect(0, (height as i32 - STATUS_BAR_HEIGHT) as usize, width, 1, BORDER);
    canvas.draw_text_system(8, height as i32 - 16, status, TEXT_DIM);

    // Cursor
    if let Some((x, y)) = pointer {
        canvas.fill_rect(x as i32, y as i32, 2, 2, rgb(255, 255, 255));
        canvas.fill_rect(x as i32 + 2, y as i32, 2, 2, rgb(255, 255, 255));
        canvas.fill_rect(x as i32, y as i32 + 2, 2, 2, rgb(255, 255, 255));
    }

    window.write_canvas(&canvas)
}
