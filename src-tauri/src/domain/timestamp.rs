//! ISO-8601 UTC timestamp parsing and formatting shared by the domain.

use time::OffsetDateTime;
use time::format_description::well_known::Rfc3339;

use super::Error;

/// Parses an ISO-8601 UTC timestamp, such as `2026-12-22T21:54:16Z`, into Unix seconds.
///
/// # Errors
/// Returns [`Error::InvalidInput`] if `text` is not a valid ISO-8601 timestamp.
pub(super) fn parse(text: &str) -> Result<i64, Error> {
    OffsetDateTime::parse(text, &Rfc3339)
        .map(OffsetDateTime::unix_timestamp)
        .map_err(|error| Error::InvalidInput(format!("invalid timestamp `{text}`: {error}")))
}

/// Formats Unix seconds as an ISO-8601 UTC timestamp, such as `2026-12-22T21:54:16Z`.
///
/// # Errors
/// Returns [`Error::InvalidInput`] if `seconds` is outside the supported date range.
pub(super) fn format(seconds: i64) -> Result<String, Error> {
    let timestamp = OffsetDateTime::from_unix_timestamp(seconds)
        .map_err(|error| Error::InvalidInput(format!("timestamp {seconds} is out of range: {error}")))?;
    let year = timestamp.year();
    let month = u8::from(timestamp.month());
    let day = timestamp.day();
    let hour = timestamp.hour();
    let minute = timestamp.minute();
    let second = timestamp.second();
    Ok(format!(
        "{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}Z"
    ))
}
