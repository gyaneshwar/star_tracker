# 03: Domain interface, data contracts, and Tauri command API

**What to build:** the single `Tracker` domain seam — the application-service interface that owns all behaviour, with no dependency on Tauri or the webview — plus the data contracts (DTOs) passed across the boundary and one Tauri command per feature function. This ticket defines the contracts, not the logic: the functions may be unimplemented (`todo!()`) as long as the interface, types, and command wiring compile and the app still runs.

**Blocked by:** 02 (database schema and data models)

**Status:** ready-for-agent

- [ ] One `Tracker` interface/type is defined, grouping every feature as a function (one function per feature).
- [ ] Data contracts (DTOs) are defined for: Stage, countdown state, TODO, In-progress timing, Check-in (STAR fields), Session/Time spent, and report aggregates.
- [ ] A Tauri command exists for every public `Tracker` function, as a thin one-to-one pass-through.
- [ ] The domain layer has no dependency on Tauri or the webview; only the command wrappers reference Tauri.
- [ ] The project compiles with the domain functions left as `todo!()` stubs.
