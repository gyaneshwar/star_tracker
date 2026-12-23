//! In progress feature: per-TODO timing and pause reasons.

use super::{Error, InProgressTiming, Tracker};

impl Tracker {
    /// Starts the In-progress timer for a TODO at `now`.
    ///
    /// # Errors
    /// Returns an error if the TODO is missing, is DONE, or is already In progress.
    ///
    /// # Panics
    /// Panics until the feature is implemented.
    pub fn start_in_progress(
        &mut self,
        _todo_id: i64,
        _now: &str,
    ) -> Result<InProgressTiming, Error> {
        todo!("In-progress timing is implemented in ticket 08")
    }

    /// Stops the In-progress timer for a TODO at `now`, optionally recording a pause reason.
    ///
    /// # Errors
    /// Returns an error if the TODO is missing or is not In progress.
    ///
    /// # Panics
    /// Panics until the feature is implemented.
    pub fn pause_in_progress(
        &mut self,
        _todo_id: i64,
        _pause_reason: Option<&str>,
        _now: &str,
    ) -> Result<InProgressTiming, Error> {
        todo!("In-progress timing is implemented in ticket 08")
    }

    /// Returns the timing and start/stop history for one TODO at `now`.
    ///
    /// # Errors
    /// Returns an error if the TODO is missing or its timing cannot be read.
    ///
    /// # Panics
    /// Panics until the feature is implemented.
    pub fn in_progress_timing(&self, _todo_id: i64, _now: &str) -> Result<InProgressTiming, Error> {
        todo!("In-progress timing is implemented in ticket 08")
    }
}
