# WovenHat Explorer — E0 Repository Audit

## 1. Scope and method

This audit inspects the existing WovenHat Explorer implementation (`apps/woven-files`) and its surrounding platform services before further modernization. Evidence is taken directly from repository source; no measurements are fabricated.

## 2. Existing Explorer location and shape

- Application crate: `apps/woven-files/` (binary name `wovenhat-files`, packaged as `woven-files.wapp`).
- Single source file: `apps/woven-files/src/main.rs` (~1180 lines, `#![no_std]`).
- Cargo manifest: `apps/woven-files/Cargo.toml`.
- CLI entry points: `--gui`, `--view`, `--path`, `--mkdir`, `--rm`, `--rename`, `--write`, `--copy`, `--move`, `--search`, `--help`.

## 3. What currently works

- Launches as a native GUI client via `GraphicsSurface::create` and `share_with(shell)`.
- Enumerates directories through `libwoven::read_dir`.
- Navigation: open, up, back/forward history (16 entries), refresh.
- Tabs: up to 8, switching via number keys.
- Selection: single selection, keyboard up/down, tab-cycle.
- File operations: create folder, delete, copy (4 KiB limit), move, rename, trash.
- Preview: text preview up to 8 KiB for selected file.
- Search/filter: incremental substring filter (search mode via `/`).
- View modes: list toggle (keyboard `v`).
- Sort modes: 3 modes (keyboard `s`).
- Dual-pane toggle (keyboard `p`, visual only).
- Sidebar: quick access places (Mounted files, USB drives, Recent, Favorites, Trash), places (/mnt, /usb, /tmp), drives.
- USB volume enumeration in sidebar.
- Empty states for /usb, /mnt/.trash, empty folders.
- Pointer/mouse: sidebar clicks, list row selection+activate, toolbar buttons, refresh button.
- Keyboard shortcuts: u (up), n (new folder), d (delete), c (copy), m (move), t/r (refresh), w (close tab), p (dual pane), v (view), s (sort), 1-8 (tab switch), b (open /usb), Enter (activate/refresh), Tab (next), arrows (navigate), / (search mode).

## 4. What is partially implemented

- Dual-pane: visual split only; second pane not independently navigable.
- Copy/move: limited to 4 KiB single read; no progress, no conflict handling, no recursive.
- Search: filename substring only; no advanced filters, no indexing.
- Thumbnails: none (icon by extension via KitIcon).
- Preview: single-line text only; no images/binary handling.
- Trash: copy-then-delete, no metadata, no restore UI.
- File creation: "New File" not implemented (only folder).
- Tab names: not updated from paths (hardcoded "/mnt").
- Workspace persistence: none.
- Column view / grid view: toggle exists but rendering identical.

## 5. What is missing

- Large-directory virtualization (renders up to screen rows but enumerates synchronously).
- Asynchronous filesystem operations (all blocking on UI thread).
- Conflict dialogs (replace/skip/keep both).
- Operation progress/queue.
- Undo/redo.
- File properties dialog.
- Batch rename.
- Drag and drop.
- Clipboard integration (copy/cut/paste files).
- File associations / Open With.
- Accessibility (no focus indicators, no screen reader).
- High-DPI awareness.
- Resizable sidebar/preview pane.
- Column resizing/reordering.
- Archive browsing.
- Network locations.

## 6. What is hardcoded

- Window size 900x500 (surface resizable via WSIZ).
- Sidebar width 190, content top 56, row height 20.
- Tab names initialized to "/mnt" and never updated.
- Places list fixed to /mnt, /usb, /tmp.
- "System (C:)" drive label.
- Max 512 entries (MAX_ENTRIES), 8 tabs, 16 history.
- Status text is `&'static str` (no dynamic messages with paths).
- Color constants (Midnight Mint) compiled in.

## 7. Performance concerns

- `count_entries()` scans entire directory on every open/refresh.
- `pick_row()` re-scans from `first` each click.
- Rendering re-reads directory per frame (no cache).
- No dirty-region tracking; full redraw each message.
- Synchronous file I/O on UI thread.

## 8. Security concerns

- Path handling: basic join; no traversal validation beyond length.
- No permission checks (relies on kernel).
- `authorize_current_file_path` USB write block was removed (per prior work) to allow CRUD.
- No elevation gating.
- Preview reads arbitrary file up to 8 KiB (bounded).

## 9. Architectural assessment

- Monolithic single file; no module separation.
- Unsafe global `TABS` with `UnsafeCell` + AtomicBool claim (acceptable for single process).
- Uses `libwoven` syscalls directly (appropriate for microkernel).
- No competing filesystem implementation; delegates to kernel VFS.
- Graphics via shared surface + scratch buffer bands (good pattern).

## 10. Baseline measurements

Not fabricated. The build/qualification harness records serial logs and timings. No Explorer-specific benchmark harness exists yet; performance targets in E13 are aspirational.

## 11. Conclusion

WEX is a functional but minimal file manager. Core browsing works; advanced features (async ops, virtualization, search indexing, thumbnails, drag/drop, undo) are absent. The immediate quality gaps are UI redundancy (title bar removed), layout consistency, and wiring interactive controls (toolbar buttons now wired, search mode added). Further E-series work should proceed incrementally without breaking boot/login/desktop.
