//! Domain layer: the single `Tracker` seam that owns all application behaviour.
//!
//! This module has no dependency on Tauri or the webview. The Tauri commands in
//! `commands.rs` are thin one-to-one pass-throughs to [`Tracker`], and tests
//! enter the application only through [`Tracker`].

mod check_in;
mod configuration;
mod contracts;
mod countdown;
mod in_progress;
mod reports;
mod session;
mod timestamp;
mod todo;

use std::fmt;

use rusqlite::Connection;

pub use contracts::{
    CalendarDay, CalendarReport, CheckIn, Configuration, CountdownState, DayReport,
    InProgressEvent, InProgressTiming, LogOffLists, MonthReport, Session, Shape, Sizes, Stage,
    Timestamp, Todo, TodoList, WeekReport, YearReport,
};

use crate::storage;

/// The single application-service seam.
///
/// Feature functions are grouped into private modules, one per feature.
#[derive(Debug)]
pub struct Tracker {
    connection: Connection,
    countdown: countdown::CountdownClock,
}

impl Tracker {
    /// Creates a tracker over an already opened and migrated database.
    #[must_use]
    pub fn new(connection: Connection) -> Self {
        Self {
            connection,
            countdown: countdown::CountdownClock::default(),
        }
    }
}

/// Errors raised by `Tracker` feature functions.
#[derive(Debug)]
pub enum Error {
    /// The database could not be opened or migrated.
    Storage(storage::Error),
    /// A SQLite operation failed.
    Sqlite(rusqlite::Error),
    /// A requested entity does not exist.
    NotFound {
        /// Entity kind, such as `TODO`.
        entity: &'static str,
        /// Identifier that was not found.
        id: i64,
    },
    /// The operation is not valid in the current state.
    InvalidState(String),
    /// The input violates a domain rule.
    InvalidInput(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Storage(error) => write!(f, "{error}"),
            Self::Sqlite(error) => write!(f, "SQLite error: {error}"),
            Self::NotFound { entity, id } => write!(f, "{entity} {id} was not found"),
            Self::InvalidState(message) => write!(f, "invalid state: {message}"),
            Self::InvalidInput(message) => write!(f, "invalid input: {message}"),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Storage(error) => Some(error),
            Self::Sqlite(error) => Some(error),
            Self::NotFound { .. } | Self::InvalidState(_) | Self::InvalidInput(_) => None,
        }
    }
}

impl From<storage::Error> for Error {
    fn from(error: storage::Error) -> Self {
        Self::Storage(error)
    }
}

impl From<rusqlite::Error> for Error {
    fn from(error: rusqlite::Error) -> Self {
        Self::Sqlite(error)
    }
}
