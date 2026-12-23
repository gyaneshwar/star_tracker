//! TODO feature: add, dedupe, reorder, delete, and DONE.

use super::{Error, Todo, TodoList, Tracker};

impl Tracker {
    /// Lists pending TODOs and DONE items in display order, with live timing at `now`.
    ///
    /// # Errors
    /// Returns an error if the TODOs cannot be read.
    ///
    /// # Panics
    /// Panics until the feature is implemented.
    pub fn todo_list(&self, _now: &str) -> Result<TodoList, Error> {
        todo!("TODO lifecycle is implemented in ticket 07")
    }

    /// Adds a TODO unless an existing one matches by 85% similarity.
    ///
    /// Returns `None` when the TODO is ignored as a duplicate.
    ///
    /// # Errors
    /// Returns an error if the text is blank or the TODO cannot be saved.
    ///
    /// # Panics
    /// Panics until the feature is implemented.
    pub fn add_todo(&mut self, _text: &str, _now: &str) -> Result<Option<Todo>, Error> {
        todo!("TODO lifecycle is implemented in ticket 07")
    }

    /// Moves a TODO to `new_position` in the pending list.
    ///
    /// # Errors
    /// Returns an error if the TODO is missing or the position is out of range.
    ///
    /// # Panics
    /// Panics until the feature is implemented.
    pub fn reorder_todo(&mut self, _todo_id: i64, _new_position: i64) -> Result<(), Error> {
        todo!("TODO lifecycle is implemented in ticket 07")
    }

    /// Deletes a TODO and its timing history.
    ///
    /// # Errors
    /// Returns an error if the TODO is missing or cannot be deleted.
    ///
    /// # Panics
    /// Panics until the feature is implemented.
    pub fn delete_todo(&mut self, _todo_id: i64) -> Result<(), Error> {
        todo!("TODO lifecycle is implemented in ticket 07")
    }

    /// Checks a TODO, moving it into DONE.
    ///
    /// # Errors
    /// Returns an error if the TODO is missing or cannot be updated.
    ///
    /// # Panics
    /// Panics until the feature is implemented.
    pub fn complete_todo(&mut self, _todo_id: i64, _now: &str) -> Result<Todo, Error> {
        todo!("TODO lifecycle is implemented in ticket 07")
    }
}
