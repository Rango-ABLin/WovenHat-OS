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
const CLIP_MAX: usize = 64;

const WIDTH: u32 = 900;
const HEIGHT: u32 = 500;

// ---- Colors (Midnight Mint) ----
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

const THEME: Theme = Theme::DARK;

fn stroke_rect(canvas: &mut Canvas<'_>, x: i32, y: i32, width: usize, height: usize, color: u32) {
    if width == 0 || height == 0 { return; }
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
const QUICK_LINK_TOP: i32 = CONTENT_TOP + 26;
const QUICK_LINK_STRIDE: i32 = 22;
const PLACES_TOP: i32 = QUICK_LINK_TOP + 5 * QUICK_LINK_STRIDE + 24;
const LIST_TOP: i32 = CONTENT_TOP + 26;
const ROW_HEIGHT: i32 = 20;
const TERM_BTN_Y: i32 = 172;

#[derive(Clone, Copy)]
struct Entry {
    index: usize,
    name: [u8; 255],
    name_len: usize,
    is_dir: bool,
    size: usize,
}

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
    sort_mode: u8,   // 0 name asc,1 name desc,2 size asc,3 size desc,4 type asc,5 type desc,6 natural asc
    view_mode: u8,   // 0 list, 1 grid
    history: [[u8; MAX_PATH]; 16],
    history_len: [usize; 16],
    history_pos: usize,
    history_count: usize,
    // multi-selection
    sel_set: [u64; 8],
    anchor: usize,
    has_anchor: bool,
    // thumbnail
    thumb: [u32; 64 * 64],
    thumb_w: u32,
    thumb_h: u32,
    thumb_valid: bool,
}

struct TabStorage(core::cell::UnsafeCell<[Tab; MAX_TABS]>);
unsafe impl Sync for TabStorage {}
static TABS: TabStorage = TabStorage(core::cell::UnsafeCell::new([const { Tab::empty() }; MAX_TABS]));
static TABS_CLAIMED: AtomicBool = AtomicBool::new(false);

impl Tab {
    const fn empty() -> Self {
        Self {
            path: [0; MAX_PATH], length: 0, first: 0, selected: usize::MAX,
            selected_is_dir: false, selected_name: [0; MAX_NAME], selected_name_len: 0,
            preview: [0; MAX_PREVIEW], preview_len: 0, filter: [0; 64], filter_len: 0,
            entry_count: 0, refresh_count: 0, sort_mode: 0, view_mode: 0,
            history: [[0; MAX_PATH]; 16], history_len: [0; 16], history_pos: 0, history_count: 0,
            sel_set: [0; 8], anchor: 0, has_anchor: false,
            thumb: [0; 64 * 64], thumb_w: 0, thumb_h: 0, thumb_valid: false,
        }
    }
    fn location(&self) -> &str { core::str::from_utf8(&self.path[..self.length]).unwrap_or("/mnt") }
    fn clear_sel(&mut self) { self.sel_set = [0; 8]; }
    fn is_sel(&self, i: usize) -> bool { if i >= 512 { return false; } (self.sel_set[i / 64] >> (i % 64)) & 1 == 1 }
    fn set_sel(&mut self, i: usize, v: bool) {
        if i >= 512 { return; }
        if v { self.sel_set[i / 64] |= 1 << (i % 64); }
        else { self.sel_set[i / 64] &= !(1 << (i % 64)); }
    }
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
        self.clear_sel(); self.has_anchor = false;
        self.thumb_valid = false;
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
            self.selected_name_len = 0; self.preview_len = 0; self.filter_len = 0;
            self.clear_sel(); self.has_anchor = false;
            self.count_entries();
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
            self.selected_name_len = 0; self.preview_len = 0; self.filter_len = 0;
            self.clear_sel(); self.has_anchor = false;
            self.count_entries();
        }
    }
    fn up(&mut self) {
        let loc = self.location();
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
        self.filter_len = 0;
        self.clear_sel(); self.has_anchor = false;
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
        true
    }
    fn is_image_name(name: &[u8]) -> bool {
        let Some(dot) = name.iter().rposition(|&b| b == b'.') else { return false; };
        let ext = &name[dot + 1..];
        ext.eq_ignore_ascii_case(b"png") || ext.eq_ignore_ascii_case(b"jpg") || ext.eq_ignore_ascii_case(b"jpeg")
            || ext.eq_ignore_ascii_case(b"bmp") || ext.eq_ignore_ascii_case(b"gif")
    }
    fn load_thumb(&mut self, path: &str) {
        self.thumb_valid = false;
        self.thumb_w = 0; self.thumb_h = 0;
        if !Self::is_image_name(path.as_bytes()) { return; }
        let Ok(file) = libwoven::open(path) else { return; };
        let mut file_buf = [0u8; 131072];
        let n = match libwoven::read_all(file, &mut file_buf) { Ok(n) => n, Err(_) => { let _ = libwoven::close(file); return; } };
        let _ = libwoven::close(file);
        let bytes = &file_buf[..n];
        let meta = match libwoven::media::parse_image_header(bytes) { Ok(m) => m, Err(_) => return, };
        let w = meta.width as usize;
        let h = meta.height as usize;
        if w == 0 || h == 0 || w > 64 || h > 64 { return; }
        if w * h > 64 * 64 { return; }
        let out = &mut self.thumb[..w * h];
        let res = match meta.format {
            libwoven::media::ImageFormat::Png => libwoven::codecs::decode_png_rgba(bytes, out),
            libwoven::media::ImageFormat::Jpeg => libwoven::codecs::decode_jpeg_rgba(bytes, out),
            _ => return,
        };
        if res.is_ok() {
            self.thumb_w = w as u32;
            self.thumb_h = h as u32;
            self.thumb_valid = true;
        }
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
            if !is_dir { self.read_preview(p); self.load_thumb(p); 
                // Track recent file for launcher "Continue working"
                if let Ok(f) = libwoven::open_access("/tmp/.wovenhat_last_file", 2 | 4) {
                    let _ = libwoven::write_file_all(f, p.as_bytes());
                    let _ = libwoven::close(f);
                }
                // Also append to recent files list (bounded, dedup)
                {
                    // Read existing
                    let mut existing = [0u8; 2048];
                    let mut existing_len = 0usize;
                    if let Ok(f) = libwoven::open("/tmp/.wovenhat_recent_files") {
                        if let Ok(n) = libwoven::read_all(f, &mut existing) {
                            existing_len = n.min(2048);
                        }
                        let _ = libwoven::close(f);
                    }
                    // Check if path already in list
                    let path_bytes = p.as_bytes();
                    let mut already = false;
                    let existing_str = core::str::from_utf8(&existing[..existing_len]).unwrap_or("");
                    for line in existing_str.lines() {
                        if line == p { already = true; break; }
                    }
                    if !already {
                        // Prepend new path
                        let mut new_buf = [0u8; 2048];
                        let mut new_len = 0;
                        // Write new path
                        let plen = path_bytes.len().min(new_buf.len());
                        new_buf[..plen].copy_from_slice(&path_bytes[..plen]);
                        new_len += plen;
                        if new_len < new_buf.len() { new_buf[new_len] = b'\n'; new_len += 1; }
                        // Append existing lines (up to 7 more)
                        let mut line_count = 1usize;
                        for line in existing_str.lines() {
                            if line_count >= 8 { break; }
                            if line.is_empty() { continue; }
                            let l = line.len().min(new_buf.len() - new_len);
                            if l == 0 { break; }
                            new_buf[new_len..new_len + l].copy_from_slice(&line.as_bytes()[..l]);
                            new_len += l;
                            if new_len < new_buf.len() { new_buf[new_len] = b'\n'; new_len += 1; }
                            line_count += 1;
                        }
                        if let Ok(f) = libwoven::open_access("/tmp/.wovenhat_recent_files", 2 | 4) {
                            let _ = libwoven::write_file_all(f, &new_buf[..new_len]);
                            let _ = libwoven::close(f);
                        }
                    }
                }
            } else { self.preview_len = 0; self.thumb_valid = false; }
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
        if !self.selected_is_dir || self.selected_name_len == 0 { return; }
        let (path, length) = self.full_selected_path();
        if let Ok(path) = core::str::from_utf8(&path[..length]) { self.open(path); }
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
            return if name.eq_ignore_ascii_case(b"downloads") { KitIcon::Downloads }
            else if name.eq_ignore_ascii_case(b"projects") { KitIcon::Projects }
            else { KitIcon::Folder };
        }
        let Some(dot) = name.iter().rposition(|&byte| byte == b'.') else { return KitIcon::Document; };
        let suffix = &name[dot + 1..];
        let mut normalized = [0; 5];
        let Some(extension) = normalized.get_mut(..suffix.len()) else { return KitIcon::Document; };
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
                _ => "File",
            }
        } else { "File" }
    }
    fn natural_cmp(a: &[u8], b: &[u8]) -> core::cmp::Ordering {
        use core::cmp::Ordering;
        let mut i = 0; let mut j = 0;
        while i < a.len() && j < b.len() {
            let ca = a[i]; let cb = b[j];
            if ca.is_ascii_digit() && cb.is_ascii_digit() {
                let start_i = i; let start_j = j;
                while i < a.len() && a[i].is_ascii_digit() { i += 1; }
                while j < b.len() && b[j].is_ascii_digit() { j += 1; }
                // strip leading zeros
                let mut si = start_i; while si + 1 < i && a[si] == b'0' { si += 1; }
                let mut sj = start_j; while sj + 1 < j && b[sj] == b'0' { sj += 1; }
                let li = i - si; let lj = j - sj;
                if li != lj { return li.cmp(&lj); }
                for k in 0..li {
                    if a[si + k] != b[sj + k] { return a[si + k].cmp(&b[sj + k]); }
                }
            } else {
                let la = ca.to_ascii_lowercase();
                let lb = cb.to_ascii_lowercase();
                if la != lb { return la.cmp(&lb); }
                i += 1; j += 1;
            }
        }
        a.len().cmp(&b.len())
    }
    fn sort_entries(entries: &mut [Entry], mode: u8) {
        // simple insertion sort
        for i in 1..entries.len() {
            let mut j = i;
            while j > 0 {
                let ord = match mode {
                    0 => { // name asc folders first
                        if entries[j-1].is_dir != entries[j].is_dir {
                            // dirs first
                            if entries[j-1].is_dir { core::cmp::Ordering::Greater } else { core::cmp::Ordering::Less }
                        } else { Self::natural_cmp(&entries[j-1].name[..entries[j-1].name_len], &entries[j].name[..entries[j].name_len]) }
                    }
                    1 => { // name desc
                        if entries[j-1].is_dir != entries[j].is_dir {
                            if entries[j-1].is_dir { core::cmp::Ordering::Less } else { core::cmp::Ordering::Greater }
                        } else { Self::natural_cmp(&entries[j].name[..entries[j].name_len], &entries[j-1].name[..entries[j-1].name_len]) }
                    }
                    2 => entries[j-1].size.cmp(&entries[j].size), // size asc
                    3 => entries[j].size.cmp(&entries[j-1].size), // size desc
                    4 => { // type asc
                        let ta = Self::file_type_ext(&entries[j-1].name[..entries[j-1].name_len], entries[j-1].is_dir);
                        let tb = Self::file_type_ext(&entries[j].name[..entries[j].name_len], entries[j].is_dir);
                        ta.cmp(tb)
                    }
                    5 => {
                        let ta = Self::file_type_ext(&entries[j-1].name[..entries[j-1].name_len], entries[j-1].is_dir);
                        let tb = Self::file_type_ext(&entries[j].name[..entries[j].name_len], entries[j].is_dir);
                        tb.cmp(ta)
                    }
                    6 => Self::natural_cmp(&entries[j-1].name[..entries[j-1].name_len], &entries[j].name[..entries[j].name_len]),
                    _ => core::cmp::Ordering::Equal,
                };
                if ord == core::cmp::Ordering::Greater {
                    entries.swap(j - 1, j);
                    j -= 1;
                } else { break; }
            }
        }
    }
    fn collect_entries(&self, filter: &[u8], filter_len: usize) -> ([Entry; 0], usize) { ([Entry { index: 0, name: [0;255], name_len: 0, is_dir: false, size: 0 }; 0], 0) }
}

// ---- Helpers ----
fn path_join(base: &str, name: &[u8]) -> Result<([u8; MAX_PATH], usize), &'static str> {
    if base.is_empty() || name.is_empty() {
        return Err("Invalid path");
    }
    let mut result = [0u8; MAX_PATH];
    let mut len = base.len();
    if len >= MAX_PATH {
        return Err("Path too long");
    }
    result[..len].copy_from_slice(&base.as_bytes()[..len]);
    if len > 0 && result[len - 1] != b'/' {
        if len >= MAX_PATH {
            return Err("Path too long");
        }
        result[len] = b'/';
        len += 1;
    }
    if name.len() > MAX_PATH - len {
        return Err("Path too long");
    }
    let name_len = name.len();
    result[len..len + name_len].copy_from_slice(&name[..name_len]);
    len += name_len;
    Ok((result, len))
}

fn delete_selected(tab: &mut Tab, status: &mut &'static str) {
    if tab.selected_name_len == 0 { *status = "No file selected"; return; }
    let (full, fl) = tab.full_selected_path();
    if let Ok(p) = core::str::from_utf8(&full[..fl]) {
        if libwoven::unlink(p).is_ok() {
            *status = "Deleted";
            tab.selected = usize::MAX; tab.selected_name_len = 0; tab.preview_len = 0;
            tab.clear_sel(); tab.count_entries();
        } else { *status = "Delete failed (may be non-empty dir)"; }
    }
}

fn delete_recursive(tab: &mut Tab, status: &mut &'static str) {
    // delete selected; if dir, remove contents first
    if tab.selected_name_len == 0 { *status = "No file selected"; return; }
    let (full, fl) = tab.full_selected_path();
    let Ok(p) = core::str::from_utf8(&full[..fl]) else { *status = "Invalid path"; return; };
    // try remove; if fails (non-empty dir), enumerate and delete children first
    if libwoven::unlink(p).is_ok() {
        *status = "Deleted";
    } else {
        // attempt to remove children
        let mut name = [0u8; 255];
        let mut idx = 0usize;
        let mut child_paths: [[u8; MAX_PATH]; 64] = [[0; MAX_PATH]; 64];
        let mut child_lens = [0usize; 64];
        let mut child_count = 0usize;
        while let Ok((len, _)) = libwoven::read_dir(p, idx, &mut name) {
            if child_count < 64 {
                if let Ok((cp, cl)) = path_join(p, &name[..len]) {
                    child_paths[child_count] = cp; child_lens[child_count] = cl; child_count += 1;
                }
            }
            idx += 1;
        }
        for i in 0..child_count {
            if let Ok(cp) = core::str::from_utf8(&child_paths[i][..child_lens[i]]) {
                let _ = libwoven::unlink(cp);
            }
        }
        if libwoven::unlink(p).is_ok() { *status = "Deleted"; }
        else { *status = "Delete failed"; }
    }
    tab.selected = usize::MAX; tab.selected_name_len = 0; tab.preview_len = 0;
    tab.clear_sel(); tab.count_entries();
}

fn create_folder(tab: &mut Tab, status: &mut &'static str) {
    let loc = tab.location();
    let name = b"New Folder";
    let Ok((full, fl)) = path_join(loc, name) else { *status = "Path too long"; return; };
    if let Ok(p) = core::str::from_utf8(&full[..fl]) {
        if libwoven::mkdir(p).is_ok() { *status = "Folder created"; tab.count_entries(); }
        else { *status = "Create failed (may exist)"; }
    }
}

fn create_file(tab: &mut Tab, status: &mut &'static str) {
    let loc = tab.location();
    let name = b"New File.txt";
    let Ok((full, fl)) = path_join(loc, name) else { *status = "Path too long"; return; };
    if let Ok(p) = core::str::from_utf8(&full[..fl]) {
        if let Ok(f) = libwoven::open(p) { let _ = libwoven::close(f); *status = "File exists"; }
        else {
            if let Ok(f) = libwoven::open(p) { let _ = libwoven::close(f); *status = "Created"; tab.count_entries(); }
            else { *status = "Create not supported"; }
        }
    }
}

fn rename_selected(tab: &mut Tab, status: &mut &'static str, new_name: &[u8]) {
    if tab.selected_name_len == 0 { *status = "No file selected"; return; }
    let (old_full, old_fl) = tab.full_selected_path();
    let loc = tab.location();
    let Ok((new_full, new_fl)) = path_join(loc, new_name) else { *status = "Path too long"; return; };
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
    if count == buffer.len() && libwoven::read(file, &mut [0]).map_err(|_| "Read failed")? != 0 {
        return Err("File exceeds transfer limit");
    }
    Ok(count)
}

fn copy_file_content(src: &str, dst: &str) -> bool {
    let Ok(src_file) = libwoven::open(src) else { return false; };
    // Read source in chunks and write to destination
    let mut buf = [0u8; 4096];
    // First, read all source data into a buffer (bounded by available memory)
    let mut data = [0u8; 65536];
    let mut total = 0usize;
    let mut eof = false;
    while !eof && total < data.len() {
        let chunk_size = (data.len() - total).min(4096);
        match libwoven::read(src_file, &mut buf[..chunk_size]) {
            Ok(0) => { eof = true; }
            Ok(n) => {
                if total + n > data.len() { let _ = libwoven::close(src_file); return false; }
                data[total..total + n].copy_from_slice(&buf[..n]);
                total += n;
            }
            Err(_) => { let _ = libwoven::close(src_file); return false; }
        }
    }
    // Check if there's more data (file too large)
    if !eof {
        let mut probe = [0u8; 1];
        if libwoven::read(src_file, &mut probe).unwrap_or(0) != 0 {
            let _ = libwoven::close(src_file);
            return false; // File too large for buffer
        }
    }
    let _ = libwoven::close(src_file);
    // Write to destination
    if let Ok(dst_file) = libwoven::open(dst) {
        if libwoven::write_file_all(dst_file, &data[..total]).is_ok() {
            let _ = libwoven::close(dst_file);
            return true;
        }
        let _ = libwoven::close(dst_file);
    }
    false
}

fn copy_selected(tab: &mut Tab, status: &mut &'static str) {
    if tab.selected_name_len == 0 { *status = "No file selected"; return; }
    let (full, fl) = tab.full_selected_path();
    let Ok(src) = core::str::from_utf8(&full[..fl]) else { *status = "Invalid path"; return; };
    let mut dst_name = [0u8; MAX_NAME];
    let sl = tab.selected_name_len;
    dst_name[..sl].copy_from_slice(&tab.selected_name[..sl]);
    let suffix = b" (copy)";
    let mut dl = sl;
    for &b in suffix { if dl < MAX_NAME { dst_name[dl] = b; dl += 1; } }
    let loc = tab.location();
    let Ok((dst_full, dst_fl)) = path_join(loc, &dst_name[..dl]) else { *status = "Path too long"; return; };
    if let Ok(dst) = core::str::from_utf8(&dst_full[..dst_fl]) {
        if copy_file_content(src, dst) { *status = "Copied"; tab.count_entries(); }
        else { *status = "Copy failed"; }
    }
}

fn move_selected(tab: &mut Tab, status: &mut &'static str) {
    if tab.selected_name_len == 0 { *status = "No file selected"; return; }
    let (full, fl) = tab.full_selected_path();
    let Ok(src) = core::str::from_utf8(&full[..fl]) else { *status = "Invalid path"; return; };
    let sl = tab.selected_name_len;
    let loc = tab.location();
    let parent = if let Some(pos) = loc.rfind('/') { if pos == 0 { "/" } else { &loc[..pos] } } else { loc };
    let Ok((dst_full, dst_fl)) = path_join(parent, &tab.selected_name[..sl]) else { *status = "Path too long"; return; };
    if let Ok(dst) = core::str::from_utf8(&dst_full[..dst_fl]) {
        if copy_file_content(src, dst) {
            if libwoven::unlink(src).is_ok() {
                *status = "Moved"; tab.selected = usize::MAX; tab.selected_name_len = 0; tab.preview_len = 0;
                tab.clear_sel(); tab.count_entries();
            } else {
                *status = "Moved (source remains - delete failed)";
                tab.count_entries();
            }
        } else { *status = "Move failed"; }
    }
}

fn trash_selected(tab: &mut Tab, status: &mut &'static str) {
    if tab.selected_name_len == 0 { *status = "No file selected"; return; }
    let (full, fl) = tab.full_selected_path();
    if let Ok(src) = core::str::from_utf8(&full[..fl]) {
        let _ = libwoven::mkdir("/mnt/.trash");
        let sl = tab.selected_name_len;
        let Ok((dst_full, dst_fl)) = path_join("/mnt/.trash", &tab.selected_name[..sl]) else { *status = "Path too long"; return; };
        if let Ok(dst) = core::str::from_utf8(&dst_full[..dst_fl]) {
            if copy_file_content(src, dst) {
                if libwoven::unlink(src).is_ok() {
                    *status = "Moved to trash"; tab.selected = usize::MAX; tab.selected_name_len = 0; tab.preview_len = 0;
                    tab.clear_sel(); tab.count_entries();
                } else {
                    *status = "Copied to trash (source remains)";
                    tab.count_entries();
                }
            } else { *status = "Trash failed"; }
        }
    }
}

fn restore_trash(tab: &mut Tab, status: &mut &'static str) {
    if tab.location() != "/mnt/.trash" { *status = "Open Trash first"; return; }
    if tab.selected_name_len == 0 { *status = "No file selected"; return; }
    let (full, fl) = tab.full_selected_path();
    if let Ok(src) = core::str::from_utf8(&full[..fl]) {
        let sl = tab.selected_name_len;
        let Ok((dst_full, dst_fl)) = path_join("/mnt", &tab.selected_name[..sl]) else { *status = "Path too long"; return; };
        if let Ok(dst) = core::str::from_utf8(&dst_full[..dst_fl]) {
            if copy_file_content(src, dst) && libwoven::unlink(src).is_ok() {
                *status = "Restored"; tab.selected = usize::MAX; tab.selected_name_len = 0; tab.preview_len = 0;
                tab.clear_sel(); tab.count_entries();
            } else { *status = "Restore failed"; }
        }
    }
}

fn batch_rename(tab: &mut Tab, status: &mut &'static str, prefix: &[u8]) {
    // rename selected file with prefix + original
    if tab.selected_name_len == 0 { *status = "No file selected"; return; }
    let mut new_name = [0u8; MAX_NAME];
    let mut nl = 0;
    for &b in prefix { if nl < MAX_NAME { new_name[nl] = b; nl += 1; } }
    let sl = tab.selected_name_len;
    if nl + sl <= MAX_NAME { new_name[nl..nl+sl].copy_from_slice(&tab.selected_name[..sl]); nl += sl; }
    rename_selected(tab, status, &new_name[..nl]);
}

// ---- Rendering ----
struct WexView<'a> {
    status: &'a str,
    tabs: &'a [Tab; MAX_TABS],
    tab_count: usize,
    active_tab: usize,
    dual_pane: bool,
    left_pane: &'a Tab,
    right_pane: &'a Tab,
    active_pane: usize,
    filter: [u8; 64],
    filter_len: usize,
    search_mode: bool,
    clip_count: usize,
    clip_cut: bool,
}

fn draw_content_region(canvas: &mut Canvas<'_>, rx: i32, ry: i32, rw: i32, rh: i32, tab: &Tab, filter: &[u8], filter_len: usize, active: bool, sort_mode_override: u8) {
    // header
    canvas.fill_rect(rx, ry, rw as usize, 20, TOOLBAR_BG);
    canvas.draw_text_system(rx + 8, ry + 4, "Name", TEXT);
    canvas.draw_text_system(rx + (rw * 2 / 3), ry + 4, "Type", TEXT);
    canvas.draw_text_system(rx + (rw - 80), ry + 4, "Size", TEXT);
    canvas.fill_rect(rx, ry + 19, rw as usize, 1, BORDER);

    // collect entries
    let mut entries: [Entry; 64] = [Entry { index: 0, name: [0;255], name_len: 0, is_dir: false, size: 0 }; 64];
    let mut ecount = 0usize;
    let mut name_buf = [0u8; 255];
    // gather
    let mut all: [Entry; 512] = [Entry { index: 0, name: [0;255], name_len: 0, is_dir: false, size: 0 }; MAX_ENTRIES];
    let mut acount = 0usize;
    for index in 0..tab.entry_count {
        if acount >= MAX_ENTRIES { break; }
        if libwoven::read_dir(tab.location(), index, &mut name_buf).is_err() { break; }
        // find actual len
        // read_dir returns via name_buf but we don't get length here; re-read properly
        let mut nb = [0u8; 255];
        let Ok((len, is_dir)) = libwoven::read_dir(tab.location(), index, &mut nb) else { break; };
        if !tab.matches_filter(&nb[..len], filter, filter_len) { continue; }
        // stat for size
        let mut full = [0u8; MAX_PATH]; let mut fl = tab.location().len();
        full[..fl].copy_from_slice(tab.location().as_bytes());
        if !tab.location().ends_with('/') && fl < MAX_PATH { full[fl] = b'/'; fl += 1; }
        let nl = len.min(MAX_PATH - fl);
        full[fl..fl+nl].copy_from_slice(&nb[..nl]); fl += nl;
        let size = if let Ok(p) = core::str::from_utf8(&full[..fl]) {
            if let Ok((is_d, sz, _w)) = libwoven::stat(p) { if is_d { 0 } else { sz } } else { 0 }
        } else { 0 };
        all[acount].index = index;
        all[acount].name[..len].copy_from_slice(&nb[..len]);
        all[acount].name_len = len;
        all[acount].is_dir = is_dir;
        all[acount].size = size;
        acount += 1;
    }
    // sort
    Tab::sort_entries(&mut all[..acount], tab.sort_mode);
    let max_rows = ((rh - 24) / ROW_HEIGHT).max(0) as usize;
    let first = tab.first.min(acount);
    let mut shown = 0usize;
    for i in first..acount {
        if shown >= max_rows { break; }
        let e = &all[i];
        let row_y = ry + 20 + (shown as i32) * ROW_HEIGHT;
        let is_sel = tab.selected == e.index || tab.is_sel(e.index);
        if is_sel {
            canvas.fill_rect(rx, row_y, rw as usize, ROW_HEIGHT as usize, SELECTION);
        } else if shown % 2 == 1 {
            canvas.fill_rect(rx, row_y, rw as usize, ROW_HEIGHT as usize, PANEL_BG);
        }
        Tab::file_type_icon(&e.name[..e.name_len], e.is_dir).draw(canvas, rx + 4, row_y + 2, 16);
        let text = core::str::from_utf8(&e.name[..e.name_len]).unwrap_or("?");
        canvas.draw_text_system(rx + 26, row_y + 5, text, TEXT);
        let type_str = Tab::file_type_ext(&e.name[..e.name_len], e.is_dir);
        canvas.draw_text_system(rx + (rw * 2 / 3), row_y + 5, type_str, TEXT_DIM);
        if !e.is_dir {
            let mut buf = [0u8; 16];
            let s = libwoven::format_u64(e.size as u64, &mut buf);
            canvas.draw_text_system(rx + (rw - 80), row_y + 5, core::str::from_utf8(s).unwrap_or("?"), TEXT_DIM);
        }
        shown += 1;
    }
    if acount == 0 {
        canvas.draw_text_system(rx + 8, ry + 24, "Empty folder", TEXT_DIM);
    }
    let _ = (entries, ecount, active, sort_mode_override);
}

fn draw_wex(canvas: &mut Canvas<'_>, size: (i32, i32), pointer: Option<(u16, u16)>, pressed: bool, view: &WexView<'_>) {
    let (w, h) = size;
    canvas.fill_rect(0, 0, w as usize, h as usize, BG);

    // Tab bar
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
        let loc = view.tabs[i].location();
        let name = if loc.len() > 12 { &loc[loc.len()-12..] } else { loc };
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

    let mut sy = content_top + 8;
    canvas.draw_text_system(12, sy, "QUICK ACCESS", ACCENT);
    sy += 18;
    let places = [
        ("/mnt", "Mounted files", KitIcon::Drive),
        ("/usb", "USB drives", KitIcon::Drive),
        ("/mnt/.trash", "Trash", KitIcon::Trash),
        ("/tmp", "Temp", KitIcon::Folder),
    ];
    for (path, name, icon) in &places {
        let active = view.left_pane.location() == *path || view.tabs[view.active_tab].location() == *path;
        let bg = if active { HOVER_COLOR } else { SIDEBAR_BG };
        canvas.fill_rect(8, sy, (sidebar_w - 16) as usize, 20, bg);
        if active { canvas.fill_rect(8, sy, 3, 20, ACCENT); }
        icon.draw(canvas, 12, sy + 2, 16);
        canvas.draw_text_system(30, sy + 4, name, if active { TEXT } else { TEXT_DIM });
        sy += 22;
    }

    sy += 6;
    // Terminal button
    canvas.fill_rect(8, TERM_BTN_Y, (sidebar_w - 16) as usize, 22, HOVER_COLOR);
    stroke_rect(canvas, 8, TERM_BTN_Y, (sidebar_w - 16) as usize, 22, ACCENT);
    KitIcon::Terminal.draw(canvas, 12, TERM_BTN_Y + 3, 16);
    canvas.draw_text_system(30, TERM_BTN_Y + 6, "Open Terminal", TEXT);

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

    // content area
    let content_x = sidebar_w + 8;
    let content_y = content_top + 4;
    let content_w = if view.dual_pane { (w - sidebar_w) / 2 - 12 } else { w - sidebar_w - 16 };
    let content_h2 = content_h - 8;

    if view.dual_pane {
        // left pane
        let left_active = view.active_pane == 0;
        canvas.fill_rect(content_x, content_y, content_w as usize, content_h2 as usize, if left_active { PANEL_BG } else { BG });
        if left_active { stroke_rect(canvas, content_x, content_y, content_w as usize, content_h2 as usize, ACCENT); }
        canvas.draw_text_system(content_x + 4, content_y - 2 + 0, view.left_pane.location(), TEXT_DIM);
        draw_content_region(canvas, content_x, content_y + 12, content_w, content_h2 - 12, view.left_pane, &view.filter, view.filter_len, left_active, view.left_pane.sort_mode);
        // right pane
        let rx = content_x + content_w + 8;
        let right_active = view.active_pane == 1;
        canvas.fill_rect(rx, content_y, content_w as usize, content_h2 as usize, if right_active { PANEL_BG } else { BG });
        if right_active { stroke_rect(canvas, rx, content_y, content_w as usize, content_h2 as usize, ACCENT); }
        canvas.draw_text_system(rx + 4, content_y - 2, view.right_pane.location(), TEXT_DIM);
        draw_content_region(canvas, rx, content_y + 12, content_w, content_h2 - 12, view.right_pane, &view.filter, view.filter_len, right_active, view.right_pane.sort_mode);
    } else {
        let active_tab = view.active_tab;
        let tab = &view.tabs[active_tab];
        canvas.fill_rect(content_x, content_y, content_w as usize, 20, TOOLBAR_BG);
        canvas.draw_text_system(content_x + 8, content_y + 4, "Name", TEXT);
        canvas.draw_text_system(content_x + (content_w * 2 / 3), content_y + 4, "Type", TEXT);
        canvas.draw_text_system(content_x + (content_w - 80), content_y + 4, "Size", TEXT);
        canvas.fill_rect(content_x, content_y + 19, content_w as usize, 1, BORDER);
        draw_content_region(canvas, content_x, content_y, content_w, content_h2, tab, &view.filter, view.filter_len, true, tab.sort_mode);
    }

    // Status bar
    let status_y = h - 32;
    canvas.fill_rect(0, status_y, w as usize, 32, STATUS_BG);
    canvas.fill_rect(0, status_y, w as usize, 1, BORDER);
    let active_tab_ref = if view.dual_pane { view.left_pane } else { &view.tabs[view.active_tab] };
    let status_text = if active_tab_ref.selected_name_len > 0 {
        core::str::from_utf8(&active_tab_ref.selected_name[..active_tab_ref.selected_name_len]).unwrap_or("?")
    } else {
        view.status
    };
    canvas.draw_text_system(12, status_y + 10, status_text, TEXT);
    canvas.draw_text_system(w - 300, status_y + 10, "Items:", TEXT_DIM);
    let mut buf = [0u8; 16];
    let count_str = libwoven::format_u64(active_tab_ref.entry_count as u64, &mut buf);
    canvas.draw_text_system(w - 250, status_y + 10, core::str::from_utf8(count_str).unwrap_or("?"), TEXT);
    canvas.draw_text_system(w / 2 - 100, status_y + 10, active_tab_ref.location(), TEXT_DIM);
    if view.clip_count > 0 {
        let clip_label = if view.clip_cut { "Cut" } else { "Copied" };
        canvas.draw_text_system(w - 180, status_y + 10, clip_label, ACCENT);
    }

    // Preview pane (thumbnail for images)
    let active_tab_ref = if view.dual_pane { view.left_pane } else { &view.tabs[view.active_tab] };
    if active_tab_ref.thumb_valid {
        let preview_y = status_y - 72;
        let tw = active_tab_ref.thumb_w as usize;
        let th = active_tab_ref.thumb_h as usize;
        let scale = if tw > 0 && th > 0 { (64 / tw.max(th)).max(1) } else { 1 };
        let dw = tw * scale;
        let dh = th * scale;
        // background
        canvas.fill_rect(content_x, preview_y, dw + 8, dh + 8, PANEL_BG);
        stroke_rect(canvas, content_x, preview_y, dw + 8, dh + 8, BORDER);
        canvas.draw_text_system(content_x + 4, preview_y + 4, "Thumb:", ACCENT);
        for y in 0..th {
            for x in 0..tw {
                let px = active_tab_ref.thumb[y * tw + x];
                for sy in 0..scale {
                    for sx in 0..scale {
                        canvas.fill_rect(content_x + 4 + (x * scale + sx) as i32, preview_y + 16 + (y * scale + sy) as i32, 1, 1, px);
                    }
                }
            }
        }
    } else if active_tab_ref.preview_len > 0 {
        let preview_y = status_y - 52;
        let pw = (content_w as i32).min(500);
        canvas.fill_rect(content_x, preview_y, pw as usize, 44, PANEL_BG);
        stroke_rect(canvas, content_x, preview_y, pw as usize, 44, BORDER);
        canvas.draw_text_system(content_x + 4, preview_y + 4, "Preview:", ACCENT);
        let preview = core::str::from_utf8(&active_tab_ref.preview[..active_tab_ref.preview_len])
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

fn render(window: &GraphicsSurface, scratch: &mut libwoven::alloc::vec::Vec<u32>, pointer: Option<(u16, u16)>, pressed: bool, view: &WexView<'_>) -> bool {
    let width = window.width() as usize;
    let height = window.height() as usize;
    let rows = height.min(32).min((16 * 1024 / width).max(1));
    let length = width * rows;
    if length > scratch.len() {
        if scratch.try_reserve_exact(length - scratch.len()).is_err() { return false; }
        scratch.resize(length, 0);
    }
    for y in (0..height).step_by(rows) {
        let count = rows.min(height - y);
        let Some(mut canvas) = Canvas::new(&mut scratch[..width * count], 0, y as i32, width, count) else { return false; };
        draw_wex(&mut canvas, (width as i32, height as i32), pointer, pressed, view);
        if window.write(0, y as u16, width as u16, count as u16, canvas.pixels()).is_err() { return false; }
    }
    true
}

macro_rules! render_wex {
    ($window:expr, $scratch:expr, $pointer:expr, $pressed:expr, $status:expr,
     $tabs:expr, $tab_count:expr, $active_tab:expr,
     $dual_pane:expr, $left_pane:expr, $right_pane:expr, $active_pane:expr,
     $filter:expr, $filter_len:expr, $search_mode:expr,
     $clip_count:expr, $clip_cut:expr) => {{
        let view = WexView {
            status: $status,
            tabs: $tabs,
            tab_count: $tab_count,
            active_tab: $active_tab,
            dual_pane: $dual_pane,
            left_pane: $left_pane,
            right_pane: $right_pane,
            active_pane: $active_pane,
            filter: $filter,
            filter_len: $filter_len,
            search_mode: $search_mode,
            clip_count: $clip_count,
            clip_cut: $clip_cut,
        };
        render($window, $scratch, $pointer, $pressed, &view)
    }};
}

fn toolbar_button_at(x: i32, y: i32) -> Option<&'static str> {
    if !(TOOLBAR_Y + 3..TOOLBAR_Y + 3 + TOOLBAR_BUTTON_HEIGHT).contains(&y) { return None; }
    let positions = [
        (8i32, "New"), (64, "Delete"), (120, "Rename"), (176, "Copy"),
        (232, "Move"), (288, "Trash"), (344, "Up"), (400, "Back"),
        (456, "Fwd"), (REFRESH_X, "Refresh"), (568, "View"), (624, "Sort"),
    ];
    for (bx, label) in &positions {
        if x >= *bx && x < *bx + TOOLBAR_BUTTON_WIDTH { return Some(label); }
    }
    None
}

fn refresh_hit(x: i32, y: i32) -> bool {
    (REFRESH_X..REFRESH_X + TOOLBAR_BUTTON_WIDTH).contains(&x)
        && (TOOLBAR_Y + 3..TOOLBAR_Y + 3 + TOOLBAR_BUTTON_HEIGHT).contains(&y)
}

fn send_resize(window: &GraphicsSurface, shell: libwoven::process::Id) -> bool {
    let mut response = [0u8; 16];
    response[..4].copy_from_slice(b"WRSZ");
    response[4..12].copy_from_slice(&window.handle().to_le_bytes());
    response[12..14].copy_from_slice(&(window.width() as u16).to_le_bytes());
    response[14..].copy_from_slice(&(window.height() as u16).to_le_bytes());
    libwoven::message_send(shell, &response).is_ok()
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

// ---- CLI helpers (unchanged) ----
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
    if copy_file_content(src, dst) { 0 } else { 1 }
}
fn move_file(src: &[u8], dst: &[u8]) -> i32 {
    let (Ok(src), Ok(dst)) = (core::str::from_utf8(src), core::str::from_utf8(dst)) else { return 2; };
    if copy_file_content(src, dst) {
        let _ = libwoven::unlink(src);
        0
    } else { 1 }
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

fn run_gui(shell: Option<&[u8]>) -> ! {
    let Some(shell) = shell.and_then(parse_u64).map(libwoven::process::Id) else { fail(7) };
    let mut window = match GraphicsSurface::create(WIDTH, HEIGHT) { Ok(w) => w, Err(_) => fail(1) };
    if TABS_CLAIMED.swap(true, Ordering::AcqRel) { fail(1); }
    let tabs = unsafe { &mut *TABS.0.get() };
    for tab in tabs.iter_mut() { tab.open("/mnt"); }
    let mut tab_count = 1usize;
    let mut active_tab = 0usize;
    let mut dual_pane = false;
    let mut active_pane = 0usize;
    let mut left_pane = Tab::empty(); left_pane.open("/mnt");
    let mut right_pane = Tab::empty(); right_pane.open("/mnt");
    let mut status = "Ready";
    let mut scratch = libwoven::alloc::vec::Vec::new();
    let mut pointer = None;
    let mut pointer_pressed = false;
    let mut tab_names: [&str; MAX_TABS] = ["/mnt", "/mnt", "/mnt", "/mnt", "/mnt", "/mnt", "/mnt", "/mnt"];
    let mut filter = [0u8; 64];
    let mut filter_len = 0usize;
    let mut search_mode = false;
    // clipboard
    let mut clip_paths: [[u8; MAX_PATH]; CLIP_MAX] = [[0; MAX_PATH]; CLIP_MAX];
    let mut clip_lens = [0usize; CLIP_MAX];
    let mut clip_count = 0usize;
    let mut clip_cut = false;
    let mut closed_tabs: [[u8; MAX_PATH]; 8] = [[0; MAX_PATH]; 8];
    let mut closed_lens = [0usize; 8];
    let mut closed_count = 0usize;

    if !render_wex!(&window, &mut scratch, None, false, status, tabs, tab_count, active_tab,
        dual_pane, &left_pane, &right_pane, active_pane, filter, filter_len, search_mode, clip_count, clip_cut) {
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
        || libwoven::message_send(shell, libwoven::gui_protocol::OPT_IN).is_err() {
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
                let _ = render_wex!(&window, &mut scratch, pointer, pointer_pressed, status, tabs, tab_count, active_tab,
                    dual_pane, &left_pane, &right_pane, active_pane, filter, filter_len, search_mode, clip_count, clip_cut);
                continue;
            }
            if message.get(..4) == Some(&b"WSIZ"[..]) && length == 8 {
                let width = u32::from(u16::from_le_bytes([message[4], message[5]]));
                let height = u32::from(u16::from_le_bytes([message[6], message[7]]));
                if let Ok(resized) = GraphicsSurface::create(width, height) {
                    if render_wex!(&resized, &mut scratch, pointer, pointer_pressed, status, tabs, tab_count, active_tab,
                        dual_pane, &left_pane, &right_pane, active_pane, filter, filter_len, search_mode, clip_count, clip_cut)
                        && resized.share_with(shell).is_ok()
                        && send_resize(&resized, shell) {
                        window = resized;
                    } else {
                        let _ = libwoven::print("WEX: replacement surface render or publication failed\n");
                    }
                } else {
                    let _ = libwoven::print("WEX: replacement surface allocation refused\n");
                }
            } else if let Some((code, ascii)) = libwoven::gui_protocol::decode_key(&message[..length]) {
                use libwoven::gui_protocol::key;
                let tab = if dual_pane {
                    if active_pane == 0 { &mut left_pane } else { &mut right_pane }
                } else { &mut tabs[active_tab] };
                match (code, ascii) {
                    (key::ASCII, Some(b'b')) => tab.open("/usb"),
                    (key::ENTER, _) if !search_mode && tab.selected_name_len == 0 => {
                        tab.refresh();
                        let _ = libwoven::print("WovenFiles: keyboard refreshed\n");
                    }
                    (key::ENTER, _) if !search_mode => tab.activate(),
                    (key::TAB, _) if tab.entry_count > 0 && !dual_pane => {
                        let index = if tab.selected >= tab.entry_count.saturating_sub(1) { 0 } else { tab.selected.saturating_add(1) };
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
                    (key::ARROW_LEFT, _) if dual_pane => { active_pane = 0; }
                    (key::ARROW_RIGHT, _) if dual_pane => { active_pane = 1; }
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
                            b'u' | b'U' => tab.up(),
                            b'B' => batch_rename(tab, &mut status, b"renamed_"),
                            b'n' | b'N' => create_folder(tab, &mut status),
                            b'd' | b'D' => delete_recursive(tab, &mut status),
                            b'c' | b'C' => copy_selected(tab, &mut status),
                            b'm' | b'M' => move_selected(tab, &mut status),
                            b't' | b'r' | b'T' | b'R' => { tab.refresh(); let _ = libwoven::print("WovenFiles: refreshed\n"); }
                            b'w' | b'W' => {
                                if tab_count > 1 {
                                    // save closed
                                    if closed_count < 8 {
                                        let loc = tabs[active_tab].location();
                                        let l = loc.len().min(MAX_PATH);
                                        closed_tabs[closed_count][..l].copy_from_slice(loc.as_bytes());
                                        closed_lens[closed_count] = l;
                                        closed_count += 1;
                                    }
                                    tab_count -= 1;
                                    if active_tab >= tab_count { active_tab = tab_count.saturating_sub(1); }
                                }
                            }
                            b'p' | b'P' => { dual_pane = !dual_pane; }
                            b'v' | b'V' => { tab.view_mode = if tab.view_mode == 0 { 1 } else { 0 }; }
                            b's' | b'S' => { tab.sort_mode = (tab.sort_mode + 1) % 7; tab.count_entries(); }
                            b'1'..=b'8' => { let idx = (key - b'1') as usize; if idx < tab_count { active_tab = idx; } }
                            b'x' | b'X' => {
                                // cut selected to clipboard
                                if tab.selected_name_len > 0 {
                                    let (full, fl) = tab.full_selected_path();
                                    if clip_count < CLIP_MAX {
                                        let l = fl.min(MAX_PATH);
                                        clip_paths[clip_count][..l].copy_from_slice(&full[..l]);
                                        clip_lens[clip_count] = l;
                                        clip_count += 1;
                                    }
                                    clip_cut = true;
                                    status = "Cut to clipboard";
                                }
                            }
                            3 => {
                                // Ctrl+C (ETX) copy
                                if tab.selected_name_len > 0 {
                                    let (full, fl) = tab.full_selected_path();
                                    if clip_count < CLIP_MAX {
                                        let l = fl.min(MAX_PATH);
                                        clip_paths[clip_count][..l].copy_from_slice(&full[..l]);
                                        clip_lens[clip_count] = l;
                                        clip_count += 1;
                                    }
                                    clip_cut = false;
                                    status = "Copied to clipboard";
                                }
                            }
                            22 => {
                                // Ctrl+V paste
                                for i in 0..clip_count {
                                    let src = core::str::from_utf8(&clip_paths[i][..clip_lens[i]]).unwrap_or("");
                                    if src.is_empty() { continue; }
                                    // derive name
                                    let name = src.rsplit('/').next().unwrap_or(src);
                                    if let Ok((dst_full, dst_fl)) = path_join(tab.location(), name.as_bytes()) {
                                        if let Ok(dst) = core::str::from_utf8(&dst_full[..dst_fl]) {
                                            if copy_file_content(src, dst) {
                                                status = "Pasted";
                                            }
                                        }
                                    }
                                }
                                if clip_cut {
                                    for i in 0..clip_count {
                                        let src = core::str::from_utf8(&clip_paths[i][..clip_lens[i]]).unwrap_or("");
                                        let _ = libwoven::unlink(src);
                                    }
                                    clip_count = 0; clip_cut = false;
                                }
                                tab.count_entries();
                            }
                            b'z' | b'Z' if tab.selected_name_len > 0 => {
                                // properties: show size via stat
                                let (full, fl) = tab.full_selected_path();
                                if let Ok(p) = core::str::from_utf8(&full[..fl]) {
                                    if let Ok((is_dir, size, writable)) = libwoven::stat(p) {
                                        let kind = if is_dir { "dir" } else { "file" };
                                        let _ = libwoven::print("Props: "); let _ = libwoven::print(p);
                                        let _ = libwoven::print(" "); let _ = libwoven::print(kind);
                                        let mut buf = [0u8; 16];
                                        let _ = libwoven::print(" size=");
                                        let _ = libwoven::write_all(1, libwoven::format_u64(size as u64, &mut buf));
                                        let _ = libwoven::print(if writable { " rw" } else { " ro" });
                                        let _ = libwoven::print("\n");
                                        status = if is_dir { "Dir properties (see serial)" } else { "File properties (see serial)" };
                                    }
                                }
                            }
                            b'q' | b'Q' => {
                                // reopen closed tab
                                if closed_count > 0 {
                                    closed_count -= 1;
                                    let l = closed_lens[closed_count];
                                    if l > 0 {
                                        if let Ok(p) = core::str::from_utf8(&closed_tabs[closed_count][..l]) {
                                            if tab_count < MAX_TABS {
                                                tabs[tab_count].open(p);
                                                tab_count += 1;
                                                active_tab = tab_count - 1;
                                            }
                                        }
                                    }
                                }
                            }
                            b'+' => { if tab_count < MAX_TABS { let loc = tab.location(); let l = loc.len().min(MAX_PATH); let mut buf = [0u8; MAX_PATH]; buf[..l].copy_from_slice(loc.as_bytes()); tabs[tab_count].open(core::str::from_utf8(&buf[..l]).unwrap_or("/mnt")); tab_count += 1; } }
                            b'0' => { dual_pane = !dual_pane; }
                            _ => {}
                        }
                    }
                    // update tab names
                    for i in 0..tab_count {
                        let loc = tabs[i].location();
                        let _ = loc;
                    }
                }
                // Sync left/right pane paths from tabs when not dual? keep separate.
                let _ = render_wex!(&window, &mut scratch, pointer, pointer_pressed, status, tabs, tab_count, active_tab,
                    dual_pane, &left_pane, &right_pane, active_pane, filter, filter_len, search_mode, clip_count, clip_cut);
            } else if length == 10 && &message[..4] == b"WPBT" && message[4] == 0 {
                let x = u16::from_le_bytes([message[6], message[7]]);
                let y = u16::from_le_bytes([message[8], message[9]]);
                pointer = Some((x, y));
                pointer_pressed = message[5] == 1;
                let (xi, yi) = (i32::from(x), i32::from(y));
                if !pointer_pressed && core::mem::take(&mut refresh_pressed) && refresh_hit(xi, yi) {
                    let tab = if dual_pane { if active_pane == 0 { &mut left_pane } else { &mut right_pane } } else { &mut tabs[active_tab] };
                    tab.refresh();
                    let _ = libwoven::print("WovenFiles: pointer refreshed\n");
                }
                if pointer_pressed {
                    refresh_pressed = refresh_hit(xi, yi);
                    if refresh_pressed {
                        let _ = libwoven::print("WovenFiles: refresh pressed\n");
                    }
                    if let Some(btn) = toolbar_button_at(xi, yi) {
                        let tab = if dual_pane { if active_pane == 0 { &mut left_pane } else { &mut right_pane } } else { &mut tabs[active_tab] };
                        match btn {
                            "New" => create_folder(tab, &mut status),
                            "Delete" => delete_recursive(tab, &mut status),
                            "Rename" => {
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
                            "Sort" => { tab.sort_mode = (tab.sort_mode + 1) % 7; tab.count_entries(); }
                            _ => {}
                        }
                    } else if (8..SIDEBAR_WIDTH - 8).contains(&xi) {
                        let tab = if dual_pane { if active_pane == 0 { &mut left_pane } else { &mut right_pane } } else { &mut tabs[active_tab] };
                        if (TERM_BTN_Y..TERM_BTN_Y + 22).contains(&yi) {
                            let mut cmd_buf = [0u8; 128];
                            let loc = tab.location();
                            let prefix = b"woven-terminal --gui ";
                            let mut len = prefix.len();
                            cmd_buf[..prefix.len()].copy_from_slice(prefix);
                            let mut digits = [0u8; 20];
                            let pid_str = libwoven::format_u64(shell.0, &mut digits);
                            let pid_len = pid_str.len().min(cmd_buf.len() - len);
                            cmd_buf[len..len + pid_len].copy_from_slice(&pid_str[..pid_len]);
                            len += pid_len;
                            let cwd_prefix = b" --cwd ";
                            if len + cwd_prefix.len() + loc.len() <= cmd_buf.len() {
                                cmd_buf[len..len + cwd_prefix.len()].copy_from_slice(cwd_prefix);
                                len += cwd_prefix.len();
                                let loc_bytes = loc.as_bytes();
                                let loc_len = loc_bytes.len().min(cmd_buf.len() - len);
                                cmd_buf[len..len + loc_len].copy_from_slice(&loc_bytes[..loc_len]);
                                len += loc_len;
                            }
                            if let Ok(cmd) = core::str::from_utf8(&cmd_buf[..len]) {
                                let _ = libwoven::spawn(cmd);
                                status = "Terminal opened";
                            }
                        } else {
                        let target = [
                            (QUICK_LINK_TOP, 20, "/mnt"),
                            (QUICK_LINK_TOP + QUICK_LINK_STRIDE, 20, "/usb"),
                            (QUICK_LINK_TOP + 2 * QUICK_LINK_STRIDE, 20, "/mnt/.trash"),
                            (QUICK_LINK_TOP + 3 * QUICK_LINK_STRIDE, 20, "/tmp"),
                        ].into_iter().find(|&(top, height, _)| (top..top + height).contains(&yi));
                        if let Some((_, _, path)) = target {
                            tab.open(path);
                        }
                        }
                    } else {
                        // list click -> determine pane and row
                        let (pane_x_offset, pane_tab) = if dual_pane {
                            let cw = (window.width() as i32 - SIDEBAR_WIDTH) / 2 - 12;
                            let left_x = SIDEBAR_WIDTH + 8;
                            let right_x = left_x + cw + 8;
                            if xi >= right_x {
                                (right_x, 1usize)
                            } else {
                                (left_x, 0usize)
                            }
                        } else {
                            (SIDEBAR_WIDTH + 8, 0usize)
                        };
                        if dual_pane {
                            if pane_tab == 0 { active_pane = 0; } else { active_pane = 1; }
                        }
                        let tab = if dual_pane { if active_pane == 0 { &mut left_pane } else { &mut right_pane } } else { &mut tabs[active_tab] };
                        let row = (yi - LIST_TOP) / ROW_HEIGHT;
                        let max_rows = (window.height() as i32 - CONTENT_TOP - 92) / ROW_HEIGHT;
                        if row >= 0 && row < max_rows && tab.pick_row(row as usize, &filter, filter_len) {
                            // if clicking same row again, activate
                        }
                    }
                }
                let _ = render_wex!(&window, &mut scratch, pointer, pointer_pressed, status, tabs, tab_count, active_tab,
                    dual_pane, &left_pane, &right_pane, active_pane, filter, filter_len, search_mode, clip_count, clip_cut);
            }
        }
    }
    libwoven::exit(0)
}

// pick_row helper on Tab (needs to be in impl; add here via separate impl block)
impl Tab {
    fn pick_row(&mut self, row: usize, filter: &[u8], filter_len: usize) -> bool {
        let mut name = [0; 255];
        let mut visible = 0usize;
        for index in self.first..MAX_ENTRIES {
            let Ok((length, is_dir)) = libwoven::read_dir(self.location(), index, &mut name) else { break; };
            if !self.matches_filter(&name[..length], filter, filter_len) { continue; }
            if visible == row {
                self.select_entry(index, &name[..length], is_dir);
                return true;
            }
            visible += 1;
        }
        false
    }
}
