# 04: Test harness

**What to build:** the test harness that every later implementation ticket will use, against an in-memory or temp-file SQLite so tests are fast, deterministic, and isolated. This ticket establishes the testing convention (assert external behaviour of the `Tracker` seam, not internals) and proves a trivial test runs green. It does not write the feature test suites — those are written test-first inside each implementation ticket.

**Blocked by:** 03 (domain interface, data contracts, and Tauri command API)

**Status:** ready-for-agent

- [ ] A test harness constructs a fresh `Tracker` backed by an in-memory or temp-file SQLite for each test.
- [ ] Tests run in-process and are isolated (no shared state between tests).
- [ ] At least one trivial smoke test passes, proving the harness works.
- [ ] The documented convention is established: tests assert external behaviour of the domain seam, not implementation details.
