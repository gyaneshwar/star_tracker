# Star Tracker

A single-user, cross-platform floating countdown timer with TODO tracking, check-ins, and calendar reporting.

## Toolchain

- Rust (stable) with Cargo
- Node.js and npm
- Platform webview dependencies required by Tauri v2
  (on macOS: Xcode Command Line Tools; on Linux: WebKitGTK and related packages;
  on Windows: WebView2)

## Development

```sh
npm install
npm run tauri dev
```

## Build

```sh
npm run build
cargo build --manifest-path src-tauri/Cargo.toml
npm run tauri build
```

No installer bundle is produced yet (`bundle.active` is `false`).

The app writes runtime errors to `star-tracker.log` in the platform log directory
(for example `~/Library/Logs/com.startracker.app/star-tracker.log` on macOS).
Set `RUST_LOG` to adjust the log filter (defaults to `info`).

## Documentation

- [Architecture](./docs/architecture.md)
- [Development](./docs/development.md)
- [Conventions](./docs/conventions.md)
- [Specification](./.scratch/star-tracker/spec.md)
- [Domain glossary](./GLOSSARY.md)
- Architecture decisions in [docs/adr](./docs/adr)
