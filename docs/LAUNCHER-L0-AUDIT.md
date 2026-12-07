# WeaveLaunch — L0 Repository Audit

## 1. Existing launcher location

The launcher is embedded in the desktop shell: `apps/woven-shell/src/main.rs`. It is not a separate crate. The shell owns the launcher state, rendering, input handling, and application launching.

Key functions:
- `toggle_launcher()` — opens/closes the launcher panel
- `launcher_key()` — keyboard navigation within launcher
- `start_app()` — launches a catalog entry
- `render` / `render_launcher` — draws the launcher panel
- Application catalog loaded via `load_catalog()` from `/etc/wovenhat/apps` or similar

## 2. What currently works

- Launcher opens/closes via taskbar button or F1
- Application catalog discovery (reads app registry)
- Search filtering (substring match on app names)
- Pinned applications (stored in shell state)
- All-applications view
- Keyboard navigation (arrows, Enter, Escape)
- Application launching via `libwoven::spawn()`
- Context menus (pin/unpin, open location)
- Toast notifications on launch failure
- Quick Settings panel alongside launcher
- Launcher anchored to bottom taskbar
- Dark theme (Midnight Mint palette)

## 3. What is incomplete / missing (per L0-L12 spec)

- Floating panel above taskbar (currently full-height side panel)
- Universal search (files, settings, commands) — only app search
- "Continue working" region (recent files/folders/apps) — not implemented
- Account/session controls in launcher — not present
- All-applications view with categories — partial
- Quick search mode (compact) — not present
- Full-screen mode — not present
- Command palette (`>` prefix) — not present
- Workspace save/restore — not present
- Pinning persistence across boots — not present
- Application context menus (open new window, etc.) — partial
- Search ranking (fuzzy, prefix, keyword) — basic substring only
- Search cancellation — not implemented
- Accessibility (focus indicators, screen reader) — minimal
- Performance benchmarks — not measured
- Light theme support in launcher — uses dark only

## 4. Hardcoded elements

- Application list comes from catalog (not hardcoded), but pinned apps default set may be hardcoded
- Search is substring-only, no fuzzy/prefix ranking
- Launcher dimensions fixed
- No per-user preference persistence

## 5. Performance concerns

- Launcher renders full panel on open (no incremental/damage tracking for launcher region specifically)
- Search scans all apps synchronously on each keystroke
- No icon caching beyond what shell provides
- No virtualized list for large app catalogs

## 6. Security concerns

- Application launch validates executable via kernel exec
- No manifest validation in launcher (relies on catalog)
- Search does not enforce filesystem permissions (only searches apps, not files)

## 7. Architecture assessment

- Launcher is tightly coupled to shell (single file, ~5000+ lines)
- No separate launcher crate/module
- State is in Shell struct fields
- Rendering is in shell's render pipeline
- Input handling is in shell's key/mouse dispatch

## 8. Baseline measurements

Not fabricated. No launcher-specific benchmark harness exists. Performance targets in L11 are aspirational.

## 9. Conclusion

The existing launcher is functional but basic. It provides app discovery, search, pinning, and launching. Major gaps vs. the L0-L12 spec: universal search (files/settings/commands), continue-working region, account controls, command palette, workspace management, persistence, accessibility, and performance optimization. The full redesign is a multi-milestone effort. Given the shared repository and concurrent agent work, implementation should proceed incrementally.
