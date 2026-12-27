//! Tauri commands: thin one-to-one pass-throughs to [`domain::Tracker`].
//!
//! This is the only module that references Tauri; all behaviour lives in
//! [`domain`].

#![allow(
    clippy::needless_pass_by_value,
    reason = "Tauri command arguments are deserialized as owned values"
)]

use std::sync::Mutex;

use serde_json::Value;
use tauri::State;
use tauri::ipc::InvokeError;

use crate::domain::{
    CalendarReport, CheckIn, Configuration, CountdownState, DayReport, Error, InProgressTiming,
    LogOffLists, MonthReport, Session, Todo, TodoList, Tracker, WeekReport, YearReport,
};

impl From<Error> for InvokeError {
    fn from(error: Error) -> Self {
        log::error!("command failed: {error}");
        Self(Value::String(error.to_string()))
    }
}

type TrackerState<'a> = State<'a, Mutex<Tracker>>;

fn lock_tracker<'a>(
    state: &'a TrackerState<'_>,
) -> Result<std::sync::MutexGuard<'a, Tracker>, Error> {
    state.lock().map_err(|error| {
        log::error!("tracker state lock was poisoned: {error}");
        Error::InvalidState("tracker state lock was poisoned".to_owned())
    })
}

/// Loads the persisted configuration.
#[tauri::command]
pub fn configuration(state: TrackerState<'_>) -> Result<Configuration, Error> {
    lock_tracker(&state)?.configuration()
}

/// Persists the configuration.
#[tauri::command]
pub fn update_configuration(
    state: TrackerState<'_>,
    configuration: Configuration,
) -> Result<Configuration, Error> {
    lock_tracker(&state)?.update_configuration(configuration)
}

/// Returns the countdown state at `now`.
#[tauri::command]
pub fn countdown(state: TrackerState<'_>, now: String) -> Result<CountdownState, Error> {
    lock_tracker(&state)?.countdown(&now)
}

/// Pauses the countdown at `now`.
#[tauri::command]
pub fn pause_countdown(state: TrackerState<'_>, now: String) -> Result<CountdownState, Error> {
    lock_tracker(&state)?.pause_countdown(&now)
}

/// Resumes the countdown at `now`.
#[tauri::command]
pub fn resume_countdown(state: TrackerState<'_>, now: String) -> Result<CountdownState, Error> {
    lock_tracker(&state)?.resume_countdown(&now)
}

/// Lists pending TODOs and DONE items at `now`.
#[tauri::command]
pub fn todo_list(state: TrackerState<'_>, now: String) -> Result<TodoList, Error> {
    lock_tracker(&state)?.todo_list(&now)
}

/// Adds a TODO unless it duplicates an existing one.
#[tauri::command]
pub fn add_todo(
    state: TrackerState<'_>,
    text: String,
    now: String,
) -> Result<Option<Todo>, Error> {
    lock_tracker(&state)?.add_todo(&text, &now)
}

/// Moves a TODO to a new position.
#[tauri::command]
pub fn reorder_todo(
    state: TrackerState<'_>,
    todo_id: i64,
    new_position: i64,
) -> Result<(), Error> {
    lock_tracker(&state)?.reorder_todo(todo_id, new_position)
}

/// Deletes a TODO.
#[tauri::command]
pub fn delete_todo(state: TrackerState<'_>, todo_id: i64) -> Result<(), Error> {
    lock_tracker(&state)?.delete_todo(todo_id)
}

/// Checks a TODO, moving it into DONE.
#[tauri::command]
pub fn complete_todo(
    state: TrackerState<'_>,
    todo_id: i64,
    now: String,
) -> Result<Todo, Error> {
    lock_tracker(&state)?.complete_todo(todo_id, &now)
}

/// Starts the In-progress timer for a TODO at `now`.
#[tauri::command]
pub fn start_in_progress(
    state: TrackerState<'_>,
    todo_id: i64,
    now: String,
) -> Result<InProgressTiming, Error> {
    lock_tracker(&state)?.start_in_progress(todo_id, &now)
}

/// Stops the In-progress timer for a TODO, optionally recording a pause reason.
#[tauri::command]
pub fn pause_in_progress(
    state: TrackerState<'_>,
    todo_id: i64,
    pause_reason: Option<String>,
    now: String,
) -> Result<InProgressTiming, Error> {
    lock_tracker(&state)?.pause_in_progress(todo_id, pause_reason.as_deref(), &now)
}

/// Returns the timing and history for one TODO at `now`.
#[tauri::command]
pub fn in_progress_timing(
    state: TrackerState<'_>,
    todo_id: i64,
    now: String,
) -> Result<InProgressTiming, Error> {
    lock_tracker(&state)?.in_progress_timing(todo_id, &now)
}

/// Parses and saves a STAR-format Check-in at `now`.
#[tauri::command]
pub fn save_check_in(
    state: TrackerState<'_>,
    note: String,
    now: String,
) -> Result<CheckIn, Error> {
    lock_tracker(&state)?.save_check_in(&note, &now)
}

/// Dismisses a Check-in prompt without recording it.
#[tauri::command]
pub fn skip_check_in(state: TrackerState<'_>) -> Result<(), Error> {
    lock_tracker(&state)?.skip_check_in()
}

/// Begins a Session at `now`.
#[tauri::command]
pub fn login(state: TrackerState<'_>, now: String) -> Result<Session, Error> {
    lock_tracker(&state)?.login(&now)
}

/// Returns the DONE and TODO lists for the Log off panel.
#[tauri::command]
pub fn log_off_preview(state: TrackerState<'_>) -> Result<LogOffLists, Error> {
    lock_tracker(&state)?.log_off_preview()
}

/// Saves the reviewed lists and ends the Session at `now`.
#[tauri::command]
pub fn log_off(
    state: TrackerState<'_>,
    lists: LogOffLists,
    now: String,
) -> Result<Session, Error> {
    lock_tracker(&state)?.log_off(lists, &now)
}

/// Returns the open Session, if any, with Time spent evaluated at `now`.
#[tauri::command]
pub fn current_session(state: TrackerState<'_>, now: String) -> Result<Option<Session>, Error> {
    lock_tracker(&state)?.current_session(&now)
}

/// Builds the calendar for `year`, marking the date of `now` as the current day.
#[tauri::command]
pub fn calendar_report(
    state: TrackerState<'_>,
    year: i32,
    now: String,
) -> Result<CalendarReport, Error> {
    lock_tracker(&state)?.calendar_report(year, &now)
}

/// Builds the report for `date`, with Time spent evaluated at `now`.
#[tauri::command]
pub fn day_report(
    state: TrackerState<'_>,
    date: String,
    now: String,
) -> Result<DayReport, Error> {
    lock_tracker(&state)?.day_report(&date, &now)
}

/// Builds the week report containing `date`, with Time spent evaluated at `now`.
#[tauri::command]
pub fn week_report(
    state: TrackerState<'_>,
    date: String,
    now: String,
) -> Result<WeekReport, Error> {
    lock_tracker(&state)?.week_report(&date, &now)
}

/// Builds the report for `month` of `year`, with Time spent evaluated at `now`.
#[tauri::command]
pub fn month_report(
    state: TrackerState<'_>,
    year: i32,
    month: u8,
    now: String,
) -> Result<MonthReport, Error> {
    lock_tracker(&state)?.month_report(year, month, &now)
}

/// Builds the report for `year`, with Time spent evaluated at `now`.
#[tauri::command]
pub fn year_report(
    state: TrackerState<'_>,
    year: i32,
    now: String,
) -> Result<YearReport, Error> {
    lock_tracker(&state)?.year_report(year, &now)
}
