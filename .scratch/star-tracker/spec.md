# Star Tracker

Status: ready-for-agent

## Problem Statement

A developer wants a lightweight, always-floating countdown timer on their desktop that also captures what they actually did between each ping, without switching to a separate notes or project tool. Today they run disconnected tools — a timer, a to-do list, a scratch notepad — and manually reconstruct "what did I do today?" at the end of the day. They need a single small window that floats above everything, counts down in visible color stages, prompts a one-line check-in whenever the countdown reaches zero, tracks a short TODO list with time-spent per item, and produces a calendar view of how each day, month, and year was spent.

## Solution

A single-user, cross-platform desktop app (Tauri v2: Rust core + system webview frontend) whose centrepiece is a floating, transparent, always-on-top timer rendered as a configurable square or circle. The timer counts down through configurable color **Stages** and **auto-restarts** after each **Ping**. At each Ping a **Check-in** prompt appears to capture a one-line **STAR-format** note (saved with date/time, skippable). A TODO panel tracks pending work as checkboxes with per-item **In progress** timing and reordering; checking an item moves it to **DONE**. A **calendar report** shows daily/monthly/weekly/yearly working-hour totals and check-in summaries, highlighting days with work. **Log off** ends the **Session**, recording its wall-clock **Time spent** and the day's DONE/TODO lists. All data is stored in a bundled SQLite database, so the app starts with no separate installation step.

## User Stories

### Timer

1. As a user, I want a timer window that always floats on screen, so that I can see it while working in any other application.
2. As a user, I want the timer shape to be a square or a circle, so that it matches my desktop preferences.
3. As a user, I want the timer shape to be configurable, so that I can change it without recompiling.
4. As a user, I want the timer to count down from a configurable duration (default 60 minutes), so that the cadence of pings matches my work rhythm.
5. As a user, I want the timer to divide its countdown into color-coded Stages, so that I can see at a glance how far through the countdown I am.
6. As a user, I want each Stage to have its own color and its own percentage of the total countdown, so that the visual mapping is meaningful to me.
7. As a user, I want the Stages to always sum to exactly 100% of the countdown, so that there is never an ambiguous gap.
8. As a user, I want the default Stages to be four (green → yellow → orange → red, 25% each), so that I have a sensible starting point.
9. As a user, I want the number of Stages and their colors and percentages to be configurable, so that I can tailor the timer to my preferences.
10. As a user, I want the timer to auto-restart after each Ping, so that the countdown keeps going without my intervention.
11. As a user, I want to double-click the timer to expand it to a larger size of the same shape, so that I can read the current time and the next Ping time at a glance.
12. As a user, I want the expanded view to show the current clock time and the next Ping time, so that I know when the next check-in will be due.

### Pause

13. As a user, I want a Pause on/off toggle in the right-click menu, so that I can stop the countdown when I step away.
14. As a user, I want pausing to stop the countdown, so that time does not elapse while I am not working.

### Float

15. As a user, I want a Float on/off toggle in the right-click menu, so that I can choose whether the timer stays above all windows.
16. As a user, I want the timer to stay above all other windows when Float is on, so that it is never hidden behind an application.

### Small size

17. As a user, I want a "small size" on/off toggle in the right-click menu, so that I can shrink the timer to a less intrusive footprint.

### TODO

18. As a user, I want a TODO on/off toggle in the right-click menu, so that I can show or hide the TODO list.
19. As a user, I want a TODO popup to appear below the timer, so that the list is near the timer without leaving the app.
20. As a user, I want every TODO to be a checkbox, so that I can mark it complete.
21. As a user, I want a cancel button on each TODO, so that I can delete a TODO I no longer need.
22. As a user, I want to reorder TODOs by dragging them up and down, so that I can prioritise them.
23. As a user, I want a checked TODO to move into the DONE category, so that completed work is separated from pending work.
24. As a user, I want the TODO panel to list 10 TODOs when it appears with the rest scrollable, so that the panel stays readable.
25. As a user, I want the top 2 TODOs to appear under the timer even when the TODO feature is disabled, so that I keep sight of my immediate work.
26. As a user, I want each TODO to track its own time spent, so that I know how long each item took.
27. As a user, I want a per-TODO "In progress" checkbox that starts and stops a timer for that item, so that I can time-track multiple TODOs independently.
28. As a user, I want to run multiple TODOs In progress at once, so that my time tracking reflects overlapping work.
29. As a user, I want each TODO's time-tracking to record the dates and times its progress was captured, so that I have a history per item.
30. As a user, I want a pause control per TODO, so that I can pause tracking on a single item.
31. As a user, I want a small popup to appear when I pause a TODO, so that I can optionally record the reason for the pause.
32. As a user, I want the pause-reason popup to auto-dismiss after an idle timeout (default 5 seconds, configurable), so that I am not interrupted when I just want to skip it.
33. As a user, I want the pause-reason popup to stay open while I am typing in it, so that it never disappears mid-entry.

### Check-in

34. As a user, I want a Check-in on/off toggle in the right-click menu, so that I can enable or disable the check-in prompt.
35. As a user, I want a check-in box to appear once the countdown finishes, so that I am prompted to record what I did.
36. As a user, I want the countdown to keep going (restart) while the check-in box is open, so that the prompt does not halt my timer.
37. As a user, I want a check-in box to appear below the timer when I click check-in, so that I can check in on demand.
38. As a user, I want the check-in box to capture a STAR-format note with `#` as the delimiter, so that my entry is structured.
39. As a user, I want the STAR fields to be Situation, Task, Action, Result, then up to three TODOs (TODO1, TODO2, TODO3), so that I can write a complete retrospective.
40. As a user, I want text typed without `#` to be treated as the Action, so that a quick one-liner always works.
41. As a user, I want Action to be required and all other fields optional, so that a check-in is as fast as one line.
42. As a user, I want the text box to always present 4 `#` markers on new lines, so that the STAR structure is obvious.
43. As a user, I want Cmd+S to save the check-in with date and time, so that it is recorded for later reports.
44. As a user, I want Cmd+G to skip the check-in, so that I can dismiss it without recording.
45. As a user, I want skips to not be recorded, so that only meaningful check-ins appear in reports.
46. As a user, I want the check-in box to auto-dismiss after an idle timeout while I am not typing, so that it does not linger.

### Calendar report

47. As a user, I want a Calendar report on/off toggle in the right-click menu, so that I can open or close the report.
48. As a user, I want a calendar panel to open when I click calendar report, so that I can browse my history.
49. As a user, I want to click a day to see a report of time spent for that day's Sessions, so that I can review a single day.
50. As a user, I want the day report to list DONE tasks and TODOs, so that I can see both completed and pending work.
51. As a user, I want TODOs to carry forward to the next day, so that unfinished work is not lost.
52. As a user, I want DONE tasks not to carry forward, so that completed work does not clutter the next day.
53. As a user, I want the day report to show the check-in information for each Session, so that I can see what I recorded.
54. As a user, I want the day report to include an Executive Summary of all check-ins done that day, so that I can read a digest.
55. As a user, I want a day highlighted in color when there was work done, so that active days stand out on the calendar.
56. As a user, I want completed days in dark blue and the current day in light blue, so that I can distinguish past from present.
57. As a user, I want the total working hours shown beside each month in the calendar, so that I can see monthly totals at a glance.
58. As a user, I want the time format "days hours minutes" for aggregate totals, so that large durations are readable.
59. As a user, I want the time format "hours minutes" for per-item durations, so that shorter durations are readable.
60. As a user, I want clicking a month's total to open a panel listing that month's DONE and TODO items, so that I can drill into the month.
61. As a user, I want the yearly view to show the total "days hours minutes" worked in that year, so that I can see my annual total.
62. As a user, I want clicking the yearly total to open a panel highlighting the year's main pointers (DONE and TODO items), so that I can review the year.
63. As a user, I want check-ins whose Action starts with a configurable keyword (default MEETING, JIRA, DEBUG) to be categorised, so that I can see those activities highlighted in daily, monthly, weekly, and yearly reports.
64. As a user, I want those categorization keywords to be configurable, so that I can adapt them to my own work vocabulary.

### Log off

65. As a user, I want a Log off on/off toggle in the right-click menu, so that I can end my Session when I am done.
66. As a user, I want a Log off panel to appear below the timer with two text boxes listing DONE and TODO items, so that I can review and edit them before ending.
67. As a user, I want Ctrl+S to save and log off, so that I can finish with a single shortcut.
68. As a user, I want Esc to cancel the Log off, so that I can abort without saving.
69. As a user, I want the Log off panel not to auto-dismiss, so that I can take my time reviewing.

### Session and time accounting

70. As a user, I want a Session to begin at app launch (login) and end at Log off, so that my time is bounded by my work session.
71. As a user, I want Time spent to be the wall-clock duration from login to Log off, so that the accounting is simple and honest.
72. As a user, I want Time spent per TODO to be the accumulated wall-clock time its In progress timer ran, so that I can attribute time to items.

### Data and configuration

73. As a user, I want all data stored in a local SQLite database, so that I have fast local access and no separate installation.
74. As a user, I want configuration (stages, keywords, ideal timeout, shape, sizes) stored and editable, so that my preferences persist across launches.
75. As a user, I want a new TODO that matches an existing TODO by 85% similarity to be ignored rather than added, so that I do not create duplicates.
76. As a user, I want errors to be logged, so that I can diagnose problems without a debugger.

### Cross-platform

77. As a user, I want the app to run on Windows, macOS, and Linux, so that it works on any operating system.
78. As a user, I want the app to be easy to start without an installation step, so that I can run it anywhere quickly.

## Implementation Decisions

- **Architecture.** Tauri v2 app: Rust core + vanilla TypeScript frontend via the system webview (ADR-0001, ADR-0003). Every feature is a single function, grouped under one Rust domain layer, to keep the code simple and editable.

- **Seam.** All behaviour lives in a single Rust domain layer (one application-service interface, here named `Tracker`), with no dependency on Tauri or the webview. The frontend renders state and forwards user events; the Tauri commands are thin one-to-one pass-throughs to `Tracker` functions. This is the sole test seam.

- **Window layer.** The timer window is a transparent rectangle with decorations off, always-on-top, and no taskbar entry (ADR-0001). The visible shape (square or circle) is drawn in the frontend; the corners outside the shape are click-through via `set_ignore_cursor_events`. The square/circle choice is configurable. Double-click swaps the window to a larger size of the same shape showing the current clock time and the next Ping time.

- **Countdown.** A duration (default 60 minutes) partitioned into ordered Stages, each a `{color, percentage}` pair; all percentages sum to 100. The timer runs through the Stages in order, reaches a Ping at zero, then auto-restarts. Pause freezes the countdown until resumed.

- **Right-click menu.** A native context menu with on/off toggles: Pause, Small size, Float, TODO, Check-in, Calendar report, Log off. (Linux: context menu works; tray mouse events do not — ADR-0001.)

- **TODO lifecycle.** TODOs are checkboxes. Add performs an 85% similarity check (normalised Jaro–Winkler) against existing TODOs; matches are not added. TODOs can be reordered by drag, deleted via a cancel button, and checked to move into DONE. The panel shows 10 TODOs and scrolls the rest; with the TODO feature off, the top 2 TODOs remain visible under the timer.

- **In progress tracking.** Each TODO has an In progress toggle that starts/stops a per-item wall-clock timer; multiple TODOs may be In progress at once. Each start/stop event is recorded with date and time. Per-item time is accumulated wall-clock duration. A per-TODO pause opens a reason popup.

- **Ideal timeout.** A configurable auto-dismiss delay (default 5 seconds) applied to the pause-reason and check-in panels. While the user is typing in the panel, the timeout is suppressed; the panel closes only after the idle interval has elapsed with no input.

- **Check-in.** A STAR-format note delimited by `#`: `# Situation # Task # Action # Result # TODO1 # TODO2 # TODO3`. Text without `#` is parsed as the Action. Action is required; all other fields optional. The text box pre-fills four `#` markers on new lines. Cmd+S saves with date and time; Cmd+G skips without recording. A check-in prompt appears at each Ping and on demand from the menu.

- **Categorization keywords.** Check-ins whose Action starts with a configurable keyword (default MEETING, JIRA, DEBUG) are categorised, enabling highlight in daily, weekly, monthly, and yearly reports.

- **Session and time accounting.** A Session spans login (app launch) to Log off; Time spent is its wall-clock duration. This is the basis for all working-hour totals. DONE items are not carried to the next day; TODOs are.

- **Log off.** A panel below the timer with two editable text boxes (DONE and TODO). Ctrl+S saves and ends the Session; Esc cancels. No ideal timeout applies.

- **Reports.** Calendar view of days, with per-day Session breakdown (time spent, DONE/TODO lists, check-ins, Executive Summary of the day's check-ins). Active days are highlighted: dark blue for completed days, light blue for the current day. Month and year views show aggregate totals in "days hours minutes"; per-item durations use "hours minutes". Clicking a month/year total opens the corresponding DONE/TODO breakdown.

- **Storage.** Bundled SQLite via rusqlite (ADR-0002). Schema evolves via migrations. Configuration (Stages, keywords, ideal timeout, shape, sizes, countdown duration) is persisted. Errors are logged (env_logger).

## Testing Decisions

- **What makes a good test.** Tests assert external behaviour of the domain layer (state transitions and results), never implementation details such as struct layout, UI markup, or Tauri internals. Each test sets up a `Tracker`, performs a public operation, and asserts the observable outcome or returned value.

- **Seam under test.** The Rust domain layer (`Tracker`) only. It is tested against an in-memory or temp-file SQLite, so tests are fast, deterministic, and isolated.

- **Modules tested.**
  - Countdown: Stage partitioning (sums to 100), Ping firing, auto-restart, Pause/resume.
  - TODO: add, 85% dedupe (Jaro–Winkler threshold), reorder, cancel, check-to-DONE, carry-forward of TODOs but not DONEs.
  - In progress timing: multiple concurrent TODOs, per-item accumulated wall-clock time, pause/reason recording.
  - Check-in: STAR parsing (`#` delimiting, Action required, other fields optional, keywordless text = Action), save-with-timestamp, skip-not-recorded.
  - Categorization: Action prefix keyword matching (default MEETING/JIRA/DEBUG, configurable).
  - Session/time accounting: login → Log off wall-clock duration = Time spent.
  - Reports: daily/monthly/weekly/yearly totals with "days hours minutes" aggregation and "hours minutes" per-item, Executive Summary of check-ins.

- **Not tested (manual verification).** The TS frontend rendering and interactions, and the Tauri command pass-through wrappers, are thin adapters verified by running the app, not by unit tests.

- **Prior art.** None — this is a greenfield project, so the tests above are the first in the codebase and establish the convention.

## Out of Scope

- **No UI automation tests** (no browser/Playwright tests of the webview).
- **No Wayland always-on-top** (unsupported by the platform — ADR-0001).
- **No Linux tray mouse events** (unsupported — ADR-0001).
- **No multi-user, sync, or cloud storage.**
- **No packaging/installers or auto-update** in this iteration.
- **No transparency-free rendering mode** — transparency is required (shaped timer).
- **No prototype carry-over** — no prototype was produced in the design session, so no snippet is inlined.

## Further Notes

- The spec derives entirely from the settled design in `GLOSSARY.md` and the ADRs; no new decisions are introduced here.
- Domain vocabulary follows `GLOSSARY.md` exactly (Session, Ping, Countdown, Stage, Pause, Float, TODO, DONE, In progress, Check-in, STAR format, Log off, Ideal timeout, Time spent).
- The keyword list, Stage definitions, ideal timeout, shape, sizes, and countdown duration are all configuration values with the defaults stated above.
