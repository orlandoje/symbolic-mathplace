//! The right-click menu: which commands it lists and which can be used now.

use super::{COMMANDS, Command};
use crate::editor::Editor;
use crate::i18n::CommandId;

const ENTRIES: [CommandId; 4] = [
    CommandId::Cut,
    CommandId::Copy,
    CommandId::Paste,
    CommandId::SelectAll,
];

/// The menu's commands for what is in `editor`, each with whether it can be used;
/// `clipboard` says whether there is text to paste.
pub fn context_menu(editor: &Editor, clipboard: bool) -> Vec<(&'static Command, bool)> {
    ENTRIES
        .into_iter()
        .filter_map(|id| COMMANDS.iter().find(|c| c.id == id))
        .map(|command| {
            let enabled = match command.id {
                CommandId::Cut | CommandId::Copy => editor.selection().is_some(),
                CommandId::Paste => clipboard,
                _ => !editor.root.is_empty(),
            };
            (command, enabled)
        })
        .collect()
}
