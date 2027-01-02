//! The sentences the app can say, as data.

use std::fmt;

use super::{CommandId, Locale, locale};

#[derive(Clone, Debug, PartialEq)]
pub enum Msg {
    // Window and status line.
    AppName,
    EnterEvaluates,
    Evaluating,
    StillEvaluating,
    PasteTooBig,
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
    /// A side panel's name, on its tab and over its body.
    PanelName(crate::commands::Panel),
    /// The heading over a group in the symbol panel.
    SymbolHeading(crate::symbols::SymbolGroup),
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
    SubscriptContents,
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
    VectorNeedsName,
    // Variables.
    /// A variable whose value leads back to itself.
    CircularDefinition(String),
    NoValue(String),
    ValueIsRelation,
    /// What is wrong in the value of the variable `name`.
    InVariable {
        name: String,
        error: Box<Msg>,
    },
    BadName,
    DuplicateName(String),
    ExpressionTooLarge,
    /// Names kept as symbols because an operator is about them.
    AlsoVariables(String),
    // Vector operations, refused by the engine.
    VectorsSideBySide,
    NeedsVectors,
    CrossNeedsThree,
    VectorSizes,
    ProductSizes,
    NumberAndVector,
    VectorPower,
    DivideByVector,
    NotSupportedForVectors,
    // The engine.
    CouldNotStartEngine(String),
    EngineNoOutput,
    EngineReadFailed,
    EngineNoAnswer,
    /// The evaluation was ended by the user.
    Stopped,
    UnreadableAnswer,
    /// Text that came from the engine or the system, shown as it is in every language.
    Raw(String),
}

impl Msg {
    pub fn text(&self) -> String {
        match locale() {
            Locale::En => super::en::en(self),
        }
    }
}

impl fmt::Display for Msg {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(&self.text())
    }
}
