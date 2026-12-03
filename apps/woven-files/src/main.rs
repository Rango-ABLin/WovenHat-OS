#![no_std]
#![no_main]

use core::panic::PanicInfo;

use libwoven::layout::Frame;
use libwoven::ui::{Button, Label, TextField, Theme};
use libwoven::{rgb, Args, Canvas, GraphicsSurface, InputEvent, Key};

#[panic_handler]
fn panic(_: &PanicInfo) -> ! {
    libwoven::exit(101)
}

libwoven::entry!(main);

const MAX_ENTRIES: usize = 256;
const MAX_PREVIEW: usize = 4096;

const WIDTH: u32 = 440;
const HEIGHT: u32 = 300;
const BG: u32 = rgb(18, 18, 28);
const SIDEBAR_BG: u32 = rgb(24, 24, 36);
const TOOLBAR_BG: u32 = rgb(28, 28, 42);
const PANEL_BG: u32 = rgb(22, 22, 34);
const STATUS_BG: u32 = rgb(20, 20, 32);
const SELECTION: u32 = rgb(0, 100, 180);
const HOVER_COLOR: u32 = rgb(45, 45, 65);
const TEXT: u32 = rgb(235, 235, 245);
const TEXT_DIM: u32 = rgb(130, 130, 155);
const ACCENT: u32 = rgb(0, 140, 220);
const FOLDER_COLOR: u32 = rgb(230, 190, 60);
const FILE_COLOR: u32 = rgb(100, 160, 230);
const SUCCESS: u32 = rgb(80, 200, 120);
const WARNING: u32 = rgb(230, 180, 50);
const ERROR: u32 = rgb(230, 80, 80);
const BORDER: u32 = rgb(60, 60, 80);

const THEME: Theme = Theme::DARK;
const MAX_PATH: usize = 512;
const MAX_NAME: usize = 255;
const MAX_SURFACE_WIDTH: usize = 960;
const MAX_SURFACE_HEIGHT: usize = 720;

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

fn fill_rounded(canvas: &mut Canvas<'_>, x: i32, y: i32, width: usize, height: usize, color: u32) {
    canvas.fill_rect(x, y, width, height, color);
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
    filter: [u8; 64],
    filter_len: usize,
    view_mode: u8, // 0 = details, 1 = icons
    sort_mode: u8, // 0 = name, 1 = type, 2 = size
    entry_count: usize,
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
            filter: [0; 64],
            filter_len: 0,
            view_mode: 0,
            sort_mode: 0,
            entry_count: 0,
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
        self.count_entries();
        if path == "/usb" || path.starts_with("/usb/") {
            let prefix = b"WovenFiles: location ";
            let mut message = [0; MAX_PATH + 32];
            let end = prefix.len() + len;
            message[..prefix.len()].copy_from_slice(prefix);
            message[prefix.len()..end].copy_from_slice(&self.path[..len]);
            message[end] = b'\n';
            if let Ok(text) = core::str::from_utf8(&message[..=end]) {
                let _ = libwoven::print(text);
            }
        }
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

    fn count_entries(&mut self) {
        let mut name = [0u8; 255];
        let mut count = 0usize;
        let mut index = 0usize;
        while libwoven::read_dir(self.location(), index, &mut name).is_ok() {
            count += 1;
            index += 1;
        }
        self.entry_count = count;
    }

    fn read_preview(&mut self, path: &str) -> bool {
        self.preview_len = 0;
        let Ok(file) = libwoven::open(path) else {
            if path.starts_with("/usb/") {
                let _ = libwoven::print("WovenFiles: USB preview open failed\n");
            }
            return false;
        };
        let result = libwoven::read_all(file, &mut self.preview);
        let _ = libwoven::close(file);
        let Ok(length) = result else {
            if path.starts_with("/usb/") {
                let _ = libwoven::print("WovenFiles: USB preview read failed\n");
            }
            return false;
        };
        self.preview_len = length.min(MAX_PREVIEW);
        if path.starts_with("/usb/") {
            let checksum = self.preview[..self.preview_len]
                .iter()
                .fold(0x811c9dc5u32, |hash, &byte| {
                    (hash ^ u32::from(byte)).wrapping_mul(0x01000193)
                });
            let mut digits = [0; 20];
            let digest = libwoven::format_u64(u64::from(checksum), &mut digits);
            let prefix = b"WovenFiles: USB preview fnv1a=";
            let mut message = [0; 64];
            let end = prefix.len() + digest.len();
            message[..prefix.len()].copy_from_slice(prefix);
            message[prefix.len()..end].copy_from_slice(digest);
            message[end] = b'\n';
            if let Ok(text) = core::str::from_utf8(&message[..=end]) {
                let _ = libwoven::print(text);
            }
        }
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

    fn selected_path(&self) -> &str {
        core::str::from_utf8(&self.selected_name[..self.selected_name_len]).unwrap_or("")
    }

    fn full_selected_path(&self) -> ([u8; MAX_PATH], usize) {
        let loc = self.location();
        let mut full = [0u8; MAX_PATH];
        let mut fl = loc.len();
        full[..fl].copy_from_slice(loc.as_bytes());
        if !loc.ends_with('/') {
            full[fl] = b'/';
            fl += 1;
        }
        let name_len = self.selected_name_len.min(MAX_PATH - fl);
        full[fl..fl + name_len].copy_from_slice(&self.selected_name[..name_len]);
        fl += name_len;
        (full, fl)
    }

    fn matches_filter(&self, name: &[u8]) -> bool {
        if self.filter_len == 0 {
            return true;
        }
        let filter = &self.filter[..self.filter_len];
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
    let (full, fl) = nav.full_selected_path();
    if let Ok(p) = core::str::from_utf8(&full[..fl]) {
        if libwoven::unlink(p).is_ok() {
            *status = "Deleted successfully";
            nav.selected = usize::MAX;
            nav.selected_name_len = 0;
            nav.preview_len = 0;
            nav.count_entries();
        } else {
            *status = "Delete failed";
        }
    }
}

fn create_folder(nav: &mut Navigation, status: &mut &'static str) {
    let loc = nav.location();
    let name = b"New Folder";
    let (full, fl) = path_join(loc, name);
    if let Ok(p) = core::str::from_utf8(&full[..fl]) {
        if libwoven::mkdir(p).is_ok() {
            *status = "Folder created";
            nav.count_entries();
        } else {
            *status = "Create failed (may exist)";
        }
    }
}

fn create_file(nav: &mut Navigation, status: &mut &'static str) {
    let loc = nav.location();
    let name = b"New File.txt";
    let (full, fl) = path_join(loc, name);
    if let Ok(p) = core::str::from_utf8(&full[..fl]) {
        // Try to create by writing empty content
        if let Ok(f) = libwoven::open(p) {
            let _ = libwoven::close(f);
            *status = "File exists";
        } else {
            // Can't create new files via open; report
            *status = "New file (use --write)";
        }
    }
}

fn rename_selected(nav: &mut Navigation, status: &mut &'static str, new_name: &[u8]) {
    if nav.selected_name_len == 0 {
        *status = "No file selected";
        return;
    }
    let loc = nav.location();
    let (old_full, old_fl) = nav.full_selected_path();
    let (new_full, new_fl) = path_join(loc, new_name);
    if let (Ok(old), Ok(new)) = (core::str::from_utf8(&old_full[..old_fl]), core::str::from_utf8(&new_full[..new_fl])) {
        if libwoven::rename(old, new).is_ok() {
            *status = "Renamed";
            let len = new_name.len().min(MAX_NAME);
            nav.selected_name[..len].copy_from_slice(&new_name[..len]);
            nav.selected_name_len = len;
            nav.count_entries();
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
    let (full, fl) = nav.full_selected_path();
    let Ok(src) = core::str::from_utf8(&full[..fl]) else {
        *status = "Invalid path";
        return;
    };
    let Ok(file) = libwoven::open(src) else {
        *status = "Cannot open source";
        return;
    };
    let mut buf = [0u8; 4096];
    let n = match libwoven::read(file, &mut buf) {
        Ok(n) => n,
        Err(_) => {
            let _ = libwoven::close(file);
            *status = "Read failed";
            return;
        }
    };
    let _ = libwoven::close(file);

    // Build destination name with " (copy)" suffix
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
    let loc = nav.location();
    let (dst_full, dst_fl) = path_join(loc, &dst_name[..dl]);
    if let Ok(dst) = core::str::from_utf8(&dst_full[..dst_fl]) {
        // Try to open or create destination
        if let Ok(f) = libwoven::open(dst) {
            if libwoven::write_file_all(f, &buf[..n]).is_ok() {
                let _ = libwoven::close(f);
                *status = "Copied";
                nav.count_entries();
                return;
            }
            let _ = libwoven::close(f);
        }
        *status = "Copy: cannot write destination";
    }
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
    canvas.fill_rect(0, 0, w as usize, h as usize, BG);

    // Title bar with gradient effect
    canvas.fill_rect(0, 0, w as usize, 32, TOOLBAR_BG);
    canvas.fill_rect(0, 31, w as usize, 1, ACCENT);

    // App icon (colored square)
    canvas.fill_rect(8, 6, 20, 20, ACCENT);
    canvas.draw_text_system(12, 10, "F", TEXT);
    canvas.draw_text_system(32, 8, "WovenFiles", TEXT);
    canvas.draw_text_system(32, 20, "File Explorer", TEXT_DIM);

    // Toolbar
    canvas.fill_rect(0, 32, w as usize, 30, TOOLBAR_BG);
    canvas.fill_rect(0, 61, w as usize, 1, BORDER);

    // Toolbar buttons
    let btn_y = 36;
    let btn_h = 22;
    let buttons = [("New", 8i32), ("Delete", 72), ("Rename", 144), ("Copy", 216), ("Up", 280), ("Refresh", 344)];
    for (label, x) in &buttons {
        canvas.fill_rect(*x, btn_y, 60, btn_h as usize, HOVER_COLOR);
        stroke_rect(canvas, *x, btn_y, 60, btn_h as usize, BORDER);
        canvas.draw_text_system(*x + 4, btn_y + 6, label, TEXT);
    }

    // Sidebar
    let sidebar_w = 180i32;
    let sidebar_top = 62;
    let sidebar_h = h - sidebar_top - 28;
    canvas.fill_rect(0, sidebar_top, sidebar_w as usize, sidebar_h as usize, SIDEBAR_BG);
    canvas.fill_rect(sidebar_w, sidebar_top, 1, sidebar_h as usize, BORDER);

    // Sidebar header
    canvas.draw_text_system(12, 70, "QUICK ACCESS", ACCENT);
    canvas.fill_rect(8, 90, (sidebar_w - 16) as usize, 22, HOVER_COLOR);
    canvas.fill_rect(8, 90, 3, 22, ACCENT);
    canvas.draw_text_system(16, 96, "Mounted files", TEXT);
    canvas.draw_text_system(16, 118, "USB drives", TEXT_DIM);
    canvas.draw_text_system(16, 140, "Recent", TEXT_DIM);

    // Sidebar places
    canvas.draw_text_system(12, 170, "PLACES", ACCENT);
    canvas.draw_text_system(16, 190, "  /mnt", TEXT_DIM);
    canvas.draw_text_system(16, 206, "  /usb", TEXT_DIM);

    if view.navigation.location() == "/usb" {
        canvas.draw_text_system(12, 226, "USB status", ACCENT);
        let mut bytes = [0; 1024];
        if let Ok(file) = libwoven::open("/usb-status.txt") {
            let read = libwoven::read(file, &mut bytes);
            let _ = libwoven::close(file);
            if let Ok(length) = read {
                let status = core::str::from_utf8(&bytes[..length]).unwrap_or("");
                let lines = ((sidebar_top + sidebar_h - 244) / 12).max(0) as usize;
                for (row, line) in status.lines().filter(|line| line.is_ascii()).take(lines).enumerate() {
                    let line = &line[..line.len().min(26)];
                    canvas.draw_text_system(12, 244 + row as i32 * 12, line, TEXT);
                }
            }
        } else {
            canvas.draw_text_system(12, 244, "Status unavailable", TEXT_DIM);
        }
    }

    // Address bar
    let addr_x = sidebar_w + 8;
    let addr_y = 66;
    let addr_w = (w - sidebar_w - 16) as usize;
    canvas.fill_rect(addr_x, addr_y, addr_w, 20, PANEL_BG);
    stroke_rect(canvas, addr_x, addr_y, addr_w, 20, BORDER);
    // Breadcrumb
    canvas.draw_text_system(addr_x + 6, addr_y + 4, view.navigation.location(), TEXT);

    // Column headers
    let content_x = sidebar_w + 8;
    let content_y = 92;
    let content_w = (w - sidebar_w - 16) as usize;
    canvas.fill_rect(content_x, content_y, content_w, 20, TOOLBAR_BG);
    canvas.draw_text_system(content_x + 8, content_y + 4, "Name", TEXT);
    canvas.draw_text_system(w - 105, content_y + 4, "Type", TEXT);
    canvas.fill_rect(content_x, content_y + 19, content_w, 1, BORDER);

    // File list
    let list_y = content_y + 22;
    let row_h = 22;
    let max_rows = ((h - list_y - 80) / row_h) as usize;
    let mut name_buf = [0u8; 255];
    let mut shown = 0usize;
    for index in view.navigation.first..MAX_ENTRIES {
        if shown >= max_rows {
            break;
        }
        match libwoven::read_dir(view.navigation.location(), index, &mut name_buf) {
            Ok((length, is_dir)) => {
                if !view.navigation.matches_filter(&name_buf[..length]) {
                    continue;
                }
                let row_y = list_y + (shown as i32) * row_h;
                if shown == view.selected {
                    canvas.fill_rect(content_x, row_y, content_w, row_h as usize, SELECTION);
                } else if shown % 2 == 1 {
                    canvas.fill_rect(content_x, row_y, content_w, row_h as usize, PANEL_BG);
                }

                // File icon
                let icon_color = if is_dir { FOLDER_COLOR } else { FILE_COLOR };
                let icon_x = content_x + 4;
                canvas.fill_rect(icon_x, row_y + 3, 16, 16, icon_color);
                canvas.draw_text_system(icon_x + 4, row_y + 6, if is_dir { "D" } else { "F" }, BG);

                // Name
                let text = core::str::from_utf8(&name_buf[..length]).unwrap_or("?");
                canvas.draw_text_system(content_x + 26, row_y + 6, text, TEXT);

                // Type
                let type_str = if is_dir { "Folder" } else { "File" };
                canvas.draw_text_system(w - 105, row_y + 6, type_str, TEXT_DIM);

                shown += 1;
            }
            Err(_) => break,
        }
    }
    if shown == 0 {
        canvas.draw_text_system(content_x + 8, list_y + 4, "This folder is empty", TEXT_DIM);
    }

    // Status bar
    let status_y = h - 28;
    canvas.fill_rect(0, status_y, w as usize, 28, STATUS_BG);
    canvas.fill_rect(0, status_y, w as usize, 1, BORDER);
    let status_text = if view.navigation.selected_name_len > 0 {
        core::str::from_utf8(&view.navigation.selected_name[..view.navigation.selected_name_len]).unwrap_or("?")
    } else {
        view.status
    };
    canvas.draw_text_system(12, status_y + 8, status_text, TEXT);
    // Entry count
    let mut buf = [0u8; 16];
    let count_str = libwoven::format_u64(view.navigation.entry_count as u64, &mut buf);
    canvas.draw_text_system(w - 120, status_y + 8, "Items:", TEXT_DIM);
    canvas.draw_text_system(w - 70, status_y + 8, core::str::from_utf8(count_str).unwrap_or("?"), TEXT);

    // Preview pane (if file selected and has preview)
    if view.navigation.preview_len > 0 {
        let preview_y = status_y - 60;
        canvas.fill_rect(content_x, preview_y, content_w, 50, PANEL_BG);
        stroke_rect(canvas, content_x, preview_y, content_w, 50, BORDER);
        canvas.draw_text_system(content_x + 4, preview_y + 4, "Preview:", ACCENT);
        let preview = core::str::from_utf8(&view.navigation.preview[..view.navigation.preview_len])
            .ok()
            .filter(|text| {
                !text.chars().any(|ch| ch.is_control() && !matches!(ch, '\n' | '\r' | '\t'))
            })
            .map(|text| text.lines().next().unwrap_or(""))
            .unwrap_or("Binary file");
        let advance = libwoven::font::ADVANCE as usize * libwoven::font::SCALE as usize;
        let cells = content_w.saturating_sub(8) / advance;
        let end = preview.char_indices().nth(cells).map_or(preview.len(), |(index, _)| index);
        canvas.draw_text_system(content_x + 4, preview_y + 24, &preview[..end], TEXT_DIM);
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
    let n = match libwoven::read(file, &mut buf) {
        Ok(n) => n,
        Err(_) => {
            let _ = libwoven::close(file);
            return 1;
        }
    };
    let _ = libwoven::close(file);

    let mut dst_name = [0u8; MAX_NAME];
    let sl = src.len().min(MAX_NAME);
    dst_name[..sl].copy_from_slice(&src.as_bytes()[..sl]);
    let suffix = b" (copy)";
    let mut dl = sl;
    for &b in suffix {
        if dl < MAX_NAME {
            dst_name[dl] = b;
            dl += 1;
        }
    }

    if let Ok(dst_file) = libwoven::open(dst) {
        let _ = libwoven::close(dst_file);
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

    if !render_files!(&window, None, false, status, selected, &navigation) {
        fail(4);
    }

    if window.share_with(shell).is_err() {
        fail(5);
    }
    const TITLE: &[u8] = b"Files";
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
                if length >= 5 {
                    let key = message[4];
                    match key {
                        b'u' | b'U' => navigation.up(),
                        b'n' | b'N' => create_folder(&mut navigation, &mut status),
                        b'd' | b'D' => delete_selected(&mut navigation, &mut status),
                        b'r' | b'R' => { navigation.count_entries(); }
                        _ => {}
                    }
                    let _ = render_files!(&window, pointer, pointer_pressed, status, selected, &navigation);
                }
            } else if message.get(..4) == Some(&b"WPBT"[..]) && length == 10 && message[4] == 0 {
                let x = u16::from_le_bytes([message[6], message[7]]);
                let y = u16::from_le_bytes([message[8], message[9]]);
                pointer = Some((x, y));
                pointer_pressed = message[5] != 0;
                if pointer_pressed {
                    if x < 180 && ((112..134).contains(&y) || (200..222).contains(&y)) {
                        navigation.open("/usb");
                        selected = usize::MAX;
                    } else if x < 180 && ((90..112).contains(&y) || (184..200).contains(&y)) {
                        navigation.open("/mnt");
                        selected = usize::MAX;
                    } else if x >= 188 && y >= 114 {
                        let index = navigation.first + usize::from((y - 114) / 22);
                        let mut name = [0u8; 255];
                        if let Ok((len, is_dir)) = libwoven::read_dir(navigation.location(), index, &mut name) {
                            if is_dir {
                                let base = navigation.location();
                                let separator = usize::from(!base.ends_with('/'));
                                if base.len() + separator + len <= MAX_PATH {
                                    let (path, length) = path_join(base, &name[..len]);
                                    if let Ok(path) = core::str::from_utf8(&path[..length]) {
                                        navigation.open(path);
                                        selected = usize::MAX;
                                    }
                                }
                            } else {
                                navigation.select_entry(index, &name[..len], false);
                                selected = index;
                            }
                        }
                    }
                }
                let _ = render_files!(&window, pointer, pointer_pressed, status, selected, &navigation);
            } else if message.get(..4) == Some(&b"WPMV"[..]) && length == 8 {
                let x = u16::from_le_bytes([message[4], message[5]]);
                let y = u16::from_le_bytes([message[6], message[7]]);
                pointer = Some((x, y));
                let _ = render_files!(&window, pointer, pointer_pressed, status, selected, &navigation);
            }
        }
    }
    libwoven::exit(0)
}

fn parse_u64(bytes: &[u8]) -> Option<u64> {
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
