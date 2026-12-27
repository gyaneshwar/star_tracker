# Development

How to launch, build, test, and verify Star Tracker. Read this before running or
testing the app.

## Running and verifying the app

- `npm run tauri dev` is the only command that launches the app.
- `npm run dev` is Vite only and opens a browser tab — never use it to check the app.
- Release binary: `src-tauri/target/release/star-tracker` (frontend assets embedded, no dev server).
- The window is transparent, frameless, and always-on-top (`src-tauri/tauri.conf.json`), with
  click-through corners. With nothing rendered it is invisible — that is expected, not a bug.
  Do not leave test placeholders (such as blinking squares) behind.
- Logs: `star-tracker.log` in the platform log directory (`~/Library/Logs/com.startracker.app/`
  on macOS). `RUST_LOG` sets the filter (default `info`).
- `bundle.active` is `false`: `npm run tauri build` produces no installer.

## Commands

Run git and cargo from the repository root. `src-tauri/.git` is a stray empty repository — git
commands run inside `src-tauri/` resolve to an orphan `master` and fail.

Rust (`--manifest-path src-tauri/Cargo.toml`):

```sh
cargo build --manifest-path src-tauri/Cargo.toml
cargo test --manifest-path src-tauri/Cargo.toml
cargo test --manifest-path src-tauri/Cargo.toml <test_name>   # single test
cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets
```

Clippy pedantic and restriction lints are `warn` in `Cargo.toml`; keep them clean. Added
`#[allow(…)]` needs a `reason = "…"`.

TypeScript:

```sh
npm run typecheck
npm run build
```

`src-tauri/tests/storage.rs` is the integration test suite; there is no frontend test runner yet.
