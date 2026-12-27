# Conventions

Project-specific patterns to follow when writing code, tests, issues, or docs.

- Use the vocabulary in `GLOSSARY.md` (Session, Ping, Countdown, Stage, Pause, Float, TODO, DONE,
  In progress, Check-in, STAR format, Log off, Ideal timeout, Time spent, …) and avoid the
  listed synonyms in code, tests, issues, and docs.
- Feature functions take caller-supplied `now` / `date` values; never read the clock in the
  domain — the domain stays deterministic and testable.
- Prefer invariants in the schema (`CHECK` constraints, partial unique indexes, generated
  columns) over checks only in application code.
- Timestamps are ISO-8601 UTC text.
- Tickets live in `.scratch/<feature-slug>/issues/NN-<slug>.md`; each has a `Status:` line and a
  checkbox list that is the definition of done. Spec: `.scratch/<feature-slug>/spec.md`.

## Coding standards

Read Rust and TypeScript standards before writing or reviewing code. Only read respective files
as needed and reduce the token usage.

- Rust: `docs/standards/google-rust-style-guide.md`, `docs/standards/microsoft-rust-guidelines.md`
- TypeScript: `docs/standards/google-typescript-style-guide.md`, `docs/standards/microsoft-typescript-guidelines.md`
