//! Every sentence the app shows, as a `Msg` that is turned into text per locale.
//!
//! Code builds a `Msg` and never English text. To add a language: add a `Locale`
//! variant, write its function like `en` (the compiler lists every message it
//! must cover), and call `set_locale` at startup. Typed input is not translated:
//! the words that expand to templates (`sqrt`, `sum`, ...) are part of the
//! notation, as are key names such as Ctrl+Z.

use std::fmt;
use std::sync::atomic::{AtomicU8, Ordering};

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Locale {
    #[default]
    En,
}

impl Locale {
    /// Every locale in the order of its stored number.
    const ALL: [Locale; 1] = [Locale::En];

    fn number(self) -> u8 {
        Self::ALL.iter().position(|l| *l == self).unwrap_or(0) as u8
    }
}

static LOCALE: AtomicU8 = AtomicU8::new(0);

pub fn set_locale(locale: Locale) {
    LOCALE.store(locale.number(), Ordering::Relaxed);
}

pub fn locale() -> Locale {
    Locale::ALL
        .get(usize::from(LOCALE.load(Ordering::Relaxed)))
        .copied()
        .unwrap_or_default()
}

/// The palette's commands, as the catalog knows them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum CommandId {
    Evaluate,
    Undo,
    Redo,
    SelectAll,
    Clear,
    ToggleToolbars,
    Fraction,
    Power,
    Index,
    SquareRoot,
    Integral,
    Summation,
    Product,
    Limit,
    Matrix,
    AddRow,
    AddColumn,
    RemoveRow,
    RemoveColumn,
    RemoveRowAbove,
    RemoveRowBelow,
    RemoveColumnLeft,
    RemoveColumnRight,
    Pi,
    Infinity,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Msg {
    // Window and status line.
    AppName,
    EnterEvaluates,
    Evaluating,
    StillEvaluating,
    // Command palette.
    TypeACommand,
    NoMatchingCommand,
    /// The size picker's heading, such as "3 × 4 matrix".
    MatrixSize {
        rows: usize,
        cols: usize,
    },
    /// The size picker's hint line.
    MatrixPickerHint,
    /// A toolbar button's tooltip: the command's name and its key or typed word.
    Tooltip {
        name: String,
        hint: String,
    },
    /// A command's name, and other words people may search it by (comma-separated).
    CmdName(CommandId),
    CmdAliases(CommandId),
    // Reading a formula.
    SomethingMissing,
    OnlyOneRelation,
    Unexpected(char),
    UnexpectedTemplate,
    UnexpectedInList,
    NotSupportedYet(char),
    SubscriptedVariables,
    PowerHasNoBase,
    SubscriptNotHere,
    NotANumber(String),
    CannotHaveSubscript(String),
    NeedsArgument(String),
    NothingToDifferentiate,
    OrdersDoNotMatch,
    MalformedIntegral,
    NeedsDifferential,
    /// A bound written as a variable, the separator and a value.
    BadBound(char),
    // The engine.
    CouldNotStartEngine(String),
    EngineNoOutput,
    EngineTookTooLong,
    EngineReadFailed,
    EngineNoAnswer,
    NoAnswerAfter(u64),
    UnreadableAnswer,
    /// Text that came from the engine or the system, shown as it is in every language.
    Raw(String),
}

impl Msg {
    pub fn text(&self) -> String {
        match locale() {
            Locale::En => en(self),
        }
    }
}

impl fmt::Display for Msg {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(&self.text())
    }
}

fn en(msg: &Msg) -> String {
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn messages_carry_their_details() {
        assert_eq!(Msg::Unexpected('x').text(), "Unexpected “x”");
        assert_eq!(Msg::NoAnswerAfter(30).text(), "No answer after 30 seconds");
        assert_eq!(Msg::Raw("Not activated.".into()).text(), "Not activated.");
    }

    #[test]
    fn a_tooltip_names_the_command_and_its_key() {
        let tip = |hint: &str| {
            Msg::Tooltip {
                name: "Undo".into(),
                hint: hint.into(),
            }
            .text()
        };
        assert_eq!(tip("Ctrl+Z"), "Undo  (Ctrl+Z)");
        assert_eq!(tip(""), "Undo");
    }

    #[test]
    fn display_is_the_text() {
        assert_eq!(Msg::AppName.to_string(), "Mathplace");
    }

    #[test]
    fn the_locale_round_trips() {
        set_locale(Locale::En);
        assert_eq!(locale(), Locale::En);
        assert_eq!(Locale::default(), Locale::En);
    }
}
