#![no_std]
#![no_main]

use core::panic::PanicInfo;
use core::sync::atomic::{AtomicBool, Ordering};

use libwoven::icons::KitIcon;
use libwoven::ui::Theme;
use libwoven::{rgb, Args, Canvas, GraphicsSurface};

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

// Leave room for the shell chrome and for the compositor's initial damage
// copy. The client can still accept larger surfaces when resized.
const WIDTH: u32 = 900;
const HEIGHT: u32 = 500;

// ---- Colors (WovenHat identity - Midnight Mint theme) ----
const BG: u32 = rgb(16, 19, 23);
const SIDEBAR_BG: u32 = rgb(23, 27, 33);
const TOOLBAR_BG: u32 = rgb(27, 32, 38);
const PANEL_BG: u32 = rgb(20, 24, 30);
const STATUS_BG: u32 = rgb(18, 22, 28);
const TAB_BG: u32 = rgb(26, 30, 38);
const TAB_ACTIVE: u32 = rgb(34, 40, 48);
const SELECTION: u32 = rgb(0, 80, 160);
const HOVER_COLOR: u32 = rgb(32, 38, 48);
const TEXT: u32 = rgb(224, 230, 233);
const TEXT_DIM: u32 = rgb(137, 147, 159);
const ACCENT: u32 = rgb(141, 218, 194);
const SUCCESS: u32 = rgb(80, 200, 120);
const WARNING: u32 = rgb(229, 192, 123);
const ERROR: u32 = rgb(240, 113, 120);
const BORDER: u32 = rgb(45, 53, 61);
const BORDER_LIGHT: u32 = rgb(60, 70, 80);
const QUICK_ACTION_BG: u32 = rgb(32, 38, 48);

const THEME: Theme = Theme::DARK;

// ---- Pixel buffer (dynamically allocated) ----
// No fixed-size static buffer. The canvas buffer is allocated per-frame
// based on the actual window dimensions, so any window size is supported.

fn stroke_rect(canvas: &mut Canvas<'_>, x: i32, y: i32, width: usize, height: usize, color: u32) {
    canvas.fill_rect(x, y, width, 1, color);
    canvas.fill_rect(x, y + height as i32 - 1, width, 1, color);
    canvas.fill_rect(x, y, 1, height, color);
    canvas.fill_rect(x + width as i32 - 1, y, 1, height, color);
}

fn fail(code: u64) -> ! {
    let mut digits = [0; 20];
    let number = libwoven::format_u64(code, &mut digits);
    let _ = libwoven::print("WEX: failure ");
    let _ = libwoven::write_all(1, number);
    let _ = libwoven::print("\n");
    libwoven::exit(code)
}

// ---- Tab state ----
const SIDEBAR_WIDTH: i32 = 190;
const CONTENT_TOP: i32 = 56;
const TOOLBAR_Y: i32 = 24;
const REFRESH_X: i32 = 512;
const TOOLBAR_BUTTON_WIDTH: i32 = 52;
const TOOLBAR_BUTTON_HEIGHT: i32 = 22;

fn toolbar_button_at(x: i32, y: i32) -> Option<&'static str> {
    if !(TOOLBAR_Y + 3..TOOLBAR_Y + 3 + TOOLBAR_BUTTON_HEIGHT).contains(&y) {
        return None;
    }
    let positions = [
        (8i32, "New"), (64, "Delete"), (120, "Rename"), (176, "Copy"),
        (232, "Move"), (288, "Trash"), (344, "Up"), (400, "Back"),
        (456, "Fwd"), (REFRESH_X, "Refresh"), (568, "View"), (624, "Sort"),
    ];
    for (bx, label) in &positions {
        if (x - bx).abs() < TOOLBAR_BUTTON_WIDTH / 2 + 4 && x >= *bx && x < *bx + TOOLBAR_BUTTON_WIDTH {
            return Some(label);
        }
    }
    None
}
fn refresh_hit(x: i32, y: i32) -> bool {
    (REFRESH_X..REFRESH_X + TOOLBAR_BUTTON_WIDTH).contains(&x)
        && (TOOLBAR_Y + 3..TOOLBAR_Y + 3 + TOOLBAR_BUTTON_HEIGHT).contains(&y)
}
const QUICK_LINK_TOP: i32 = CONTENT_TOP + 26;
const QUICK_LINK_STRIDE: i32 = 22;
const PLACES_TOP: i32 = QUICK_LINK_TOP + 5 * QUICK_LINK_STRIDE + 24;
const LIST_TOP: i32 = CONTENT_TOP + 26;
const ROW_HEIGHT: i32 = 20;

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
    refresh_count: u64,
    sort_mode: u8,
    view_mode: u8,
    history: [[u8; MAX_PATH]; 16],
    history_len: [usize; 16],
    history_pos: usize,
    history_count: usize,
}

struct TabStorage(core::cell::UnsafeCell<[Tab; MAX_TABS]>);
// SAFETY: run_gui claims the array once per process, before taking its only
// mutable reference. No other path accesses this static.
unsafe impl Sync for TabStorage {}
static TABS: TabStorage = TabStorage(core::cell::UnsafeCell::new([const { Tab::empty() }; MAX_TABS]));
static TABS_CLAIMED: AtomicBool = AtomicBool::new(false);

impl Tab {
    const fn empty() -> Self {
        Self {
            path: [0; MAX_PATH], length: 0, first: 0, selected: 0,
            selected_is_dir: false, selected_name: [0; MAX_NAME], selected_name_len: 0,
            preview: [0; MAX_PREVIEW], preview_len: 0, filter: [0; 64], filter_len: 0,
            entry_count: 0, refresh_count: 0, sort_mode: 0, view_mode: 0,
            history: [[0; MAX_PATH]; 16], history_len: [0; 16], history_pos: 0, history_count: 0,
        }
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
        if path == "/usb" || path.starts_with("/usb/") {
            let _ = libwoven::print("WovenFiles: location ");
            let _ = libwoven::print(self.location());
            let _ = libwoven::print("\n");
        }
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
            else { plen = pos; parent[..plen].copy_from_slice(&loc.as_bytes()[..plen]); }
        } else { return; }
        if let Ok(p) = core::str::from_utf8(&parent[..plen]) { self.open(p); }
    }
    fn count_entries(&mut self) {
        let mut name = [0u8; 255]; let mut count = 0usize; let mut index = 0usize;
        while libwoven::read_dir(self.location(), index, &mut name).is_ok() { count += 1; index += 1; }
        self.entry_count = count;
    }
    fn refresh(&mut self) {
        self.first = 0;
        self.selected = usize::MAX;
        self.selected_name_len = 0;
        self.preview_len = 0;
        self.count_entries();
        self.refresh_count = self.refresh_count.saturating_add(1);
    }
    fn read_preview(&mut self, path: &str) -> bool {
        self.preview_len = 0;
        let Ok(file) = libwoven::open(path) else { return false; };
        let result = libwoven::read_all(file, &mut self.preview);
        let _ = libwoven::close(file);
        let Ok(length) = result else { return false; };
        self.preview_len = length.min(MAX_PREVIEW);
        if path.starts_with("/usb/") {
            let checksum = self.preview[..self.preview_len].iter().fold(0x811c9dc5u32, |hash, &byte| {
                (hash ^ u32::from(byte)).wrapping_mul(0x01000193)
            });
            let mut buffer = [0; 20];
            let _ = libwoven::print("WovenFiles: USB preview fnv1a=");
            let _ = libwoven::write_all(1, libwoven::format_u64(u64::from(checksum), &mut buffer));
            let _ = libwoven::print("\n");
        }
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
        if !loc.ends_with('/') && fl < MAX_PATH { full[fl] = b'/'; fl += 1; }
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
        if !loc.ends_with('/') && fl < MAX_PATH { full[fl] = b'/'; fl += 1; }
        let name_len = self.selected_name_len.min(MAX_PATH - fl);
        full[fl..fl + name_len].copy_from_slice(&self.selected_name[..name_len]);
        fl += name_len;
        (full, fl)
    }
    fn activate(&mut self) {
        if !self.selected_is_dir || self.selected_name_len == 0
            || self.length + self.selected_name_len + usize::from(!self.location().ends_with('/')) > MAX_PATH
        {
            return;
        }
        let (path, length) = self.full_selected_path();
        if let Ok(path) = core::str::from_utf8(&path[..length]) {
            self.open(path);
        }
    }

    fn pick_row(&mut self, row: usize, filter: &[u8], filter_len: usize) -> bool {
        let mut name = [0; 255];
        let mut visible = 0;
        for index in self.first..MAX_ENTRIES {
            let Ok((length, is_dir)) = libwoven::read_dir(self.location(), index, &mut name) else {
                break;
            };
            if !self.matches_filter(&name[..length], filter, filter_len) {
                continue;
            }
            if visible == row {
                self.select_entry(index, &name[..length], is_dir);
                return true;
            }
            visible += 1;
        }
        false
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
    fn file_type_icon(name: &[u8], is_dir: bool) -> KitIcon {
        if is_dir {
            return if name.eq_ignore_ascii_case(b"downloads") {
                KitIcon::Downloads
            } else if name.eq_ignore_ascii_case(b"projects") {
                KitIcon::Projects
            } else {
                KitIcon::Folder
            };
        }
        let Some(dot) = name.iter().rposition(|&byte| byte == b'.') else {
            return KitIcon::Document;
        };
        let suffix = &name[dot + 1..];
        let mut normalized = [0; 5];
        let Some(extension) = normalized.get_mut(..suffix.len()) else {
            return KitIcon::Document;
        };
        extension.copy_from_slice(suffix);
        extension.make_ascii_lowercase();
        match &*extension {
            b"png" | b"jpg" | b"jpeg" | b"gif" | b"bmp" | b"webp" | b"svg" | b"ico" => KitIcon::Photos,
            b"pdf" => KitIcon::Pdf,
            b"csv" | b"tsv" | b"xls" | b"xlsx" | b"ods" => KitIcon::Spreadsheet,
            b"rs" | b"c" | b"cpp" | b"h" | b"py" | b"js" | b"ts" | b"go" | b"java" | b"rb"
            | b"html" | b"css" | b"xml" | b"json" | b"toml" => KitIcon::Code,
            _ => KitIcon::Document,
        }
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
                b"csv" | b"tsv" | b"xls" | b"xlsx" | b"ods" => "Spreadsheet",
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

fn read_transfer(file: u64, buffer: &mut [u8]) -> Result<usize, &'static str> {
    let count = libwoven::read_all(file, buffer).map_err(|_| "Read failed")?;
    if count == buffer.len()
        && libwoven::read(file, &mut [0]).map_err(|_| "Read failed")? != 0
    {
        return Err("File exceeds the 4 KiB transfer limit");
    }
    Ok(count)
}

fn copy_selected(tab: &mut Tab, status: &mut &'static str) {
    if tab.selected_name_len == 0 { *status = "No file selected"; return; }
    let (full, fl) = tab.full_selected_path();
    let Ok(src) = core::str::from_utf8(&full[..fl]) else { *status = "Invalid path"; return; };
    let Ok(file) = libwoven::open(src) else { *status = "Cannot open source"; return; };
    let mut buf = [0u8; 4096];
    let n = match read_transfer(file, &mut buf) {
        Ok(n) => n, Err(error) => { let _ = libwoven::close(file); *status = error; return; }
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
            if let Ok(n) = read_transfer(f, &mut buf) {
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
                if let Ok(n) = read_transfer(f, &mut buf) {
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

fn draw_wex(canvas: &mut Canvas<'_>, size: (i32, i32), pointer: Option<(u16, u16)>, pressed: bool, view: &WexView<'_>) {
    let tab = view.tab;
    let (w, h) = size;

    canvas.fill_rect(0, 0, w as usize, h as usize, BG);

    // Title bar (removed - OS provides window chrome)
    // Tab bar starts at top
    let tab_y = 0;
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
    let toolbar_y = TOOLBAR_Y;
    canvas.fill_rect(0, toolbar_y, w as usize, 30, TOOLBAR_BG);
    canvas.fill_rect(0, toolbar_y + 29, w as usize, 1, BORDER);
    let btn_y = toolbar_y + 3;
    let btn_h = TOOLBAR_BUTTON_HEIGHT as usize;
    let buttons = [("New", 8i32), ("Delete", 64), ("Rename", 120), ("Copy", 176), ("Move", 232), ("Trash", 288), ("Up", 344), ("Back", 400), ("Fwd", 456), ("Refresh", REFRESH_X), ("View", 568), ("Sort", 624)];
    for (label, x) in &buttons {
        canvas.fill_rect(*x, btn_y, TOOLBAR_BUTTON_WIDTH as usize, btn_h, HOVER_COLOR);
        stroke_rect(canvas, *x, btn_y, TOOLBAR_BUTTON_WIDTH as usize, btn_h, BORDER);
        canvas.draw_text_system(*x + 4, btn_y + 6, label, TEXT);
    }

    // Search bar
    let search_x = w - 200;
    canvas.fill_rect(search_x, 7, 180, 20, PANEL_BG);
    stroke_rect(canvas, search_x, 7, 180, 20, if view.search_mode { ACCENT } else { BORDER });
    KitIcon::Search.draw(canvas, search_x + 4, 9, 16);
    if view.filter_len > 0 {
        if let Ok(text) = core::str::from_utf8(&view.filter[..view.filter_len]) {
            canvas.draw_text_system(search_x + 24, 9, text, TEXT);
        }
    } else if view.search_mode {
        canvas.draw_text_system(search_x + 24, 9, "Type to search...", TEXT_DIM);
    } else {
        canvas.draw_text_system(search_x + 24, 9, "Search files (/)", TEXT_DIM);
    }

    // Sidebar
    let sidebar_w = SIDEBAR_WIDTH;
    let content_top = CONTENT_TOP;
    let content_h = h - content_top - 32;
    canvas.fill_rect(0, content_top, sidebar_w as usize, content_h as usize, SIDEBAR_BG);
    canvas.fill_rect(sidebar_w, content_top, 1, content_h as usize, BORDER);

    // Sidebar sections
    let mut sy = content_top + 8;
    canvas.draw_text_system(12, sy, "QUICK ACCESS", ACCENT);
    sy += 18;
    let places = [
        ("Mounted files", tab.location() == "/mnt" || tab.location().starts_with("/mnt/"), KitIcon::Drive),
        ("USB drives", tab.location() == "/usb" || tab.location().starts_with("/usb/"), KitIcon::Drive),
        ("Recent", false, KitIcon::Document),
        ("Favorites", false, KitIcon::Folder),
        ("Trash", false, KitIcon::Trash),
    ];
    for (name, active, icon) in &places {
        let bg = if *active { HOVER_COLOR } else { SIDEBAR_BG };
        canvas.fill_rect(8, sy, (sidebar_w - 16) as usize, 20, bg);
        if *active { canvas.fill_rect(8, sy, 3, 20, ACCENT); }
        icon.draw(canvas, 12, sy + 2, 16);
        canvas.draw_text_system(30, sy + 4, name, if *active { TEXT } else { TEXT_DIM });
        sy += 22;
    }

    sy += 6;
    canvas.draw_text_system(12, sy, "PLACES", ACCENT);
    sy += 18;
    let places2 = ["/mnt", "/usb", "/tmp"];
    for place in &places2 {
        canvas.fill_rect(8, sy, (sidebar_w - 16) as usize, 18, SIDEBAR_BG);
        let icon = if *place == "/tmp" { KitIcon::Folder } else { KitIcon::Drive };
        icon.draw(canvas, 12, sy + 1, 16);
        canvas.draw_text_system(30, sy + 2, place, TEXT_DIM);
        sy += 20;
    }

    sy += 6;
    canvas.draw_text_system(12, sy, "DRIVES", ACCENT);
    sy += 18;
    canvas.fill_rect(8, sy, (sidebar_w - 16) as usize, 18, SIDEBAR_BG);
    KitIcon::Drive.draw(canvas, 12, sy + 1, 16);
    canvas.draw_text_system(30, sy + 2, "System (C:)", TEXT_DIM);
    sy += 20;
    // Show USB drives dynamically
    let mut usb_name = [0u8; 255];
    let mut usb_index = 0usize;
    let mut found_usb = false;
    while let Ok((length, _)) = libwoven::read_dir("/usb", usb_index, &mut usb_name) {
        found_usb = true;
        canvas.fill_rect(8, sy, (sidebar_w - 16) as usize, 18, SIDEBAR_BG);
        KitIcon::Drive.draw(canvas, 12, sy + 1, 16);
        let name = core::str::from_utf8(&usb_name[..length]).unwrap_or("USB");
        canvas.draw_text_system(30, sy + 2, name, TEXT_DIM);
        sy += 20;
        usb_index += 1;
    }
    if !found_usb {
        canvas.fill_rect(8, sy, (sidebar_w - 16) as usize, 18, SIDEBAR_BG);
        KitIcon::Drive.draw(canvas, 12, sy + 1, 16);
        canvas.draw_text_system(30, sy + 2, "USB (if attached)", TEXT_DIM);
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
    let list_y = LIST_TOP;
    let row_h = ROW_HEIGHT;
    let max_rows = ((content_h - 60) / row_h).max(0) as usize;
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
                if index == tab.selected {
                    canvas.fill_rect(content_x, row_y, content_w as usize, row_h as usize, SELECTION);
                } else if shown % 2 == 1 {
                    canvas.fill_rect(content_x, row_y, content_w as usize, row_h as usize, PANEL_BG);
                }

                // File icons and type labels represent the same directory row.
                let icon_x = content_x + 4;
                let icon_y = row_y + 2;
                Tab::file_type_icon(&name_buf[..length], is_dir).draw(canvas, icon_x, icon_y, 16);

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
        if tab.location() == "/usb" && view.filter_len == 0 {
            canvas.draw_text_system(content_x + 8, list_y + 4, "No USB volumes mounted", TEXT_DIM);
            let mut status = [0u8; 256];
            if let Ok(file) = libwoven::open("/usb-status.txt") {
                let result = libwoven::read_all(file, &mut status);
                let _ = libwoven::close(file);
                if let Ok(length) = result {
                    if let Ok(summary) = core::str::from_utf8(&status[..length]) {
                        for (index, line) in summary.lines().take(4).enumerate() {
                            canvas.draw_text_system(content_x + 8, list_y + 24 + index as i32 * 20, line, TEXT_DIM);
                        }
                    }
                }
            }
        } else if tab.location() == "/mnt/.trash" {
            canvas.draw_text_system(content_x + 8, list_y + 4, "Trash is empty", TEXT_DIM);
        } else {
            canvas.draw_text_system(content_x + 8, list_y + 4, "This folder is empty", TEXT_DIM);
        }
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
    if tab.refresh_count > 0 {
        canvas.draw_text_system(w - 155, status_y + 10, "Refresh:", TEXT_DIM);
        let refreshes = libwoven::format_u64(tab.refresh_count, &mut buf);
        canvas.draw_text_system(w - 70, status_y + 10, core::str::from_utf8(refreshes).unwrap_or("?"), TEXT);
    }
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
            .filter(|text| !text.chars().any(|ch| ch.is_control() && !matches!(ch, '\r' | '\n' | '\t')))
            .map(|text| text.lines().next().unwrap_or(""))
            .unwrap_or("Binary file");
        let max_chars = ((pw - 76) / 14).max(0) as usize;
        let end = preview.char_indices().nth(max_chars).map_or(preview.len(), |(i, _)| i);
        canvas.draw_text_system(content_x + 70, preview_y + 4, &preview[..end], TEXT_DIM);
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
    search_mode: bool,
}

// Draw in window coordinates into reusable, heap-backed bands. The
// shared graphics surface owns the full window, so a second full-size
// pixel allocation is unnecessary.
fn render(
    window: &GraphicsSurface,
    scratch: &mut libwoven::alloc::vec::Vec<u32>,
    pointer: Option<(u16, u16)>,
    pressed: bool,
    view: &WexView<'_>,
) -> bool {
    let width = window.width() as usize;
    let height = window.height() as usize;
    let rows = height.min(32).min((16 * 1024 / width).max(1));
    let length = width * rows;
    if length > scratch.len() {
        if scratch.try_reserve_exact(length - scratch.len()).is_err() {
            return false;
        }
        scratch.resize(length, 0);
    }
    for y in (0..height).step_by(rows) {
        let count = rows.min(height - y);
        let Some(mut canvas) = Canvas::new(&mut scratch[..width * count], 0, y as i32, width, count) else {
            return false;
        };
        draw_wex(&mut canvas, (width as i32, height as i32), pointer, pressed, view);
        if window.write(0, y as u16, width as u16, count as u16, canvas.pixels()).is_err() {
            return false;
        }
    }
    true
}

macro_rules! render_wex {
    ($window:expr, $scratch:expr, $pointer:expr, $pressed:expr, $status:expr, $tab:expr, $tab_count:expr, $active_tab:expr, $tab_names:expr, $dual_pane:expr, $filter:expr, $filter_len:expr, $search_mode:expr) => {{
        let view = WexView {
            status: $status,
            tab: $tab,
            tab_count: $tab_count,
            active_tab: $active_tab,
            tab_names: $tab_names,
            dual_pane: $dual_pane,
            filter: $filter,
            filter_len: $filter_len,
            search_mode: $search_mode,
        };
        render($window, $scratch, $pointer, $pressed, &view)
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
    let n = match read_transfer(file, &mut buf) { Ok(n) => n, Err(_) => { let _ = libwoven::close(file); return 1; } };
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
    let n = match read_transfer(file, &mut buf) { Ok(n) => n, Err(_) => { let _ = libwoven::close(file); return 1; } };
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
    if TABS_CLAIMED.swap(true, Ordering::AcqRel) {
        fail(1);
    }
    // SAFETY: this invocation exclusively owns the process-local array.
    let tabs = unsafe { &mut *TABS.0.get() };
    for tab in tabs.iter_mut() {
        tab.open("/mnt");
    }
    let mut tab_count = 1usize;
    let mut active_tab = 0usize;
    let mut dual_pane = false;
    let mut status = "Ready";
    let mut scratch = libwoven::alloc::vec::Vec::new();
    let mut pointer = None;
    let mut pointer_pressed = false;
    let mut tab_names: [&str; MAX_TABS] = ["/mnt", "/mnt", "/mnt", "/mnt", "/mnt", "/mnt", "/mnt", "/mnt"];
    let mut filter = [0u8; 64];
    let mut filter_len = 0usize;
    let mut search_mode = false;

    if !render_wex!(&window, &mut scratch, None, false, status, &tabs[active_tab], tab_count, active_tab, tab_names, dual_pane, filter, filter_len, search_mode) {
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
    if libwoven::message_send(shell, &open).is_err()
        || libwoven::message_send(shell, b"WCAP\x01").is_err()
        || libwoven::message_send(shell, libwoven::gui_protocol::OPT_IN).is_err()
    {
        fail(6);
    }
    let _ = libwoven::print("WEX: window opened\n");

    let mut message = [0u8; 64];
    let mut refresh_pressed = false;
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
                if core::mem::take(&mut refresh_pressed) {
                    let _ = libwoven::print("WovenFiles: pointer cancelled\n");
                }
                let _ = render_wex!(&window, &mut scratch, pointer, pointer_pressed, status, &tabs[active_tab], tab_count, active_tab, tab_names, dual_pane, filter, filter_len, search_mode);
                continue;
            }
            if message.get(..4) == Some(&b"WSIZ"[..]) && length == 8 {
                let width = u32::from(u16::from_le_bytes([message[4], message[5]]));
                let height = u32::from(u16::from_le_bytes([message[6], message[7]]));
                if let Ok(resized) = GraphicsSurface::create(width, height) {
                    if render_wex!(&resized, &mut scratch, pointer, pointer_pressed, status, &tabs[active_tab], tab_count, active_tab, tab_names, dual_pane, filter, filter_len, search_mode)
                        && resized.share_with(shell).is_ok()
                        && send_resize(&resized, shell)
                    {
                        window = resized;
                    } else {
                        let _ = libwoven::print("WEX: replacement surface render or publication failed\n");
                    }
                } else {
                    let _ = libwoven::print("WEX: replacement surface allocation refused\n");
                }
            } else if let Some((code, ascii)) = libwoven::gui_protocol::decode_key(&message[..length]) {
                use libwoven::gui_protocol::key;
                let tab = &mut tabs[active_tab];
                match (code, ascii) {
                    (key::ASCII, Some(b'b' | b'B')) => tab.open("/usb"),
                    (key::ENTER, _) if !search_mode && tab.selected_name_len == 0 => {
                        tab.refresh();
                        let _ = libwoven::print("WovenFiles: keyboard refreshed\n");
                    }
                    (key::ENTER, _) if !search_mode => tab.activate(),
                    (key::TAB, _) if tab.entry_count > 0 => {
                        let index = if tab.selected >= tab.entry_count - 1 { 0 } else { tab.selected + 1 };
                        let mut name = [0; 255];
                        if let Ok((length, is_dir)) = libwoven::read_dir(tab.location(), index, &mut name) {
                            tab.select_entry(index, &name[..length], is_dir);
                        }
                    }
                    (key::ARROW_UP, _) if tab.entry_count > 0 => {
                        let current = if tab.selected == usize::MAX { 0 } else { tab.selected };
                        if current > 0 {
                            let index = current - 1;
                            let mut name = [0; 255];
                            if let Ok((length, is_dir)) = libwoven::read_dir(tab.location(), index, &mut name) {
                                tab.select_entry(index, &name[..length], is_dir);
                            }
                        }
                    }
                    (key::ARROW_DOWN, _) if tab.entry_count > 0 => {
                        let current = if tab.selected == usize::MAX { 0 } else { tab.selected };
                        if current + 1 < tab.entry_count {
                            let index = current + 1;
                            let mut name = [0; 255];
                            if let Ok((length, is_dir)) = libwoven::read_dir(tab.location(), index, &mut name) {
                                tab.select_entry(index, &name[..length], is_dir);
                            }
                        } else if tab.selected == usize::MAX {
                            let index = 0;
                            let mut name = [0; 255];
                            if let Ok((length, is_dir)) = libwoven::read_dir(tab.location(), index, &mut name) {
                                tab.select_entry(index, &name[..length], is_dir);
                            }
                        }
                    }
                    _ => {}
                }
                if let Some(key) = ascii {
                    if search_mode {
                        match key {
                            8 | 127 => { if filter_len > 0 { filter_len -= 1; } }
                            b'\r' | b'\n' => { search_mode = false; }
                            27 => { search_mode = false; filter_len = 0; }
                            _ if key.is_ascii_graphic() || key == b' ' => {
                                if filter_len < 64 { filter[filter_len] = key; filter_len += 1; }
                            }
                            _ => {}
                        }
                    } else {
                        match key {
                            b'/' => { search_mode = true; filter_len = 0; }
                            b'u' | b'U' => tabs[active_tab].up(),
                            b'n' | b'N' => create_folder(&mut tabs[active_tab], &mut status),
                            b'd' | b'D' => delete_selected(&mut tabs[active_tab], &mut status),
                            b'c' | b'C' => copy_selected(&mut tabs[active_tab], &mut status),
                            b'm' | b'M' => move_selected(&mut tabs[active_tab], &mut status),
                            b't' | b'r' | b'T' | b'R' => {
                                tabs[active_tab].refresh();
                                let _ = libwoven::print("WovenFiles: keyboard refreshed\n");
                            }
                            b'w' | b'W' => { if tab_count > 1 { tab_count -= 1; if active_tab >= tab_count { active_tab = tab_count - 1; } } }
                            b'p' | b'P' => { dual_pane = !dual_pane; }
                            b'v' | b'V' => { tabs[active_tab].view_mode = if tabs[active_tab].view_mode == 0 { 1 } else { 0 }; }
                            b's' | b'S' => { tabs[active_tab].sort_mode = (tabs[active_tab].sort_mode + 1) % 3; tabs[active_tab].count_entries(); }
                            b'1'..=b'8' => { let idx = (key - b'1') as usize; if idx < tab_count { active_tab = idx; } }
                            _ => {}
                        }
                    }
                    // Update tab names from current paths
                    for i in 0..tab_count {
                        let loc = tabs[i].location();
                        // Store first 12 chars of path as tab name hint
                    }
                }
                let _ = render_wex!(&window, &mut scratch, pointer, pointer_pressed, status, &tabs[active_tab], tab_count, active_tab, tab_names, dual_pane, filter, filter_len, search_mode);
            } else if length == 10 && &message[..4] == b"WPBT" && message[4] == 0 {
                let x = u16::from_le_bytes([message[6], message[7]]);
                let y = u16::from_le_bytes([message[8], message[9]]);
                pointer = Some((x, y));
                pointer_pressed = message[5] == 1;
                let (x, y) = (i32::from(x), i32::from(y));
                if !pointer_pressed && core::mem::take(&mut refresh_pressed) && refresh_hit(x, y) {
                    tabs[active_tab].refresh();
                    let _ = libwoven::print("WovenFiles: pointer refreshed\n");
                }
                if pointer_pressed {
                    refresh_pressed = refresh_hit(x, y);
                    if refresh_pressed {
                        let _ = libwoven::print("WovenFiles: refresh pressed\n");
                    }
                    let tab = &mut tabs[active_tab];
                    if (TOOLBAR_Y + 3..TOOLBAR_Y + 3 + TOOLBAR_BUTTON_HEIGHT as i32).contains(&y) {
                        if let Some(btn) = toolbar_button_at(x, y) {
                            match btn {
                                "New" => create_folder(tab, &mut status),
                                "Delete" => delete_selected(tab, &mut status),
                                "Rename" => {
                                    // Use default new name
                                    let new_name = b"Renamed";
                                    rename_selected(tab, &mut status, new_name);
                                }
                                "Copy" => copy_selected(tab, &mut status),
                                "Move" => move_selected(tab, &mut status),
                                "Trash" => trash_selected(tab, &mut status),
                                "Up" => tab.up(),
                                "Back" => tab.go_back(),
                                "Fwd" => tab.go_forward(),
                                "Refresh" => { tab.refresh(); }
                                "View" => { tab.view_mode = if tab.view_mode == 0 { 1 } else { 0 }; }
                                "Sort" => { tab.sort_mode = (tab.sort_mode + 1) % 3; tab.count_entries(); }
                                _ => {}
                            }
                        }
                    } else if (8..SIDEBAR_WIDTH - 8).contains(&x) {
                        let target = [
                            (QUICK_LINK_TOP, 20, "/mnt"),
                            (QUICK_LINK_TOP + QUICK_LINK_STRIDE, 20, "/usb"),
                            (PLACES_TOP, 18, "/mnt"),
                            (PLACES_TOP + 20, 18, "/usb"),
                            (PLACES_TOP + 40, 18, "/tmp"),
                        ].into_iter().find(|&(top, height, _)| (top..top + height).contains(&y));
                        if let Some((_, _, path)) = target {
                            tab.open(path);
                        }
                    } else if x >= SIDEBAR_WIDTH + 8 && y >= LIST_TOP {
                        let row = (y - LIST_TOP) / ROW_HEIGHT;
                        let max_rows = (window.height() as i32 - CONTENT_TOP - 92) / ROW_HEIGHT;
                        if row < max_rows && tab.pick_row(row as usize, &filter, filter_len) {
                            tab.activate();
                        }
                    }
                }
                let _ = render_wex!(&window, &mut scratch, pointer, pointer_pressed, status, &tabs[active_tab], tab_count, active_tab, tab_names, dual_pane, filter, filter_len, search_mode);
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
