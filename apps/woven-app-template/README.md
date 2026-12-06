# WovenHat App Template

This is a template for creating WovenHat OS applications.

## Structure
```
woven-app-template/
  src/
    main.rs    - Entry point, CLI + GUI dispatch
    gui.rs     - GUI rendering and input handling
  Cargo.toml   - Package manifest
```

## Building
```bash
cd apps/woven-app-template
cargo build --release --target x86_64-unknown-none
```

## Packaging
```bash
WOVENHAT_APP_TRUSTED_PUBLIC_KEY_HEX=<key> \
  target/wapp-packager/debug/wovenhat-wapp-packager \
  apps/woven-app-template/target/x86_64-unknown-none/release/wovenhat-app-template \
  target/system-apps/0.8.0/packages/woven-app-template.wapp
```

## Template Features
- GUI mode with dynamic surface sizing
- Theme support (DARK, LIGHT, HIGH_CONTRAST)
- Input handling (keyboard, mouse, arrow keys)
- File operations (open, read, write)
- IPC with shell (WOPN, WCAP, WKEY2, WPBT)
- Status bar and toolbar
- Sidebar with navigation
- Content area with scrolling

## Adapting for Your App
1. Copy this template to `apps/woven-<name>`
2. Update `Cargo.toml` with your app name
3. Modify `gui.rs` for your app's specific UI
4. Add app-specific logic in `main.rs`
5. Build and package
6. Add to `build_image4.bat` for image inclusion
