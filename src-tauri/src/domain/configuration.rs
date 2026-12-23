//! Configuration feature.

use super::{Configuration, Error, Tracker};

impl Tracker {
    /// Loads the persisted user configuration.
    ///
    /// # Errors
    /// Returns an error if the configuration cannot be read or decoded.
    ///
    /// # Panics
    /// Panics until the feature is implemented.
    pub fn configuration(&self) -> Result<Configuration, Error> {
        todo!("configuration is implemented in a later ticket")
    }

    /// Persists the user configuration and returns the stored value.
    ///
    /// # Errors
    /// Returns an error if the configuration violates a domain rule or cannot be saved.
    ///
    /// # Panics
    /// Panics until the feature is implemented.
    pub fn update_configuration(
        &mut self,
        _configuration: Configuration,
    ) -> Result<Configuration, Error> {
        todo!("configuration is implemented in a later ticket")
    }
}
