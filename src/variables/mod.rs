//! The user's variables: the rows of the panel, the field being edited and the panel's
//! own history. No GPUI types, so all of it is unit-tested.

use crate::editor::{Editor, Key};
use crate::i18n::Msg;
use crate::meaning::{self, Definition, whole_name};
use crate::model::{Caret, Node, Row};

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

/// The rows as they were, and where the caret was.
struct State {
    rows: Vec<Variable>,
    at: Option<(usize, Field, Caret)>,
}

/// A formula written `name := value`: a variable to add or replace.
#[derive(Debug, PartialEq)]
pub struct Assignment {
    pub name: Row,
    pub value: Row,
}

/// Reads a formula as an assignment; none if it has no `:=`. What is wrong in it is
/// reported with the slot of the formula it is about.
pub fn assignment(row: &[Node]) -> Option<Result<Assignment, meaning::Error>> {
    let at = row
        .windows(2)
        .position(|pair| pair == [Node::Sym(':'), Node::Sym('=')])?;
    let (name, value) = (row[..at].to_vec(), row[at + 2..].to_vec());
    let fail = |message| meaning::Error {
        message,
        slot: None,
    };
    if whole_name(&name).is_none() {
        return Some(Err(fail(Msg::BadName)));
    }
    if value.iter().any(meaning::is_relation) {
        return Some(Err(fail(Msg::ValueIsRelation)));
    }
    // Read on its own, so that a value that cannot be read is not stored.
    if let Err(mut error) = meaning::read(&value, &[]) {
        if let Some(first) = error.slot.as_mut().and_then(|path| path.first_mut()) {
            first.0 += at + 2;
        }
        return Some(Err(error));
    }
    Some(Ok(Assignment { name, value }))
}

#[derive(Default)]
pub struct Variables {
    rows: Vec<Variable>,
    focus: Option<Focus>,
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

    /// Gives the caret to a field, at its end.
    pub fn focus_on(&mut self, row: usize, field: Field) {
        let Some(variable) = self.rows.get(row) else {
            return;
        };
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

    pub fn unfocus(&mut self) {
        self.focus = None;
    }

    fn state(&self) -> State {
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
    }

    /// Remembers `before` if the rows have changed since.
    fn record(&mut self, before: State) {
        if before.rows != self.rows {
            self.undo.push(before);
            self.redo.clear();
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

    /// Edits the focused field; returns what `change` does, or false with no field.
    pub fn edit(&mut self, change: impl FnOnce(&mut Editor) -> bool) -> bool {
        let before = self.state();
        let Some(focus) = self.focus.as_mut() else {
            return false;
        };
        let handled = change(&mut focus.editor);
        let content = focus.editor.root.clone();
        *self.rows[focus.row].field_mut(focus.field) = content;
        self.record(before);
        handled
    }

    /// A key press in the focused field; false if it has no use for it.
    pub fn key(&mut self, key: Key) -> bool {
        match (key.control, key.name) {
            (false, "enter" | "escape") => self.unfocus(),
            (true, "z") if key.shift => self.redo(),
            (true, "z") => self.undo(),
            (true, "y") => self.redo(),
            (false, "tab") => {
                let before = self.focus.as_ref().map(|f| f.editor.caret.clone());
                let shift = key.shift;
                let handled = self.edit(|editor| editor.key(key));
                // With no empty slot to go to, Tab goes to the next field.
                if self.focus.as_ref().map(|f| f.editor.caret.clone()) == before {
                    self.next_field(!shift);
                }
                return handled;
            }
            _ => return self.edit(|editor| editor.key(key)),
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

    /// Gives the name its value, in its row if it has one, and switches it on.
    /// Returns the row.
    pub fn define(&mut self, Assignment { name, value }: Assignment) -> usize {
        let before = self.state();
        let symbol = whole_name(&name).map(|(symbol, _)| symbol);
        let found = self
            .rows
            .iter()
            .position(|v| whole_name(&v.name).map(|(s, _)| s) == symbol);
        let row = match found {
            Some(row) => {
                self.rows[row].value = value;
                self.rows[row].on = true;
                row
            }
            None => {
                self.rows.push(Variable {
                    name,
                    value,
                    on: true,
                });
                self.rows.len() - 1
            }
        };
        self.record(before);
        row
    }

    pub fn remove(&mut self, row: usize) {
        if row >= self.rows.len() {
            return;
        }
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
        let taken = self.rows[..row]
            .iter()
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

#[cfg(test)]
mod tests;
