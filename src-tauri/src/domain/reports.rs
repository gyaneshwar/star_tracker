//! Reports feature: day, week, month, year, and calendar aggregates.

use super::{CalendarReport, DayReport, Error, MonthReport, Tracker, WeekReport, YearReport};

impl Tracker {
    /// Builds the calendar for `year`, marking the date of `now` as the current day.
    ///
    /// # Errors
    /// Returns an error if the report data cannot be read.
    ///
    /// # Panics
    /// Panics until the feature is implemented.
    pub fn calendar_report(&self, _year: i32, _now: &str) -> Result<CalendarReport, Error> {
        todo!("reports are implemented in ticket 11")
    }

    /// Builds the report for `date` in `YYYY-MM-DD` form, with Time spent evaluated at `now`.
    ///
    /// # Errors
    /// Returns an error if the date is invalid or the report data cannot be read.
    ///
    /// # Panics
    /// Panics until the feature is implemented.
    pub fn day_report(&self, _date: &str, _now: &str) -> Result<DayReport, Error> {
        todo!("reports are implemented in ticket 11")
    }

    /// Builds the week report containing `date`, with Time spent evaluated at `now`.
    ///
    /// # Errors
    /// Returns an error if the date is invalid or the report data cannot be read.
    ///
    /// # Panics
    /// Panics until the feature is implemented.
    pub fn week_report(&self, _date: &str, _now: &str) -> Result<WeekReport, Error> {
        todo!("reports are implemented in ticket 11")
    }

    /// Builds the report for `month` of `year`, with Time spent evaluated at `now`.
    ///
    /// # Errors
    /// Returns an error if the month is out of range or the report data cannot be read.
    ///
    /// # Panics
    /// Panics until the feature is implemented.
    pub fn month_report(&self, _year: i32, _month: u8, _now: &str) -> Result<MonthReport, Error> {
        todo!("reports are implemented in ticket 11")
    }

    /// Builds the report for `year`, with Time spent evaluated at `now`.
    ///
    /// # Errors
    /// Returns an error if the report data cannot be read.
    ///
    /// # Panics
    /// Panics until the feature is implemented.
    pub fn year_report(&self, _year: i32, _now: &str) -> Result<YearReport, Error> {
        todo!("reports are implemented in ticket 11")
    }
}
