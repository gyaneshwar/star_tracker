//! Check-in feature: STAR parsing, save/skip, and keyword categorisation.

use super::{CheckIn, Error, Tracker};

impl Tracker {
    /// Parses a STAR-format note and saves it as a Check-in at `now`.
    ///
    /// Text without `#` is treated as the Action. Action is required; the other
    /// STAR fields are optional.
    ///
    /// # Errors
    /// Returns an error if the note has no Action or cannot be saved.
    ///
    /// # Panics
    /// Panics until the feature is implemented.
    pub fn save_check_in(&mut self, _note: &str, _now: &str) -> Result<CheckIn, Error> {
        todo!("Check-in is implemented in ticket 09")
    }

    /// Dismisses a Check-in prompt without recording it.
    ///
    /// # Errors
    /// Returns an error if the skip cannot be applied.
    ///
    /// # Panics
    /// Panics until the feature is implemented.
    pub fn skip_check_in(&mut self) -> Result<(), Error> {
        todo!("Check-in is implemented in ticket 09")
    }
}
