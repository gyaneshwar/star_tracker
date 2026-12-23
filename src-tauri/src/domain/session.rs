//! Session feature: login, Log off, and Time spent.

use super::{Error, LogOffLists, Session, Tracker};

impl Tracker {
    /// Begins a Session at `now` (login), resuming TODOs marked In progress by the last Log off.
    ///
    /// # Errors
    /// Returns an error if the Session cannot be created.
    ///
    /// # Panics
    /// Panics until the feature is implemented.
    pub fn login(&mut self, _now: &str) -> Result<Session, Error> {
        todo!("Session accounting is implemented in ticket 10")
    }

    /// Returns the DONE and TODO lists to present in the Log off panel.
    ///
    /// # Errors
    /// Returns an error if the lists cannot be read.
    ///
    /// # Panics
    /// Panics until the feature is implemented.
    pub fn log_off_preview(&self) -> Result<LogOffLists, Error> {
        todo!("Log off is implemented in ticket 10")
    }

    /// Saves the reviewed DONE/TODO lists and ends the current Session at `now`.
    ///
    /// # Errors
    /// Returns an error if there is no open Session or the Log off cannot be saved.
    ///
    /// # Panics
    /// Panics until the feature is implemented.
    pub fn log_off(&mut self, _lists: LogOffLists, _now: &str) -> Result<Session, Error> {
        todo!("Log off is implemented in ticket 10")
    }

    /// Returns the open Session, if one exists, with Time spent evaluated at `now`.
    ///
    /// # Errors
    /// Returns an error if the Session cannot be read.
    ///
    /// # Panics
    /// Panics until the feature is implemented.
    pub fn current_session(&self, _now: &str) -> Result<Option<Session>, Error> {
        todo!("Session accounting is implemented in ticket 10")
    }
}
