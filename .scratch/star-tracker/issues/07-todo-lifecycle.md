# 07: TODO lifecycle (add + 85% dedupe + reorder + check → DONE + panel)

**What to build:** the TODO list. A TODO is a checkbox shown in a panel below the timer. Adding a TODO performs an 85% similarity check against existing TODOs and does not add a duplicate. TODOs can be reordered by dragging up/down and deleted via a cancel button. Checking a TODO moves it into DONE. The panel shows 10 TODOs when it appears with the rest scrollable; when the TODO feature is off, the top 2 TODOs still appear under the timer. Written test-first.

**Blocked by:** 04 (test harness)

**Status:** ready-for-agent

- [ ] A TODO is added as a checkbox.
- [ ] Adding a TODO matching an existing one by 85% similarity is ignored (normalised Jaro–Winkler).
- [ ] TODOs can be reordered by dragging up/down.
- [ ] A TODO can be deleted via its cancel button.
- [ ] Checking a TODO moves it into DONE.
- [ ] The panel shows 10 TODOs on appearance, with the rest scrollable.
- [ ] With the TODO feature off, the top 2 TODOs still appear under the timer.
- [ ] Tests are written first and cover add, 85% dedupe, reorder, cancel, and check-to-DONE.
