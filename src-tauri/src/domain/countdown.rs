//! Countdown feature: Stages, Ping, auto-restart, and Pause.

use super::{CountdownState, Error, Tracker};

impl Tracker {
    /// Returns the countdown state at `now`, firing a Ping and restarting when due.
    ///
    /// # Errors
    /// Returns an error if the countdown state cannot be loaded or persisted.
    ///
    /// # Panics
    /// Panics until the feature is implemented.
    pub fn countdown(&mut self, _now: &str) -> Result<CountdownState, Error> {
        todo!("countdown is implemented in ticket 05")
    }

    /// Pauses the countdown at `now`.
    ///
    /// # Errors
    /// Returns an error if the countdown state cannot be loaded or persisted.
    ///
    /// # Panics
    /// Panics until the feature is implemented.
    pub fn pause_countdown(&mut self, _now: &str) -> Result<CountdownState, Error> {
        todo!("countdown is implemented in ticket 05")
    }

    /// Resumes a paused countdown at `now`.
    ///
    /// # Errors
    /// Returns an error if the countdown state cannot be loaded or persisted.
    ///
    /// # Panics
    /// Panics until the feature is implemented.
    pub fn resume_countdown(&mut self, _now: &str) -> Result<CountdownState, Error> {
        todo!("countdown is implemented in ticket 05")
    }
}
