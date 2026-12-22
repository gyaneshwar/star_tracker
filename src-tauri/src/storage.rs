use std::path::Path;
use std::sync::{Mutex, MutexGuard};

use rusqlite::Connection;

/// The application's shared SQLite connection.
pub struct Database {
    connection: Mutex<Connection>,
}

impl Database {
    /// Wraps an already-initialised connection for sharing across the app.
    pub fn new(connection: Connection) -> Self {
        Self {
            connection: Mutex::new(connection),
        }
    }

    /// Borrows the connection behind the shared lock.
    pub fn connection(&self) -> MutexGuard<'_, Connection> {
        self.connection.lock().expect("database mutex poisoned")
    }
}

/// Opens the SQLite database at `path`, creating it if necessary.
pub fn open_database(path: &Path) -> rusqlite::Result<Connection> {
    let connection = Connection::open(path)?;
    connection.execute_batch("PRAGMA foreign_keys = ON;")?;
    Ok(connection)
}
