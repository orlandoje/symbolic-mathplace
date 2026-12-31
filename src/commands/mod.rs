//! What the user can do by name: the commands, the palette that finds them, the toolbar
//! groups and the matrix size picker. No GPUI types, so all of it is unit-tested.

use crate::editor::{Editor, Relative};
use crate::i18n::{CommandId, Msg};
use crate::symbols::{SYMBOLS, Symbol};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Action {
    Evaluate,
    Undo,
    Redo,
    SelectAll,
    Clear,
    ToggleToolbars,
    /// Shows or hides the symbol panel; the view's.
    ToggleSymbols,
    /// Opens the size picker (the toolbar's Matrix button); the view's.
    PickMatrix,
    /// Reshapes the matrix the caret is in.
    Matrix(Relative),
    /// Typed into the formula as if from the keyboard, so templates expand as usual.
    Type(&'static str),
}

/// The toolbar groups, left to right.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Group {
    Edit,
    Templates,
    Symbols,
}

pub const GROUPS: [Group; 3] = [Group::Edit, Group::Templates, Group::Symbols];

pub struct Command {
    pub id: CommandId,
    /// The toolbar group with a button for it, if any.
    pub toolbar: Option<Group>,
    /// The key or word that does the same by hand.
    pub hint: &'static str,
    pub action: Action,
}

impl Command {
    pub fn name(&self) -> String {
        Msg::CmdName(self.id).text()
    }

    /// What the toolbar button does. A matrix asks for its size there, while the palette
    /// inserts the default 2 × 2, as typing `mat` does.
    pub fn button_action(&self) -> Action {
        match self.id {
            CommandId::Matrix => Action::PickMatrix,
            _ => self.action,
        }
    }

    /// The symbol it inserts, if it is one of the table's.
    pub fn symbol(&self) -> Option<&'static Symbol> {
        match self.action {
            Action::Type(text) => SYMBOLS
                .iter()
                .find(|s| s.text == text || s.word[1..] == *text),
            _ => None,
        }
    }

    pub(super) fn aliases(&self) -> String {
        Msg::CmdAliases(self.id).text()
    }
}

/// The commands with a button in `group`, in toolbar order.
pub fn toolbar(group: Group) -> impl Iterator<Item = &'static Command> {
    COMMANDS.iter().filter(move |c| c.toolbar == Some(group))
}

/// Runs an action that only changes the formula; `Evaluate` is the view's.
pub fn apply(editor: &mut Editor, action: Action) {
    match action {
        Action::Evaluate | Action::ToggleToolbars | Action::ToggleSymbols | Action::PickMatrix => {}
        Action::Matrix(change) => {
            editor.matrix_relative(change);
        }
        Action::Undo => editor.undo(),
        Action::Redo => editor.redo(),
        Action::SelectAll => editor.select_all(),
        Action::Clear => editor.clear(),
        Action::Type(text) => text.chars().for_each(|c| editor.type_char(c)),
    }
}

mod palette;
mod picker;
mod preview;
mod registry;
mod search;
#[cfg(test)]
mod tests;

pub use palette::{Outcome, Palette};
pub use picker::{MatrixPicker, PickerOutcome};
pub use preview::preview_layout;
pub use registry::COMMANDS;
pub use search::matching;
