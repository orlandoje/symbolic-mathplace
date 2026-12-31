//! Named functions and their arguments.

use super::*;

impl Parser<'_> {
    pub(super) fn function(&mut self, name: &str, head: &str) -> Result<String> {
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
        let argument = not_vector(argument);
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
}
