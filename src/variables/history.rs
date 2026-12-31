//! The panel's own undo and redo, over all its rows.

use super::{Field, Variable, Variables};
use crate::model::Caret;

/// The rows as they were, and where the caret was.
pub(super) struct State {
    pub rows: Vec<Variable>,
    pub at: Option<(usize, Field, Caret)>,
}

impl Variables {
    pub(super) fn state(&self) -> State {
        State {
            rows: self.rows.clone(),
            at: self
                .focus
                .as_ref()
                .map(|f| (f.row, f.field, f.editor.caret.clone())),
        }
    }

    fn restore(&mut self, state: State) {
        self.rows = state.rows;
        self.focus = None;
        if let Some((row, field, caret)) = state.at {
            self.focus_on(row, field);
            if let Some(focus) = self.focus.as_mut() {
                focus.editor.click(caret);
            }
        }
        self.active = true;
    }

    pub(super) fn push(&mut self, state: State) {
        self.undo.push(state);
        self.redo.clear();
    }

    /// Remembers `before` if the rows have changed since.
    pub(super) fn record(&mut self, before: State) {
        if before.rows != self.rows {
            self.push(before);
        }
    }

    pub fn undo(&mut self) {
        if let Some(state) = self.undo.pop() {
            self.redo.push(self.state());
            self.restore(state);
        }
    }

    pub fn redo(&mut self) {
        if let Some(state) = self.redo.pop() {
            self.undo.push(self.state());
            self.restore(state);
        }
    }
}
