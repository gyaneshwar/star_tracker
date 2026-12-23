# Roadmap

Ideas considered but intentionally deferred. Each item records the conditions under which it becomes worth pursuing.

## DuckDB analytics sidecar

**Status:** Deferred — SQLite is sufficient for current scale (ADR-0002).

**Trigger cases** (revisit when any of these become true):

- **Ad-hoc exploratory analysis** — the user wants a REPL to join arbitrary tables or CSVs against app data.
- **External file joins** — importing/joining CSV or Parquet exports alongside app data becomes a requirement.
- **Data volume** — data grows to millions of rows (unlikely for a single-user timer), where SQLite's scan-based aggregation slows down.

**Shape when adopted:** keep SQLite as the source of truth; add DuckDB as a read-only analytics layer over SQLite (or over exported Parquet). Do not replace SQLite.
