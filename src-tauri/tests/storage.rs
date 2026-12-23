use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use rusqlite::{Connection, params};
use serde_json::{Value, json};
use star_tracker_lib::storage::{migrate, open_database};

static NEXT_DATABASE_ID: AtomicU64 = AtomicU64::new(0);

struct TempDatabase {
    path: PathBuf,
}

impl TempDatabase {
    fn new(name: &str) -> Self {
        let id = NEXT_DATABASE_ID.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!(
            "star-tracker-{name}-{}-{id}.db",
            std::process::id()
        ));
        let _ = std::fs::remove_file(&path);
        Self { path }
    }

    fn connection(&self) -> Connection {
        open_database(&self.path).unwrap()
    }
}

impl Drop for TempDatabase {
    fn drop(&mut self) {
        for suffix in ["", "-wal", "-shm", "-journal"] {
            let _ = std::fs::remove_file(format!("{}{suffix}", self.path.display()));
        }
    }
}

fn table_names(connection: &Connection) -> Vec<String> {
    let mut statement = connection
        .prepare(
            "SELECT name FROM sqlite_master
             WHERE type = 'table' AND name NOT LIKE 'sqlite_%'
             ORDER BY name",
        )
        .unwrap();
    statement
        .query_map([], |row| row.get(0))
        .unwrap()
        .map(Result::unwrap)
        .collect()
}

fn schema_version(connection: &Connection) -> i64 {
    connection
        .pragma_query_value(None, "user_version", |row| row.get(0))
        .unwrap()
}

#[test]
fn open_database_creates_schema_and_runs_migrations() {
    let connection = open_database(Path::new(":memory:")).unwrap();

    assert_eq!(schema_version(&connection), 1);
    let tables = table_names(&connection);
    for expected in [
        "check_ins",
        "configuration",
        "in_progress_logs",
        "sessions",
        "todo_times",
        "todos",
    ] {
        assert!(tables.contains(&expected.to_owned()), "missing table {expected}");
    }
}

#[test]
fn migrate_is_idempotent() {
    let connection = Connection::open_in_memory().unwrap();

    migrate(&connection).unwrap();
    migrate(&connection).unwrap();

    assert_eq!(schema_version(&connection), 1);
}

#[test]
fn migrate_rejects_newer_schema_version() {
    let connection = Connection::open_in_memory().unwrap();
    connection
        .pragma_update(None, "user_version", 99)
        .unwrap();

    let error = migrate(&connection).unwrap_err();

    assert!(matches!(
        error,
        star_tracker_lib::storage::Error::NewerSchemaVersion {
            found: 99,
            supported: 1
        }
    ));
}

#[test]
fn session_records_login_log_off_and_time_spent() {
    let connection = open_database(Path::new(":memory:")).unwrap();
    connection
        .execute(
            "INSERT INTO sessions (logged_in_at) VALUES (?1)",
            params!["2026-12-22T09:00:00Z"],
        )
        .unwrap();

    let time_spent: Option<i64> = connection
        .query_row("SELECT time_spent_seconds FROM sessions", [], |row| {
            row.get(0)
        })
        .unwrap();
    assert_eq!(time_spent, None);

    connection
        .execute(
            "UPDATE sessions SET logged_off_at = ?1",
            params!["2026-12-22T11:30:00Z"],
        )
        .unwrap();

    let time_spent: Option<i64> = connection
        .query_row("SELECT time_spent_seconds FROM sessions", [], |row| {
            row.get(0)
        })
        .unwrap();
    assert_eq!(time_spent, Some(9_000));
}

#[test]
fn session_log_off_cannot_precede_login() {
    let connection = open_database(Path::new(":memory:")).unwrap();
    connection
        .execute(
            "INSERT INTO sessions (logged_in_at) VALUES (?1)",
            params!["2026-12-22T09:00:00Z"],
        )
        .unwrap();

    let result = connection.execute(
        "UPDATE sessions SET logged_off_at = ?1",
        params!["2026-12-22T08:59:59Z"],
    );

    assert!(result.is_err());
}

fn insert_session(connection: &Connection) -> i64 {
    connection
        .execute(
            "INSERT INTO sessions (logged_in_at) VALUES (?1)",
            params!["2026-12-22T09:00:00Z"],
        )
        .unwrap();
    connection.last_insert_rowid()
}

#[test]
fn todo_records_text_position_done_state_and_carry_forward() {
    let connection = open_database(Path::new(":memory:")).unwrap();
    let session_id = insert_session(&connection);

    connection
        .execute(
            "INSERT INTO todos (session_id, text, position, created_at)
             VALUES (?1, ?2, ?3, ?4)",
            params![session_id, "Write schema", 0, "2026-12-22T09:05:00Z"],
        )
        .unwrap();

    let todo: (String, i64, i64, i64) = connection
        .query_row(
            "SELECT text, position, done, carries_forward FROM todos",
            [],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
        )
        .unwrap();
    assert_eq!(todo, ("Write schema".to_owned(), 0, 0, 1));

    connection
        .execute(
            "UPDATE todos
             SET done = 1, carries_forward = 0, done_at = ?1
             WHERE id = 1",
            params!["2026-12-22T10:00:00Z"],
        )
        .unwrap();

    let done_state: (i64, i64) = connection
        .query_row("SELECT done, carries_forward FROM todos", [], |row| {
            Ok((row.get(0)?, row.get(1)?))
        })
        .unwrap();
    assert_eq!(done_state, (1, 0));
}

#[test]
fn done_todo_does_not_carry_forward() {
    let connection = open_database(Path::new(":memory:")).unwrap();
    let session_id = insert_session(&connection);

    let result = connection.execute(
        "INSERT INTO todos (session_id, text, position, done, carries_forward, created_at)
         VALUES (?1, ?2, 0, 1, 1, ?3)",
        params![session_id, "Write schema", "2026-12-22T09:05:00Z"],
    );

    assert!(result.is_err());
}

#[test]
fn todo_resume_in_progress_defaults_to_zero() {
    let connection = open_database(Path::new(":memory:")).unwrap();
    let session_id = insert_session(&connection);
    insert_todo(&connection, session_id);

    let resume: i64 = connection
        .query_row("SELECT resume_in_progress FROM todos", [], |row| row.get(0))
        .unwrap();
    assert_eq!(resume, 0);
}

#[test]
fn pending_todo_can_require_resume_in_progress() {
    let connection = open_database(Path::new(":memory:")).unwrap();
    let session_id = insert_session(&connection);
    let todo_id = insert_todo(&connection, session_id);

    connection
        .execute(
            "UPDATE todos SET resume_in_progress = 1 WHERE id = ?1",
            params![todo_id],
        )
        .unwrap();

    let resume: i64 = connection
        .query_row(
            "SELECT resume_in_progress FROM todos WHERE id = ?1",
            params![todo_id],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(resume, 1);
}

#[test]
fn done_todo_cannot_require_resume_in_progress() {
    let connection = open_database(Path::new(":memory:")).unwrap();
    let session_id = insert_session(&connection);
    let todo_id = insert_todo(&connection, session_id);

    let result = connection.execute(
        "UPDATE todos
         SET done = 1, carries_forward = 0, done_at = ?1, resume_in_progress = 1
         WHERE id = ?2",
        params!["2026-12-22T10:00:00Z", todo_id],
    );

    assert!(result.is_err());
}

#[test]
fn log_off_stops_running_todos_and_login_resumes_them() {
    let connection = open_database(Path::new(":memory:")).unwrap();
    let session_id = insert_session(&connection);
    let todo_id = insert_todo(&connection, session_id);
    connection
        .execute(
            "INSERT INTO in_progress_logs (todo_id, started_at) VALUES (?1, ?2)",
            params![todo_id, "2026-12-22T09:10:00Z"],
        )
        .unwrap();

    connection
        .execute(
            "UPDATE sessions SET logged_off_at = ?1 WHERE id = ?2",
            params!["2026-12-22T17:00:00Z", session_id],
        )
        .unwrap();
    connection
        .execute(
            "UPDATE in_progress_logs
             SET stopped_at = ?1
             WHERE todo_id = ?2 AND stopped_at IS NULL",
            params!["2026-12-22T17:00:00Z", todo_id],
        )
        .unwrap();
    connection
        .execute(
            "UPDATE todos SET resume_in_progress = 1 WHERE id = ?1",
            params![todo_id],
        )
        .unwrap();

    let open_logs: i64 = connection
        .query_row(
            "SELECT count(*) FROM in_progress_logs WHERE stopped_at IS NULL",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(open_logs, 0);

    connection
        .execute(
            "INSERT INTO sessions (logged_in_at) VALUES (?1)",
            params!["2026-12-23T09:00:00Z"],
        )
        .unwrap();
    let marked: Vec<i64> = connection
        .prepare("SELECT id FROM todos WHERE resume_in_progress = 1")
        .unwrap()
        .query_map([], |row| row.get(0))
        .unwrap()
        .map(Result::unwrap)
        .collect();
    for id in marked {
        connection
            .execute(
                "UPDATE todos SET resume_in_progress = 0 WHERE id = ?1",
                params![id],
            )
            .unwrap();
        connection
            .execute(
                "INSERT INTO in_progress_logs (todo_id, started_at) VALUES (?1, ?2)",
                params![id, "2026-12-23T09:00:00Z"],
            )
            .unwrap();
    }

    let open_logs: i64 = connection
        .query_row(
            "SELECT count(*) FROM in_progress_logs
             WHERE todo_id = ?1 AND stopped_at IS NULL",
            params![todo_id],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(open_logs, 1);
    let resume: i64 = connection
        .query_row(
            "SELECT resume_in_progress FROM todos WHERE id = ?1",
            params![todo_id],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(resume, 0);
}

fn insert_todo(connection: &Connection, session_id: i64) -> i64 {
    connection
        .execute(
            "INSERT INTO todos (session_id, text, position, created_at)
             VALUES (?1, ?2, 0, ?3)",
            params![session_id, "Write schema", "2026-12-22T09:05:00Z"],
        )
        .unwrap();
    connection.last_insert_rowid()
}

#[test]
fn in_progress_log_records_start_and_stop_per_todo() {
    let connection = open_database(Path::new(":memory:")).unwrap();
    let session_id = insert_session(&connection);
    let todo_id = insert_todo(&connection, session_id);

    connection
        .execute(
            "INSERT INTO in_progress_logs (todo_id, started_at) VALUES (?1, ?2)",
            params![todo_id, "2026-12-22T09:10:00Z"],
        )
        .unwrap();

    let open_log: (String, Option<String>, Option<String>) = connection
        .query_row(
            "SELECT started_at, stopped_at, pause_reason FROM in_progress_logs",
            [],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .unwrap();
    assert_eq!(open_log, ("2026-12-22T09:10:00Z".to_owned(), None, None));

    connection
        .execute(
            "UPDATE in_progress_logs
             SET stopped_at = ?1, pause_reason = ?2
             WHERE todo_id = ?3 AND stopped_at IS NULL",
            params!["2026-12-22T09:40:00Z", "Waiting on review", todo_id],
        )
        .unwrap();

    let stopped_log: (String, Option<String>, Option<String>) = connection
        .query_row(
            "SELECT started_at, stopped_at, pause_reason FROM in_progress_logs",
            [],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .unwrap();
    assert_eq!(
        stopped_log,
        (
            "2026-12-22T09:10:00Z".to_owned(),
            Some("2026-12-22T09:40:00Z".to_owned()),
            Some("Waiting on review".to_owned())
        )
    );
}

#[test]
fn pause_reason_requires_stopped_in_progress_log() {
    let connection = open_database(Path::new(":memory:")).unwrap();
    let session_id = insert_session(&connection);
    let todo_id = insert_todo(&connection, session_id);

    let result = connection.execute(
        "INSERT INTO in_progress_logs (todo_id, started_at, pause_reason)
         VALUES (?1, ?2, ?3)",
        params![todo_id, "2026-12-22T09:10:00Z", "Waiting on review"],
    );

    assert!(result.is_err());
}

#[test]
fn todo_can_have_only_one_open_in_progress_log() {
    let connection = open_database(Path::new(":memory:")).unwrap();
    let session_id = insert_session(&connection);
    let todo_id = insert_todo(&connection, session_id);
    connection
        .execute(
            "INSERT INTO in_progress_logs (todo_id, started_at) VALUES (?1, ?2)",
            params![todo_id, "2026-12-22T09:10:00Z"],
        )
        .unwrap();

    let second_start = connection.execute(
        "INSERT INTO in_progress_logs (todo_id, started_at) VALUES (?1, ?2)",
        params![todo_id, "2026-12-22T09:20:00Z"],
    );

    assert!(second_start.is_err());
}

#[test]
fn deleting_todo_deletes_its_in_progress_logs() {
    let connection = open_database(Path::new(":memory:")).unwrap();
    let session_id = insert_session(&connection);
    let todo_id = insert_todo(&connection, session_id);
    connection
        .execute(
            "INSERT INTO in_progress_logs (todo_id, started_at) VALUES (?1, ?2)",
            params![todo_id, "2026-12-22T09:10:00Z"],
        )
        .unwrap();

    connection
        .execute("DELETE FROM todos WHERE id = ?1", params![todo_id])
        .unwrap();

    let log_count: i64 = connection
        .query_row("SELECT count(*) FROM in_progress_logs", [], |row| {
            row.get(0)
        })
        .unwrap();
    assert_eq!(log_count, 0);
}

#[test]
fn todo_times_records_idle_and_finish_duration_per_todo() {
    let connection = open_database(Path::new(":memory:")).unwrap();
    let session_id = insert_session(&connection);
    let todo_id = insert_todo(&connection, session_id);

    connection
        .execute(
            "INSERT INTO todo_times (todo_id, idle_seconds, time_spent_seconds)
             VALUES (?1, ?2, ?3)",
            params![todo_id, 600, 1_800],
        )
        .unwrap();

    let times: (i64, i64) = connection
        .query_row(
            "SELECT idle_seconds, time_spent_seconds FROM todo_times WHERE todo_id = ?1",
            params![todo_id],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .unwrap();
    assert_eq!(times, (600, 1_800));
}

#[test]
fn todo_times_rejects_negative_durations() {
    let connection = open_database(Path::new(":memory:")).unwrap();
    let session_id = insert_session(&connection);
    let todo_id = insert_todo(&connection, session_id);

    let negative_idle = connection.execute(
        "INSERT INTO todo_times (todo_id, idle_seconds, time_spent_seconds)
         VALUES (?1, -1, 0)",
        params![todo_id],
    );
    assert!(negative_idle.is_err());

    let negative_finish = connection.execute(
        "INSERT INTO todo_times (todo_id, idle_seconds, time_spent_seconds)
         VALUES (?1, 0, -1)",
        params![todo_id],
    );
    assert!(negative_finish.is_err());
}

#[test]
fn todo_times_allows_only_one_row_per_todo() {
    let connection = open_database(Path::new(":memory:")).unwrap();
    let session_id = insert_session(&connection);
    let todo_id = insert_todo(&connection, session_id);
    connection
        .execute(
            "INSERT INTO todo_times (todo_id) VALUES (?1)",
            params![todo_id],
        )
        .unwrap();

    let duplicate = connection.execute(
        "INSERT INTO todo_times (todo_id) VALUES (?1)",
        params![todo_id],
    );

    assert!(duplicate.is_err());
}

#[test]
fn deleting_todo_deletes_its_todo_times() {
    let connection = open_database(Path::new(":memory:")).unwrap();
    let session_id = insert_session(&connection);
    let todo_id = insert_todo(&connection, session_id);
    connection
        .execute(
            "INSERT INTO todo_times (todo_id) VALUES (?1)",
            params![todo_id],
        )
        .unwrap();

    connection
        .execute("DELETE FROM todos WHERE id = ?1", params![todo_id])
        .unwrap();

    let time_count: i64 = connection
        .query_row("SELECT count(*) FROM todo_times", [], |row| row.get(0))
        .unwrap();
    assert_eq!(time_count, 0);
}

#[test]
fn todo_times_cannot_reference_missing_todo() {
    let connection = open_database(Path::new(":memory:")).unwrap();

    let result = connection.execute("INSERT INTO todo_times (todo_id) VALUES (999)", []);

    assert!(result.is_err());
}

#[test]
fn check_in_records_star_fields_and_saved_at() {
    let connection = open_database(Path::new(":memory:")).unwrap();
    let session_id = insert_session(&connection);

    connection
        .execute(
            "INSERT INTO check_ins
                (session_id, situation, task, action, result, saved_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                session_id,
                "Schema ticket",
                "Model entities",
                "Wrote migration",
                "Tests pass",
                "2026-12-22T10:05:00Z"
            ],
        )
        .unwrap();

    let check_in: (String, String, String, String, String) = connection
        .query_row(
            "SELECT situation, task, action, result, saved_at FROM check_ins",
            [],
            |row| {
                Ok((
                    row.get(0)?,
                    row.get(1)?,
                    row.get(2)?,
                    row.get(3)?,
                    row.get(4)?,
                ))
            },
        )
        .unwrap();
    assert_eq!(
        check_in,
        (
            "Schema ticket".to_owned(),
            "Model entities".to_owned(),
            "Wrote migration".to_owned(),
            "Tests pass".to_owned(),
            "2026-12-22T10:05:00Z".to_owned(),
        )
    );
}

#[test]
fn check_ins_do_not_store_todos() {
    let connection = open_database(Path::new(":memory:")).unwrap();

    let mut statement = connection
        .prepare("SELECT name FROM pragma_table_info('check_ins')")
        .unwrap();
    let columns: Vec<String> = statement
        .query_map([], |row| row.get(0))
        .unwrap()
        .map(Result::unwrap)
        .collect();

    assert!(!columns.iter().any(|column| column.starts_with("todo")));
}

#[test]
fn check_in_requires_action_and_allows_optional_fields() {
    let connection = open_database(Path::new(":memory:")).unwrap();
    let session_id = insert_session(&connection);

    connection
        .execute(
            "INSERT INTO check_ins (session_id, action, saved_at) VALUES (?1, ?2, ?3)",
            params![session_id, "Quick one-liner", "2026-12-22T10:05:00Z"],
        )
        .unwrap();
    let optional_fields: (Option<String>, Option<String>, Option<String>) = connection
        .query_row(
            "SELECT situation, task, result FROM check_ins",
            [],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .unwrap();
    assert_eq!(optional_fields, (None, None, None));

    let missing_action = connection.execute(
        "INSERT INTO check_ins (session_id, saved_at) VALUES (?1, ?2)",
        params![session_id, "2026-12-22T10:06:00Z"],
    );
    assert!(missing_action.is_err());

    let blank_action = connection.execute(
        "INSERT INTO check_ins (session_id, action, saved_at) VALUES (?1, ?2, ?3)",
        params![session_id, "   ", "2026-12-22T10:07:00Z"],
    );
    assert!(blank_action.is_err());
}

fn read_configuration(connection: &Connection, key: &str) -> Value {
    let raw: String = connection
        .query_row(
            "SELECT value FROM configuration WHERE key = ?1",
            params![key],
            |row| row.get(0),
        )
        .unwrap();
    serde_json::from_str(&raw).unwrap()
}

#[test]
fn configuration_seeds_documented_defaults() {
    let connection = open_database(Path::new(":memory:")).unwrap();

    let stages = read_configuration(&connection, "stages");
    let stages = stages.as_array().unwrap();
    assert_eq!(stages.len(), 4);
    let total_percentage: f64 = stages
        .iter()
        .map(|stage| {
            assert!(stage.get("color").and_then(Value::as_str).is_some());
            stage.get("percentage").and_then(Value::as_f64).unwrap()
        })
        .sum();
    assert!((total_percentage - 100.0).abs() < f64::EPSILON);

    assert_eq!(
        read_configuration(&connection, "categorization_keywords"),
        json!(["MEETING", "JIRA", "DEBUG"])
    );
    assert_eq!(
        read_configuration(&connection, "ideal_timeout_seconds"),
        json!(5)
    );
    assert!(
        matches!(
            read_configuration(&connection, "shape").as_str(),
            Some("square" | "circle")
        ),
        "shape must be square or circle"
    );
    let sizes = read_configuration(&connection, "sizes");
    for size in ["small", "regular", "expanded"] {
        assert!(
            sizes.get(size).and_then(Value::as_u64).is_some(),
            "missing size {size}"
        );
    }
    assert_eq!(
        read_configuration(&connection, "countdown_duration_seconds"),
        json!(3600)
    );
}

#[test]
fn configuration_rejects_non_json_values() {
    let connection = open_database(Path::new(":memory:")).unwrap();

    let result = connection.execute(
        "INSERT INTO configuration (key, value) VALUES ('shape', 'square')",
        [],
    );

    assert!(result.is_err());
}

#[test]
fn schema_and_data_survive_reopen_across_restarts() {
    let database = TempDatabase::new("persistence");
    {
        let connection = database.connection();
        insert_session(&connection);
        connection
            .execute(
                "UPDATE configuration SET value = ?1 WHERE key = 'shape'",
                params![r#""circle""#],
            )
            .unwrap();
    }

    let connection = database.connection();
    assert_eq!(schema_version(&connection), 1);
    let session_count: i64 = connection
        .query_row("SELECT count(*) FROM sessions", [], |row| row.get(0))
        .unwrap();
    assert_eq!(session_count, 1);
    assert_eq!(read_configuration(&connection, "shape"), json!("circle"));
}
