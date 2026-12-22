# 02: Database schema and data models

**What to build:** the SQLite schema and its migrations, created and applied automatically on app startup. The schema must support every entity the features need: Sessions, TODOs (and their DONE state), per-TODO In-progress time logs, Check-ins, and persisted configuration (Stages, keywords, ideal timeout, shape, sizes, countdown duration). After this ticket, the database can be created from scratch on any system and survive restarts.

**Blocked by:** 01 (project scaffold)

**Status:** ready-for-agent

- [ ] A migration mechanism creates the schema idempotently on first run and upgrades it on later runs.
- [ ] A `sessions` entity records login time, Log off time, and computed Time spent.
- [ ] A `todos` entity records text, order, done state, and carry-forward flag (TODO carries to next day; DONE does not).
- [ ] An in-progress time-log entity records per-TODO start/stop events with date and time.
- [ ] A `check-ins` entity records the parsed STAR fields and the date/time saved.
- [ ] A configuration store persists Stages (color + percentage), categorization keywords, ideal timeout, shape, sizes, and countdown duration.
- [ ] The schema uses the domain vocabulary (Session, Ping, TODO, DONE, In progress, Check-in, Stage, etc.) for its tables and columns.
