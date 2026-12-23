-- Initial schema: Sessions, TODOs, In-progress time logs, Check-ins, and configuration.

CREATE TABLE sessions (
    id INTEGER PRIMARY KEY,
    logged_in_at TEXT NOT NULL,
    logged_off_at TEXT,
    time_spent_seconds INTEGER GENERATED ALWAYS AS (
        CAST(strftime('%s', logged_off_at) AS INTEGER)
        - CAST(strftime('%s', logged_in_at) AS INTEGER)
    ) STORED,
    CHECK (logged_off_at IS NULL OR logged_off_at >= logged_in_at)
);

CREATE INDEX sessions_logged_in_at ON sessions (logged_in_at);

CREATE TABLE todos (
    id INTEGER PRIMARY KEY,
    session_id INTEGER REFERENCES sessions (id) ON DELETE SET NULL,
    text TEXT NOT NULL CHECK (length(trim(text)) > 0),
    position INTEGER NOT NULL CHECK (position >= 0),
    done INTEGER NOT NULL DEFAULT 0 CHECK (done IN (0, 1)),
    carries_forward INTEGER NOT NULL DEFAULT 1 CHECK (carries_forward IN (0, 1)),
    resume_in_progress INTEGER NOT NULL DEFAULT 0 CHECK (resume_in_progress IN (0, 1)),
    created_at TEXT NOT NULL,
    done_at TEXT,
    CHECK (carries_forward = 1 - done),
    CHECK (resume_in_progress = 0 OR done = 0)
);

CREATE INDEX todos_session_id ON todos (session_id);

CREATE TABLE in_progress_logs (
    id INTEGER PRIMARY KEY,
    todo_id INTEGER NOT NULL REFERENCES todos (id) ON DELETE CASCADE,
    started_at TEXT NOT NULL,
    stopped_at TEXT,
    pause_reason TEXT,
    CHECK (stopped_at IS NULL OR stopped_at >= started_at),
    CHECK (pause_reason IS NULL OR stopped_at IS NOT NULL)
);

CREATE UNIQUE INDEX in_progress_logs_one_open_per_todo
    ON in_progress_logs (todo_id)
    WHERE stopped_at IS NULL;

CREATE INDEX in_progress_logs_todo_id ON in_progress_logs (todo_id);

CREATE TABLE todo_times (
    todo_id INTEGER PRIMARY KEY REFERENCES todos (id) ON DELETE CASCADE,
    idle_seconds INTEGER NOT NULL DEFAULT 0 CHECK (idle_seconds >= 0),
    time_spent_seconds INTEGER NOT NULL DEFAULT 0 CHECK (time_spent_seconds >= 0)
);

CREATE TABLE check_ins (
    id INTEGER PRIMARY KEY,
    session_id INTEGER REFERENCES sessions (id) ON DELETE SET NULL,
    situation TEXT,
    task TEXT,
    action TEXT NOT NULL CHECK (length(trim(action)) > 0),
    result TEXT,
    saved_at TEXT NOT NULL
);

CREATE INDEX check_ins_session_id ON check_ins (session_id);
CREATE INDEX check_ins_saved_at ON check_ins (saved_at);

CREATE TABLE configuration (
    key TEXT PRIMARY KEY,
    value TEXT NOT NULL CHECK (json_valid(value))
);

INSERT INTO configuration (key, value) VALUES
    ('stages', '[{"color":"#4CAF50","percentage":25},{"color":"#FFEB3B","percentage":25},{"color":"#FF9800","percentage":25},{"color":"#F44336","percentage":25}]'),
    ('categorization_keywords', '["MEETING","JIRA","DEBUG"]'),
    ('ideal_timeout_seconds', '5'),
    ('shape', '"square"'),
    ('sizes', '{"small":80,"regular":128,"expanded":256}'),
    ('countdown_duration_seconds', '3600');
