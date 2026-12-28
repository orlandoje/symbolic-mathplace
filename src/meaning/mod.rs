//! What a formula means: the tree becomes an explicit Wolfram expression.
//! Only tokens produced here reach the engine, so typed text is never run as code.

use crate::i18n::Msg;
use crate::model::{Node, Path, Row, function_at};

#[derive(Debug, PartialEq)]
pub struct Error {
    pub message: Msg,
    /// The empty slot the message is about, if any.
    pub slot: Option<Path>,
}

type Result<T> = std::result::Result<T, Error>;

fn fail<T>(message: Msg) -> Result<T> {
    Err(Error {
        message,
        slot: None,
    })
}

/// The Wolfram expression for a whole formula.
pub fn expression(row: &Row) -> Result<String> {
    let relations: Vec<usize> = (0..row.len())
        .filter(|&i| matches!(row[i], Node::Sym('=' | '<' | '>')))
        .collect();
    let path = Path::new();
    match relations[..] {
        [] => Parser::new(row, path, 0, row.len()).all(),
        [at] => {
            let head = match row[at] {
                Node::Sym('<') => "Less",
                Node::Sym('>') => "Greater",
                _ => "Equal",
            };
            let left = Parser::new(row, path.clone(), 0, at).all()?;
            let right = Parser::new(row, path, at + 1, row.len()).all()?;
            Ok(format!("{head}[{left}, {right}]"))
        }
        _ => fail(Msg::OnlyOneRelation),
    }
}

/// Reads the nodes `pos..end` of one row.
struct Parser<'a> {
    row: &'a Row,
    path: Path,
    pos: usize,
    end: usize,
}

impl<'a> Parser<'a> {
    pub(super) fn new(row: &'a Row, path: Path, pos: usize, end: usize) -> Self {
        Self {
            row,
            path,
            pos,
            end,
        }
    }

    /// A parser for slot `slot` of the node at `index`.
    pub(super) fn child(&self, index: usize, slot: usize) -> Parser<'a> {
        let child = self.row[index].slots()[slot];
        let mut path = self.path.clone();
        path.push((index, slot));
        Parser::new(child, path, 0, child.len())
    }

    pub(super) fn peek(&self) -> Option<&'a Node> {
        (self.pos < self.end).then(|| &self.row[self.pos])
    }

    pub(super) fn eat(&mut self, c: char) -> bool {
        let found = self.peek() == Some(&Node::Sym(c));
        self.pos += usize::from(found);
        found
    }

    /// The whole range as one expression.
    pub(super) fn all(mut self) -> Result<String> {
        if self.pos == self.end {
            let slot = self.path.clone();
            return Err(Error {
                message: Msg::SomethingMissing,
                slot: (self.row.is_empty() && !slot.is_empty()).then_some(slot),
            });
        }
        let value = self.sum()?;
        match self.peek() {
            None => Ok(value),
            Some(Node::Sym(c)) => fail(Msg::Unexpected(*c)),
            Some(_) => fail(Msg::UnexpectedTemplate),
        }
    }

    /// Comma-separated values.
    pub(super) fn list(mut self) -> Result<Vec<String>> {
        if self.row.is_empty() {
            return Err(Error {
                message: Msg::SomethingMissing,
                slot: Some(self.path),
            });
        }
        let mut items = vec![self.sum()?];
        while self.eat(',') {
            items.push(self.sum()?);
        }
        if self.peek().is_some() {
            return fail(Msg::UnexpectedInList);
        }
        Ok(items)
    }
}

fn variable(c: char) -> String {
    // These capitals already mean something to Wolfram.
    if "CDEIKNO".contains(c) {
        format!("\\[FormalCapital{c}]")
    } else {
        c.to_string()
    }
}

fn negate(negative: bool, value: String) -> String {
    if negative {
        format!("Times[-1, {value}]")
    } else {
        value
    }
}

fn join(head: &str, mut values: Vec<String>) -> String {
    if values.len() == 1 {
        values.remove(0)
    } else {
        format!("{head}[{}]", values.join(", "))
    }
}

mod arithmetic;
mod calculus;
mod functions;
#[cfg(test)]
mod tests;
