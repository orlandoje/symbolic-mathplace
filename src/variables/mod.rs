//! The user's variables: the rows of the panel and the field being edited. No GPUI
//! types, so all of it is unit-tested.

use crate::editor::{Editor, Key};
use crate::i18n::Msg;
use crate::meaning::{self, Definition, whole_name};
use crate::model::{Node, Row};

#[derive(Clone, Debug, PartialEq)]
pub struct Variable {
    pub name: Row,
    pub value: Row,
    pub on: bool,
}

impl Variable {
    pub fn field(&self, field: Field) -> &Row {
        match field {
            Field::Name => &self.name,
            Field::Value => &self.value,
        }
    }

    fn field_mut(&mut self, field: Field) -> &mut Row {
        match field {
            Field::Name => &mut self.name,
            Field::Value => &mut self.value,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Field {
    Name,
    Value,
}

/// What a command does to the list. Removing and switching act on the row being edited.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum VariableAction {
    Add,
    Remove,
    Toggle,
}

/// The field that has the caret.
pub struct Focus {
    pub row: usize,
    pub field: Field,
    /// Holds the field's content; its own history is not used.
    pub editor: Editor,
}

#[derive(Default)]
pub struct Variables {
    rows: Vec<Variable>,
    focus: Option<Focus>,
    /// Whether the panel is the area being worked in, which undo and redo act on. It
    /// stays so when its last action leaves no field with the caret.
    active: bool,
    undo: Vec<State>,
    redo: Vec<State>,
}

impl Variables {
    pub fn rows(&self) -> &[Variable] {
        &self.rows
    }

    pub fn focus(&self) -> Option<&Focus> {
        self.focus.as_ref()
    }

    pub fn is_active(&self) -> bool {
        self.active
    }

    /// Gives the caret to a field, at its end.
    pub fn focus_on(&mut self, row: usize, field: Field) {
        let Some(variable) = self.rows.get(row) else {
            return;
        };
        self.active = true;
        if self
            .focus
            .as_ref()
            .is_some_and(|f| f.row == row && f.field == field)
        {
            return;
        }
        let editor = Editor::of(variable.field(field).clone());
        self.focus = Some(Focus { row, field, editor });
    }

    /// Leaves the panel for the formula.
    pub fn unfocus(&mut self) {
        self.focus = None;
        self.active = false;
    }

    /// Edits the focused field; returns what `change` does, or false with no field.
    pub fn edit(&mut self, change: impl FnOnce(&mut Editor) -> bool) -> bool {
        let before = self.state();
        let Some(focus) = self.focus.as_mut() else {
            return false;
        };
        let saved = focus.editor.saved();
        let handled = change(&mut focus.editor);
        let (row, field) = (focus.row, focus.field);
        let content = focus.editor.root.clone();
        // What the editor saved along the way, such as a word before it expanded, can
        // be gone back to here too.
        let between: Vec<_> = focus.editor.saved_after(saved + 1).to_vec();
        let mut before = before;
        for (root, caret) in between {
            let mut rows = before.rows.clone();
            *rows[row].field_mut(field) = root;
            let next = State {
                rows,
                at: Some((row, field, caret)),
            };
            if next.rows != before.rows {
                self.push(std::mem::replace(&mut before, next));
            }
        }
        *self.rows[row].field_mut(field) = content;
        self.record(before);
        handled
    }

    /// A key press while the panel is active; false if it is not the panel's.
    pub fn key(&mut self, key: &Key) -> bool {
        match (key.control, key.name) {
            (false, "enter" | "escape") if self.focus.is_some() => self.unfocus(),
            (true, "z") if key.shift => self.redo(),
            (true, "z") => self.undo(),
            (true, "y") => self.redo(),
            (false, "tab") => {
                let before = self.focus.as_ref().map(|f| f.editor.caret.clone());
                let shift = key.shift;
                let handled = self.edit(|editor| editor.key(key.clone()));
                // With no empty slot to go to, Tab goes to the next field.
                if self.focus.as_ref().map(|f| f.editor.caret.clone()) == before {
                    self.next_field(!shift);
                }
                return handled;
            }
            _ if self.focus.is_some() => return self.edit(|editor| editor.key(key.clone())),
            // With no field to type in, the key is the formula's.
            _ => {
                self.unfocus();
                return false;
            }
        }
        true
    }

    fn next_field(&mut self, forward: bool) {
        let Some(focus) = &self.focus else {
            return;
        };
        let at = 2 * focus.row + usize::from(focus.field == Field::Value);
        let next = if forward {
            Some(at + 1).filter(|n| *n < 2 * self.rows.len())
        } else {
            at.checked_sub(1)
        };
        if let Some(next) = next {
            let field = if next % 2 == 0 {
                Field::Name
            } else {
                Field::Value
            };
            self.focus_on(next / 2, field);
        }
    }

    /// Adds an empty row and puts the caret in its name.
    pub fn add(&mut self) {
        let before = self.state();
        self.rows.push(Variable {
            name: Row::new(),
            value: Row::new(),
            on: true,
        });
        self.record(before);
        self.focus_on(self.rows.len() - 1, Field::Name);
    }

    pub fn remove(&mut self, row: usize) {
        if row >= self.rows.len() {
            return;
        }
        self.active = true;
        let before = self.state();
        self.rows.remove(row);
        match self.focus.as_mut() {
            Some(focus) if focus.row == row => self.focus = None,
            Some(focus) if focus.row > row => focus.row -= 1,
            _ => {}
        }
        self.record(before);
    }

    pub fn toggle(&mut self, row: usize) {
        if row >= self.rows.len() {
            return;
        }
        self.active = true;
        let before = self.state();
        self.rows[row].on = !self.rows[row].on;
        self.record(before);
    }

    pub fn run(&mut self, action: VariableAction) {
        let row = self.focus.as_ref().map(|f| f.row);
        match (action, row) {
            (VariableAction::Add, _) => self.add(),
            (VariableAction::Remove, Some(row)) => self.remove(row),
            (VariableAction::Toggle, Some(row)) => self.toggle(row),
            (_, None) => {}
        }
    }

    /// The variables a formula is read with: switched on and named, the first of a name.
    pub fn definitions(&self) -> Vec<Definition<'_>> {
        let mut definitions: Vec<Definition> = Vec::new();
        for variable in self.rows.iter().filter(|v| v.on) {
            if let Some((symbol, label)) = whole_name(&variable.name)
                && definitions.iter().all(|d| d.symbol != symbol)
            {
                definitions.push(Definition {
                    symbol,
                    label,
                    value: &variable.value,
                });
            }
        }
        definitions
    }

    /// What is wrong with a row, in words.
    pub fn error(&self, row: usize) -> Option<Msg> {
        let variable = self.rows.get(row)?;
        if variable.name.is_empty() {
            return None;
        }
        let Some((symbol, label)) = whole_name(&variable.name) else {
            return Some(Msg::BadName);
        };
        // Only a row that is used takes its name.
        let taken = self.rows[..row]
            .iter()
            .filter(|v| v.on)
            .any(|v| whole_name(&v.name).is_some_and(|(s, _)| s == symbol));
        if taken {
            return Some(Msg::DuplicateName(label));
        }
        if !variable.on || variable.value.is_empty() {
            return None;
        }
        // Reading the name on its own reads its value.
        let name: Vec<Node> = variable.name.clone();
        meaning::read(&name, &self.definitions())
            .err()
            .map(|error| error.message)
    }
}

mod assignment;
mod history;
#[cfg(test)]
mod tests;

pub use assignment::{Assignment, assignment};
use history::State;
