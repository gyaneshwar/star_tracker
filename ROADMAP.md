# Roadmap

Ideas considered but intentionally deferred. Each item records the conditions under which it becomes worth pursuing.

## DuckDB analytics sidecar

**Status:** Deferred — SQLite is sufficient for current scale (ADR-0002).

**Trigger cases** (revisit when any of these become true):

- **Ad-hoc exploratory analysis** — the user wants a REPL to join arbitrary tables or CSVs against app data.
- **External file joins** — importing/joining CSV or Parquet exports alongside app data becomes a requirement.
- **Data volume** — data grows to millions of rows (unlikely for a single-user timer), where SQLite's scan-based aggregation slows down.

**Shape when adopted:** keep SQLite as the source of truth; add DuckDB as a read-only analytics layer over SQLite (or over exported Parquet). Do not replace SQLite.

## Non-LLM local summarization for Executive Summaries

**Status:** Researched; recommended default is deterministic extractive summarization (not LLM).

**Research findings** (full report: [docs/research/non-llm-local-summarization.md](./docs/research/non-llm-local-summarization.md), 13 citations):

- **Algorithm:** TextRank (or LexRank), optionally MMR re-ranking. Deterministic, training-free, no model weights, no network, ~1 ms on a day's 5–20 short check-ins. It scores sentences relative to each other, so it still works on tiny inputs — unlike TF-IDF/LSA (degenerate on one small document) and Luhn/Edmundson (need word-frequency peaks/cue phrases absent from terse notes).
- **Implementation:** a pure TypeScript TextRank module (~50 lines) inside the vanilla-TS frontend — avoids a Python sidecar (`sumy`, Apache-2.0) and a GPL C binary (`ots`, GPL-2.0), keeping "no install, low file count".
- **Hierarchical rollups:** daily → weekly → monthly → yearly via materialized summary tables, not a continuously running job. A single `summaries` table keyed by `(period, start, kind)` with composable `count/sum/min/max`; refresh incrementally with SQLite `UPSERT` (no built-in materialized views). A new day's data invalidates only its day, week, month, and year buckets. Store `total` and `n` — compute `avg = total/n` on read (averages do not roll up).
- **Error propagation:** anchor every level to the raw check-ins, not only the level below; prefer deterministic extractive (verbatim selection, no drift); use per-level length budgets.

**Open gap:** the text-focused "summary-of-summaries" literature was not fetched (research subagent budget limit); mitigations above are reasoned, not cited.

## LLM-based Executive Summaries (optional provider)

**Status:** Discussed; not recommended as default. Deterministic (template/extractive) summary remains canonical.

**Trigger cases** (revisit when any of these become true):

- The user explicitly wants synthesized prose beyond listing/bucketing check-ins.
- A privacy-preserving local model (e.g. Ollama) is acceptable to bundle or depend on.
- An opted-in cloud LLM backend with user-supplied credentials is desired.

**Shape when adopted:** a `SummaryProvider` seam with two implementations — `TemplateSummary` (default, offline, deterministic) and `LlmSummary` (opt-in, config-driven). Local-first (Ollama) preferred over cloud; cloud clearly documented as sending notes off-device. Record as an ADR before implementing (introduces a data-egress path).
