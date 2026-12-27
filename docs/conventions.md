# Conventions

Project-specific patterns to follow when writing code, tests, issues, or docs.

- Use the vocabulary in `GLOSSARY.md` (Session, Ping, Countdown, Stage, Pause, Float, TODO, DONE,
  In progress, Check-in, STAR format, Log off, Ideal timeout, Time spent, …) and avoid the
  listed synonyms in code, tests, issues, and docs.
- Feature functions take caller-supplied `now` / `date` values; never read the clock in the
  domain — the domain stays deterministic and testable.
- Prefer invariants in the schema (`CHECK` constraints, partial unique indexes, generated
  columns) over checks only in application code.
- Timestamps are ISO-8601 UTC text, parsed and formatted through `src/domain/timestamp.rs`
  (`time` crate).
- Tickets live in `.scratch/<feature-slug>/issues/NN-<slug>.md`; each has a `Status:` line and a
  checkbox list that is the definition of done. Spec: `.scratch/<feature-slug>/spec.md`.

## Testing

- Domain tests are integration tests under `src-tauri/tests/`. Start each test with
  `TestHarness::new()` from `src-tauri/tests/common/mod.rs` (declare `mod common;`). The harness
  wraps a fresh `Tracker` over its own migrated in-memory SQLite database, so tests are isolated
  and parallel-safe.
- Assert external behaviour through `harness.tracker` only. Never assert schema tables, private
  fields, Tauri commands, or webview markup. Pass explicit `now` / `date` values.
- Every `Tracker` feature function implemented by a ticket gets behavioural tests in that
  ticket's test file.
- `src-tauri/tests/storage.rs` holds schema and persistence tests, separate from the domain seam.

## Coding standards

Read Rust and TypeScript standards before writing or reviewing code. Only read respective files
as needed and reduce the token usage.

- Rust: `docs/standards/google-rust-style-guide.md`, `docs/standards/microsoft-rust-guidelines.md`
- TypeScript: `docs/standards/google-typescript-style-guide.md`, `docs/standards/microsoft-typescript-guidelines.md`
