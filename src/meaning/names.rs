//! Variable names: a letter, with or without a subscript such as `x_a,1`.

use super::*;
use crate::symbols::is_variable;

/// The engine symbol of the name starting at `at`, and how many nodes it takes; none
/// if no name starts there. Plain `e` and `i` are constants, not names.
pub(crate) fn name_at(row: &[Node], at: usize) -> Option<(String, usize)> {
    let &Node::Sym(letter) = row.get(at)? else {
        return None;
    };
    if !is_variable(letter) {
        return None;
    }
    match row.get(at + 1) {
        Some(Node::Sub { sub }) => {
            let text = subscript(sub)?;
            Some((format!("Subscript[{}, \"{text}\"]", variable(letter)), 2))
        }
        _ if matches!(letter, 'e' | 'i') => None,
        _ => Some((variable(letter), 1)),
    }
}

/// The name a whole row spells: its engine symbol and how the user reads it.
pub fn whole_name(row: &[Node]) -> Option<(String, String)> {
    let (symbol, length) = name_at(row, 0)?;
    if length != row.len() {
        return None;
    }
    let mut label = String::new();
    for node in row {
        match node {
            Node::Sym(c) => label.push(*c),
            Node::Sub { sub } => {
                label.push('_');
                label.extend(sub.iter().filter_map(|n| match n {
                    Node::Sym(c) => Some(*c),
                    _ => None,
                }));
            }
            _ => return None,
        }
    }
    Some((symbol, label))
}

/// A subscript that is part of a name, as the inside of an engine string. Every
/// character is written as its code, so that nothing in it reads as code or a head.
fn subscript(row: &Row) -> Option<String> {
    let text = row.iter().map(|node| match node {
        &Node::Sym(c) if is_variable(c) || c == 'π' || c == ',' || c.is_ascii_digit() => {
            Some(format!("\\:{:04x}", c as u32))
        }
        _ => None,
    });
    let text: Option<String> = text.collect();
    text.filter(|t| !t.is_empty())
}

/// Why the subscript after a letter is not part of a name.
pub(super) fn bad_subscript(sub: &Row, path: Path) -> Error {
    if sub.is_empty() {
        Error {
            message: Msg::SomethingMissing,
            slot: Some(path),
        }
    } else {
        Error {
            message: Msg::SubscriptContents,
            slot: None,
        }
    }
}
