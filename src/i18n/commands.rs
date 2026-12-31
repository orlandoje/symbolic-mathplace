//! The ids of the commands; their names live in each language's catalog.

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
    NthRoot,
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
    Vector,
    AbsoluteValue,
    DotProduct,
    CrossProduct,
    SymbolPanel,
    /// A symbol of the table without a command of its own above.
    Symbol(char),
}
