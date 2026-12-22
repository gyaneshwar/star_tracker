# 01: Project scaffold (Tauri v2 + Vite + TS + SQLite + logging)

**What to build:** a runnable desktop app that opens a transparent, always-on-top, frameless, floating window using the system webview, with the Rust↔TypeScript build pipeline working, the bundled SQLite dependency wired in, and error logging enabled. Launching the app shows an empty transparent window that can be closed normally; this proves the whole toolchain end to end before any feature exists.

**Blocked by:** None (can start immediately)

**Status:** ready-for-agent

- [ ] Tauri v2 project builds and runs (Rust core + system webview), per ADR-0001.
- [ ] Frontend toolchain (Vite + vanilla TypeScript) compiles and serves, per ADR-0003.
- [ ] The timer window opens transparent, frameless, always-on-top, and without a taskbar entry.
- [ ] Bundled SQLite dependency (rusqlite) is available and initialises a connection, per ADR-0002.
- [ ] Error logging is configured so runtime errors are written to a log.
- [ ] A clean `npm`/`cargo` build succeeds from a fresh checkout with no manual installation beyond the documented toolchain.
