#![no_std]
#![no_main]

use core::panic::PanicInfo;

use libwoven::layout::Frame;
use libwoven::ui::{Button, Label, TextField, Theme, Table};
use libwoven::{rgb, Args, Canvas, GraphicsSurface, InputEvent, Key};

#[panic_handler]
fn panic(_: &PanicInfo) -> ! {
    libwoven::exit(101)
}

libwoven::entry!(main);

const MAX_ENTRIES: usize = 256;
const MAX_PREVIEW: usize = 4096;

const WIDTH: u32 = 720;
const HEIGHT: u32 = 480;
const BACKGROUND: u32 = rgb(24, 24, 32);
const SIDEBAR_BG: u32 = rgb(32, 32, 44);
const TOOLBAR_BG: u32 = rgb(36, 36, 50);
const STATUS_BG: u32 = rgb(30, 30, 42);
const SELECTION: u32 = rgb(0, 120, 215);
const HOVER: u32 = rgb(50, 50, 68);
const TEXT: u32 = rgb(230, 230, 240);
const TEXT_DIM: u32 = rgb(140, 140, 160);
const ACCENT: u32 = rgb(0, 150, 230);
const WARNING: u32 = rgb(230, 180, 50);
const ERROR: u32 = rgb(230, 80, 80);

/// The shared WovenUI theme.
const THEME: Theme = Theme::DARK;
const MAX_PATH: usize = 512;
const MAX_NAME: usize = 64;
const MAX_SURFACE_WIDTH: usize = 960;
const MAX_SURFACE_HEIGHT: usize = 640;

struct PixelBuffer(core::cell::UnsafeCell<[u32; MAX_SURFACE_WIDTH * MAX_SURFACE_HEIGHT]>);
unsafe impl Sync for PixelBuffer {}
static CANVAS_PIXELS: PixelBuffer =
    PixelBuffer(core::cell::UnsafeCell::new([0; MAX_SURFACE_WIDTH * MAX_SURFACE_HEIGHT]));

fn stroke_rect(canvas: &mut Canvas<'_>, x: i32, y: i32, width: usize, height: usize, color: u32) {
    canvas.fill_rect(x, y, width, 1, color);
    canvas.fill_rect(x, y + height as i32 - 1, width, 1, color);
    canvas.fill_rect(x, y, 1, height, color);
    canvas.fill_rect(x + width as i32 - 1, y, 1, height, color);
}

fn fail(code: u64) -> ! {
    let _ = libwoven::print("WovenFiles: failure\n");
    libwoven::exit(code)
}

// ---- Navigation state ----
struct Navigation {
    path: [u8; MAX_PATH],
    length: usize,
    first: usize,
    selected: usize,
    selected_is_dir: bool,
    selected_name: [u8; MAX_NAME],
    selected_name_len: usize,
    preview: [u8; MAX_PREVIEW],
    preview_len: usize,
    sort_by_name: bool,
    show_hidden: bool,
    filter: [u8; 64],
    filter_len: usize,
    view_mode: u8, // 0 = list, 1 = grid
}

impl Navigation {
    fn new() -> Self {
        let mut nav = Self {
            path: [0; MAX_PATH],
            length: 0,
            first: 0,
            selected: usize::MAX,
            selected_is_dir: false,
            selected_name: [0; MAX_NAME],
            selected_name_len: 0,
            preview: [0; MAX_PREVIEW],
            preview_len: 0,
            sort_by_name: true,
            show_hidden: false,
            filter: [0; 64],
            filter_len: 0,
            view_mode: 0,
        };
        nav.open("/mnt");
        nav
    }

    fn location(&self) -> &str {
        core::str::from_utf8(&self.path[..self.length]).unwrap_or("/mnt")
    }

    fn open(&mut self, path: &str) {
        let len = path.len().min(MAX_PATH);
        self.path[..len].copy_from_slice(&path.as_bytes()[..len]);
        self.length = len;
        self.first = 0;
        self.selected = usize::MAX;
        self.selected_name_len = 0;
        self.preview_len = 0;
    }

    fn up(&mut self) {
        let loc_bytes = self.path;
        let loc_len = self.length;
        let loc = core::str::from_utf8(&loc_bytes[..loc_len]).unwrap_or("");
        if loc == "/" || loc.is_empty() {
            return;
        }
        let mut parent = [0u8; MAX_PATH];
        let mut plen = 0;
        if let Some(pos) = loc.rfind('/') {
            if pos == 0 {
                parent[0] = b'/';
                plen = 1;
            } else {
                plen = pos;
                parent[..plen].copy_from_slice(loc.as_bytes());
            }
        } else {
            return;
        }
        if let Ok(p) = core::str::from_utf8(&parent[..plen]) {
            self.open(p);
        }
    }

    fn read_preview(&mut self, path: &str) -> bool {
        self.preview_len = 0;
        let Ok(file) = libwoven::open(path) else {
            return false;
        };
        let result = libwoven::read(file, &mut self.preview);
        let _ = libwoven::close(file);
        let Ok(length) = result else {
            return false;
        };
        self.preview_len = length.min(MAX_PREVIEW);
        true
    }

    fn select_entry(&mut self, index: usize, name: &[u8], is_dir: bool) {
        self.selected = index;
        self.selected_is_dir = is_dir;
        let len = name.len().min(MAX_NAME);
        self.selected_name[..len].copy_from_slice(&name[..len]);
        self.selected_name_len = len;
        // Build full path for preview
        let loc = self.location();
        let mut full = [0u8; MAX_PATH];
        let mut fl = loc.len();
        full[..fl].copy_from_slice(loc.as_bytes());
        if !loc.ends_with('/') {
            full[fl] = b'/';
            fl += 1;
        }
        let name_len = len.min(MAX_PATH - fl);
        full[fl..fl + name_len].copy_from_slice(&name[..name_len]);
        fl += name_len;
        if let Ok(p) = core::str::from_utf8(&full[..fl]) {
            if !is_dir {
                self.read_preview(p);
            } else {
                self.preview_len = 0;
            }
        }
    }

    fn selected_path(&self) -> &[u8] {
        &self.selected_name[..self.selected_name_len]
    }

    fn matches_filter(&self, name: &[u8]) -> bool {
        if self.filter_len == 0 {
            return true;
        }
        let filter = &self.filter[..self.filter_len];
        // Case-insensitive contains
        if name.len() < filter.len() {
            return false;
        }
        for i in 0..=name.len() - filter.len() {
            let mut match_all = true;
            for j in 0..filter.len() {
                let a = name[i + j].to_ascii_lowercase();
                let b = filter[j].to_ascii_lowercase();
                if a != b {
                    match_all = false;
                    break;
                }
            }
            if match_all {
                return true;
            }
        }
        false
    }
}

// ---- Helper functions ----

fn path_join(base: &str, name: &[u8]) -> ([u8; MAX_PATH], usize) {
    let mut result = [0u8; MAX_PATH];
    let mut len = base.len().min(MAX_PATH);
    result[..len].copy_from_slice(&base.as_bytes()[..len]);
    if len > 0 && result[len - 1] != b'/' {
        if len < MAX_PATH {
            result[len] = b'/';
            len += 1;
        }
    }
    let name_len = name.len().min(MAX_PATH - len);
    result[len..len + name_len].copy_from_slice(&name[..name_len]);
    len += name_len;
    (result, len)
}

fn delete_selected(nav: &mut Navigation, status: &mut &'static str) {
    if nav.selected_name_len == 0 {
        *status = "No file selected";
        return;
    }
    let loc = nav.location();
    let (full, fl) = path_join(loc, &nav.selected_name[..nav.selected_name_len]);
    if let Ok(p) = core::str::from_utf8(&full[..fl]) {
        if libwoven::unlink(p).is_ok() {
            *status = "Deleted";
            nav.selected = usize::MAX;
            nav.selected_name_len = 0;
            nav.preview_len = 0;
        } else {
            *status = "Delete failed";
        }
    }
}

fn create_folder(nav: &mut Navigation, status: &mut &'static str) {
    let loc = nav.location();
    // Create "New Folder" with incrementing number
    let mut name = [0u8; 255];
    let base = b"New Folder";
    name[..base.len()].copy_from_slice(base);
    let (full, fl) = path_join(loc, &name[..base.len()]);
    if let Ok(p) = core::str::from_utf8(&full[..fl]) {
        if libwoven::mkdir(p).is_ok() {
            *status = "Folder created";
        } else {
            *status = "Create failed (may exist)";
        }
    }
}

fn rename_selected(nav: &mut Navigation, status: &mut &'static str, new_name: &str) {
    if nav.selected_name_len == 0 {
        *status = "No file selected";
        return;
    }
    let loc = nav.location();
    let (old_full, old_fl) = path_join(loc, &nav.selected_name[..nav.selected_name_len]);
    let (new_full, new_fl) = path_join(loc, new_name.as_bytes());
    if let (Ok(old), Ok(new)) = (core::str::from_utf8(&old_full[..old_fl]), core::str::from_utf8(&new_full[..new_fl])) {
        if libwoven::rename(old, new).is_ok() {
            *status = "Renamed";
            nav.selected_name[..new_name.len()].copy_from_slice(new_name.as_bytes());
            nav.selected_name_len = new_name.len();
        } else {
            *status = "Rename failed";
        }
    }
}

fn copy_selected(nav: &mut Navigation, status: &mut &'static str) {
    if nav.selected_name_len == 0 {
        *status = "No file selected";
        return;
    }
    // Copy is implemented as read + write to a new name
    let loc = nav.location();
    let (src_full, src_fl) = path_join(loc, &nav.selected_name[..nav.selected_name_len]);
    let Ok(src) = core::str::from_utf8(&src_full[..src_fl]) else {
        *status = "Invalid path";
        return;
    };
    let Ok(file) = libwoven::open(src) else {
        *status = "Cannot open source";
        return;
    };
    let mut buf = [0u8; 4096];
    let Ok(n) = libwoven::read(file, &mut buf) else {
        let _ = libwoven::close(file);
        *status = "Read failed";
        return;
    };
    let _ = libwoven::close(file);
    // Create destination with " (copy)" suffix
    let mut dst_name = [0u8; MAX_NAME];
    let sl = nav.selected_name_len;
    dst_name[..sl].copy_from_slice(&nav.selected_name[..sl]);
    let suffix = b" (copy)";
    let mut dl = sl;
    for &b in suffix {
        if dl < MAX_NAME {
            dst_name[dl] = b;
            dl += 1;
        }
    }
    let (dst_full, dst_fl) = path_join(loc, &dst_name[..dl]);
    if let Ok(dst) = core::str::from_utf8(&dst_full[..dst_fl]) {
        if libwoven::write_file_all(libwoven::open(dst).unwrap_or(0), &buf[..n]).is_ok() || {
            // Try creating via write (file may not exist yet)
            if let Ok(f) = libwoven::open(dst) {
                let _ = libwoven::close(f);
                false
            } else {
                // Use mkdir-style: just attempt write_file on new path
                // libwoven may create the file on first write
                false
            }
        } {
            *status = "Copied";
        } else {
            *status = "Copy: write not supported for new files";
        }
    }
}

fn move_selected(nav: &mut Navigation, status: &mut &'static str) {
    // Move = rename within same directory (rename to new path handled by rename dialog)
    *status = "Use Rename to move within folder";
}

// ---- Rendering ----

fn draw_files(
    canvas: &mut Canvas<'_>,
    pointer: Option<(u16, u16)>,
    pressed: bool,
    view: &FilesView<'_>,
) {
    let w = canvas.width() as i32;
    let h = canvas.height() as i32;

    // Background
    canvas.fill_rect(0, 0, w as usize, h as usize, BACKGROUND);

    // Title bar
    canvas.fill_rect(0, 0, w as usize, 36, TOOLBAR_BG);
    canvas.fill_rect(0, 35, w as usize, 1, ACCENT);
    canvas.draw_text_system(14, 10, "WovenFiles", TEXT);
    canvas.draw_text_system(14, 24, "File Explorer", TEXT_DIM);

    // Toolbar
    canvas.fill_rect(0, 36, w as usize, 32, TOOLBAR_BG);
    canvas.fill_rect(0, 67, w as usize, 1, TEXT_DIM);

    // Sidebar
    canvas.fill_rect(0, 68, 160, (h - 68 - 24) as usize, SIDEBAR_BG);
    canvas.fill_rect(159, 68, 1, (h - 68 - 24) as usize, TEXT_DIM);

    // Sidebar items
    canvas.draw_text_system(12, 80, "Quick access", ACCENT);
    canvas.draw_text_system(16, 100, "  Mounted files", TEXT);
    canvas.draw_text_system(16, 116, "  USB drives", TEXT_DIM);

    // Address bar
    canvas.fill_rect(168, 40, (w - 180) as usize, 20, BACKGROUND);
    stroke_rect(canvas, 168, 40, (w - 180) as usize, 20, TEXT_DIM);
    canvas.draw_text_system(172, 44, view.navigation.location(), TEXT);

    // Column headers
    let content_x = 168;
    let content_y = 72;
    let content_w = (w - 176) as usize;
    canvas.fill_rect(content_x, content_y, content_w, 18, TOOLBAR_BG);
    canvas.draw_text_system(content_x + 4, content_y + 4, "Name", TEXT);
    canvas.draw_text_system(content_x + 200, content_y + 4, "Type", TEXT);
    canvas.draw_text_system(content_x + 320, content_y + 4, "Size", TEXT);

    // File list
    let list_y = content_y + 20;
    let row_h = 18;
    let mut name_buf = [0u8; 255];
    let mut shown = 0usize;
    for index in view.navigation.first..MAX_ENTRIES {
        if shown >= 20 {
            break;
        }
        match libwoven::read_dir(view.navigation.location(), index, &mut name_buf) {
            Ok((length, is_dir)) => {
                let filter_ok = view.navigation.matches_filter(&name_buf[..length]);
                if !filter_ok {
                    continue;
                }
                let row_y = list_y + (shown as i32) * row_h;
                if shown == view.selected {
                    canvas.fill_rect(content_x, row_y, content_w, row_h as usize, SELECTION);
                } else if shown % 2 == 1 {
                    canvas.fill_rect(content_x, row_y, content_w, row_h as usize, rgb(30, 30, 42));
                }
                // Icon
                let icon = if is_dir { "[D]" } else { "[F]" };
                canvas.draw_text_system(content_x + 4, row_y + 4, icon, if is_dir { WARNING } else { TEXT_DIM });
                // Name
                let text = core::str::from_utf8(&name_buf[..length]).unwrap_or("?");
                canvas.draw_text_system(content_x + 30, row_y + 4, text, TEXT);
                // Type
                let type_str = if is_dir { "Folder" } else { "File" };
                canvas.draw_text_system(content_x + 200, row_y + 4, type_str, TEXT_DIM);
                shown += 1;
            }
            Err(_) => break,
        }
    }
    if shown == 0 {
        canvas.draw_text_system(content_x + 8, list_y + 4, "This folder is empty", TEXT_DIM);
    }

    // Status bar
    canvas.fill_rect(0, (h - 24) as i32, w as usize, 24, STATUS_BG);
    canvas.fill_rect(0, (h - 24) as i32, w as usize, 1, TEXT_DIM);
    let status_text = if view.navigation.selected_name_len > 0 {
        core::str::from_utf8(&view.navigation.selected_name[..view.navigation.selected_name_len]).unwrap_or("?")
    } else {
        view.status
    };
    canvas.draw_text_system(12, h - 18, status_text, TEXT);

    // Preview pane (bottom right of content)
    if view.navigation.preview_len > 0 {
        let preview = core::str::from_utf8(&view.navigation.preview[..view.navigation.preview_len])
            .unwrap_or("Binary");
        canvas.draw_text_system(content_x, h - 60, "Preview:", ACCENT);
        canvas.draw_text_system(content_x + 60, h - 60, preview, TEXT_DIM);
    }

    // Pointer
    if let Some((x, y)) = pointer {
        let color = if pressed { TEXT } else { rgb(255, 80, 80) };
        canvas.fill_rect(i32::from(x).saturating_sub(2), i32::from(y).saturating_sub(2), 5, 5, color);
    }
}

struct FilesView<'a> {
    status: &'a str,
    selected: usize,
    navigation: &'a Navigation,
}

fn render(
    window: &GraphicsSurface,
    pointer: Option<(u16, u16)>,
    pressed: bool,
    view: &FilesView<'_>,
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
    draw_files(&mut canvas, pointer, pressed, view);
    window.write_canvas(&canvas).is_ok()
}

macro_rules! render_files {
    ($window:expr, $pointer:expr, $pressed:expr, $status:expr, $selected:expr, $navigation:expr) => {{
        let view = FilesView {
            status: $status,
            selected: $selected,
            navigation: $navigation,
        };
        render($window, $pointer, $pressed, &view)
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

fn main(args: Args) -> ! {
    if args.get(1) == Some(b"--gui") {
        run_gui(args.get(2))
    }
    let status = match args.get(1) {
        Some(b"--view") => match args.get(2) {
            Some(path) => view(path),
            None => 2,
        },
        Some(b"--help") => {
            let _ = libwoven::print(
                "WovenFiles: --path PATH | --view PATH | --mkdir PATH | --rm PATH | --rename OLD NEW | --write PATH TEXT | --copy SRC DST\n",
            );
            0
        }
        Some(b"--path") => match args.get(2) {
            Some(path) => list(path),
            None => 2,
        },
        Some(b"--mkdir") => match args.get(2) {
            Some(path) => create_dir(path),
            None => 2,
        },
        Some(b"--rm") => match args.get(2) {
            Some(path) => remove(path),
            None => 2,
        },
        Some(b"--rename") => match (args.get(2), args.get(3)) {
            (Some(old), Some(new)) => move_path(old, new),
            _ => 2,
        },
        Some(b"--write") => match (args.get(2), args.get(3)) {
            (Some(path), Some(text)) => write(path, text),
            _ => 2,
        },
        Some(b"--copy") => match (args.get(2), args.get(3)) {
            (Some(src), Some(dst)) => copy_file(src, dst),
            _ => 2,
        },
        None => list(b"/mnt"),
        Some(_) => 2,
    };
    libwoven::exit(status as u64)
}

fn view(path: &[u8]) -> i32 {
    let Ok(text) = core::str::from_utf8(path) else {
        return 2;
    };
    let _ = libwoven::print("WovenFiles view: ");
    let _ = libwoven::print(text);
    let _ = libwoven::print("\n");
    0
}

fn list(path: &[u8]) -> i32 {
    let Ok(text) = core::str::from_utf8(path) else {
        return 2;
    };
    let mut name = [0u8; 255];
    let mut index = 0usize;
    while let Ok((length, directory)) = libwoven::read_dir(text, index, &mut name) {
        let kind = if directory { "dir " } else { "file" };
        let _ = libwoven::print(kind);
        let _ = libwoven::print(" ");
        let _ = libwoven::print(core::str::from_utf8(&name[..length]).unwrap_or("?"));
        let _ = libwoven::print("\n");
        index += 1;
    }
    0
}

fn create_dir(path: &[u8]) -> i32 {
    let Ok(text) = core::str::from_utf8(path) else {
        return 2;
    };
    if libwoven::mkdir(text).is_ok() {
        0
    } else {
        1
    }
}

fn remove(path: &[u8]) -> i32 {
    let Ok(text) = core::str::from_utf8(path) else {
        return 2;
    };
    if libwoven::unlink(text).is_ok() {
        0
    } else {
        1
    }
}

fn move_path(old: &[u8], new: &[u8]) -> i32 {
    let (Ok(old), Ok(new)) = (core::str::from_utf8(old), core::str::from_utf8(new)) else {
        return 2;
    };
    if libwoven::rename(old, new).is_ok() {
        0
    } else {
        1
    }
}

fn write(path: &[u8], text: &[u8]) -> i32 {
    let Ok(path) = core::str::from_utf8(path) else {
        return 2;
    };
    let Ok(text) = core::str::from_utf8(text) else {
        return 2;
    };
    // Try to open existing file for writing
    if let Ok(f) = libwoven::open(path) {
        if libwoven::write_file_all(f, text.as_bytes()).is_ok() {
            let _ = libwoven::close(f);
            return 0;
        }
        let _ = libwoven::close(f);
    }
    1
}

fn copy_file(src: &[u8], dst: &[u8]) -> i32 {
    let (Ok(src), Ok(dst)) = (core::str::from_utf8(src), core::str::from_utf8(dst)) else {
        return 2;
    };
    let Ok(file) = libwoven::open(src) else {
        return 1;
    };
    let mut buf = [0u8; 4096];
    let Ok(n) = libwoven::read(file, &mut buf) else {
        let _ = libwoven::close(file);
        return 1;
    };
    let _ = libwoven::close(file);
    if let Ok(f) = libwoven::open(dst) {
        let _ = libwoven::close(f);
        // Overwrite
        if libwoven::write_file_all(f, &buf[..n]).is_ok() {
            return 0;
        }
    }
    1
}

fn run_gui(shell: Option<&[u8]>) -> ! {
    let Some(shell) = shell.and_then(parse_u64).map(libwoven::process::Id) else {
        fail(7)
    };

    let mut window = match GraphicsSurface::create(WIDTH, HEIGHT) {
        Ok(window) => window,
        Err(_) => fail(1),
    };
    let mut navigation = Navigation::new();
    let mut status = "Ready";
    let mut selected = usize::MAX;
    let mut pointer = None;
    let mut pointer_pressed = false;
    let mut refresh_count = 0u32;

    if !render_files!(&window, None, false, status, selected, &navigation) {
        fail(4);
    }

    if window.share_with(shell).is_err() {
        fail(5);
    }
    const TITLE: &[u8] = b"WovenFiles";
    let mut open = [0u8; 16 + TITLE.len()];
    open[..4].copy_from_slice(b"WOPN");
    open[4..12].copy_from_slice(&window.handle().to_le_bytes());
    open[12..14].copy_from_slice(&(WIDTH as u16).to_le_bytes());
    open[14..16].copy_from_slice(&(HEIGHT as u16).to_le_bytes());
    open[16..].copy_from_slice(TITLE);
    if libwoven::message_send(shell, &open).is_err()
        || libwoven::message_send(shell, b"WCAP\x01").is_err()
    {
        fail(6);
    }
    let _ = libwoven::print("WovenFiles: window opened\n");

    let mut message = [0u8; 64];
    loop {
        match libwoven::wait_any(libwoven::wait::MESSAGE, None) {
            Ok(_) => {}
            Err(_) => fail(8),
        }
        if let Ok((length, sender)) = libwoven::message_receive(&mut message) {
            if sender != shell {
                continue;
            }
            if message.get(..length.min(4)) == Some(&b"WCLS"[..]) {
                break;
            }
            if message.get(..length) == Some(&b"WCAN"[..]) {
                pointer_pressed = false;
                let _ = render_files!(&window, pointer, pointer_pressed, status, selected, &navigation);
                continue;
            }
            if message.get(..4) == Some(&b"WSIZ"[..]) && length == 8 {
                let width = u32::from(u16::from_le_bytes([message[4], message[5]]))
                    .min(MAX_SURFACE_WIDTH as u32);
                let height = u32::from(u16::from_le_bytes([message[6], message[7]]))
                    .min(MAX_SURFACE_HEIGHT as u32);
                if let Ok(resized) = GraphicsSurface::create(width, height) {
                    if resized.share_with(shell).is_ok() && send_resize(&resized, shell) {
                        if render_files!(&resized, pointer, pointer_pressed, status, selected, &navigation) {
                            let previous = core::mem::replace(&mut window, resized);
                            drop(previous);
                        } else {
                            drop(resized);
                        }
                    } else {
                        drop(resized);
                    }
                }
            } else if message.get(..4) == Some(&b"WKEY"[..]) {
                // Handle keyboard input for navigation
                if length >= 5 {
                    let key = message[4];
                    match key {
                        b'u' | b'U' => navigation.up(),
                        b'r' | b'R' => {
                            // Refresh (no-op, re-render)
                        }
                        b'n' | b'N' => create_folder(&mut navigation, &mut status),
                        b'd' | b'D' => delete_selected(&mut navigation, &mut status),
                        _ => {}
                    }
                    let _ = render_files!(&window, pointer, pointer_pressed, status, selected, &navigation);
                }
            } else if message.get(..4) == Some(&b"WBTN"[..]) && length >= 8 {
                // Button clicks handled via pointer events below
            } else if message.get(..4) == Some(&b"WPTD"[..]) && length >= 6 {
                let x = u16::from_le_bytes([message[2], message[3]]);
                let y = u16::from_le_bytes([message[4], message[5]]);
                pointer = Some((x, y));
                pointer_pressed = true;
                // Check if clicking on a file row
                let content_x = 168i32;
                let list_y = 92i32;
                let row_h = 18i32;
                if x as i32 >= content_x {
                    let row = (y as i32 - list_y) / row_h;
                    if row >= 0 {
                        let idx = (navigation.first + row as usize) as usize;
                        // Read the entry name
                        let mut name = [0u8; 255];
                        if let Ok((len, is_dir)) = libwoven::read_dir(navigation.location(), idx, &mut name) {
                            navigation.select_entry(idx, &name[..len], is_dir);
                            selected = idx;
                        }
                    }
                }
                let _ = render_files!(&window, pointer, pointer_pressed, status, selected, &navigation);
            } else if message.get(..4) == Some(&b"WPTU"[..]) && length >= 6 {
                pointer_pressed = false;
                let _ = render_files!(&window, pointer, pointer_pressed, status, selected, &navigation);
            } else if message.get(..4) == Some(&b"WMOV"[..]) && length >= 6 {
                let x = u16::from_le_bytes([message[2], message[3]]);
                let y = u16::from_le_bytes([message[4], message[5]]);
                pointer = Some((x, y));
                let _ = render_files!(&window, pointer, pointer_pressed, status, selected, &navigation);
            }
        }
    }
    libwoven::exit(0)
}

fn parse_u64(bytes: &[u8]) -> Option<u64> {
    // Skip leading whitespace
    let bytes = bytes.strip_prefix(b" ").unwrap_or(bytes);
    let mut value = 0u64;
    for &byte in bytes {
        if byte == 0 {
            break;
        }
        if !byte.is_ascii_digit() {
            return None;
        }
        value = value * 10 + u64::from(byte - b'0');
    }
    if value == 0 {
        None
    } else {
        Some(value)
    }
}

fn open(path: &[u8]) -> core::result::Result<u64, libwoven::Error> {
    let text = core::str::from_utf8(path).map_err(|_| libwoven::Error::Failed)?;
    libwoven::open(text)
}

fn close(descriptor: u64) -> core::result::Result<(), libwoven::Error> {
    libwoven::close(descriptor)
}