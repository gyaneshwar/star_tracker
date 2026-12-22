//! Bundled SQLite database setup.

use std::path::Path;

use rusqlite::{Connection, Result};

/// Opens the SQLite database at `path`, creating it if necessary.
///
/// # Errors
/// Returns an error if the database cannot be opened or configured.
pub fn open_database(path: &Path) -> Result<Connection> {
    let connection = Connection::open(path)?;
    connection.execute_batch("PRAGMA foreign_keys = ON;")?;
    Ok(connection)
}
