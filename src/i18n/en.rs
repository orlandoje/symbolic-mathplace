//! English: every message, and the names and aliases of the commands.

use super::{CommandId, Msg};

pub(super) fn en(msg: &Msg) -> String {
    use Msg::*;
    match msg {
        AppName => "Mathplace".into(),
        EnterEvaluates => "Enter evaluates".into(),
        Evaluating => "Evaluating…".into(),
        StillEvaluating => "Still evaluating the previous formula".into(),
        TypeACommand => "Type a command…".into(),
        NoMatchingCommand => "No matching command".into(),
        MatrixSize { rows, cols } => format!("{rows} × {cols} matrix"),
        MatrixPickerHint => "Click or press Enter to insert · arrows resize · Esc cancels".into(),
        Tooltip { name, hint } if hint.is_empty() => name.clone(),
        Tooltip { name, hint } => format!("{name}  ({hint})"),
        CmdName(id) => command_name(*id).into(),
        CmdAliases(id) => command_aliases(*id).into(),
        SomethingMissing => "Something is missing".into(),
        OnlyOneRelation => "Only one =, < or > is supported".into(),
        Unexpected(c) => format!("Unexpected “{c}”"),
        UnexpectedTemplate => "Unexpected template".into(),
        UnexpectedInList => "Unexpected symbol in a list".into(),
        NotSupportedYet(c) => format!("“{c}” is not supported yet"),
        SubscriptedVariables => "Subscripted variables are not supported yet".into(),
        PowerHasNoBase => "A power has no base".into(),
        SubscriptNotHere => "A subscript is not supported here".into(),
        NotANumber(text) => format!("“{text}” is not a number"),
        CannotHaveSubscript(name) => format!("{name} cannot have a subscript"),
        NeedsArgument(name) => format!("{name} needs an argument"),
        NothingToDifferentiate => "The derivative has nothing to differentiate".into(),
        OrdersDoNotMatch => "The orders of the derivative do not match".into(),
        MalformedIntegral => "Malformed integral".into(),
        NeedsDifferential => "The integral needs its differential, such as dx".into(),
        BadBound(separator) => {
            format!("Write this as a variable, “{separator}” and a value, such as k{separator}1")
        }
        CouldNotStartEngine(error) => format!("Could not start wolframscript: {error}"),
        EngineNoOutput => "No output from wolframscript".into(),
        EngineTookTooLong => "Wolfram Engine took too long".into(),
        EngineReadFailed => "Reading wolframscript failed".into(),
        EngineNoAnswer => "Wolfram Engine gave no answer".into(),
        NoAnswerAfter(seconds) => format!("No answer after {seconds} seconds"),
        UnreadableAnswer => "Unreadable answer".into(),
        Raw(text) => text.clone(),
    }
}

/// Commands are named as a mathematician would; the everyday and typed words are aliases.
fn command_name(id: CommandId) -> &'static str {
    use CommandId::*;
    match id {
        Evaluate => "Evaluate",
        Undo => "Undo",
        Redo => "Redo",
        SelectAll => "Select all",
        Clear => "Clear formula",
        ToggleToolbars => "Toggle toolbars",
        Fraction => "Fraction",
        Power => "Power",
        Index => "Index",
        SquareRoot => "Square root",
        NthRoot => "n-th root",
        Integral => "Integral",
        Summation => "Summation",
        Product => "Product",
        Limit => "Limit",
        Matrix => "Matrix",
        AddRow => "Add row",
        AddColumn => "Add column",
        RemoveRow => "Remove row",
        RemoveColumn => "Remove column",
        RemoveRowAbove => "Remove row above",
        RemoveRowBelow => "Remove row below",
        RemoveColumnLeft => "Remove column left",
        RemoveColumnRight => "Remove column right",
        Pi => "Pi",
        Infinity => "Infinity",
    }
}

fn command_aliases(id: CommandId) -> &'static str {
    use CommandId::*;
    match id {
        Evaluate => "calculate, compute, solve, simplify, run, equals",
        Undo => "back, revert",
        Redo => "again, forward",
        SelectAll => "everything",
        Clear => "reset, empty, delete all, new",
        ToggleToolbars => "show toolbar, hide toolbar, ribbon, buttons",
        Fraction => "quotient, division, divide, ratio, over",
        Power => "superscript, exponent, raise, exponentiation",
        Index => "subscript, sub, indexed",
        SquareRoot => "radical, root, sqrt",
        NthRoot => "nth root, cube root, degree, index",
        Integral => "integrate, antiderivative, area, int",
        Summation => "sum, sigma, series, total",
        Product => "multiply, factors, prod",
        Limit => "approaches, tends to, lim",
        Matrix => "grid, table, array, vector, determinant, rows and columns, mat",
        AddRow => "insert row, new row, row below, row above",
        AddColumn => "insert column, new column, column right, column left",
        RemoveRow => "delete row, drop row",
        RemoveColumn => "delete column, drop column",
        RemoveRowAbove => "delete row above, drop row above",
        RemoveRowBelow => "delete row below, drop row below",
        RemoveColumnLeft => "delete column left, drop column left",
        RemoveColumnRight => "delete column right, drop column right",
        Pi => "circle constant",
        Infinity => "unbounded, endless, inf",
    }
}
