//! What a command looks like in the palette and on its toolbar button.

use super::Command;
use crate::i18n::CommandId;
use crate::layout::{Engine, Layout};
use crate::model::{Node, Row};

impl Command {
    /// A small formula showing what the command makes; none for commands that make nothing.
    pub fn preview(&self) -> Option<Row> {
        use CommandId::*;
        let syms = |text: &str| text.chars().map(Node::Sym).collect::<Row>();
        let with = |base: &str, node: Node| {
            let mut row = syms(base);
            row.push(node);
            row
        };
        Some(match self.id {
            Evaluate | Stop | Undo | Redo | SelectAll | Clear | Cut | Copy | Paste
            | ToggleToolbars | AddRow | AddColumn | RemoveRow | RemoveColumn | RemoveRowAbove
            | RemoveRowBelow | RemoveColumnLeft | RemoveColumnRight | SymbolPanel
            | VariablesPanel | AddVariable | RemoveVariable | ToggleVariable => return None,
            Symbol(c) => vec![Node::Sym(c)],
            DefineVariable => syms("a:=2"),
            Fraction => vec![Node::Frac {
                num: syms("a"),
                den: syms("b"),
            }],
            Power => with("x", Node::Sup { exp: syms("2") }),
            Index => with("x", Node::Sub { sub: syms("n") }),
            SquareRoot => vec![Node::Sqrt { body: syms("x") }],
            NthRoot => vec![Node::Root {
                index: syms("n"),
                body: syms("x"),
            }],
            Integral => vec![Node::Integral {
                lower: syms("0"),
                upper: syms("1"),
                body: syms("x"),
            }],
            Summation | Product => vec![Node::BigOp {
                op: if self.id == Summation { '∑' } else { '∏' },
                lower: syms("k=1"),
                upper: syms("n"),
                body: syms("k"),
            }],
            Matrix => vec![Node::Matrix {
                cols: 2,
                cells: vec![syms("a"), syms("b"), syms("c"), syms("d")],
            }],
            Limit => vec![Node::Limit {
                sub: syms("x→0"),
                body: syms("x"),
            }],
            Pi => syms("π"),
            Infinity => syms("∞"),
            Vector => vec![Node::Vector { body: syms("a") }],
            AbsoluteValue => vec![Node::Fence {
                open: '|',
                body: syms("x"),
            }],
            DotProduct => syms("·"),
            CrossProduct => syms("×"),
        })
    }
}

/// A preview laid out to fit `height` pixels, at most `size` pixels for the text.
pub fn preview_layout(engine: &Engine, row: &Row, size: f32, height: f32) -> Layout {
    let mut layout = engine.layout(row, size);
    let tall = layout.ascent + layout.descent;
    if tall > height {
        layout = engine.layout(row, size * height / tall);
    }
    // A preview is read-only: an absent limit is just absent.
    layout.placeholders.clear();
    layout
}
