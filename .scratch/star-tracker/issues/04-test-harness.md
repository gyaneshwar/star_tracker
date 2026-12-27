# 04: Test harness

**What to build:** the test harness that every later implementation ticket will use, against an in-memory or temp-file SQLite so tests are fast, deterministic, and isolated. This ticket establishes the testing convention (assert external behaviour of the `Tracker` seam, not internals) and proves a trivial test runs green. It does not write the feature test suites — those are written test-first inside each implementation ticket.

**Blocked by:** 03 (domain interface, data contracts, and Tauri command API)

**Status:** ready-for-agent

- [ ] A test harness constructs a fresh `Tracker` backed by an in-memory or temp-file SQLite for each test.
- [ ] Tests run in-process and are isolated (no shared state between tests).
- [ ] At least one trivial smoke test passes, proving the harness works.
- [ ] The documented convention is established: tests assert external behaviour of the domain seam, not implementation details.

## Comments

### Grilling — 2026-12-27

- **Harness location and shape:** `src-tauri/tests/common/mod.rs` holds `TestHarness`. `TestHarness::new()` opens in-memory SQLite via `storage::open_database(Path::new(":memory:"))`, runs migrations, and wraps `Tracker::new(connection)` in a public `tracker: Tracker` field. Later integration tests declare `mod common;`. The smoke test lives in `src-tauri/tests/harness.rs`.
- **SQLite backing:** every `TestHarness::new()` uses in-memory SQLite. Each test gets a fresh migrated database, runs in-process, is parallel-safe, and needs no file cleanup.
- **Smoke test scope:** construction-only. It constructs fresh harnesses and asserts success. Feature `todo!()` stubs stay untouched.
- **Convention documentation:** add a `## Testing` section to `docs/conventions.md`, update `docs/development.md` to name the harness path and convention, and add a module doc comment to `tests/common/mod.rs`. No `GLOSSARY.md`, ADR, or `README.md` changes are needed.
- **Existing storage tests:** `src-tauri/tests/storage.rs` stays unchanged as schema and persistence coverage.
- **Coverage rule:** every later implementation ticket tests every `Tracker` feature function it implements with behavioural tests through `TestHarness`.
