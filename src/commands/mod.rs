//! What the user can do by name: the commands, the palette that finds them, the toolbar
//! groups and the matrix size picker. No GPUI types, so all of it is unit-tested.

use crate::editor::{Editor, Relative};
use crate::i18n::{CommandId, Msg};
use crate::symbols::{SYMBOLS, Symbol, SymbolGroup};
use crate::variables::VariableAction;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Action {
    Evaluate,
    /// Ends the evaluation under way; the view's.
    Stop,
    Undo,
    Redo,
    SelectAll,
    Clear,
    /// The clipboard is the view's.
    Cut,
    Copy,
    Paste,
    ToggleToolbars,
    /// Opens or closes a side panel; the view's.
    TogglePanel(Panel),
    /// Changes the list of variables; the view's.
    Variable(VariableAction),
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

    /// The command its toolbar button is for: Stop takes Evaluate's place while the engine
    /// runs.
    pub fn in_toolbar(&'static self, evaluating: bool) -> &'static Command {
        match self.id {
            CommandId::Evaluate if evaluating => COMMANDS
                .iter()
                .find(|c| c.id == CommandId::Stop)
                .unwrap_or(self),
            _ => self,
        }
    }

    /// The symbol it inserts, if it is one of the table's.
    pub fn symbol(&self) -> Option<&'static Symbol> {
        match self.action {
            Action::Type(text) => SYMBOLS.iter().find(|s| s.text == text),
            _ => None,
        }
    }

    /// Whether the palette ranks it as a symbol; `·` and `×` are operations.
    pub(super) fn ranks_as_symbol(&self) -> bool {
        matches!(
            self.id,
            CommandId::Symbol(_) | CommandId::Pi | CommandId::Infinity
        )
    }

    pub(super) fn aliases(&self) -> String {
        Msg::CmdAliases(self.id).text()
    }
}

/// The commands with a button in `group`, in toolbar order.
pub fn toolbar(group: Group) -> impl Iterator<Item = &'static Command> {
    COMMANDS.iter().filter(move |c| c.toolbar == Some(group))
}

/// The commands of the symbol panel's `group`, in the table's order.
pub fn symbol_panel(group: SymbolGroup) -> impl Iterator<Item = &'static Command> {
    SYMBOLS
        .iter()
        .filter(move |s| s.group == group)
        .filter_map(|s| {
            COMMANDS
                .iter()
                .find(|c| c.symbol().is_some_and(|own| own.ch == s.ch))
        })
}

/// Runs an action that only changes the formula; `Evaluate` is the view's.
pub fn apply(editor: &mut Editor, action: Action) {
    match action {
        Action::Evaluate
        | Action::Stop
        | Action::Cut
        | Action::Copy
        | Action::Paste
        | Action::ToggleToolbars
        | Action::TogglePanel(_)
        | Action::Variable(_)
        | Action::PickMatrix => {}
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

mod menu;
mod palette;
mod panel;
mod picker;
mod preview;
mod registry;
mod search;
#[cfg(test)]
mod tests;

pub use menu::context_menu;
pub use palette::{Outcome, Palette};
pub use panel::{PANELS, Panel};
pub use picker::{MatrixPicker, PickerOutcome};
pub use preview::preview_layout;
pub use registry::COMMANDS;
pub use search::matching;
