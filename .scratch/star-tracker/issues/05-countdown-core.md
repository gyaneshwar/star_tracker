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
