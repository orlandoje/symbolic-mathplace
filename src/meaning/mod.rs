//! What a formula means: the tree becomes an explicit Wolfram expression.
//! Only tokens produced here reach the engine, so typed text is never run as code.

use crate::i18n::Msg;
use crate::model::{Node, Path, Row, function_at};
use std::cell::RefCell;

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

/// A switched-on variable: the name's engine symbol, the name as the user reads it,
/// and its value.
pub struct Definition<'a> {
    pub symbol: String,
    pub label: String,
    pub value: &'a Row,
}

/// A formula as read for the engine.
#[derive(Debug)]
pub struct Reading {
    pub expression: String,
    /// Variables left as symbols because an operator is about them.
    pub kept: Vec<String>,
}

/// Past this length an expression no longer fits on the engine's command line; values
/// that use each other twice grow that fast.
const LONGEST: usize = 60_000;

/// What the names mean while reading.
struct Scope<'a> {
    definitions: &'a [Definition<'a>],
    /// Which sign every `±` is read as.
    sign: Option<char>,
    kept: RefCell<Vec<String>>,
}

/// The Wolfram expression for a formula on its own.
#[cfg(test)]
pub fn expression(row: &Row) -> Result<String> {
    Ok(read(row, &[])?.expression)
}

/// The Wolfram expression for a whole formula, variables replaced by their values.
pub fn read(row: &Row, definitions: &[Definition]) -> Result<Reading> {
    let signed = has_sign(row) || definitions.iter().any(|d| has_sign(d.value));
    if !signed {
        return one_reading(row, definitions, None);
    }
    // Every `±` is read as `+`, then as `−`.
    let first = one_reading(row, definitions, Some('+'))?;
    let second = one_reading(row, definitions, Some('-'))?;
    // A `±` in a value the formula does not use makes no difference.
    if first.expression == second.expression {
        return Ok(first);
    }
    let relation = row.iter().any(|n| relation_head(n).is_some());
    let head = if relation { "Or" } else { "mpEither" };
    Ok(Reading {
        expression: format!("{head}[{}, {}]", first.expression, second.expression),
        kept: first.kept,
    })
}

fn has_sign(row: &Row) -> bool {
    row.iter()
        .any(|n| *n == Node::Sym('±') || n.slots().into_iter().any(has_sign))
}

/// Replaces every `±` in the row and its slots.
fn choose_sign(row: &mut Row, sign: char) {
    for node in row {
        if *node == Node::Sym('±') {
            *node = Node::Sym(sign);
        }
        for slot in 0..node.slots().len() {
            choose_sign(node.slot_mut(slot), sign);
        }
    }
}

/// Whether the node makes what it is in an equation or inequality.
pub fn is_relation(node: &Node) -> bool {
    relation_head(node).is_some()
}

/// The Wolfram head of a relation.
fn relation_head(node: &Node) -> Option<&'static str> {
    Some(match node {
        Node::Sym('=') => "Equal",
        Node::Sym('<') => "Less",
        Node::Sym('>') => "Greater",
        Node::Sym('≤') => "LessEqual",
        Node::Sym('≥') => "GreaterEqual",
        Node::Sym('≠') => "Unequal",
        _ => return None,
    })
}

fn one_reading(row: &Row, definitions: &[Definition], sign: Option<char>) -> Result<Reading> {
    let scope = Scope {
        definitions,
        sign,
        kept: RefCell::default(),
    };
    let mut row = row.clone();
    if let Some(sign) = sign {
        choose_sign(&mut row, sign);
    }
    let relations: Vec<(usize, &str)> = row
        .iter()
        .enumerate()
        .filter_map(|(i, node)| Some((i, relation_head(node)?)))
        .collect();
    let path = Path::new();
    let part = |from, to| Parser::new(&row, path.clone(), from, to, &scope).all();
    let expression = match relations[..] {
        [] => part(0, row.len())?,
        [(at, head)] => {
            let left = part(0, at)?;
            let right = part(at + 1, row.len())?;
            format!("{head}[{left}, {right}]")
        }
        _ => return fail(Msg::OnlyOneRelation),
    };
    Ok(Reading {
        expression,
        kept: scope.kept.take(),
    })
}

/// Reads the nodes `pos..end` of one row.
struct Parser<'a> {
    row: &'a Row,
    path: Path,
    pos: usize,
    end: usize,
    scope: &'a Scope<'a>,
    /// Names an operator around this place is about, which stay symbols.
    bound: Vec<String>,
    /// The variables whose values are being read, to catch circles.
    reading: Vec<String>,
}

impl<'a> Parser<'a> {
    fn new(row: &'a Row, path: Path, pos: usize, end: usize, scope: &'a Scope<'a>) -> Self {
        Self {
            row,
            path,
            pos,
            end,
            scope,
            bound: Vec::new(),
            reading: Vec::new(),
        }
    }

    /// Another part of the formula, read under the same operators.
    fn over(&self, row: &'a Row, path: Path, pos: usize, end: usize) -> Parser<'a> {
        Parser {
            bound: self.bound.clone(),
            reading: self.reading.clone(),
            ..Parser::new(row, path, pos, end, self.scope)
        }
    }

    /// Keeps `name` a symbol from here on: an operator is about it.
    pub(super) fn bind(&mut self, name: &str) {
        if let Some(definition) = self.definition(name) {
            let mut kept = self.scope.kept.borrow_mut();
            if !kept.contains(&definition.label) {
                kept.push(definition.label.clone());
            }
        }
        self.bound.push(name.into());
    }

    fn definition(&self, symbol: &str) -> Option<&'a Definition<'a>> {
        self.scope.definitions.iter().find(|d| d.symbol == symbol)
    }

    /// What a name stands for here: its value if it is a variable, else itself.
    pub(super) fn name(&self, symbol: String) -> Result<String> {
        let bound = self.bound.contains(&symbol);
        let Some(definition) = self.definition(&symbol).filter(|_| !bound) else {
            return Ok(symbol);
        };
        let label = definition.label.clone();
        if self.reading.contains(&symbol) {
            return fail(Msg::CircularDefinition(label));
        }
        if definition.value.is_empty() {
            return fail(Msg::NoValue(label));
        }
        if definition.value.iter().any(|n| relation_head(n).is_some()) {
            return in_variable(label, fail(Msg::ValueIsRelation));
        }
        // A value is read with its own copy, so that the sign can be chosen in it.
        let mut row = definition.value.clone();
        if let Some(sign) = self.scope.sign {
            choose_sign(&mut row, sign);
        }
        let scope = Scope {
            definitions: self.scope.definitions,
            sign: self.scope.sign,
            kept: RefCell::default(),
        };
        let mut value = Parser::new(&row, Path::new(), 0, row.len(), &scope);
        value.bound = self.bound.clone();
        value.reading = self.reading.clone();
        value.reading.push(symbol);
        let value = in_variable(label, value.all())?;
        let mut kept = self.scope.kept.borrow_mut();
        for name in scope.kept.take() {
            if !kept.contains(&name) {
                kept.push(name);
            }
        }
        if value.len() > LONGEST {
            return fail(Msg::ExpressionTooLarge);
        }
        Ok(value)
    }

    /// A parser for slot `slot` of the node at `index`.
    pub(super) fn child(&self, index: usize, slot: usize) -> Parser<'a> {
        let child = self.row[index].slots()[slot];
        let mut path = self.path.clone();
        path.push((index, slot));
        self.over(child, path, 0, child.len())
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

/// Says which variable's value an error is about. Its slot is not one of the formula's.
fn in_variable<T>(name: String, result: Result<T>) -> Result<T> {
    result.map_err(|error| {
        let message = match error.message {
            already @ (Msg::InVariable { .. }
            | Msg::CircularDefinition(_)
            | Msg::NoValue(_)
            | Msg::ExpressionTooLarge) => already,
            other => Msg::InVariable {
                name,
                error: Box::new(other),
            },
        };
        Error {
            message,
            slot: None,
        }
    })
}

pub use names::whole_name;

fn variable(c: char) -> String {
    // These capitals already mean something to Wolfram.
    if !c.is_ascii() {
        // Greek, by code point, so that the program stays ASCII.
        format!("\\:{:04x}", c as u32)
    } else if "CDEIKNO".contains(c) {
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
mod names;
#[cfg(test)]
mod tests;
