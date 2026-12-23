//! Data contracts passed across the `Tracker` seam to the webview.

use serde::{Deserialize, Serialize};

/// An ISO-8601 UTC timestamp, such as `2026-12-22T21:54:16Z`.
pub type Timestamp = String;

/// A color-coded segment of the countdown.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Stage {
    /// CSS color of the stage.
    pub color: String,
    /// Share of the countdown, in percent; all stages sum to 100.
    pub percentage: f64,
}

/// The timer shape drawn in the webview.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Shape {
    /// A square timer.
    Square,
    /// A circular timer.
    Circle,
}

/// Window sizes for the timer shape, in logical pixels.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Sizes {
    /// Size when Small size is on.
    pub small: u32,
    /// Default size.
    pub regular: u32,
    /// Size after expanding the timer.
    pub expanded: u32,
}

/// User-editable settings persisted across launches.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Configuration {
    /// Ordered stages partitioning the countdown.
    pub stages: Vec<Stage>,
    /// Action prefixes that categorise a Check-in.
    pub categorization_keywords: Vec<String>,
    /// Seconds before popups auto-dismiss while the user is idle.
    pub ideal_timeout_seconds: u64,
    /// Shape of the timer window.
    pub shape: Shape,
    /// Available timer sizes.
    pub sizes: Sizes,
    /// Total countdown duration in seconds.
    pub countdown_duration_seconds: u64,
}

/// Snapshot of the countdown at the requested instant.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CountdownState {
    /// Ordered stages partitioning the countdown.
    pub stages: Vec<Stage>,
    /// Total countdown duration in seconds.
    pub duration_seconds: u64,
    /// Seconds left before the next Ping.
    pub remaining_seconds: u64,
    /// Index into `stages` of the stage currently shown.
    pub active_stage: usize,
    /// Whether Pause is on.
    pub paused: bool,
    /// When the next Ping is due; absent while paused.
    pub next_ping_at: Option<Timestamp>,
    /// When the most recent Ping fired.
    pub last_ping_at: Option<Timestamp>,
}

/// A recorded start/stop interval of a TODO's In-progress timer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InProgressEvent {
    /// When the TODO became In progress.
    pub started_at: Timestamp,
    /// When the TODO stopped being In progress.
    pub stopped_at: Option<Timestamp>,
    /// Optional reason recorded when the TODO was paused.
    pub pause_reason: Option<String>,
}

/// Time accounting for one TODO.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InProgressTiming {
    /// Whether the TODO is In progress now.
    pub in_progress: bool,
    /// Accumulated wall-clock seconds the TODO spent In progress.
    pub time_spent_seconds: u64,
    /// Lifecycle seconds not spent In progress.
    pub idle_seconds: u64,
    /// Start/stop events with their dates and times.
    pub events: Vec<InProgressEvent>,
}

/// A pending or DONE work item.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Todo {
    /// Persistent identifier.
    pub id: i64,
    /// Text shown beside the checkbox.
    pub text: String,
    /// Zero-based order within the list.
    pub position: i64,
    /// Whether the TODO is DONE.
    pub done: bool,
    /// Unchecked TODOs carry forward to the next day; DONEs do not.
    pub carries_forward: bool,
    /// When the TODO was added.
    pub created_at: Timestamp,
    /// When the TODO became DONE.
    pub done_at: Option<Timestamp>,
    /// In-progress timing history for this TODO.
    pub timing: InProgressTiming,
}

/// Pending TODOs and DONE items, each in display order.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TodoList {
    /// Pending TODOs.
    pub todos: Vec<Todo>,
    /// Completed DONE items.
    pub done: Vec<Todo>,
}

/// A saved Check-in in STAR format.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CheckIn {
    /// Persistent identifier.
    pub id: i64,
    /// Session during which the Check-in was saved.
    pub session_id: Option<i64>,
    /// Situation field.
    pub situation: Option<String>,
    /// Task field.
    pub task: Option<String>,
    /// Action field; always present.
    pub action: String,
    /// Result field.
    pub result: Option<String>,
    /// When the Check-in was saved.
    pub saved_at: Timestamp,
    /// Whether the Action starts with a categorisation keyword.
    pub categorized: bool,
}

/// A Session from login to Log off.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Session {
    /// Persistent identifier.
    pub id: i64,
    /// When the Session began.
    pub logged_in_at: Timestamp,
    /// When the Session ended; absent while it is open.
    pub logged_off_at: Option<Timestamp>,
    /// Wall-clock Time spent, from login to Log off.
    pub time_spent_seconds: u64,
}

/// Editable DONE and TODO lists shown by the Log off panel.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LogOffLists {
    /// DONE items presented for review.
    pub done: Vec<String>,
    /// Pending TODOs presented for review.
    pub todos: Vec<String>,
}

/// Aggregated work for one day.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DayReport {
    /// Calendar date in `YYYY-MM-DD` form.
    pub date: String,
    /// Wall-clock Time spent across the day's Sessions.
    pub total_time_spent_seconds: u64,
    /// Sessions that ran during the day.
    pub sessions: Vec<Session>,
    /// DONE items for the day.
    pub done: Vec<Todo>,
    /// Pending TODOs carried through the day.
    pub todos: Vec<Todo>,
    /// Check-ins saved during the day.
    pub check_ins: Vec<CheckIn>,
    /// Digest of the day's Check-ins.
    pub executive_summary: String,
    /// Whether any work was recorded for the day.
    pub has_work: bool,
}

/// Aggregated work for one week.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WeekReport {
    /// ISO week number within `start_date`'s year.
    pub week: u32,
    /// First date of the week in `YYYY-MM-DD` form.
    pub start_date: String,
    /// Last date of the week in `YYYY-MM-DD` form.
    pub end_date: String,
    /// Wall-clock Time spent across the week.
    pub total_time_spent_seconds: u64,
    /// DONE items for the week.
    pub done: Vec<String>,
    /// Pending TODOs for the week.
    pub todos: Vec<String>,
    /// Check-ins saved during the week.
    pub check_ins: Vec<CheckIn>,
}

/// Aggregated work for one month.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MonthReport {
    /// Calendar year.
    pub year: i32,
    /// Month number, from 1 to 12.
    pub month: u8,
    /// Wall-clock Time spent across the month.
    pub total_time_spent_seconds: u64,
    /// Weekly breakdown of the month.
    pub weeks: Vec<WeekReport>,
    /// DONE items for the month.
    pub done: Vec<String>,
    /// Pending TODOs for the month.
    pub todos: Vec<String>,
    /// Check-ins saved during the month.
    pub check_ins: Vec<CheckIn>,
}

/// Aggregated work for one year.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct YearReport {
    /// Calendar year.
    pub year: i32,
    /// Wall-clock Time spent across the year.
    pub total_time_spent_seconds: u64,
    /// Monthly breakdown of the year.
    pub months: Vec<MonthReport>,
    /// DONE items for the year.
    pub done: Vec<String>,
    /// Pending TODOs for the year.
    pub todos: Vec<String>,
    /// Check-ins saved during the year.
    pub check_ins: Vec<CheckIn>,
}

/// Highlight data for one day in the calendar.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CalendarDay {
    /// Calendar date in `YYYY-MM-DD` form.
    pub date: String,
    /// Wall-clock Time spent on the day.
    pub total_time_spent_seconds: u64,
    /// Whether any work was recorded for the day.
    pub has_work: bool,
    /// Whether the day is today.
    pub is_current_day: bool,
}

/// Calendar data for one year.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CalendarReport {
    /// Calendar year.
    pub year: i32,
    /// Wall-clock Time spent across the year.
    pub total_time_spent_seconds: u64,
    /// Per-day highlight data for the year.
    pub days: Vec<CalendarDay>,
    /// Per-month totals for the year.
    pub months: Vec<MonthReport>,
}
