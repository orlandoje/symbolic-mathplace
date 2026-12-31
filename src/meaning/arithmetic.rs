//! Sums, products, powers and the pieces they are made of.

use super::calculus::derivative;
use super::names::{bad_subscript, name_at};
use super::*;
use crate::symbols::{is_binary_operator, is_variable};

impl Parser<'_> {
    pub(super) fn sum(&mut self) -> Result<String> {
        let negative = self.sign();
        let mut terms = vec![negate(negative, self.term()?)];
        while matches!(self.peek(), Some(Node::Sym('+' | '-'))) {
            let negative = self.sign();
            terms.push(negate(negative, self.term()?));
        }
        Ok(join("Plus", terms))
    }

    pub(super) fn sign(&mut self) -> bool {
        let mut negative = false;
        loop {
            if self.eat('-') {
                negative = !negative;
            } else if !self.eat('+') {
                return negative;
            }
        }
    }

    /// Factors written side by side or joined with `*`, and what `·` and `×` join.
    /// The right side of `·` or `×` ends at its first vector, so `a·b c` is `(a·b) c`.
    pub(super) fn term(&mut self) -> Result<String> {
        let mut factors = vec![self.factor()?];
        loop {
            if self.eat('*') {
                self.star(&mut factors)?;
            } else if let Some(&Node::Sym(c @ ('·' | '×'))) = self.peek() {
                self.pos += 1;
                let left = join("Times", factors);
                let head = if c == '·' { "mpDot" } else { "mpCross" };
                let right = self.operand()?;
                factors = vec![format!("{head}[{left}, {right}]")];
            } else if self.starts_factor() {
                factors.push(self.factor()?);
            } else {
                return Ok(join("Times", factors));
            }
        }
    }

    /// What follows a `*`: ordinary multiplication, or a dot product between two vectors.
    fn star(&mut self, factors: &mut Vec<String>) -> Result<()> {
        if factors.iter().all(|f| scalar(f)) {
            let negative = self.sign();
            factors.push(negate(negative, self.factor()?));
            return Ok(());
        }
        let left = join("Times", factors.clone());
        let right = self.operand()?;
        if scalar(&left) || scalar(&right) {
            factors.push(right);
        } else {
            // With a matrix about, only the engine knows which sides are vectors.
            let matrices = [&left, &right].iter().any(|v| v.contains("List[List["));
            let head = if matrices { "mpStar" } else { "mpDot" };
            *factors = vec![format!("{head}[{left}, {right}]")];
        }
        Ok(())
    }

    /// The right side of `·`, `×` or a `*` after a vector: any scalars and the vector after them.
    fn operand(&mut self) -> Result<String> {
        let negative = self.sign();
        let mut factors = vec![self.factor()?];
        while factors.last().is_some_and(|f| scalar(f)) {
            if self.eat('*') {
                let negative = self.sign();
                factors.push(negate(negative, self.factor()?));
            } else if self.starts_factor() {
                factors.push(self.factor()?);
            } else {
                break;
            }
        }
        Ok(negate(negative, join("Times", factors)))
    }

    pub(super) fn starts_factor(&self) -> bool {
        !matches!(self.peek(), None | Some(Node::Sym(',' | '!')))
            && !matches!(self.peek(), Some(Node::Sym(c)) if is_binary_operator(*c))
    }

    pub(super) fn factor(&mut self) -> Result<String> {
        // A one-column matrix is a vector, which has no matrix power.
        let is_matrix = matches!(self.peek(), Some(Node::Matrix { cols, .. }) if *cols > 1);
        let value = self.primary()?;
        // A variable may hold a matrix.
        let is_matrix = is_matrix || value.starts_with("List[List[");
        self.postfix(value, is_matrix)
    }

    /// Powers and factorials that follow a value. A power of a matrix is the matrix
    /// power, not a power of each entry.
    pub(super) fn postfix(&mut self, mut value: String, is_matrix: bool) -> Result<String> {
        loop {
            if let Some(Node::Sup { .. }) = self.peek() {
                let exponent = self.child(self.pos, 0).all()?;
                value = if is_matrix {
                    format!("MatrixPower[{value}, {exponent}]")
                } else {
                    call("Power", &[value, exponent])
                };
                self.pos += 1;
            } else if self.eat('!') {
                value = format!("Factorial[{value}]");
            } else {
                return Ok(value);
            }
        }
    }

    pub(super) fn primary(&mut self) -> Result<String> {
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
            Node::Sym(c) if is_variable(*c) => {
                if let Some((name, length)) = name_at(self.row, index) {
                    self.pos = index + length;
                    return self.name(name);
                }
                if let Some(Node::Sub { sub }) = self.peek() {
                    let path = self.child(self.pos, 0).path;
                    return Err(bad_subscript(sub, path));
                }
                Ok(if *c == 'e' { "E" } else { "I" }.into())
            }
            Node::Sym('π') => Ok("Pi".into()),
            Node::Sym('∞') => Ok("Infinity".into()),
            Node::Sym(c @ ('·' | '×')) => fail(Msg::Unexpected(*c)),
            Node::Sym(c) => fail(Msg::NotSupportedYet(*c)),
            Node::Frac { num, den } => match derivative(num, den)? {
                Some(d) => self.differentiate(index, d),
                None => {
                    let num = self.child(index, 0).all()?;
                    let den = self.child(index, 1).all()?;
                    Ok(call("Divide", &[num, den]))
                }
            },
            Node::Sqrt { .. } => {
                let body = not_vector(self.child(index, 0).all()?);
                Ok(format!("Sqrt[{body}]"))
            }
            Node::Root { .. } => {
                let n = self.child(index, 0).all()?;
                let body = not_vector(self.child(index, 1).all()?);
                Ok(format!("Power[{body}, Divide[1, {n}]]"))
            }
            Node::Fence { open: '{', .. } => {
                let items = self.child(index, 0).list()?;
                Ok(format!("List[{}]", items.join(", ")))
            }
            Node::Fence { open: '|', .. } => {
                let body = self.child(index, 0).all()?;
                Ok(call("Abs", &[body]))
            }
            Node::Fence { open: '(', body } if body.contains(&Node::Sym(',')) => {
                let items = self.child(index, 0).list()?;
                Ok(format!("List[{}]", items.join(", ")))
            }
            Node::Fence { .. } => self.child(index, 0).all(),
            Node::Vector { body } => match body[..] {
                [Node::Sym(c)] if is_variable(c) => Ok(format!("mpVec[{}]", c as u32)),
                [] => self.child(index, 0).all(),
                _ => fail(Msg::VectorNeedsName),
            },
            Node::Matrix { cols: 1, cells } if cells.len() > 1 => {
                let items: Result<Vec<String>> = (0..cells.len())
                    .map(|i| self.child(index, i).all())
                    .collect();
                Ok(format!("List[{}]", items?.join(", ")))
            }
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

    pub(super) fn number(&mut self, start: usize) -> Result<String> {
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
}
