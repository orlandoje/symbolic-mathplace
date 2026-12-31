//! Derivatives, integrals, sums, products and limits.

use super::names::name_at;
use super::*;

impl Parser<'_> {
    pub(super) fn differentiate(&mut self, index: usize, d: Derivative) -> Result<String> {
        let outer = self.bound.len();
        self.bind(&d.variable);
        let operand = if d.operand_start < self.row[index].slots()[0].len() {
            let mut numerator = self.child(index, 0);
            numerator.pos = d.operand_start;
            numerator.all()?
        } else if self.starts_factor() {
            self.term()?
        } else {
            return fail(Msg::NothingToDifferentiate);
        };
        self.bound.truncate(outer);
        let variable = d.variable;
        let order = d.order;
        Ok(format!("D[{operand}, {{{variable}, {order}}}]"))
    }

    /// A slot written `k=1` or `x→a`: its variable and the value after `separator`.
    pub(super) fn bound(
        &self,
        index: usize,
        slot: usize,
        separator: char,
    ) -> Result<(String, String)> {
        let child = self.child(index, slot);
        if child.row.is_empty() {
            return Err(Error {
                message: Msg::SomethingMissing,
                slot: Some(child.path),
            });
        }
        let at = child.row.iter().position(|n| *n == Node::Sym(separator));
        let name = match (at, name_at(child.row, 0)) {
            (Some(at), Some((name, length))) if at == length => name,
            _ => return fail(Msg::BadBound(separator)),
        };
        let start = at.map_or(0, |at| at + 1);
        if child.row.len() == start {
            return Err(Error {
                message: Msg::SomethingMissing,
                slot: Some(child.path),
            });
        }
        let value = self
            .over(child.row, child.path.clone(), start, child.row.len())
            .all()?;
        Ok((name, value))
    }

    pub(super) fn big_op(&mut self, index: usize, op: char) -> Result<String> {
        let (variable, start) = self.bound(index, 0, '=')?;
        let end = self.child(index, 1).all()?;
        let mut body = self.child(index, 2);
        body.bind(&variable);
        let body = body.all()?;
        let head = if op == '∑' { "Sum" } else { "Product" };
        Ok(format!("{head}[{body}, {{{variable}, {start}, {end}}}]"))
    }

    pub(super) fn limit(&mut self, index: usize) -> Result<String> {
        let (variable, target) = self.bound(index, 0, '→')?;
        let mut body = self.child(index, 1);
        body.bind(&variable);
        let body = body.all()?;
        Ok(format!("Limit[{body}, Rule[{variable}, {target}]]"))
    }

    pub(super) fn integral(&mut self, index: usize) -> Result<String> {
        let [lower, upper, body] = self.row[index].slots()[..] else {
            return fail(Msg::MalformedIntegral);
        };
        let no_differential = || fail(Msg::NeedsDifferential);
        let (integrand, variable) = if let Some((variable, end)) = differential(body) {
            let mut inside = self.child(index, 2);
            inside.end = end;
            inside.bind(&variable);
            let integrand = if end == 0 { "1".into() } else { inside.all()? };
            (integrand, variable)
        } else if let [Node::Frac { num, .. }] = &body[..]
            && let Some((variable, end)) = differential(num)
        {
            // ∫ dx / x
            let mut fraction = self.child(index, 2);
            fraction.bind(&variable);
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
pub(super) fn differential(row: &Row) -> Option<(String, usize)> {
    [2, 3].into_iter().find_map(|taken| {
        let end = row.len().checked_sub(taken)?;
        let (name, length) = name_at(row, end + 1)?;
        (row[end] == Node::Sym('d') && length == taken - 1).then_some((name, end))
    })
}

pub(super) struct Derivative {
    variable: String,
    order: u32,
    /// Where the operand starts in the numerator, if it is written there.
    operand_start: usize,
}

/// Recognizes `d/dx` and `dⁿ/dxⁿ`.
pub(super) fn derivative(num: &Row, den: &Row) -> Result<Option<Derivative>> {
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
    let (Some(Node::Sym('d' | '∂')), Some(Node::Sym('d' | '∂'))) = (num.first(), den.first())
    else {
        return Ok(None);
    };
    let Some((variable, length)) = name_at(den, 1) else {
        return Ok(None);
    };
    // `e` and `i` alone are constants; `name_at` has refused them.
    let rest = &den[1 + length..];
    if rest.len() > 1 {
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
        variable,
        order: above.unwrap_or(1),
        operand_start: 1 + usize::from(above.is_some()),
    }))
}
