# WovenHat Explorer (WEX) — Architecture Specification

## Product Identity
- **Name**: WovenHat Explorer
- **Short name**: WEX
- **Classification**: Native system file management environment
- **Design philosophy**: Performance first, security by design, predictable behavior

## Capability Matrix

| Capability | Status | Notes |
|---|---|---|
| Directory enumeration | Implemented | `libwoven::read_dir` |
| File metadata | Partial | Basic (name, is_dir) |
| Path normalization | Implemented | `libwoven::mkdir`, `unlink`, `rename` |
| Unicode filenames | Implemented | UTF-8 throughout |
| File identity | Partial | Path-based identity |
| Symbolic links | Not implemented | Kernel lacks symlink support |
| Mount points | Partial | /mnt, /usb via VFS |
| File watching | Not implemented | No inotify equivalent |
| Permission-aware ops | Partial | Kernel enforces FileWrite |
| Cancellation | Not implemented | No async I/O in userspace |
| Async I/O | Not implemented | Synchronous syscalls only |
| Directory caching | Not implemented | No client-side cache |
| Tabs | Not implemented | Single view only |
| Dual-pane | Not implemented | Single pane only |
| Search | Not implemented | No indexing service |
| Thumbnails | Not implemented | No thumbnail cache |
| Preview | Partial | Text preview only |
| Trash/Recycle bin | Not implemented | Direct delete only |
| File operations (copy/move) | Partial | Via CLI args, not GUI |
| Drag-and-drop | Not implemented | No DnD protocol |
| Context menus | Not implemented | No right-click menus |
| Keyboard shortcuts | Partial | Basic (U, N, D, R) |
| Dark/light theme | Implemented | Theme::DARK/LIGHT |
| HiDPI scaling | Implemented | Compositor scale + 2x font |
| Virtualized rendering | Not implemented | Fixed row count |

## Component Boundaries

```
WEX App (Ring 3)
  ├── Navigation (path, history, tabs)
  ├── Filesystem (libwoven VFS API)
  ├── Rendering (Canvas, GraphicsSurface)
  ├── Operations (copy, move, delete, rename)
  ├── Search (planned: local index)
  ├── Preview (text, planned: images/PDF)
  └── Shell IPC (message_send/receive)
```

## Security Model
- Least-privilege: runs as normal user process
- Path traversal prevention: kernel validates all paths
- No script execution for previews
- File operations require FileWrite capability

## Implementation Roadmap
- E0: ✅ Audit complete
- E1: ✅ Filesystem abstraction (libwoven)
- E2: ✅ Basic UI (improved with TrueType, larger icons)
- E3: 🔄 Tabs, panes (in progress)
- E4: 🔄 File operations engine (partial)
- E5: 🔄 Preview (text only)
- E6: ❌ Search (not started)
- E7: 🔄 Security (kernel-enforced)
- E8: ❌ Storage intelligence (not started)
- E9: 🔄 Storage providers (local + USB)
- E10: ✅ Desktop integration
- E11: ❌ Developer tools
- E12: ❌ Extension framework
- E13: ❌ Intelligent organization
- E14: 🔄 Performance (virtualized rendering pending)
- E15: ❌ Production qualification

## Known Limitations
- No tabs or dual-pane yet
- No search or indexing
- No thumbnail generation
- No trash/recycle bin
- No drag-and-drop
- No context menus
- Direct file deletion (no undo)
- Text preview only (no images/PDF)
- No virtualized rendering for large directories
