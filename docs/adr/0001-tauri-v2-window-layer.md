# Tauri v2 for the windowed UI

The app needs a cross-platform, floating, always-on-top timer with a transparent (square/circle) shaped window plus a native tray and right-click menu, and Rust was preferred. We chose **Tauri v2** (Rust backend + system webview frontend) over the pure-Rust GUI frameworks, because it is the only option that delivers stable always-on-top, cross-platform transparency, and native tray/menu in one codebase.

**Considered Options**:
- **egui/eframe, iced, Slint** — rejected because none offer true per-pixel shaped windows, and always-on-top is unsupported on Wayland and tray support is less mature.

**Consequences**:
- Two languages (Rust + TS) and a webview dependency; slower cold start (~100–300ms).
- Shaped windows are approximated: transparent rectangle + drawn shape + click-through corners via `set_ignore_cursor_events`.
- Always-on-top unsupported on Wayland; Linux tray mouse events unsupported (context menu still works).
