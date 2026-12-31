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

/// Whether a value may hold a vector or matrix, which plain `Times` and `Plus` would
/// take entry by entry. Only tokens written here are looked at.
fn arrays(value: &str) -> bool {
    value.contains("List[") || value.contains("mp")
}

/// Whether a value is a number for certain: nothing in it is a vector or matrix
/// outside a dot product or a length.
fn scalar(value: &str) -> bool {
    let mut rest = value.to_string();
    while let Some(at) = ["mpDot[", "mpAbs["].iter().find_map(|head| rest.find(head)) {
        let mut depth = 0;
        let end = rest[at..].find(|c| {
            depth += i32::from(c == '[') - i32::from(c == ']');
            c == ']' && depth == 0
        });
        let Some(end) = end else { break };
        rest.replace_range(at..=at + end, "0");
    }
    !["List[", "mpVec[", "mpCross["]
        .iter()
        .any(|token| rest.contains(token))
}

/// An argument that must not be a symbolic vector, such as that of a root.
fn not_vector(value: String) -> String {
    if arrays(&value) {
        format!("mpNumber[{value}]")
    } else {
        value
    }
}

/// `head[values]`, or the engine's own version of it (`mp` + head) when vectors or
/// matrices may be among them.
fn call(head: &str, values: &[String]) -> String {
    let prefix = if values.iter().any(|v| arrays(v)) {
        "mp"
    } else {
        ""
    };
    format!("{prefix}{head}[{}]", values.join(", "))
}

fn negate(negative: bool, value: String) -> String {
    if negative {
        call("Times", &["-1".into(), value])
    } else {
        value
    }
}

fn join(head: &str, mut values: Vec<String>) -> String {
    if values.len() == 1 {
        values.remove(0)
    } else {
        call(head, &values)
    }
}

mod arithmetic;
mod calculus;
mod functions;
#[cfg(test)]
mod tests;
