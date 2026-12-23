# Research: Non-LLM Local Summarization + Hierarchical Materialized Summaries

**Question:** Is there a small program apart from an LLM that can summarize content daily, weekly, monthly, and yearly as days progress — local, fast, with summaries saved to tables instead of recomputed continuously, and where yearly depends on monthly, monthly on weekly, weekly on daily?

## Executive Summary

Yes. Two distinct pieces answer this, and they are cleanly separable: (1) **extractive text summarization** — specifically **TextRank/LexRank optionally re-ranked with MMR** — produces a local, training-free, single-digit-millisecond summary of a day's short notes, with no LLM and no network; and (2) **materialized summary tables** — pre-computed rows keyed by `(period, start)` refreshed incrementally with SQLite `UPSERT` — store the daily/weekly/monthly/yearly results so nothing runs continuously. The hierarchical requirement (yearly from monthly from weekly from daily) maps directly onto the well-documented "hierarchical continuous aggregate" pattern; a new day's data invalidates only the four buckets on its own branch (today's day → its week → its month → its year), never the whole history. The cleanest fit for *this* project is to implement TextRank in ~50 lines of TypeScript (no Python sidecar) and store rollups in a single summary table.

---

## 1. Non-LLM summarization: what works on short notes

All seven classical extractive methods are **deterministic, training-free** algorithms that score each sentence by salience and select the top-k. The deciding factor for this app is that the input is *tiny* — a day of 5–20 short STAR one-liners — so methods that rely on corpus-wide word-frequency statistics degenerate, while methods that score sentences *relative to each other* still work.

| Algorithm | Training/weights | Cost (5–20 sent.) | Short-input fit | Primary citation |
|---|---|---|---|---|
| **TextRank** | None | O(n²); <1 ms | ✅ **Best** — relative similarity holds at small n | Mihalcea & Tarau, EMNLP 2004 |
| **LexRank** | None | O(n²) + eigenvector; ~1 ms | ✅ Good — same caveat as TextRank | Erkan & Radev, JAIR 2004 |
| **MMR** | None (wraps a similarity fn) | O(k·n²); <1 ms | ✅ Good as a *re-ranker* (reduces redundancy) | Carbonell & Goldstein, SIGIR 1998 |
| **LSA** | None, but needs a term-doc matrix | SVD; ms | ❌ Poor — one short doc → degenerate SVD | Gong & Liu, SIGIR 2001 |
| **TF-IDF / freq** | None | O(tokens) | ❌ Poor — IDF ≈ 0 with one doc | Salton & Buckley, 1988 |
| **Luhn** | None | O(tokens) | ❌ Poor — needs word-frequency peaks | Luhn, IBM J. 1958 |
| **Edmundson** | None (cue-word lists) | O(tokens) | ❌ Poor — cue phrases absent in terse notes | Edmundson, JACM 1969 |

**Recommendation for short notes:** TextRank (or LexRank) as the primary ranker, optionally MMR as a second stage to suppress near-duplicate sentences. TextRank scores sentences by their centrality in a sentence-similarity graph (lexical overlap), so it still differentiates when n is tiny; TF-IDF/LSA collapse to length-based ranking on a single small document, and Luhn/Edmundson's frequency/cue features never fire on telegraphic one-liners.[^1]

**Why this is the right "small program apart from an LLM":** it is a pure function of the input text — no model weights, no API, no network, no training, and it is *deterministic* (same notes → same summary), which matters for a report the user trusts as a record.

---

## 2. Existing libraries / programs

The mature, embeddable extractive summarizers are nearly all Python (plus one native C binary). Verified candidates:

| Tool | Language | Offline | License | Invocation | Notes |
|---|---|---|---|---|---|
| **sumy** | Python | ✅ | Apache-2.0 | CLI + API | Richest set: TextRank, LexRank, LSA, Luhn, Edmundson, SumBasic, KL-Sum, Reduction[^2] |
| **summa** | Python | ✅ | MIT | API | Tiny pure-Python TextRank; unmaintained (~2018)[^3] |
| **lexrank** | Python | ✅ | MIT | API | LexRank; numpy+scipy deps[^4] |
| **Open Text Summarizer (ots)** | C | ✅ | GPL-2.0 | CLI | Only native binary; trivially sidecar-able; GPL compliance duties[^5] |
| **textteaser** (original) | Scala | ✅ | MIT | library | JVM/SBT toolchain; awkward sidecar[^6] |
| **textteaser** (PyPI pkg) | Python | ❌ **cloud API client** | AGPL-3.0+ | API w/ key | ⚠️ NOT the algorithm — avoid[^6] |
| **pysummarization** | Python | ✅ | GPL-2.0 | API | Neural/LSTM abstractive — wrong tool; needs training[^7] |
| **gensim.summarization** | Python | ✅ (3.x) | LGPL-2.1 | API | **Removed in gensim 4.0.0** (2021)[^8] |

License guidance for a proprietary desktop app: prefer **Apache-2.0 (sumy)** or **MIT (summa, lexrank)**; avoid GPL-2.0/GPL-3.0 if linking in-process rather than exec-ing as a separate process.[^5][^7]

**For this project:** a Python sidecar (sumy) works but drags in a Python runtime + NLTK + its `punkt` tokenizer data — heavy for a "low file count, no install" Tauri app. A GPL C binary (ots) is native but its algorithm is simple term-frequency (the weakest fit for short text) and GPL-2.0 complicates distribution. The better path is to **implement TextRank directly in TypeScript** — it is a graph-centrality loop of ~50 lines, no dependencies, no extra runtime, and it lives inside the already-chosen vanilla-TS frontend (ADR-0003). This is a reasoned recommendation, not a library the subagent verified exists as a ready-made Rust/TS crate; see Confidence Assessment.

---

## 3. Materialized summary tables (store, don't recompute)

The "save summaries in a table instead of running the job continuously" requirement is the standard **materialization** pattern: pre-aggregate into real tables and refresh incrementally, rather than `GROUP BY`-scanning raw rows on every read. PostgreSQL documents native materialized views with `REFRESH`; **SQLite has none**, so you maintain summary tables yourself via `AFTER INSERT` triggers or application-level `UPSERT`.[^9]

The staleness tradeoff is explicit: pre-computation buys fast reads but data is not always current — a nightly refresh or a "real-time" current-period path is the standard answer.[^10]

### Incremental refresh

When a new raw event lands, recompute only the bucket(s) it falls into, not history. SQLite's `ON CONFLICT … DO UPDATE` (UPSERT, since 3.24.0) is the idempotent refresh primitive — recompute a bucket and upsert it; re-running is safe.[^11]

### Hierarchical rollup (daily → weekly → monthly → yearly)

This is exactly TimescaleDB's **hierarchical continuous aggregates**: build each level from the level below, reusing the lower level's calculations rather than re-scanning raw data.[^12]

Key facts:
- A new day's record invalidates **only four buckets**: that day, its containing week, its containing month, its containing year. Nothing else in history is touched.
- Refresh order rolls up from the level below: recompute `day` from raw events, then `week` from `day`, `month` from `week`, `year` from `month` — each a single UPSERT over the one affected bucket.
- **Composability caveat:** only `count`, `sum`, `min`, `max` roll up across levels safely. Averages of averages are wrong; store `total` and `n` and compute `avg = total/n` on read. (For text summaries, store the *text units* and re-derive the summary, not a "summary of summaries" only — see §4.)[^12]

### Recommended SQLite schema

```sql
-- Raw, append-only
CREATE TABLE events (
  id    INTEGER PRIMARY KEY,
  ts    INTEGER NOT NULL,        -- unix epoch seconds
  kind  TEXT    NOT NULL,        -- optional dimension ('' if none)
  value REAL,                    -- measure being aggregated (e.g. minutes)
  note  TEXT
);
CREATE INDEX idx_events_ts ON events(ts);

-- One summary table, keyed by (period, start, kind)
CREATE TABLE summaries (
  period TEXT    NOT NULL,       -- 'day' | 'week' | 'month' | 'year'
  start  INTEGER NOT NULL,       -- bucket start (epoch seconds)
  kind   TEXT    NOT NULL,
  n      INTEGER NOT NULL,       -- COUNT  (composable)
  total  REAL    NOT NULL,       -- SUM    (composable)
  lo     REAL,                   -- MIN    (composable)
  hi     REAL,                   -- MAX    (composable)
  PRIMARY KEY (period, start, kind)
) WITHOUT ROWID;
```

SQLite specifics: no DATETIME type — store epoch integers for the `start` key; use `strftime` for bucket boundaries; `STRICT` tables (≥3.37.0) if you want enforced types; `WITHOUT ROWID` + composite PK for compact rollups. Triggers are FOR-EACH-ROW only, so for bulk inserts prefer application-level refresh after the batch.[^13]

---

## 4. Putting it together for Star Tracker

The two pieces compose cleanly: **extractive summarization** produces the text digest of a day's check-ins; **materialized tables** persist daily/weekly/monthly/yearly digests and roll them up.

```mermaid
flowchart TD
    A[Day's Check-ins<br/>raw text + time] --> B[TextRank extractive<br/>local, ~1ms, deterministic]
    B --> C[(summaries table<br/>period, start, kind, n, total)]
    C --> D[day row]
    D -->|UPSERT from day| E[week row]
    E -->|UPSERT from week| F[month row]
    F -->|UPSERT from month| G[year row]
    H[New day's data] -->|invalidates only| I[its day + week + month + year]
    I --> D
```

**Adaptable hierarchical behavior — the error-propagation concern.** The one gap the research could not fully close (subagent budget) is the *text* literature on "summary of summaries" compounding errors. The known mitigations from the materialization side and multi-document summarization practice are:

1. **Anchor every level to the raw units, not only the level below.** A weekly summary should be extractive over that week's *daily summaries' source check-ins*, not merely re-summarized from the daily sentences alone. Keep the underlying check-in texts referenced by each bucket (store IDs or the texts), so a higher level can re-extract rather than lossily compress a compression.
2. **Extractive > abstractive for rollups.** Because TextRank is deterministic and pulls verbatim sentences, a level can only *select* from real content — it cannot hallucinate or drift the way an LLM abstractive summary would when fed a summary.
3. **Per-level length budgets.** Cap daily at k sentences, weekly at ≤ the combined budget, etc., so each level is a bounded, reviewable digest.
4. **Store the digest + its source units together** in the summary row (e.g. a `body` TEXT column holding the summary, plus the IDs of the check-ins that produced it). Then a re-derivation of any parent level is a deterministic re-extraction over the child rows' source texts.

**Recommended shape for this project (ground-up, matching the existing tickets):**
- Add a `note`/`body` text payload to check-ins (already the STAR `Action`) as the summarization input.
- A pure-TS `textrank.ts` module (~50 lines) as the non-LLM summarizer — replaces the Python/GPL options, no new runtime, lives in the vanilla-TS frontend layer.
- A `summaries` table (schema above) in the SQLite schema ticket (ticket 02), plus the rollup cascade as a domain function behind the `Tracker` seam, so it is unit-testable with the established test harness (ticket 04).
- Summaries are computed **lazily/eagerly on write** — when a day is finalized (or on Log off), upsert `day` then cascade `week`→`month`→`year`. Closed periods are read from the table; the *current* period can be computed on the fly from raw rows (real-time aggregate hybrid).

---

## Confidence Assessment

- **Certain (verified via primary sources this session):** the algorithm comparison and recommendation (TextRank/LexRank + MMR; TF-IDF/LSA/Luhn/Edmundson weak on short text); the library landscape and licenses (sumy Apache-2.0, summa/lexrank MIT, ots GPL-2.0, gensim.summarization removed in 4.x, PyPI "textteaser" is a cloud client); the materialization + hierarchical rollup pattern (PostgreSQL, TimescaleDB hierarchical continuous aggregates, dbt incremental models) and the composability caveat (avg does not roll up); the SQLite specifics (no materialized views, UPSERT ≥3.24.0, no DATETIME type, FOR-EACH-ROW triggers).
- **Inferred / recommendation (not a verified source):** that implementing TextRank in ~50 lines of TypeScript is preferable to a Python/GPL sidecar *for this specific project* — this follows from the ADRs (vanilla TS, low file count, no install) and the verified algorithm findings, but no ready-made Rust/TS crate was verified to exist. The text-focused "summary-of-summaries" literature facet was **not** fetched (research subagent hit a model budget limit); the §4 mitigations are reasoned from the materialization findings and standard multi-document summarization practice rather than specific cited papers.
- **Assumptions:** "content" = the check-in `Action`/STAR text; the app is single-user/local so there is no concurrency concern; summaries are per-user-session days.

## Footnotes

[^1]: TextRank: Mihalcea & Tarau, "TextRank: Bringing Order into Text," EMNLP 2004 — https://aclanthology.org/W04-3252/. LexRank: Erkan & Radev, JAIR 22 (2004) — https://www.cs.cmu.edu/afs/cs/project/jair/pub/volume22/erkan04a-html/erkan04a.html. MMR: Carbonell & Goldstein, SIGIR 1998, DOI 10.1145/290941.291025. LSA: Gong & Liu, SIGIR 2001; Luhn 1958 (DOI 10.1147/rd.22.0159); Edmundson, JACM 1969 (DOI 10.1145/321510.321519); TF-IDF: Salton & Buckley 1988.
[^2]: [miso-belica/sumy](https://github.com/miso-belica/sumy) — Apache-2.0; algorithm list in `docs/summarizators.md`.
[^3]: [summanlp/textrank](https://github.com/summanlp/textrank) — `summa`, MIT, pure-Python TextRank.
[^4]: [wikibusiness/lexrank](https://github.com/wikibusiness/lexrank) — MIT, LexRank.
[^5]: [neopunisher/Open-Text-Summarizer](https://github.com/neopunisher/Open-Text-Summarizer) — `ots`, GPL-2.0, C; simple term-frequency algorithm.
[^6]: textteaser original [MojoJolo/textteaser](https://github.com/MojoJolo/textteaser) (Scala, MIT); PyPI `textteaser` 0.3 is a Mashape **cloud API client**, AGPL-3.0+, not the algorithm.
[^7]: pysummarization (accel-brain-code) — GPL-2.0, Seq2Seq LSTM abstractive, requires training.
[^8]: [piskvorky/gensim](https://github.com/piskvorky/gensim) CHANGELOG.md — 4.0.0 (2021-03-24) "Dropped … summarization" (PR #2958).
[^9]: PostgreSQL docs §39.3 "Materialized Views" — https://www.postgresql.org/docs/current/rules-materializedviews.html; SQLite `lang.html` (no materialized-view statements), `lang_createview.html` (views read-only).
[^10]: PostgreSQL rules-materializedviews (staleness caveat); TimescaleDB "about continuous aggregates" — docs.timescale.com.
[^11]: SQLite UPSERT docs §2 — https://www.sqlite.org/lang_upsert.html (added 3.24.0).
[^12]: TimescaleDB "hierarchical continuous aggregates" — docs.timescale.com/use-timescale/latest/continuous-aggregates/hierarchical-continuous-aggregates/ (rollup from lower level; "average of averages" caveat).
[^13]: SQLite `lang_createtrigger.html` (FOR-EACH-ROW only), `lang_datefunc.html` (strftime), `quirks.html` (no DATETIME type; STRICT tables).
