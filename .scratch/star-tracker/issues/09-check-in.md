# 09: Check-in (STAR parse, save/skip, keywords)

**What to build:** the Check-in prompt and its STAR-format capture. A check-in box appears at each Ping and on demand from the menu. The note is `#`-delimited: `# Situation # Task # Action # Result # TODO1 # TODO2 # TODO3`; text without `#` is the Action, Action is required, and all other fields are optional. The box pre-fills four `#` markers on new lines. Cmd+S saves with date and time; Cmd+G skips without recording. The panel auto-dismisses after the ideal timeout unless the user is typing. Check-ins whose Action starts with a configurable keyword (default MEETING, JIRA, DEBUG) are categorised. Written test-first.

**Blocked by:** 05 (countdown core)

**Status:** ready-for-agent

- [ ] A check-in box appears at each Ping and on demand from the menu.
- [ ] The STAR note is parsed on `#` delimiters into Situation, Task, Action, Result, TODO1, TODO2, TODO3.
- [ ] Text without `#` is treated as the Action.
- [ ] Action is required; all other fields are optional.
- [ ] The text box pre-fills four `#` markers on new lines.
- [ ] Cmd+S saves the check-in with date and time.
- [ ] Cmd+G skips the check-in, and skips are not recorded.
- [ ] The panel auto-dismisses after the ideal timeout unless the user is typing.
- [ ] Actions starting with a configurable keyword (default MEETING, JIRA, DEBUG) are categorised.
- [ ] Tests are written first and cover STAR parsing, Action-required, keywordless text, save-with-timestamp, skip-not-recorded, and keyword categorization.
