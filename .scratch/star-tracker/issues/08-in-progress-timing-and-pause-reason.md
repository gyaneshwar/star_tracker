# 08: In-progress timing + pause reason

**What to build:** per-TODO time tracking. Each TODO has an In-progress toggle that starts/stops a wall-clock timer for that item; multiple TODOs may be In progress at once. Every start/stop is recorded with date and time, and each item accumulates its own wall-clock time. A per-TODO pause opens a reason popup that auto-dismisses after the ideal timeout (default 5 seconds, configurable) unless the user is typing. Written test-first.

**Blocked by:** 07 (TODO lifecycle)

**Status:** ready-for-agent

- [ ] Each TODO has an In-progress toggle that starts and stops its timer.
- [ ] Multiple TODOs can be In progress at once.
- [ ] Each start/stop event is recorded with date and time.
- [ ] Per-item time accumulates as wall-clock duration.
- [ ] A per-TODO pause control opens a reason popup.
- [ ] The pause-reason popup auto-dismisses after the ideal timeout (default 5 seconds, configurable).
- [ ] The popup stays open while the user is typing.
- [ ] Tests are written first and cover concurrent In-progress TODOs, accumulated time, and pause-reason recording.
