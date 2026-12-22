# SQLite (bundled) for storage

The app is single-user and local with a "no installation, easy start on any system" goal, and must produce calendar reports with day/month/week/year working-hour totals and keyword-categorized check-ins. We chose a **bundled SQLite database via rusqlite** over flat files, because report queries and aggregation are faster and simpler than scanning and summing JSON, and bundling avoids any separate install step.

**Considered Options**:
- **JSON/TOML flat files** — rejected because every report would require loading all data and manual aggregation, which grows with history.

**Consequences**:
- Adds the `rusqlite` dependency (SQLite compiled in).
- Schema migrations become a maintenance concern as features evolve.
