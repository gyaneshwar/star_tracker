# Architecture

Star Tracker is a Tauri v2 desktop app: a vanilla TypeScript frontend in the system webview, a Rust core, and a bundled SQLite database. Decisions: [ADR-0001](./adr/0001-tauri-v2-window-layer.md), [ADR-0002](./adr/0002-sqlite-for-storage.md), [ADR-0003](./adr/0003-vanilla-typescript-frontend.md). Behaviour is specified in the [spec](../.scratch/star-tracker/spec.md).

The diagrams show the target architecture. The scaffold holds the window layer, the SQLite connection and schema migrations (`storage.rs`, `migrations/`), and logging (`logging.rs`). The domain seam lives in `src/domain/`: `mod.rs` defines `Tracker` and its error type, `contracts.rs` holds the DTOs, `timestamp.rs` parses and formats ISO-8601 UTC timestamps, and one file per feature holds that feature's functions. `countdown.rs` and `configuration.rs` are implemented; the remaining feature files hold `todo!()` stubs until their tickets implement them. `src/commands.rs` registers one Tauri command per public `Tracker` function and is the only module that references Tauri. Frontend panels are built by the feature issues under `.scratch/star-tracker/issues/`.

## Layers

```mermaid
flowchart TB
    subgraph Frontend["System webview — vanilla TypeScript (src/)"]
        Panels["Panels<br/>Timer · TODO · Check-in · Calendar · Log off"]
    end

    subgraph Backend["Rust core (src-tauri/src/)"]
        Commands["Tauri commands<br/>thin one-to-one wrappers"]
        subgraph Domain["Domain — no Tauri or webview dependency"]
            Tracker["Tracker<br/>single application-service seam"]
            Features["Feature modules<br/>Countdown · TODO · In progress · Check-in · Session · Reports · Configuration"]
        end
        Storage["storage.rs<br/>bundled SQLite via rusqlite"]
        Logging["logging.rs<br/>env_logger + panic hook"]
    end

    Window["Window layer (tauri.conf.json)<br/>transparent · frameless · always-on-top"]
    DB[("star-tracker.db")]
    Log[("star-tracker.log")]

    Window --> Frontend
    Panels -- "invoke command" --> Commands
    Commands --> Tracker
    Tracker --> Features
    Features --> Storage
    Storage --> DB
    Logging --> Log
```

- The **window layer** is configured in `src-tauri/tauri.conf.json` and opened by `src-tauri/src/lib.rs`; the visible square/circle shape is drawn in the frontend, with click-through corners via `set_ignore_cursor_events`.
- The **frontend** renders state and forwards user events; it holds no domain logic.
- **Tauri commands** (`src/commands.rs`) are thin one-to-one pass-throughs to `Tracker`; only they reference Tauri, and `lib.rs` manages `Mutex<Tracker>` as app state. The commands return domain DTOs directly and map `domain::Error` into Tauri's invoke error at the boundary.
- **`Tracker`** is the single seam that owns all behaviour and the only side tests enter; keep it free of Tauri and webview dependencies.
- **DTOs** (`src/domain/contracts.rs`) always use the domain vocabulary (`Stage`, `Todo`, `CheckIn`, `Session`, `Time spent`, etc.) and serialize as the same JSON keys the webview consumes.
- **`storage.rs`** opens `star-tracker.db` from the app data directory with `PRAGMA foreign_keys = ON`, applies pending SQL migrations from `migrations/` during startup, and tracks the applied version in `PRAGMA user_version`; **`logging.rs`** writes runtime errors and panics to `star-tracker.log` in the platform log directory, falling back to stderr.

## Feature modules

Every feature is a single function grouped under `Tracker`. Feature modules persist their data through `storage.rs`; the Countdown keeps its running state (cycle anchor, Pause, `last_ping_at`) in memory on `Tracker`, so it starts fresh at app launch. Domain vocabulary comes from [GLOSSARY.md](../GLOSSARY.md).

Each feature module is a file under `src/domain/` that adds an `impl Tracker` block: `countdown.rs`, `todo.rs`, `in_progress.rs`, `check_in.rs`, `session.rs`, `reports.rs`, and `configuration.rs`. Feature functions take caller-supplied `now`/`date` values rather than reading the clock, so the domain stays deterministic for tests.

The **Countdown** module evaluates `countdown(now)`, `pause_countdown(now)`, and `resume_countdown(now)` against the configured duration and Stages: it fires a Ping at each due boundary, auto-restarts on an anchored schedule, freezes remaining time and Stage while paused, and validates Pause/resume ordering. The **Configuration** module loads and saves the `configuration` keys (`stages`, `categorization_keywords`, `ideal_timeout_seconds`, `shape`, `sizes`, `countdown_duration_seconds`) and rejects a zero duration, blank Stage colors, non-positive percentages, or Stages that do not sum to 100 within 1e-6.

```mermaid
flowchart LR
    Tracker["Tracker"]
    Tracker --> Countdown["Countdown<br/>Stages · Ping · auto-restart · Pause"]
    Tracker --> Todo["TODO<br/>add · dedupe · reorder · DONE · carry-forward"]
    Tracker --> InProgress["In progress<br/>per-TODO timing · pause reason"]
    Tracker --> CheckIn["Check-in<br/>STAR parse · categorisation"]
    Tracker --> Session["Session<br/>login → Log off · Time spent"]
    Tracker --> Reports["Reports<br/>day · month · week · year"]
    Tracker --> Config["Configuration<br/>Stages · keywords · timeout · shape · sizes"]

    Countdown --> Config
    CheckIn --> Config
    InProgress --> Todo
    Session --> Todo
    Reports --> Session
    Reports --> Todo
    Reports --> CheckIn
```

## Request path

```mermaid
sequenceDiagram
    autonumber
    participant Panel as Webview panel
    participant Cmd as Tauri command
    participant T as Tracker
    participant DB as SQLite

    Panel->>Cmd: invoke(command, payload)
    Cmd->>T: feature function(payload)
    T->>T: apply domain rules
    T->>DB: persist
    T-->>Cmd: DTO
    Cmd-->>Panel: result
    Panel->>Panel: render state
```

## Schema

The SQLite schema is defined in [0001_initial_schema.sql](../src-tauri/migrations/0001_initial_schema.sql) and applied as a migration by `storage.rs` on startup. Timestamps are ISO-8601 UTC text.

```mermaid
erDiagram
    sessions ||--o{ todos : "owns (SET NULL)"
    sessions ||--o{ check_ins : "owns (SET NULL)"
    todos ||--o{ in_progress_logs : "tracks (CASCADE)"
    todos ||--|| todo_times : "has (CASCADE)"

    sessions {
        INTEGER id PK
        TEXT logged_in_at
        TEXT logged_off_at "nullable"
        INTEGER time_spent_seconds "generated: strftime diff"
    }

    todos {
        INTEGER id PK
        INTEGER session_id FK "nullable"
        TEXT text
        INTEGER position
        INTEGER done "0|1"
        INTEGER carries_forward "1 - done"
        INTEGER resume_in_progress "0|1; pending TODOs stopped by Log off"
        TEXT created_at
        TEXT done_at "nullable"
    }

    in_progress_logs {
        INTEGER id PK
        INTEGER todo_id FK
        TEXT started_at
        TEXT stopped_at "nullable"
        TEXT pause_reason "nullable; requires stopped_at"
    }

    todo_times {
        INTEGER todo_id PK "FK to todos"
        INTEGER idle_seconds ">= 0; lifecycle time minus In progress"
        INTEGER time_spent_seconds ">= 0; accumulated In progress time"
    }

    check_ins {
        INTEGER id PK
        INTEGER session_id FK "nullable"
        TEXT situation "nullable"
        TEXT task "nullable"
        TEXT action "required, non-blank"
        TEXT result "nullable"
        TEXT saved_at
    }

    configuration {
        TEXT key PK
        TEXT value "JSON, json_valid()"
    }
```

- `in_progress_logs_one_open_per_todo` is a partial unique index: at most one log with `stopped_at IS NULL` per TODO.
- `configuration` is a key/value store independent of the other tables. Seeded keys: `stages`, `categorization_keywords`, `ideal_timeout_seconds`, `shape`, `sizes`, `countdown_duration_seconds`.
- `check_ins` stores only the STAR fields (Situation, Task, Action, Result) and `saved_at`. TODOs parsed from a Check-in's TODO fields are written to `todos`; Check-ins do not reference them.
- `todo_times` holds one row per TODO, maintained by the application (`Tracker`): `idle_seconds` is the TODO's lifecycle time (created to DONE, or to now while pending) minus its accumulated In-progress time, and `time_spent_seconds` is its accumulated In-progress time (the TODO's Time spent).
- At **Log off**, every TODO that is In progress is stopped — its open `in_progress_logs` row is closed at the Session's `logged_off_at` — and `todos.resume_in_progress` is set to 1. At the next login, `Tracker` clears the flag and opens a new `in_progress_logs` row at the new Session's `logged_in_at` for each resumed TODO. A DONE TODO cannot carry `resume_in_progress = 1`.
