# 10: Log off + Session time accounting

**What to build:** the end of a Session. Log off opens a panel below the timer with two editable text boxes listing DONE and TODO items. Ctrl+S saves and ends the Session; Esc cancels without saving; no ideal timeout applies. A Session spans login (app launch) to Log off, and its Time spent is the wall-clock duration — the basis for all working-hour totals. TODOs carry forward to the next day; DONEs do not. Written test-first.

**Blocked by:** 07 (TODO lifecycle), 09 (Check-in)

**Status:** ready-for-agent

- [ ] Log off opens a panel below the timer with DONE and TODO text boxes.
- [ ] Ctrl+S saves and ends the Session.
- [ ] Esc cancels the Log off without saving.
- [ ] The Log off panel does not auto-dismiss.
- [ ] A Session spans login to Log off.
- [ ] Time spent is the wall-clock duration from login to Log off.
- [ ] TODOs carry forward to the next day; DONEs do not.
- [ ] Tests are written first and cover Session login → Log off wall-clock duration and TODO/DONE carry-forward.
