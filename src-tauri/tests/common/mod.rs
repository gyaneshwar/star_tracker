//! Shared test harness for `Tracker` domain-seam tests.
//!
//! Each [`TestHarness`] owns one fresh, migrated in-memory SQLite database and
//! the [`Tracker`] over it. Tests assert external behaviour through
//! `harness.tracker`; they do not inspect the database or other internals.

use std::path::Path;

use star_tracker_lib::domain::Tracker;
use star_tracker_lib::storage;

/// A fresh [`Tracker`] backed by its own migrated in-memory SQLite database.
#[derive(Debug)]
pub struct TestHarness {
    /// The domain seam under test.
    pub tracker: Tracker,
}

impl TestHarness {
    /// Creates a fresh `Tracker` over a new in-memory SQLite database.
    ///
    /// # Panics
    /// Panics if the in-memory database cannot be opened or migrated.
    #[must_use]
    pub fn new() -> Self {
        let connection = storage::open_database(Path::new(":memory:"))
            .expect("in-memory database should open and migrate");
        Self {
            tracker: Tracker::new(connection),
        }
    }
}

impl Default for TestHarness {
    fn default() -> Self {
        Self::new()
    }
}
