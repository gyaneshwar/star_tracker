//! Bundled SQLite database setup and schema migrations.

use std::fmt;
use std::path::Path;

use rusqlite::Connection;

/// Errors raised while opening or migrating the database.
#[derive(Debug)]
pub enum Error {
    /// The underlying SQLite operation failed.
    Sqlite(rusqlite::Error),
    /// The database schema is newer than this version of the app supports.
    NewerSchemaVersion {
        /// Schema version recorded in the database.
        found: i64,
        /// Latest schema version this app knows how to migrate to.
        supported: i64,
    },
    /// The migration list skips or duplicates a schema version.
    MigrationGap {
        /// Next schema version required after the last applied migration.
        expected: i64,
        /// Schema version found in the migration list.
        found: i64,
    },
}

impl fmt::Display for Error {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Sqlite(error) => write!(formatter, "SQLite error: {error}"),
            Self::NewerSchemaVersion { found, supported } => write!(
                formatter,
                "database schema version {found} is newer than supported version {supported}"
            ),
            Self::MigrationGap { expected, found } => write!(
                formatter,
                "expected migration version {expected} but found {found}"
            ),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Sqlite(error) => Some(error),
            Self::NewerSchemaVersion { .. } | Self::MigrationGap { .. } => None,
        }
    }
}

impl From<rusqlite::Error> for Error {
    fn from(error: rusqlite::Error) -> Self {
        Self::Sqlite(error)
    }
}

struct Migration {
    version: i64,
    sql: &'static str,
}

const MIGRATIONS: &[Migration] = &[Migration {
    version: 1,
    sql: include_str!("../migrations/0001_initial_schema.sql"),
}];

/// Opens the SQLite database at `path`, creating and migrating it if necessary.
///
/// # Errors
/// Returns an error if the database cannot be opened, configured, or migrated.
pub fn open_database(path: &Path) -> Result<Connection, Error> {
    let connection = Connection::open(path)?;
    connection.execute_batch("PRAGMA foreign_keys = ON;")?;
    migrate(&connection)?;
    Ok(connection)
}

/// Brings the database schema up to the latest version.
///
/// Migrations are applied in order and recorded in `PRAGMA user_version`, so
/// repeated calls are idempotent.
///
/// # Errors
/// Returns an error if the schema is newer than supported or a migration fails.
pub fn migrate(connection: &Connection) -> Result<(), Error> {
    apply_migrations(connection, MIGRATIONS)
}

fn apply_migrations(connection: &Connection, migrations: &[Migration]) -> Result<(), Error> {
    let mut current = schema_version(connection)?;
    let latest = migrations.iter().map(|m| m.version).max().unwrap_or(0);
    if current > latest {
        return Err(Error::NewerSchemaVersion {
            found: current,
            supported: latest,
        });
    }

    let mut pending: Vec<&Migration> = migrations
        .iter()
        .filter(|m| m.version > current)
        .collect();
    pending.sort_by_key(|migration| migration.version);

    for migration in pending {
        let expected = current + 1;
        if migration.version != expected {
            return Err(Error::MigrationGap {
                expected,
                found: migration.version,
            });
        }

        let transaction = connection.unchecked_transaction()?;
        transaction.execute_batch(migration.sql)?;
        transaction.pragma_update(None, "user_version", migration.version)?;
        transaction.commit()?;
        current = migration.version;
    }

    Ok(())
}

fn schema_version(connection: &Connection) -> Result<i64, Error> {
    Ok(connection.pragma_query_value(None, "user_version", |row| row.get(0))?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn applies_only_pending_migrations_and_preserves_data() {
        let connection = Connection::open_in_memory().unwrap();
        let migrations = [
            Migration {
                version: 1,
                sql: "CREATE TABLE notes (body TEXT NOT NULL);",
            },
            Migration {
                version: 2,
                sql: "CREATE TABLE tags (label TEXT NOT NULL);",
            },
        ];
        apply_migrations(&connection, &migrations).unwrap();
        connection
            .execute("INSERT INTO notes (body) VALUES ('kept')", [])
            .unwrap();

        apply_migrations(&connection, &migrations).unwrap();

        assert_eq!(schema_version(&connection).unwrap(), 2);
        let body: String = connection
            .query_row("SELECT body FROM notes", [], |row| row.get(0))
            .unwrap();
        assert_eq!(body, "kept");
    }

    #[test]
    fn applies_migrations_in_version_order() {
        let connection = Connection::open_in_memory().unwrap();
        let migrations = [
            Migration {
                version: 2,
                sql: "CREATE TABLE tags (label TEXT NOT NULL);",
            },
            Migration {
                version: 1,
                sql: "CREATE TABLE notes (body TEXT NOT NULL);",
            },
        ];

        apply_migrations(&connection, &migrations).unwrap();

        assert_eq!(schema_version(&connection).unwrap(), 2);
        let table_count: i64 = connection
            .query_row(
                "SELECT count(*) FROM sqlite_master WHERE type = 'table' AND name IN ('notes', 'tags')",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(table_count, 2);
    }

    #[test]
    fn rejects_missing_migration_version() {
        let connection = Connection::open_in_memory().unwrap();
        let migrations = [
            Migration {
                version: 1,
                sql: "CREATE TABLE notes (body TEXT NOT NULL);",
            },
            Migration {
                version: 3,
                sql: "CREATE TABLE tags (label TEXT NOT NULL);",
            },
        ];

        let error = apply_migrations(&connection, &migrations).unwrap_err();

        assert!(matches!(
            error,
            Error::MigrationGap {
                expected: 2,
                found: 3
            }
        ));
        assert_eq!(schema_version(&connection).unwrap(), 1);
    }

    #[test]
    fn failed_migration_rolls_back_and_keeps_previous_version() {
        let connection = Connection::open_in_memory().unwrap();
        let migrations = [
            Migration {
                version: 1,
                sql: "CREATE TABLE notes (body TEXT NOT NULL);",
            },
            Migration {
                version: 2,
                sql: "CREATE TABLE broken (;",
            },
        ];

        let result = apply_migrations(&connection, &migrations);

        assert!(result.is_err());
        assert_eq!(schema_version(&connection).unwrap(), 1);
        let notes_table: i64 = connection
            .query_row(
                "SELECT count(*) FROM sqlite_master WHERE type = 'table' AND name = 'notes'",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(notes_table, 1);
    }
}
