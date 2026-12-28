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
    fn new(row: &'a Row, path: Path, pos: usize, end: usize) -> Self {
        Self {
            row,
            path,
            pos,
            end,
        }
    }

    /// A parser for slot `slot` of the node at `index`.
    fn child(&self, index: usize, slot: usize) -> Parser<'a> {
        let child = self.row[index].slots()[slot];
        let mut path = self.path.clone();
        path.push((index, slot));
        Parser::new(child, path, 0, child.len())
    }

    fn peek(&self) -> Option<&'a Node> {
        (self.pos < self.end).then(|| &self.row[self.pos])
    }

    fn eat(&mut self, c: char) -> bool {
        let found = self.peek() == Some(&Node::Sym(c));
        self.pos += usize::from(found);
        found
    }

    /// The whole range as one expression.
    fn all(mut self) -> Result<String> {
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

    fn sum(&mut self) -> Result<String> {
        let negative = self.sign();
        let mut terms = vec![negate(negative, self.term()?)];
        while matches!(self.peek(), Some(Node::Sym('+' | '-'))) {
            let negative = self.sign();
            terms.push(negate(negative, self.term()?));
        }
        Ok(join("Plus", terms))
    }

    fn sign(&mut self) -> bool {
        let mut negative = false;
        loop {
            if self.eat('-') {
                negative = !negative;
            } else if !self.eat('+') {
                return negative;
            }
        }
    }

    /// Factors written side by side, or joined with `*`.
    fn term(&mut self) -> Result<String> {
        let mut factors = vec![self.factor()?];
        loop {
            if self.eat('*') {
                let negative = self.sign();
                factors.push(negate(negative, self.factor()?));
            } else if self.starts_factor() {
                factors.push(self.factor()?);
            } else {
                return Ok(join("Times", factors));
            }
        }
    }

    fn starts_factor(&self) -> bool {
        !matches!(
            self.peek(),
            None | Some(Node::Sym('+' | '-' | '=' | '<' | '>' | ',' | '*' | '!'))
        )
    }

    fn factor(&mut self) -> Result<String> {
        let is_matrix = matches!(self.peek(), Some(Node::Matrix { .. }));
        let value = self.primary()?;
        self.postfix(value, is_matrix)
    }

    /// Powers and factorials that follow a value. A power of a matrix is the matrix
    /// power, not a power of each entry.
    fn postfix(&mut self, mut value: String, is_matrix: bool) -> Result<String> {
        loop {
            if let Some(Node::Sup { .. }) = self.peek() {
                let exponent = self.child(self.pos, 0).all()?;
                let head = if is_matrix { "MatrixPower" } else { "Power" };
                value = format!("{head}[{value}, {exponent}]");
                self.pos += 1;
            } else if self.eat('!') {
                value = format!("Factorial[{value}]");
            } else {
                return Ok(value);
            }
        }
    }

    fn primary(&mut self) -> Result<String> {
        if let Some((name, head)) = function_at(self.row, self.pos) {
            self.pos += name.len();
            return self.function(name, head);
        }
        let index = self.pos;
        let Some(node) = self.peek() else {
            return fail(Msg::SomethingMissing);
        };
        self.pos += 1;
        match node {
            Node::Sym(c) if c.is_ascii_digit() || *c == '.' => self.number(index),
            Node::Sym('e') => Ok("E".into()),
            Node::Sym('i') => Ok("I".into()),
            Node::Sym('π') => Ok("Pi".into()),
            Node::Sym('∞') => Ok("Infinity".into()),
            Node::Sym(c) if c.is_ascii_alphabetic() => {
                if let Some(Node::Sub { .. }) = self.peek() {
                    return fail(Msg::SubscriptedVariables);
                }
                Ok(variable(*c))
            }
            Node::Sym(c) => fail(Msg::NotSupportedYet(*c)),
            Node::Frac { num, den } => match derivative(num, den)? {
                Some(d) => self.differentiate(index, d),
                None => {
                    let num = self.child(index, 0).all()?;
                    let den = self.child(index, 1).all()?;
                    Ok(format!("Divide[{num}, {den}]"))
                }
            },
            Node::Sqrt { .. } => Ok(format!("Sqrt[{}]", self.child(index, 0).all()?)),
            Node::Fence { open: '{', .. } => {
                let items = self.child(index, 0).list()?;
                Ok(format!("List[{}]", items.join(", ")))
            }
            Node::Fence { .. } => self.child(index, 0).all(),
            Node::Integral { .. } => self.integral(index),
            Node::BigOp { op, .. } => self.big_op(index, *op),
            Node::Limit { .. } => self.limit(index),
            Node::Matrix { cols, cells } => {
                let rows: Result<Vec<String>> = cells
                    .chunks(*cols)
                    .enumerate()
                    .map(|(r, row)| {
                        let cells: Result<Vec<String>> = (0..row.len())
                            .map(|c| self.child(index, r * cols + c).all())
                            .collect();
                        Ok(format!("List[{}]", cells?.join(", ")))
                    })
                    .collect();
                Ok(format!("List[{}]", rows?.join(", ")))
            }
            Node::Sup { .. } => fail(Msg::PowerHasNoBase),
            Node::Sub { .. } => fail(Msg::SubscriptNotHere),
        }
    }

    /// Comma-separated values.
    fn list(mut self) -> Result<Vec<String>> {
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

    fn number(&mut self, start: usize) -> Result<String> {
        self.pos = start;
        let mut number = String::new();
        while let Some(&Node::Sym(c)) = self.peek()
            && (c.is_ascii_digit() || c == '.')
        {
            number.push(c);
            self.pos += 1;
        }
        if number.matches('.').count() > 1 || number == "." {
            return fail(Msg::NotANumber(number));
        }
        Ok(number)
    }

    fn function(&mut self, name: &str, head: &str) -> Result<String> {
        let mut base = None;
        if let Some(Node::Sub { .. }) = self.peek() {
            if name != "log" {
                return fail(Msg::CannotHaveSubscript(name.into()));
            }
            base = Some(self.child(self.pos, 0).all()?);
            self.pos += 1;
        }
        let mut power = None;
        let mut head = head.to_string();
        if let Some(Node::Sup { exp }) = self.peek() {
            let minus_one = exp[..] == [Node::Sym('-'), Node::Sym('1')];
            let invertible = matches!(
                name,
                "sin" | "cos" | "tan" | "sec" | "csc" | "cot" | "sinh" | "cosh" | "tanh"
            );
            if minus_one && invertible {
                head = format!("Arc{head}");
            } else {
                power = Some(self.child(self.pos, 0).all()?);
            }
            self.pos += 1;
        }
        let parenthesized = matches!(self.peek(), Some(Node::Fence { open: '(', .. }));
        let argument = if parenthesized {
            self.pos += 1;
            self.child(self.pos - 1, 0).all()?
        } else {
            let mut factors = Vec::new();
            while self.starts_factor() && function_at(self.row, self.pos).is_none() {
                factors.push(self.factor()?);
            }
            if factors.is_empty() {
                return fail(Msg::NeedsArgument(name.into()));
            }
            join("Times", factors)
        };
        let mut value = match base {
            Some(base) => format!("{head}[{base}, {argument}]"),
            None => format!("{head}[{argument}]"),
        };
        if let Some(power) = power {
            value = format!("Power[{value}, {power}]");
        }
        // After sin(x), a power or ! belongs to the result, which `factor` handles.
        Ok(value)
    }

    fn differentiate(&mut self, index: usize, d: Derivative) -> Result<String> {
        let operand = if d.operand_start < self.row[index].slots()[0].len() {
            let mut numerator = self.child(index, 0);
            numerator.pos = d.operand_start;
            numerator.all()?
        } else if self.starts_factor() {
            self.term()?
        } else {
            return fail(Msg::NothingToDifferentiate);
        };
        let variable = variable(d.variable);
        let order = d.order;
        Ok(format!("D[{operand}, {{{variable}, {order}}}]"))
    }

    /// A slot written `k=1` or `x→a`: its variable and the value after `separator`.
    fn bound(&self, index: usize, slot: usize, separator: char) -> Result<(String, String)> {
        let child = self.child(index, slot);
        if child.row.is_empty() {
            return Err(Error {
                message: Msg::SomethingMissing,
                slot: Some(child.path),
            });
        }
        let at = child.row.iter().position(|n| *n == Node::Sym(separator));
        let letter = match (at, child.row.first()) {
            (Some(1), Some(&Node::Sym(c))) if c.is_ascii_alphabetic() && c != 'e' && c != 'i' => c,
            _ => return fail(Msg::BadBound(separator)),
        };
        if child.row.len() < 3 {
            return Err(Error {
                message: Msg::SomethingMissing,
                slot: Some(child.path),
            });
        }
        let value = Parser::new(child.row, child.path.clone(), 2, child.row.len()).all()?;
        Ok((variable(letter), value))
    }

    fn big_op(&mut self, index: usize, op: char) -> Result<String> {
        let (variable, start) = self.bound(index, 0, '=')?;
        let end = self.child(index, 1).all()?;
        let body = self.child(index, 2).all()?;
        let head = if op == '∑' { "Sum" } else { "Product" };
        Ok(format!("{head}[{body}, {{{variable}, {start}, {end}}}]"))
    }

    fn limit(&mut self, index: usize) -> Result<String> {
        let (variable, target) = self.bound(index, 0, '→')?;
        let body = self.child(index, 1).all()?;
        Ok(format!("Limit[{body}, Rule[{variable}, {target}]]"))
    }

    fn integral(&mut self, index: usize) -> Result<String> {
        let [lower, upper, body] = self.row[index].slots()[..] else {
            return fail(Msg::MalformedIntegral);
        };
        let no_differential = || fail(Msg::NeedsDifferential);
        let (integrand, variable) = if let Some((variable, end)) = differential(body) {
            let mut inside = self.child(index, 2);
            inside.end = end;
            let integrand = if end == 0 { "1".into() } else { inside.all()? };
            (integrand, variable)
        } else if let [Node::Frac { num, .. }] = &body[..]
            && let Some((variable, end)) = differential(num)
        {
            // ∫ dx / x
            let fraction = self.child(index, 2);
            let mut num = fraction.child(0, 0);
            num.end = end;
            let num = if end == 0 { "1".into() } else { num.all()? };
            let den = fraction.child(0, 1).all()?;
            (format!("Divide[{num}, {den}]"), variable)
        } else if body.is_empty() {
            return self.child(index, 2).all();
        } else {
            return no_differential();
        };
        let variable = self::variable(variable);
        if lower.is_empty() && upper.is_empty() {
            return Ok(format!("Integrate[{integrand}, {variable}]"));
        }
        let lower = self.child(index, 0).all()?;
        let upper = self.child(index, 1).all()?;
        Ok(format!(
            "Integrate[{integrand}, {{{variable}, {lower}, {upper}}}]"
        ))
    }
}

/// A trailing `dx`: the variable and where the integrand ends.
fn differential(row: &Row) -> Option<(char, usize)> {
    match row[..] {
        [.., Node::Sym('d'), Node::Sym(v)] if v.is_ascii_alphabetic() => Some((v, row.len() - 2)),
        _ => None,
    }
}

struct Derivative {
    variable: char,
    order: u32,
    /// Where the operand starts in the numerator, if it is written there.
    operand_start: usize,
}

/// Recognizes `d/dx` and `dⁿ/dxⁿ`.
fn derivative(num: &Row, den: &Row) -> Result<Option<Derivative>> {
    let order = |node: Option<&Node>| match node {
        Some(Node::Sup { exp }) => exp
            .iter()
            .map(|n| match n {
                Node::Sym(c) => c.to_digit(10),
                _ => None,
            })
            .try_fold(0u32, |total, digit| Some(total.checked_mul(10)? + digit?)),
        _ => None,
    };
    let (Some(Node::Sym('d' | '∂')), [Node::Sym('d' | '∂'), Node::Sym(variable), rest @ ..]) =
        (num.first(), &den[..])
    else {
        return Ok(None);
    };
    if !variable.is_ascii_alphabetic() || rest.len() > 1 {
        return Ok(None);
    }
    // An empty order is an empty slot, which reading it as a fraction reports.
    let unfilled = |node: Option<&Node>| matches!(node, Some(Node::Sup { exp }) if exp.is_empty());
    if unfilled(num.get(1)) || unfilled(rest.first()) {
        return Ok(None);
    }
    let above = order(num.get(1));
    let below = match rest.first() {
        None => None,
        Some(node) => match order(Some(node)) {
            Some(n) => Some(n),
            None => return Ok(None),
        },
    };
    if above != below {
        return fail(Msg::OrdersDoNotMatch);
    }
    Ok(Some(Derivative {
        variable: *variable,
        order: above.unwrap_or(1),
        operand_start: 1 + usize::from(above.is_some()),
    }))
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

#[cfg(test)]
mod tests;
