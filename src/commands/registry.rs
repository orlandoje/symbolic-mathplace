//! The list of commands, in palette order.

use super::{Action, Command, Group};
use crate::editor::Relative;
use crate::i18n::CommandId;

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

pub static COMMANDS: [Command; 30] = [
    command(
        CommandId::Evaluate,
        Some(Group::Edit),
        "Enter",
        Action::Evaluate,
    ),
    command(CommandId::Undo, Some(Group::Edit), "Ctrl+Z", Action::Undo),
    command(CommandId::Redo, Some(Group::Edit), "Ctrl+Y", Action::Redo),
    command(CommandId::SelectAll, None, "Ctrl+A", Action::SelectAll),
    command(CommandId::Clear, None, "", Action::Clear),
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
    command(
        CommandId::Pi,
        Some(Group::Symbols),
        "pi",
        Action::Type("pi"),
    ),
    command(
        CommandId::Infinity,
        Some(Group::Symbols),
        "inf",
        Action::Type("inf"),
    ),
    command(
        CommandId::DotProduct,
        Some(Group::Symbols),
        "dot",
        Action::Type("dot"),
    ),
    command(
        CommandId::CrossProduct,
        Some(Group::Symbols),
        "cross",
        Action::Type("cross"),
    ),
];
