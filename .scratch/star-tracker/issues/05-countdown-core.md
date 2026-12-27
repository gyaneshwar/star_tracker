# 05: Countdown core (Stages → Ping → auto-restart → Pause)

**What to build:** the countdown behaviour — the domain state machine behind the timer. A configurable-duration Countdown (default 60 minutes) is partitioned into ordered Stages, each a color plus a percentage; all percentages sum to 100. The countdown runs through the Stages, reaches a Ping at zero, then auto-restarts. Pause freezes the countdown until resumed. Written test-first.

**Blocked by:** 04 (test harness)

**Status:** ready-for-agent

- [ ] Countdown defaults to 60 minutes and is configurable.
- [ ] Stages are ordered, each with a color and a percentage, and all percentages sum to 100.
- [ ] The default Stages are four (green → yellow → orange → red, 25% each).
- [ ] A Ping fires when the countdown reaches zero.
- [ ] The countdown auto-restarts after each Ping.
- [ ] Pause stops the countdown and resume continues it.
- [ ] Tests are written first and cover Stage partitioning, Ping, auto-restart, and Pause/resume.

## Comments

### Grilling — 2026-12-27

- **Countdown state storage:** runtime Countdown state (cycle anchor, paused state, remaining at Pause, `last_ping_at`) lives in memory on `Tracker`, not in SQLite. It resets at app launch; the `configuration` table stays user settings.
- **Cycle anchor:** lazy — the first `countdown(now)` call sets the anchor at `now`. `pause_countdown(now)` before any `countdown` call anchors at `now` and pauses with the full duration remaining. `login` (ticket 10) is not required.
- **Ping catch-up and exact zero:** anchored schedule: elapsed `e = now − anchor`; when `e ≥ duration`, a Ping is due at the latest boundary `anchor + floor(e / duration) × duration`; `last_ping_at` becomes that boundary, the new cycle starts there and `remaining_seconds = duration − (e mod duration)`. At an exact boundary the Ping fires and auto-restart is immediate (`remaining_seconds = duration`, `active_stage = 0`); a running countdown never reports `remaining_seconds = 0`. A `now` earlier than the anchor returns `Error::InvalidInput`.
- **Stage boundaries:** Stages are ordered from the start of the countdown; stage `i` is active while `cumulative_i ≤ elapsed / duration < cumulative_{i+1}` (1e-9 tolerance). Stage 0 is active at the start; a boundary belongs to the next Stage.
- **Pause/resume:** Pause freezes `remaining_seconds` and `active_stage`; while paused `paused = true`, `next_ping_at = None`, `last_ping_at` is preserved, and no Ping fires regardless of wall clock. Resume at `r` shifts the anchor forward by the pause duration so the remaining time continues, with `next_ping_at = r + remaining_seconds`. Pause when already paused and Resume when running are idempotent no-ops. A `now` earlier than the anchor or Pause instant returns `Error::InvalidInput`.
- **Configuration seam:** ticket 05 implements `configuration()` and `update_configuration()`. `update_configuration` rejects `countdown_duration_seconds = 0`, empty Stages, blank Stage colors, or percentages that are non-finite, ≤ 0, or do not sum to 100 within 1e-6 (`Error::InvalidInput`); the other `Configuration` fields round-trip unchanged. Updated Stages and duration apply on the next `countdown(now)` evaluation without resetting the anchor.
- **Timestamps:** add direct dependency `time = "0.3"` (already in `Cargo.lock` via Tauri) with `parsing` and `formatting`; a shared domain timestamp helper parses and formats ISO-8601 UTC (`YYYY-MM-DDTHH:MM:SSZ`). Invalid text returns `Error::InvalidInput`.
- **Tests:** `src-tauri/tests/countdown.rs` and `src-tauri/tests/configuration.rs`, using `mod common;` and `TestHarness`, written test-first. Coverage: 60-minute default, four 25% default Stages (green `#4CAF50` → yellow `#FFEB3B` → orange `#FF9800` → red `#F44336`), custom Stages and duration, sum-to-100 rejection, Stage boundaries and ordering, Ping, auto-restart, multi-period catch-up, Pause freeze/no Ping, resume continuation, idempotent Pause/Resume, invalid timestamps.
