//! Sums, products, powers and the pieces they are made of.

use super::calculus::derivative;
use super::*;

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

    /// Factors written side by side, or joined with `*`.
    pub(super) fn term(&mut self) -> Result<String> {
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

    pub(super) fn starts_factor(&self) -> bool {
        !matches!(
            self.peek(),
            None | Some(Node::Sym('+' | '-' | '=' | '<' | '>' | ',' | '*' | '!'))
        )
    }

    pub(super) fn factor(&mut self) -> Result<String> {
        let is_matrix = matches!(self.peek(), Some(Node::Matrix { .. }));
        let value = self.primary()?;
        self.postfix(value, is_matrix)
    }

    /// Powers and factorials that follow a value. A power of a matrix is the matrix
    /// power, not a power of each entry.
    pub(super) fn postfix(&mut self, mut value: String, is_matrix: bool) -> Result<String> {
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
            Node::Root { .. } => {
                let n = self.child(index, 0).all()?;
                let body = self.child(index, 1).all()?;
                Ok(format!("Power[{body}, Divide[1, {n}]]"))
            }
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
