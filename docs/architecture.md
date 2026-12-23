# Architecture

Star Tracker is a Tauri v2 desktop app: a vanilla TypeScript frontend in the system webview, a Rust core, and a bundled SQLite database. Decisions: [ADR-0001](./adr/0001-tauri-v2-window-layer.md), [ADR-0002](./adr/0002-sqlite-for-storage.md), [ADR-0003](./adr/0003-vanilla-typescript-frontend.md). Behaviour is specified in the [spec](../.scratch/star-tracker/spec.md).

The diagrams show the target architecture. The scaffold holds the window layer, the SQLite connection (`storage.rs`), and logging (`logging.rs`); the `Tracker` seam, Tauri commands, and frontend panels are built by the feature issues under `.scratch/star-tracker/issues/`.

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
- **Tauri commands** are thin one-to-one pass-throughs to `Tracker`; only they reference Tauri.
- **`Tracker`** is the single seam that owns all behaviour and the only side tests enter; keep it free of Tauri and webview dependencies.
- **`storage.rs`** opens `star-tracker.db` from the app data directory with `PRAGMA foreign_keys = ON`; **`logging.rs`** writes runtime errors and panics to `star-tracker.log` in the platform log directory, falling back to stderr.

## Feature modules

Every feature is a single function grouped under `Tracker`. All feature modules persist through `storage.rs`. Domain vocabulary comes from [GLOSSARY.md](../GLOSSARY.md).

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
