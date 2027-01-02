//! The list of commands, in palette order.

use std::sync::LazyLock;

use super::{Action, Command, Group, Panel};
use crate::editor::Relative;
use crate::i18n::CommandId;
use crate::symbols::SYMBOLS;
use crate::variables::VariableAction;

const fn command(
    id: CommandId,
    toolbar: Option<Group>,
    hint: &'static str,
    action: Action,
) -> Command {
    Command {
        id,
        toolbar,
        hint,
        action,
    }
}

/// The operations, then a command for each symbol that has none among them.
pub static COMMANDS: LazyLock<Vec<Command>> = LazyLock::new(|| {
    let mut commands = Vec::from(OPERATIONS);
    for symbol in &SYMBOLS {
        if commands
            .iter()
            .all(|c| c.symbol().is_none_or(|s| s.ch != symbol.ch))
        {
            let id = CommandId::Symbol(symbol.ch);
            commands.push(command(id, None, symbol.word, Action::Type(symbol.text)));
        }
    }
    commands
});

const OPERATIONS: [Command; 40] = [
    command(
        CommandId::Evaluate,
        Some(Group::Edit),
        "Enter",
        Action::Evaluate,
    ),
    command(CommandId::Stop, None, "Esc", Action::Stop),
    command(CommandId::Undo, Some(Group::Edit), "Ctrl+Z", Action::Undo),
    command(CommandId::Redo, Some(Group::Edit), "Ctrl+Y", Action::Redo),
    command(CommandId::SelectAll, None, "Ctrl+A", Action::SelectAll),
    command(CommandId::Clear, None, "", Action::Clear),
    command(CommandId::Cut, None, "Ctrl+X", Action::Cut),
    command(CommandId::Copy, None, "Ctrl+C", Action::Copy),
    command(CommandId::Paste, None, "Ctrl+V", Action::Paste),
    command(CommandId::ToggleToolbars, None, "", Action::ToggleToolbars),
    command(
        CommandId::Fraction,
        Some(Group::Templates),
        "/",
        Action::Type("/"),
    ),
    command(
        CommandId::Power,
        Some(Group::Templates),
        "^",
        Action::Type("^"),
    ),
    command(
        CommandId::Index,
        Some(Group::Templates),
        "_",
        Action::Type("_"),
    ),
    command(
        CommandId::SquareRoot,
        Some(Group::Templates),
        "sqrt",
        Action::Type("sqrt"),
    ),
    command(
        CommandId::NthRoot,
        Some(Group::Templates),
        "root",
        Action::Type("root"),
    ),
    command(
        CommandId::Integral,
        Some(Group::Templates),
        "int",
        Action::Type("int"),
    ),
    command(
        CommandId::Summation,
        Some(Group::Templates),
        "sum",
        Action::Type("sum"),
    ),
    command(
        CommandId::Product,
        Some(Group::Templates),
        "prod",
        Action::Type("prod"),
    ),
    command(
        CommandId::Limit,
        Some(Group::Templates),
        "lim",
        Action::Type("lim"),
    ),
    command(
        CommandId::Matrix,
        Some(Group::Templates),
        "mat",
        Action::Type("mat"),
    ),
    command(
        CommandId::Vector,
        Some(Group::Templates),
        "vec",
        Action::Type("vec"),
    ),
    command(
        CommandId::AbsoluteValue,
        Some(Group::Templates),
        "|",
        Action::Type("|"),
    ),
    command(
        CommandId::AddRow,
        None,
        "Alt+↓",
        Action::Matrix(Relative::RowBelow),
    ),
    command(
        CommandId::AddColumn,
        None,
        "Alt+→",
        Action::Matrix(Relative::ColumnRight),
    ),
    command(
        CommandId::RemoveRow,
        None,
        "",
        Action::Matrix(Relative::RemoveRow),
    ),
    command(
        CommandId::RemoveColumn,
        None,
        "",
        Action::Matrix(Relative::RemoveColumn),
    ),
    command(
        CommandId::RemoveRowAbove,
        None,
        "Alt+Shift+↑",
        Action::Matrix(Relative::RemoveRowAbove),
    ),
    command(
        CommandId::RemoveRowBelow,
        None,
        "Alt+Shift+↓",
        Action::Matrix(Relative::RemoveRowBelow),
    ),
    command(
        CommandId::RemoveColumnLeft,
        None,
        "Alt+Shift+←",
        Action::Matrix(Relative::RemoveColumnLeft),
    ),
    command(
        CommandId::RemoveColumnRight,
        None,
        "Alt+Shift+→",
        Action::Matrix(Relative::RemoveColumnRight),
    ),
    command(CommandId::Pi, Some(Group::Symbols), "pi", Action::Type("π")),
    command(
        CommandId::Infinity,
        Some(Group::Symbols),
        "inf",
        Action::Type("∞"),
    ),
    command(
        CommandId::DotProduct,
        Some(Group::Symbols),
        "dot",
        Action::Type("·"),
    ),
    command(
        CommandId::CrossProduct,
        Some(Group::Symbols),
        "cross",
        Action::Type("×"),
    ),
    command(
        CommandId::SymbolPanel,
        None,
        "",
        Action::TogglePanel(Panel::Symbols),
    ),
    command(
        CommandId::VariablesPanel,
        None,
        "",
        Action::TogglePanel(Panel::Variables),
    ),
    command(CommandId::DefineVariable, None, ":=", Action::Type(":=")),
    command(
        CommandId::AddVariable,
        None,
        "",
        Action::Variable(VariableAction::Add),
    ),
    command(
        CommandId::RemoveVariable,
        None,
        "",
        Action::Variable(VariableAction::Remove),
    ),
    command(
        CommandId::ToggleVariable,
        None,
        "",
        Action::Variable(VariableAction::Toggle),
    ),
];
