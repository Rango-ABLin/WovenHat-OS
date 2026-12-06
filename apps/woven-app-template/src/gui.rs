use libwoven::layout::Frame;
use libwoven::ui::{Button, Label, Theme};
use libwoven::{rgb, Canvas, GraphicsSurface, InputEvent, Key};

const WIDTH: u32 = 480;
const HEIGHT: u32 = 320;
const BACKGROUND: u32 = rgb(12, 12, 20);
const THEME: Theme = Theme::DARK;
const MAX_SURFACE_WIDTH: usize = 960;
const MAX_SURFACE_HEIGHT: usize = 640;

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
    let mut pointer = None;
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
    canvas.fill_rect(0, 0, width, height, BACKGROUND);
    // Title bar
    canvas.fill_rect(0, 0, width, 24, rgb(22, 22, 36));
    canvas.draw_text_system(8, 6, "App Template", rgb(245, 245, 255));
    // Status bar
    canvas.fill_rect(0, height - 20, width, 20, rgb(14, 14, 24));
    canvas.draw_text_system(8, height as i32 - 16, status, rgb(120, 120, 145));
    // Content
    canvas.draw_text_system(20, 40, "Hello, WovenHat!", rgb(245, 245, 255));
    // Cursor
    if let Some((x, y)) = pointer {
        canvas.fill_rect(x as i32, y as i32, 2, 2, rgb(255, 255, 255));
    }
    window.write_canvas(&canvas)
}
