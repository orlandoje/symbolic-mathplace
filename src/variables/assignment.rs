//! `name := value` written in the formula, and how it changes the list.

use super::{Variable, Variables};
use crate::i18n::Msg;
use crate::meaning::{self, whole_name};
use crate::model::{Node, Row};

/// A formula written `name := value`: a variable to add or replace.
#[derive(Debug, PartialEq)]
pub struct Assignment {
    pub name: Row,
    pub value: Row,
}

/// Reads a formula as an assignment; none if it has no `:=`. What is wrong in it is
/// reported with the slot of the formula it is about.
pub fn assignment(row: &[Node]) -> Option<Result<Assignment, meaning::Error>> {
    let at = row
        .windows(2)
        .position(|pair| pair == [Node::Sym(':'), Node::Sym('=')])?;
    let (name, value) = (row[..at].to_vec(), row[at + 2..].to_vec());
    let fail = |message| meaning::Error {
        message,
        slot: None,
    };
    if whole_name(&name).is_none() {
        return Some(Err(fail(Msg::BadName)));
    }
    if value.iter().any(meaning::is_relation) {
        return Some(Err(fail(Msg::ValueIsRelation)));
    }
    // Read on its own, so that a value that cannot be read is not stored.
    if let Err(mut error) = meaning::read(&value, &[]) {
        if let Some(first) = error.slot.as_mut().and_then(|path| path.first_mut()) {
            first.0 += at + 2;
        }
        return Some(Err(error));
    }
    Some(Ok(Assignment { name, value }))
}

impl Variables {
    /// Gives the name its value, in its row if it has one, and switches it on.
    /// Returns the row.
    pub fn define(&mut self, Assignment { name, value }: Assignment) -> usize {
        let before = self.state();
        let symbol = whole_name(&name).map(|(symbol, _)| symbol);
        let named = |v: &Variable| whole_name(&v.name).map(|(s, _)| s) == symbol;
        // The row in use, if there is one; else a switched-off row of the name.
        let found = self
            .rows
            .iter()
            .position(|v| v.on && named(v))
            .or_else(|| self.rows.iter().position(named));
        let row = match found {
            Some(row) => {
                self.rows[row].value = value;
                self.rows[row].on = true;
                row
            }
            None => {
                self.rows.push(Variable {
                    name,
                    value,
                    on: true,
                });
                self.rows.len() - 1
            }
        };
        self.record(before);
        row
    }
}
