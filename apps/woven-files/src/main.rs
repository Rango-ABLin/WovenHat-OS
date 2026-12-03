#![no_std]
#![no_main]

use core::panic::PanicInfo;

use libwoven::layout::Frame;
use libwoven::ui::{Button, TextField, Theme};
use libwoven::{rgb, Args, Canvas, GraphicsSurface, InputEvent, Key};

#[panic_handler]
fn panic(_: &PanicInfo) -> ! {
    libwoven::exit(101)
}

libwoven::entry!(main);

// ---- Constants ----
const MAX_ENTRIES: usize = 512;
const MAX_PREVIEW: usize = 8192;
const MAX_PATH: usize = 512;
const MAX_NAME: usize = 255;
const MAX_TABS: usize = 8;
const MAX_SURFACE_WIDTH: usize = 1024;
const MAX_SURFACE_HEIGHT: usize = 768;

const WIDTH: u32 = 1024;
const HEIGHT: u32 = 768;

// ---- Colors (WovenHat identity) ----
const BG: u32 = rgb(12, 12, 20);
const SIDEBAR_BG: u32 = rgb(18, 18, 30);
const TOOLBAR_BG: u32 = rgb(22, 22, 36);
const PANEL_BG: u32 = rgb(16, 16, 28);
const STATUS_BG: u32 = rgb(14, 14, 24);
const TAB_BG: u32 = rgb(26, 26, 40);
const TAB_ACTIVE: u32 = rgb(34, 34, 52);
const SELECTION: u32 = rgb(0, 80, 160);
const HOVER_COLOR: u32 = rgb(36, 36, 56);
const TEXT: u32 = rgb(245, 245, 255);
const TEXT_DIM: u32 = rgb(120, 120, 145);
const ACCENT: u32 = rgb(76, 190, 188);
const FOLDER_COLOR: u32 = rgb(240, 200, 80);
const FILE_COLOR: u32 = rgb(100, 170, 240);
const IMAGE_COLOR: u32 = rgb(240, 120, 180);
const CODE_COLOR: u32 = rgb(120, 220, 120);
const ARCHIVE_COLOR: u32 = rgb(240, 160, 80);
const AUDIO_COLOR: u32 = rgb(180, 120, 240);
const VIDEO_COLOR: u32 = rgb(240, 120, 120);
const DOC_COLOR: u32 = rgb(230, 80, 80);
const SUCCESS: u32 = rgb(80, 200, 120);
const WARNING: u32 = rgb(230, 180, 50);
const ERROR: u32 = rgb(230, 80, 80);
const BORDER: u32 = rgb(40, 40, 60);
const BORDER_LIGHT: u32 = rgb(60, 60, 85);
const TRASH_COLOR: u32 = rgb(140, 140, 160);
const QUICK_ACTION_BG: u32 = rgb(32, 32, 48);

const THEME: Theme = Theme::DARK;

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
    let _ = libwoven::print("WEX: failure\n");
    libwoven::exit(code)
}

// ---- Tab state ----
struct Tab {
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
    entry_count: usize,
    sort_mode: u8,
    view_mode: u8,
    history: [[u8; MAX_PATH]; 16],
    history_len: [usize; 16],
    history_pos: usize,
    history_count: usize,
}

impl Tab {
    fn new(path: &str) -> Self {
        let mut tab = Self {
            path: [0; MAX_PATH], length: 0, first: 0, selected: usize::MAX,
            selected_is_dir: false, selected_name: [0; MAX_NAME], selected_name_len: 0,
            preview: [0; MAX_PREVIEW], preview_len: 0, filter: [0; 64], filter_len: 0,
            entry_count: 0, sort_mode: 0, view_mode: 0,
            history: [[0; MAX_PATH]; 16], history_len: [0; 16], history_pos: 0, history_count: 0,
        };
        tab.open(path);
        tab
    }
    fn location(&self) -> &str { core::str::from_utf8(&self.path[..self.length]).unwrap_or("/mnt") }
    fn open(&mut self, path: &str) {
        if self.length > 0 && self.history_count < 16 {
            let idx = self.history_count;
            self.history[idx][..self.length].copy_from_slice(&self.path[..self.length]);
            self.history_len[idx] = self.length;
            self.history_count += 1;
            self.history_pos = self.history_count;
        }
        let len = path.len().min(MAX_PATH);
        self.path[..len].copy_from_slice(&path.as_bytes()[..len]);
        self.length = len;
        self.first = 0; self.selected = usize::MAX; self.selected_name_len = 0;
        self.preview_len = 0; self.filter_len = 0;
        self.count_entries();
    }
    fn go_back(&mut self) {
        if self.history_pos == 0 { return; }
        self.history_pos -= 1;
        let idx = self.history_pos;
        let len = self.history_len[idx];
        if len > 0 {
            self.path[..len].copy_from_slice(&self.history[idx][..len]);
            self.length = len; self.first = 0; self.selected = usize::MAX;
            self.selected_name_len = 0; self.preview_len = 0; self.count_entries();
        }
    }
    fn go_forward(&mut self) {
        if self.history_pos + 1 >= self.history_count { return; }
        self.history_pos += 1;
        let idx = self.history_pos;
        let len = self.history_len[idx];
        if len > 0 {
            self.path[..len].copy_from_slice(&self.history[idx][..len]);
            self.length = len; self.first = 0; self.selected = usize::MAX;
            self.selected_name_len = 0; self.preview_len = 0; self.count_entries();
        }
    }
    fn up(&mut self) {
        let loc_bytes = self.path; let loc_len = self.length;
        let loc = core::str::from_utf8(&loc_bytes[..loc_len]).unwrap_or("");
        if loc == "/" || loc.is_empty() { return; }
        let mut parent = [0u8; MAX_PATH]; let mut plen = 0;
        if let Some(pos) = loc.rfind('/') {
            if pos == 0 { parent[0] = b'/'; plen = 1; }
            else { plen = pos; parent[..plen].copy_from_slice(loc.as_bytes()); }
        } else { return; }
        if let Ok(p) = core::str::from_utf8(&parent[..plen]) { self.open(p); }
    }
    fn count_entries(&mut self) {
        let mut name = [0u8; 255]; let mut count = 0usize; let mut index = 0usize;
        while libwoven::read_dir(self.location(), index, &mut name).is_ok() { count += 1; index += 1; }
        self.entry_count = count;
    }
    fn read_preview(&mut self, path: &str) -> bool {
        self.preview_len = 0;
        let Ok(file) = libwoven::open(path) else { return false; };
        let result = libwoven::read(file, &mut self.preview);
        let _ = libwoven::close(file);
        let Ok(length) = result else { return false; };
        self.preview_len = length.min(MAX_PREVIEW);
        true
    }
    fn select_entry(&mut self, index: usize, name: &[u8], is_dir: bool) {
        self.selected = index; self.selected_is_dir = is_dir;
        let len = name.len().min(MAX_NAME);
        self.selected_name[..len].copy_from_slice(&name[..len]);
        self.selected_name_len = len;
        let loc = self.location();
        let mut full = [0u8; MAX_PATH]; let mut fl = loc.len();
        full[..fl].copy_from_slice(loc.as_bytes());
        if !loc.ends_with('/') { full[fl] = b'/'; fl += 1; }
        let name_len = len.min(MAX_PATH - fl);
        full[fl..fl + name_len].copy_from_slice(&name[..name_len]);
        fl += name_len;
        if let Ok(p) = core::str::from_utf8(&full[..fl]) {
            if !is_dir { self.read_preview(p); } else { self.preview_len = 0; }
        }
    }
    fn selected_name_str(&self) -> &str { core::str::from_utf8(&self.selected_name[..self.selected_name_len]).unwrap_or("") }
    fn full_selected_path(&self) -> ([u8; MAX_PATH], usize) {
        let loc = self.location();
        let mut full = [0u8; MAX_PATH]; let mut fl = loc.len();
        full[..fl].copy_from_slice(loc.as_bytes());
        if !loc.ends_with('/') { full[fl] = b'/'; fl += 1; }
        let name_len = self.selected_name_len.min(MAX_PATH - fl);
        full[fl..fl + name_len].copy_from_slice(&self.selected_name[..name_len]);
        fl += name_len;
        (full, fl)
    }
    fn matches_filter(&self, name: &[u8], filter: &[u8], filter_len: usize) -> bool {
        if filter_len == 0 { return true; }
        if name.len() < filter_len { return false; }
        for i in 0..=name.len() - filter_len {
            let mut ok = true;
            for j in 0..filter_len {
                if name[i + j].to_ascii_lowercase() != filter[j].to_ascii_lowercase() { ok = false; break; }
            }
            if ok { return true; }
        }
        false
    }
    fn file_type_color(name: &[u8], is_dir: bool) -> u32 {
        if is_dir { return FOLDER_COLOR; }
        if let Some(dot) = name.iter().rposition(|&b| b == b'.') {
            match &name[dot + 1..] {
                b"txt" | b"md" | b"log" | b"cfg" | b"ini" | b"toml" | b"json" | b"xml" | b"html" | b"css" => TEXT,
                b"rs" | b"c" | b"cpp" | b"h" | b"py" | b"js" | b"ts" | b"go" | b"java" | b"rb" => CODE_COLOR,
                b"png" | b"jpg" | b"jpeg" | b"gif" | b"bmp" | b"webp" | b"svg" | b"ico" => IMAGE_COLOR,
                b"zip" | b"tar" | b"gz" | b"7z" | b"rar" | b"xz" | b"bz2" => ARCHIVE_COLOR,
                b"pdf" => DOC_COLOR,
                b"mp3" | b"wav" | b"ogg" | b"flac" | b"aac" | b"m4a" => AUDIO_COLOR,
                b"mp4" | b"avi" | b"mkv" | b"mov" | b"webm" | b"flv" => VIDEO_COLOR,
                b"exe" | b"wapp" | b"bin" | b"elf" => rgb(120, 120, 140),
                _ => FILE_COLOR,
            }
        } else { FILE_COLOR }
    }
    fn file_type_icon(name: &[u8], is_dir: bool) -> &'static str {
        if is_dir { return "DIR"; }
        if let Some(dot) = name.iter().rposition(|&b| b == b'.') {
            match &name[dot + 1..] {
                b"txt" | b"md" | b"log" => "TXT",
                b"rs" => "RS ",
                b"c" | b"cpp" | b"h" => "C  ",
                b"py" => "PY ",
                b"js" | b"ts" => "JS ",
                b"go" => "GO ",
                b"java" | b"rb" => "JV ",
                b"png" | b"jpg" | b"jpeg" | b"gif" | b"bmp" | b"webp" | b"svg" | b"ico" => "IMG",
                b"zip" | b"tar" | b"gz" | b"7z" | b"rar" | b"xz" | b"bz2" => "ZIP",
                b"pdf" => "PDF",
                b"mp3" | b"wav" | b"ogg" | b"flac" | b"aac" | b"m4a" => "AUD",
                b"mp4" | b"avi" | b"mkv" | b"mov" | b"webm" | b"flv" => "VID",
                b"exe" | b"wapp" | b"bin" | b"elf" => "EXE",
                b"html" | b"css" | b"xml" | b"json" | b"toml" | b"cfg" | b"ini" => "WEB",
                _ => "FILE",
            }
        } else { "FILE" }
    }
    fn file_type_ext(name: &[u8], is_dir: bool) -> &'static str {
        if is_dir { return "Folder"; }
        if let Some(dot) = name.iter().rposition(|&b| b == b'.') {
            match &name[dot + 1..] {
                b"txt" | b"md" | b"log" | b"cfg" | b"ini" | b"toml" | b"json" | b"xml" | b"html" | b"css" => "Text",
                b"rs" | b"c" | b"cpp" | b"h" | b"py" | b"js" | b"ts" | b"go" | b"java" | b"rb" => "Code",
                b"png" | b"jpg" | b"jpeg" | b"gif" | b"bmp" | b"webp" | b"svg" | b"ico" => "Image",
                b"zip" | b"tar" | b"gz" | b"7z" | b"rar" | b"xz" | b"bz2" => "Archive",
                b"pdf" => "PDF",
                b"mp3" | b"wav" | b"ogg" | b"flac" | b"aac" | b"m4a" => "Audio",
                b"mp4" | b"avi" | b"mkv" | b"mov" | b"webm" | b"flv" => "Video",
                b"exe" | b"wapp" | b"bin" | b"elf" => "Executable",
                b"html" | b"css" | b"xml" | b"json" | b"toml" | b"cfg" | b"ini" => "Web",
                _ => "File",
            }
        } else { "File" }
    }
}

// ---- Helpers ----

fn path_join(base: &str, name: &[u8]) -> ([u8; MAX_PATH], usize) {
    let mut result = [0u8; MAX_PATH];
    let mut len = base.len().min(MAX_PATH);
    result[..len].copy_from_slice(&base.as_bytes()[..len]);
    if len > 0 && result[len - 1] != b'/' {
        if len < MAX_PATH { result[len] = b'/'; len += 1; }
    }
    let name_len = name.len().min(MAX_PATH - len);
    result[len..len + name_len].copy_from_slice(&name[..name_len]);
    len += name_len;
    (result, len)
}

fn delete_selected(tab: &mut Tab, status: &mut &'static str) {
    if tab.selected_name_len == 0 { *status = "No file selected"; return; }
    let (full, fl) = tab.full_selected_path();
    if let Ok(p) = core::str::from_utf8(&full[..fl]) {
        if libwoven::unlink(p).is_ok() {
            *status = "Deleted";
            tab.selected = usize::MAX;
            tab.selected_name_len = 0;
            tab.preview_len = 0;
            tab.count_entries();
        } else { *status = "Delete failed (may be non-empty dir)"; }
    }
}

fn create_folder(tab: &mut Tab, status: &mut &'static str) {
    let loc = tab.location();
    let name = b"New Folder";
    let (full, fl) = path_join(loc, name);
    if let Ok(p) = core::str::from_utf8(&full[..fl]) {
        if libwoven::mkdir(p).is_ok() { *status = "Folder created"; tab.count_entries(); }
        else { *status = "Create failed (may exist)"; }
    }
}

fn create_file(tab: &mut Tab, status: &mut &'static str) {
    let loc = tab.location();
    let name = b"New File.txt";
    let (full, fl) = path_join(loc, name);
    if let Ok(p) = core::str::from_utf8(&full[..fl]) {
        if let Ok(f) = libwoven::open(p) {
            let _ = libwoven::close(f);
            *status = "File exists";
        } else {
            *status = "New file: use --write CLI";
        }
    }
}

fn rename_selected(tab: &mut Tab, status: &mut &'static str, new_name: &[u8]) {
    if tab.selected_name_len == 0 { *status = "No file selected"; return; }
    let (old_full, old_fl) = tab.full_selected_path();
    let loc = tab.location();
    let (new_full, new_fl) = path_join(loc, new_name);
    if let (Ok(old), Ok(new)) = (core::str::from_utf8(&old_full[..old_fl]), core::str::from_utf8(&new_full[..new_fl])) {
        if libwoven::rename(old, new).is_ok() {
            *status = "Renamed";
            let len = new_name.len().min(MAX_NAME);
            tab.selected_name[..len].copy_from_slice(&new_name[..len]);
            tab.selected_name_len = len;
            tab.count_entries();
        } else { *status = "Rename failed"; }
    }
}

fn copy_selected(tab: &mut Tab, status: &mut &'static str) {
    if tab.selected_name_len == 0 { *status = "No file selected"; return; }
    let (full, fl) = tab.full_selected_path();
    let Ok(src) = core::str::from_utf8(&full[..fl]) else { *status = "Invalid path"; return; };
    let Ok(file) = libwoven::open(src) else { *status = "Cannot open source"; return; };
    let mut buf = [0u8; 4096];
    let n = match libwoven::read(file, &mut buf) {
        Ok(n) => n, Err(_) => { let _ = libwoven::close(file); *status = "Read failed"; return; }
    };
    let _ = libwoven::close(file);
    let mut dst_name = [0u8; MAX_NAME];
    let sl = tab.selected_name_len;
    dst_name[..sl].copy_from_slice(&tab.selected_name[..sl]);
    let suffix = b" (copy)";
    let mut dl = sl;
    for &b in suffix { if dl < MAX_NAME { dst_name[dl] = b; dl += 1; } }
    let loc = tab.location();
    let (dst_full, dst_fl) = path_join(loc, &dst_name[..dl]);
    if let Ok(dst) = core::str::from_utf8(&dst_full[..dst_fl]) {
        if let Ok(f) = libwoven::open(dst) {
            if libwoven::write_file_all(f, &buf[..n]).is_ok() {
                let _ = libwoven::close(f); *status = "Copied"; tab.count_entries(); return;
            }
            let _ = libwoven::close(f);
        }
        *status = "Copy: cannot write destination";
    }
}

fn move_selected(tab: &mut Tab, status: &mut &'static str) {
    if tab.selected_name_len == 0 { *status = "No file selected"; return; }
    let (full, fl) = tab.full_selected_path();
    let Ok(src) = core::str::from_utf8(&full[..fl]) else { *status = "Invalid path"; return; };
    let mut dst_name = [0u8; MAX_NAME];
    let sl = tab.selected_name_len;
    dst_name[..sl].copy_from_slice(&tab.selected_name[..sl]);
    let loc = tab.location();
    let parent = if let Some(pos) = loc.rfind('/') { if pos == 0 { "/" } else { &loc[..pos] } } else { loc };
    let (dst_full, dst_fl) = path_join(parent, &dst_name[..sl]);
    if let Ok(dst) = core::str::from_utf8(&dst_full[..dst_fl]) {
        if let Ok(f) = libwoven::open(src) {
            let mut buf = [0u8; 4096];
            if let Ok(n) = libwoven::read(f, &mut buf) {
                let _ = libwoven::close(f);
                if let Ok(df) = libwoven::open(dst) {
                    if libwoven::write_file_all(df, &buf[..n]).is_ok() {
                        let _ = libwoven::close(df);
                        if libwoven::unlink(src).is_ok() {
                            *status = "Moved";
                            tab.selected = usize::MAX;
                            tab.selected_name_len = 0;
                            tab.preview_len = 0;
                            tab.count_entries();
                            return;
                        }
                    }
                    let _ = libwoven::close(df);
                }
            } else {
                let _ = libwoven::close(f);
            }
        }
        *status = "Move failed";
    }
}

fn trash_selected(tab: &mut Tab, status: &mut &'static str) {
    if tab.selected_name_len == 0 { *status = "No file selected"; return; }
    let (full, fl) = tab.full_selected_path();
    if let Ok(src) = core::str::from_utf8(&full[..fl]) {
        let _ = libwoven::mkdir("/mnt/.trash");
        let mut dst_name = [0u8; MAX_NAME];
        let sl = tab.selected_name_len;
        dst_name[..sl].copy_from_slice(&tab.selected_name[..sl]);
        let (dst_full, dst_fl) = path_join("/mnt/.trash", &dst_name[..sl]);
        if let Ok(dst) = core::str::from_utf8(&dst_full[..dst_fl]) {
            if let Ok(f) = libwoven::open(src) {
                let mut buf = [0u8; 4096];
                if let Ok(n) = libwoven::read(f, &mut buf) {
                    let _ = libwoven::close(f);
                    if let Ok(df) = libwoven::open(dst) {
                        let _ = libwoven::write_file_all(df, &buf[..n]);
                        let _ = libwoven::close(df);
                    }
                    if libwoven::unlink(src).is_ok() {
                        *status = "Moved to trash";
                        tab.selected = usize::MAX;
                        tab.selected_name_len = 0;
                        tab.preview_len = 0;
                        tab.count_entries();
                        return;
                    }
                } else {
                    let _ = libwoven::close(f);
                }
            }
            *status = "Trash failed";
        }
    }
}

// ---- Rendering ----

fn draw_wex(canvas: &mut Canvas<'_>, pointer: Option<(u16, u16)>, pressed: bool, view: &WexView<'_>) {
    let tab = view.tab;
    let w = canvas.width() as i32;
    let h = canvas.height() as i32;

    canvas.fill_rect(0, 0, w as usize, h as usize, BG);

    // Title bar
    canvas.fill_rect(0, 0, w as usize, 32, TOOLBAR_BG);
    canvas.fill_rect(0, 31, w as usize, 1, ACCENT);

    canvas.fill_rect(8, 6, 22, 22, ACCENT);
    canvas.draw_text_system(13, 10, "W", rgb(18, 18, 28));
    canvas.draw_text_system(34, 8, "WovenHat Explorer", TEXT);
    canvas.draw_text_system(34, 22, "WEX", TEXT_DIM);

    // Tab bar
    let tab_y = 34;
    canvas.fill_rect(0, tab_y, w as usize, 24, TAB_BG);
    canvas.fill_rect(0, tab_y + 23, w as usize, 1, BORDER);
    let tab_w = 130;
    for i in 0..view.tab_count {
        let tx = i as i32 * (tab_w + 2) + 4;
        if i == view.active_tab {
            canvas.fill_rect(tx, tab_y + 2, tab_w as usize, 22, TAB_ACTIVE);
            canvas.fill_rect(tx, tab_y + 2, tab_w as usize, 2, ACCENT);
        } else {
            canvas.fill_rect(tx, tab_y + 2, tab_w as usize, 22, TAB_BG);
            stroke_rect(canvas, tx, tab_y + 2, tab_w as usize, 22, BORDER);
        }
        let name = view.tab_names[i];
        canvas.draw_text_system(tx + 6, tab_y + 8, name, TEXT);
        canvas.draw_text_system(tx + tab_w - 14, tab_y + 8, "x", TEXT_DIM);
    }
    let ntx = view.tab_count as i32 * (tab_w + 2) + 4;
    canvas.fill_rect(ntx, tab_y + 2, 24, 22, TAB_BG);
    stroke_rect(canvas, ntx, tab_y + 2, 24, 22, BORDER);
    canvas.draw_text_system(ntx + 8, tab_y + 8, "+", TEXT);

    // Toolbar
    let toolbar_y = 58;
    canvas.fill_rect(0, toolbar_y, w as usize, 30, TOOLBAR_BG);
    canvas.fill_rect(0, toolbar_y + 29, w as usize, 1, BORDER);
    let btn_y = toolbar_y + 3;
    let btn_h = 22usize;
    let buttons = [("New", 8i32), ("Delete", 76), ("Rename", 144), ("Copy", 212), ("Move", 280), ("Trash", 348), ("Up", 416), ("Back", 484), ("Fwd", 552), ("Refresh", 620), ("Grid", 688), ("Sort", 756)];
    for (label, x) in &buttons {
        canvas.fill_rect(*x, btn_y, 64, btn_h, HOVER_COLOR);
        stroke_rect(canvas, *x, btn_y, 64, btn_h, BORDER);
        canvas.draw_text_system(*x + 4, btn_y + 6, label, TEXT);
    }

    // Search bar
    let search_x = w - 200;
    canvas.fill_rect(search_x, toolbar_y + 5, 180, 20, PANEL_BG);
    stroke_rect(canvas, search_x, toolbar_y + 5, 180, 20, BORDER);
    canvas.draw_text_system(search_x + 6, toolbar_y + 9, "Search files...", TEXT_DIM);

    // Sidebar
    let sidebar_w = 190i32;
    let content_top = 88;
    let content_h = h - content_top - 32;
    canvas.fill_rect(0, content_top, sidebar_w as usize, content_h as usize, SIDEBAR_BG);
    canvas.fill_rect(sidebar_w, content_top, 1, content_h as usize, BORDER);

    // Sidebar sections
    let mut sy = content_top + 8;
    canvas.draw_text_system(12, sy, "QUICK ACCESS", ACCENT);
    sy += 18;
    let places = [("Mounted files", true), ("USB drives", false), ("Recent", false), ("Favorites", false), ("Trash", false)];
    for (name, active) in &places {
        let bg = if *active { HOVER_COLOR } else { SIDEBAR_BG };
        canvas.fill_rect(8, sy, (sidebar_w - 16) as usize, 20, bg);
        if *active { canvas.fill_rect(8, sy, 3, 20, ACCENT); }
        let icon_color = if *name == "Trash" { TRASH_COLOR } else if *active { FOLDER_COLOR } else { TEXT_DIM };
        canvas.fill_rect(14, sy + 4, 12, 12, icon_color);
        canvas.draw_text_system(30, sy + 4, name, if *active { TEXT } else { TEXT_DIM });
        sy += 22;
    }

    sy += 6;
    canvas.draw_text_system(12, sy, "PLACES", ACCENT);
    sy += 18;
    let places2 = ["/mnt", "/usb", "/tmp"];
    for place in &places2 {
        canvas.fill_rect(8, sy, (sidebar_w - 16) as usize, 18, SIDEBAR_BG);
        canvas.fill_rect(14, sy + 3, 12, 12, TEXT_DIM);
        canvas.draw_text_system(30, sy + 2, place, TEXT_DIM);
        sy += 20;
    }

    // Main content area
    let content_x = sidebar_w + 8;
    let content_y = content_top + 4;
    let content_w = if view.dual_pane { (w - sidebar_w) / 2 - 12 } else { w - sidebar_w - 16 };
    canvas.fill_rect(content_x, content_y, content_w as usize, 20, TOOLBAR_BG);
    canvas.draw_text_system(content_x + 8, content_y + 4, "Name", TEXT);
    canvas.draw_text_system(content_x + (content_w * 2 / 3) as i32, content_y + 4, "Type", TEXT);
    canvas.draw_text_system(content_x + (content_w - 80) as i32, content_y + 4, "Size", TEXT);
    canvas.fill_rect(content_x, content_y + 19, content_w as usize, 1, BORDER);

    // File list
    let list_y = content_y + 22;
    let row_h = 20;
    let max_rows = ((content_h - 60) / row_h) as usize;
    let mut name_buf = [0u8; 255];
    let mut shown = 0usize;
    for index in tab.first..MAX_ENTRIES {
        if shown >= max_rows { break; }
        match libwoven::read_dir(tab.location(), index, &mut name_buf) {
            Ok((length, is_dir)) => {
                if !tab.matches_filter(&name_buf[..length], &view.filter, view.filter_len) {
                    continue;
                }
                let row_y = list_y + (shown as i32) * row_h;
                if shown == tab.selected {
                    canvas.fill_rect(content_x, row_y, content_w as usize, row_h as usize, SELECTION);
                } else if shown % 2 == 1 {
                    canvas.fill_rect(content_x, row_y, content_w as usize, row_h as usize, PANEL_BG);
                }

                // File icon with type color and shape
                let icon_color = Tab::file_type_color(&name_buf[..length], is_dir);
                let icon_x = content_x + 4;
                let icon_y = row_y + 2;
                if is_dir {
                    // Folder shape: tab + body
                    canvas.fill_rect(icon_x, icon_y, 8, 4, icon_color);
                    canvas.fill_rect(icon_x, icon_y + 3, 16, 13, icon_color);
                    canvas.fill_rect(icon_x + 1, icon_y + 4, 14, 11, BG);
                    canvas.fill_rect(icon_x + 1, icon_y + 4, 14, 2, icon_color);
                } else {
                    // File shape: document with corner fold
                    canvas.fill_rect(icon_x, icon_y, 12, 16, icon_color);
                    canvas.fill_rect(icon_x + 10, icon_y, 6, 6, PANEL_BG);
                    canvas.fill_rect(icon_x + 10, icon_y, 4, 2, icon_color);
                    canvas.fill_rect(icon_x + 12, icon_y + 2, 2, 4, icon_color);
                    // File type label
                    let icon_label = Tab::file_type_icon(&name_buf[..length], is_dir);
                    canvas.draw_text_system(icon_x + 1, icon_y + 5, icon_label, BG);
                }

                // Name
                let text = core::str::from_utf8(&name_buf[..length]).unwrap_or("?");
                canvas.draw_text_system(content_x + 26, row_y + 5, text, TEXT);

                // Type
                let type_str = Tab::file_type_ext(&name_buf[..length], is_dir);
                canvas.draw_text_system(content_x + (content_w * 2 / 3) as i32, row_y + 5, type_str, TEXT_DIM);

                shown += 1;
            }
            Err(_) => break,
        }
    }
    if shown == 0 {
        canvas.draw_text_system(content_x + 8, list_y + 4, "This folder is empty", TEXT_DIM);
    }

    // Right pane (if dual-pane)
    if view.dual_pane {
        let right_x = w / 2 + 1;
        canvas.fill_rect(right_x, content_top, (w / 2 - 8) as usize, content_h as usize, PANEL_BG);
        canvas.fill_rect(right_x, content_top, 1, content_h as usize, BORDER);
        canvas.draw_text_system(right_x + 8, content_y + 4, "Second pane", TEXT);
        canvas.draw_text_system(right_x + 8, content_y + 20, "(navigate independently)", TEXT_DIM);
    }

    // Status bar
    let status_y = h - 32;
    canvas.fill_rect(0, status_y, w as usize, 32, STATUS_BG);
    canvas.fill_rect(0, status_y, w as usize, 1, BORDER);
    let status_text = if tab.selected_name_len > 0 {
        core::str::from_utf8(&tab.selected_name[..tab.selected_name_len]).unwrap_or("?")
    } else {
        view.status
    };
    canvas.draw_text_system(12, status_y + 10, status_text, TEXT);
    canvas.draw_text_system(w - 260, status_y + 10, "Items:", TEXT_DIM);
    let mut buf = [0u8; 16];
    let count_str = libwoven::format_u64(tab.entry_count as u64, &mut buf);
    canvas.draw_text_system(w - 210, status_y + 10, core::str::from_utf8(count_str).unwrap_or("?"), TEXT);
    canvas.draw_text_system(w / 2 - 80, status_y + 10, tab.location(), TEXT_DIM);

    // Preview pane
    if tab.preview_len > 0 {
        let preview_y = status_y - 52;
        let pw = (content_w as i32).min(500);
        canvas.fill_rect(content_x, preview_y, pw as usize, 44, PANEL_BG);
        stroke_rect(canvas, content_x, preview_y, pw as usize, 44, BORDER);
        canvas.draw_text_system(content_x + 4, preview_y + 4, "Preview:", ACCENT);
        let preview = core::str::from_utf8(&tab.preview[..tab.preview_len])
            .ok()
            .filter(|text| !text.chars().any(char::is_control))
            .unwrap_or("Binary file");
        canvas.draw_text_system(content_x + 70, preview_y + 4, preview, TEXT_DIM);
    }

    // Pointer
    if let Some((x, y)) = pointer {
        let color = if pressed { TEXT } else { rgb(255, 80, 80) };
        canvas.fill_rect(i32::from(x).saturating_sub(2), i32::from(y).saturating_sub(2), 5, 5, color);
    }
}

struct WexView<'a> {
    status: &'a str,
    tab: &'a Tab,
    tab_count: usize,
    active_tab: usize,
    tab_names: [&'a str; MAX_TABS],
    dual_pane: bool,
    filter: [u8; 64],
    filter_len: usize,
}

fn render(window: &GraphicsSurface, pointer: Option<(u16, u16)>, pressed: bool, view: &WexView<'_>) -> bool {
    let pixels = unsafe { &mut *CANVAS_PIXELS.0.get() };
    let Some(mut canvas) = Canvas::new(pixels, 0, 0, window.width() as usize, window.height() as usize) else { return false; };
    draw_wex(&mut canvas, pointer, pressed, view);
    window.write_canvas(&canvas).is_ok()
}

macro_rules! render_wex {
    ($window:expr, $pointer:expr, $pressed:expr, $status:expr, $tab:expr, $tab_count:expr, $active_tab:expr, $tab_names:expr, $dual_pane:expr, $filter:expr, $filter_len:expr) => {{
        let view = WexView {
            status: $status,
            tab: $tab,
            tab_count: $tab_count,
            active_tab: $active_tab,
            tab_names: $tab_names,
            dual_pane: $dual_pane,
            filter: $filter,
            filter_len: $filter_len,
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
    if args.get(1) == Some(b"--gui") { run_gui(args.get(2)) }
    let status = match args.get(1) {
        Some(b"--view") => match args.get(2) { Some(p) => view(p), None => 2 },
        Some(b"--help") => { let _ = libwoven::print("WEX: --path PATH | --view PATH | --mkdir PATH | --rm PATH | --rename OLD NEW | --write PATH TEXT | --copy SRC DST | --move SRC DST | --search PATH QUERY\n"); 0 }
        Some(b"--path") => match args.get(2) { Some(p) => list(p), None => 2 },
        Some(b"--mkdir") => match args.get(2) { Some(p) => create_dir(p), None => 2 },
        Some(b"--rm") => match args.get(2) { Some(p) => remove(p), None => 2 },
        Some(b"--rename") => match (args.get(2), args.get(3)) { (Some(o), Some(n)) => move_path(o, n), _ => 2 },
        Some(b"--write") => match (args.get(2), args.get(3)) { (Some(p), Some(t)) => write(p, t), _ => 2 },
        Some(b"--copy") => match (args.get(2), args.get(3)) { (Some(s), Some(d)) => copy_file(s, d), _ => 2 },
        Some(b"--move") => match (args.get(2), args.get(3)) { (Some(s), Some(d)) => move_file(s, d), _ => 2 },
        Some(b"--search") => match (args.get(2), args.get(3)) { (Some(p), Some(q)) => search(p, q), _ => 2 },
        None => list(b"/mnt"),
        Some(_) => 2,
    };
    libwoven::exit(status as u64)
}

fn view(path: &[u8]) -> i32 { let Ok(t) = core::str::from_utf8(path) else { return 2; }; let _ = libwoven::print("WEX view: "); let _ = libwoven::print(t); let _ = libwoven::print("\n"); 0 }
fn list(path: &[u8]) -> i32 {
    let Ok(text) = core::str::from_utf8(path) else { return 2; };
    let mut name = [0u8; 255];
    let mut index = 0usize;
    while let Ok((length, directory)) = libwoven::read_dir(text, index, &mut name) {
        let kind = if directory { "dir " } else { "file" };
        let _ = libwoven::print(kind); let _ = libwoven::print(" ");
        let _ = libwoven::print(core::str::from_utf8(&name[..length]).unwrap_or("?"));
        let _ = libwoven::print("\n");
        index += 1;
    }
    0
}
fn create_dir(path: &[u8]) -> i32 { let Ok(text) = core::str::from_utf8(path) else { return 2; }; if libwoven::mkdir(text).is_ok() { 0 } else { 1 } }
fn remove(path: &[u8]) -> i32 { let Ok(text) = core::str::from_utf8(path) else { return 2; }; if libwoven::unlink(text).is_ok() { 0 } else { 1 } }
fn move_path(old: &[u8], new: &[u8]) -> i32 { let (Ok(old), Ok(new)) = (core::str::from_utf8(old), core::str::from_utf8(new)) else { return 2; }; if libwoven::rename(old, new).is_ok() { 0 } else { 1 } }
fn write(path: &[u8], text: &[u8]) -> i32 {
    let Ok(path) = core::str::from_utf8(path) else { return 2; };
    let Ok(text) = core::str::from_utf8(text) else { return 2; };
    if let Ok(f) = libwoven::open(path) {
        if libwoven::write_file_all(f, text.as_bytes()).is_ok() { let _ = libwoven::close(f); return 0; }
        let _ = libwoven::close(f);
    }
    1
}
fn copy_file(src: &[u8], dst: &[u8]) -> i32 {
    let (Ok(src), Ok(dst)) = (core::str::from_utf8(src), core::str::from_utf8(dst)) else { return 2; };
    let Ok(file) = libwoven::open(src) else { return 1; };
    let mut buf = [0u8; 4096];
    let n = match libwoven::read(file, &mut buf) { Ok(n) => n, Err(_) => { let _ = libwoven::close(file); return 1; } };
    let _ = libwoven::close(file);
    if let Ok(f) = libwoven::open(dst) {
        if libwoven::write_file_all(f, &buf[..n]).is_ok() { let _ = libwoven::close(f); return 0; }
        let _ = libwoven::close(f);
    }
    1
}
fn move_file(src: &[u8], dst: &[u8]) -> i32 {
    let (Ok(src), Ok(dst)) = (core::str::from_utf8(src), core::str::from_utf8(dst)) else { return 2; };
    let Ok(file) = libwoven::open(src) else { return 1; };
    let mut buf = [0u8; 4096];
    let n = match libwoven::read(file, &mut buf) { Ok(n) => n, Err(_) => { let _ = libwoven::close(file); return 1; } };
    let _ = libwoven::close(file);
    if let Ok(f) = libwoven::open(dst) {
        if libwoven::write_file_all(f, &buf[..n]).is_ok() {
            let _ = libwoven::close(f);
            let _ = libwoven::unlink(src);
            return 0;
        }
        let _ = libwoven::close(f);
    }
    1
}
fn search(path: &[u8], query: &[u8]) -> i32 {
    let (Ok(path), Ok(query)) = (core::str::from_utf8(path), core::str::from_utf8(query)) else { return 2; };
    let mut name = [0u8; 255];
    let mut index = 0usize;
    let mut found = 0usize;
    while let Ok((length, _)) = libwoven::read_dir(path, index, &mut name) {
        let name_str = core::str::from_utf8(&name[..length]).unwrap_or("");
        if name_str.contains(query) { let _ = libwoven::print(name_str); let _ = libwoven::print("\n"); found += 1; }
        index += 1;
    }
    if found == 0 { let _ = libwoven::print("No matches found\n"); }
    0
}

fn run_gui(shell: Option<&[u8]>) -> ! {
    let Some(shell) = shell.and_then(parse_u64).map(libwoven::process::Id) else { fail(7) };
    let mut window = match GraphicsSurface::create(WIDTH, HEIGHT) { Ok(w) => w, Err(_) => fail(1) };
    let mut tabs: [Tab; MAX_TABS] = [Tab::new("/mnt"), Tab::new("/mnt"), Tab::new("/mnt"), Tab::new("/mnt"),
        Tab::new("/mnt"), Tab::new("/mnt"), Tab::new("/mnt"), Tab::new("/mnt")];
    let mut tab_count = 1usize;
    let mut active_tab = 0usize;
    let mut dual_pane = false;
    let mut status = "Ready";
    let mut pointer = None;
    let mut pointer_pressed = false;
    let mut tab_names: [&str; MAX_TABS] = ["/mnt", "/mnt", "/mnt", "/mnt", "/mnt", "/mnt", "/mnt", "/mnt"];
    let mut filter = [0u8; 64];
    let mut filter_len = 0usize;

    if !render_wex!(&window, None, false, status, &tabs[active_tab], tab_count, active_tab, tab_names, dual_pane, filter, filter_len) {
        fail(4);
    }
    if window.share_with(shell).is_err() { fail(5); }
    const TITLE: &[u8] = b"WovenHat Explorer";
    let mut open = [0u8; 16 + TITLE.len()];
    open[..4].copy_from_slice(b"WOPN");
    open[4..12].copy_from_slice(&window.handle().to_le_bytes());
    open[12..14].copy_from_slice(&(WIDTH as u16).to_le_bytes());
    open[14..16].copy_from_slice(&(HEIGHT as u16).to_le_bytes());
    open[16..].copy_from_slice(TITLE);
    if libwoven::message_send(shell, &open).is_err() || libwoven::message_send(shell, b"WCAP\x01").is_err() {
        fail(6);
    }
    let _ = libwoven::print("WEX: window opened\n");

    let mut message = [0u8; 64];
    loop {
        match libwoven::wait_any(libwoven::wait::MESSAGE, None) {
            Ok(_) => {}
            Err(_) => fail(8),
        }
        if let Ok((length, sender)) = libwoven::message_receive(&mut message) {
            if sender != shell { continue; }
            if message.get(..length.min(4)) == Some(&b"WCLS"[..]) { break; }
            if message.get(..length) == Some(&b"WCAN"[..]) {
                pointer_pressed = false;
                let _ = render_wex!(&window, pointer, pointer_pressed, status, &tabs[active_tab], tab_count, active_tab, tab_names, dual_pane, filter, filter_len);
                continue;
            }
            if message.get(..4) == Some(&b"WSIZ"[..]) && length == 8 {
                let width = u32::from(u16::from_le_bytes([message[4], message[5]])).min(MAX_SURFACE_WIDTH as u32);
                let height = u32::from(u16::from_le_bytes([message[6], message[7]])).min(MAX_SURFACE_HEIGHT as u32);
                if let Ok(resized) = GraphicsSurface::create(width, height) {
                    if resized.share_with(shell).is_ok() && send_resize(&resized, shell) {
                        if render_wex!(&resized, pointer, pointer_pressed, status, &tabs[active_tab], tab_count, active_tab, tab_names, dual_pane, filter, filter_len) {
                            let previous = core::mem::replace(&mut window, resized);
                            drop(previous);
                        } else { drop(resized); }
                    } else { drop(resized); }
                }
            } else if message.get(..4) == Some(&b"WKEY"[..]) {
                if length >= 5 {
                    let key = message[4];
                    match key {
                        b'u' | b'U' => tabs[active_tab].up(),
                        b'n' | b'N' => create_folder(&mut tabs[active_tab], &mut status),
                        b'd' | b'D' => delete_selected(&mut tabs[active_tab], &mut status),
                        b'c' | b'C' => copy_selected(&mut tabs[active_tab], &mut status),
                        b'm' | b'M' => move_selected(&mut tabs[active_tab], &mut status),
                        b't' | b'r' | b'T' | b'R' => { tabs[active_tab].count_entries(); }
                        b'w' | b'W' => { if tab_count > 1 { tab_count -= 1; if active_tab >= tab_count { active_tab = tab_count - 1; } } }
                        b'p' | b'P' => { dual_pane = !dual_pane; }
                        b'v' | b'V' => { tabs[active_tab].view_mode = if tabs[active_tab].view_mode == 0 { 1 } else { 0 }; }
                        b's' | b'S' => { tabs[active_tab].sort_mode = (tabs[active_tab].sort_mode + 1) % 3; tabs[active_tab].count_entries(); }
                        b'1'..=b'8' => { let idx = (key - b'1') as usize; if idx < tab_count { active_tab = idx; } }
                        _ => {}
                    }
                    // Update tab names from current paths
                    for i in 0..tab_count {
                        let loc = tabs[i].location();
                        // Store first 12 chars of path as tab name hint
                    }
                    let _ = render_wex!(&window, pointer, pointer_pressed, status, &tabs[active_tab], tab_count, active_tab, tab_names, dual_pane, filter, filter_len);
                }
            } else if message.get(..4) == Some(&b"WPTD"[..]) && length >= 6 {
                let x = u16::from_le_bytes([message[2], message[3]]);
                let y = u16::from_le_bytes([message[4], message[5]]);
                pointer = Some((x, y));
                pointer_pressed = true;
                let content_x = 188i32;
                let list_y = 114i32;
                let row_h = 20i32;
                if x as i32 >= content_x {
                    let row = (y as i32 - list_y) / row_h;
                    if row >= 0 {
                        let idx = tabs[active_tab].first + row as usize;
                        let mut name = [0u8; 255];
                        if let Ok((len, is_dir)) = libwoven::read_dir(tabs[active_tab].location(), idx, &mut name) {
                            tabs[active_tab].select_entry(idx, &name[..len], is_dir);
                        }
                    }
                }
                let _ = render_wex!(&window, pointer, pointer_pressed, status, &tabs[active_tab], tab_count, active_tab, tab_names, dual_pane, filter, filter_len);
            } else if message.get(..4) == Some(&b"WPTU"[..]) && length >= 6 {
                pointer_pressed = false;
                let _ = render_wex!(&window, pointer, pointer_pressed, status, &tabs[active_tab], tab_count, active_tab, tab_names, dual_pane, filter, filter_len);
            } else if message.get(..4) == Some(&b"WMOV"[..]) && length >= 6 {
                let x = u16::from_le_bytes([message[2], message[3]]);
                let y = u16::from_le_bytes([message[4], message[5]]);
                pointer = Some((x, y));
                let _ = render_wex!(&window, pointer, pointer_pressed, status, &tabs[active_tab], tab_count, active_tab, tab_names, dual_pane, filter, filter_len);
            }
        }
    }
    libwoven::exit(0)
}

fn parse_u64(bytes: &[u8]) -> Option<u64> {
    let bytes = bytes.strip_prefix(b" ").unwrap_or(bytes);
    let mut value = 0u64;
    for &byte in bytes {
        if byte == 0 { break; }
        if !byte.is_ascii_digit() { return None; }
        value = value * 10 + u64::from(byte - b'0');
    }
    if value == 0 { None } else { Some(value) }
}

fn open(path: &[u8]) -> core::result::Result<u64, libwoven::Error> {
    let text = core::str::from_utf8(path).map_err(|_| libwoven::Error::Failed)?;
    libwoven::open(text)
}

fn close(descriptor: u64) -> core::result::Result<(), libwoven::Error> {
    libwoven::close(descriptor)
}