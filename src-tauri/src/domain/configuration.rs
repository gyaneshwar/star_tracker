//! Configuration feature: load and persist user-editable settings.

use rusqlite::Connection;
use rusqlite::OptionalExtension;
use serde::Serialize;
use serde::de::DeserializeOwned;

use super::{Configuration, Error, Tracker};

/// Tolerance when checking that Stage percentages sum to 100.
const STAGE_TOTAL_TOLERANCE: f64 = 1e-6;

impl Tracker {
    /// Loads the persisted user configuration.
    ///
    /// # Errors
    /// Returns an error if the configuration cannot be read, decoded, or violates
    /// a domain rule.
    pub fn configuration(&self) -> Result<Configuration, Error> {
        let configuration = Configuration {
            stages: read_key(&self.connection, "stages")?,
            categorization_keywords: read_key(&self.connection, "categorization_keywords")?,
            ideal_timeout_seconds: read_key(&self.connection, "ideal_timeout_seconds")?,
            shape: read_key(&self.connection, "shape")?,
            sizes: read_key(&self.connection, "sizes")?,
            countdown_duration_seconds: read_key(&self.connection, "countdown_duration_seconds")?,
        };
        validate(&configuration).map_err(|message| {
            Error::InvalidState(format!("stored configuration is invalid: {message}"))
        })?;
        Ok(configuration)
    }

    /// Persists the user configuration and returns the stored value.
    ///
    /// # Errors
    /// Returns an error if the configuration violates a domain rule or cannot be saved.
    pub fn update_configuration(
        &mut self,
        configuration: Configuration,
    ) -> Result<Configuration, Error> {
        validate(&configuration).map_err(Error::InvalidInput)?;
        let transaction = self.connection.transaction()?;
        write_key(&transaction, "stages", &configuration.stages)?;
        write_key(
            &transaction,
            "categorization_keywords",
            &configuration.categorization_keywords,
        )?;
        write_key(
            &transaction,
            "ideal_timeout_seconds",
            &configuration.ideal_timeout_seconds,
        )?;
        write_key(&transaction, "shape", &configuration.shape)?;
        write_key(&transaction, "sizes", &configuration.sizes)?;
        write_key(
            &transaction,
            "countdown_duration_seconds",
            &configuration.countdown_duration_seconds,
        )?;
        transaction.commit()?;
        Ok(configuration)
    }
}

fn validate(configuration: &Configuration) -> Result<(), String> {
    if configuration.countdown_duration_seconds == 0 {
        return Err("countdown duration must be greater than zero".to_owned());
    }
    if configuration.stages.is_empty() {
        return Err("at least one Stage is required".to_owned());
    }
    let mut total = 0.0;
    for stage in &configuration.stages {
        if stage.color.trim().is_empty() {
            return Err("Stage color must not be blank".to_owned());
        }
        if !stage.percentage.is_finite() || stage.percentage <= 0.0 {
            return Err("Stage percentage must be a positive finite number".to_owned());
        }
        total += stage.percentage;
    }
    if (total - 100.0).abs() > STAGE_TOTAL_TOLERANCE {
        return Err(format!("Stage percentages must sum to 100, got {total}"));
    }
    Ok(())
}

fn read_key<T: DeserializeOwned>(connection: &Connection, key: &str) -> Result<T, Error> {
    let value: Option<String> = connection
        .query_row(
            "SELECT value FROM configuration WHERE key = ?1",
            [key],
            |row| row.get(0),
        )
        .optional()?;
    let value =
        value.ok_or_else(|| Error::InvalidState(format!("configuration key `{key}` is missing")))?;
    serde_json::from_str(&value).map_err(|error| {
        Error::InvalidState(format!("configuration key `{key}` is not valid JSON: {error}"))
    })
}

fn write_key<T: Serialize>(connection: &Connection, key: &str, value: &T) -> Result<(), Error> {
    let json = serde_json::to_string(value).map_err(|error| {
        Error::InvalidInput(format!(
            "configuration key `{key}` cannot be serialized: {error}"
        ))
    })?;
    connection.execute(
        "INSERT INTO configuration (key, value) VALUES (?1, ?2)
         ON CONFLICT (key) DO UPDATE SET value = excluded.value",
        rusqlite::params![key, json],
    )?;
    Ok(())
}
