use super::*;
use crate::editor::Editor;
use crate::i18n::CommandId;
use crate::layout::Engine;
use crate::model::{Node, Row};

fn names(query: &str) -> Vec<String> {
    matching(query).into_iter().map(|c| c.name()).collect()
}

fn typed_into(palette: &mut Palette, text: &str) {
    for c in text.chars() {
        palette.key(&c.to_string(), Some(&c.to_string()));
    }
}

/// The command that makes a node; a new `Node` variant does not compile until it
/// is listed here, which is the reminder to give it a command and a button.
fn made_by(node: &Node) -> Option<CommandId> {
    match node {
        Node::Sym(_) => None,
        Node::Frac { .. } => Some(CommandId::Fraction),
        Node::Sup { .. } => Some(CommandId::Power),
        Node::Sub { .. } => Some(CommandId::Index),
        Node::Sqrt { .. } => Some(CommandId::SquareRoot),
        Node::Root { .. } => Some(CommandId::NthRoot),
        // Brackets are typed, `(` `[` `{`; no command yet.
        Node::Fence { .. } => None,
        Node::Integral { .. } => Some(CommandId::Integral),
        Node::BigOp { op: '∑', .. } => Some(CommandId::Summation),
        Node::BigOp { .. } => Some(CommandId::Product),
        Node::Limit { .. } => Some(CommandId::Limit),
        Node::Matrix { .. } => Some(CommandId::Matrix),
        Node::Vector { .. } => Some(CommandId::Vector),
    }
}

mod actions;
mod menu;
mod palette;
mod picker;
mod previews;
mod search;
mod symbols;
mod toolbar;
