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

Domain tests live in `src-tauri/tests/` and use `TestHarness` from
`src-tauri/tests/common/mod.rs` (a fresh in-memory SQLite database per test). `src-tauri/tests/storage.rs`
covers schema and persistence. There is no frontend test runner yet.

## Git workflow scripts

Branch, commit, issue-completion, and PR rules live in
`.github/skills/implement-star-tracker/SKILL.md`.

- `.github/scripts/commit.sh <message-file>` commits the current branch. It refuses `main`,
  `master`, detached HEAD, secrets, and generated paths, and appends the Copilot co-author
  trailer when absent.
- `.github/scripts/create-pr.sh "<title>" <body-file>` pushes the current branch and creates or
  updates the PR into `main`. The body must include `## Summary` and a fenced `mermaid` block.
  The script uses `gh` when installed and authenticated; otherwise it calls the GitHub REST API
  with the token from `git credential fill`.

CI (`.github/workflows/ci.yml`) runs on every PR into `main`: `cargo test`, `cargo clippy
--all-targets -- -D warnings`, `npm run typecheck`, and `npm run build`.

## Agent skills and hooks

Project skills live in `.github/skills/`: `implement-star-tracker` (branch, commit, issue, and PR
gates), `grill-ticket`, `verify-change`, and `star-tracker-visual-cards` (the in-repo normal
answer plus visual Card template required by `AGENTS.md`).

Hooks in `.github/hooks/`:

- `verify-change` (post-edit): runs `npm run typecheck` and `cargo test` after code edits and
  reminds the model to sweep the docs.
- `response-gates` (every user prompt): restates the session `todos` update and the normal answer
  plus visual Card gates.
