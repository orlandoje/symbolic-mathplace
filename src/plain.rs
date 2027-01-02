//! A formula as one line of text, for other apps: close to what would be typed.

use crate::model::{Node, Row, closing};

pub fn text(row: &[Node]) -> String {
    let mut out = String::new();
    for (i, n) in row.iter().enumerate() {
        let mut part = node(n);
        // `x^2` followed by 3 must not read as `x^23`.
        let runs_on = matches!(row.get(i + 1), Some(Node::Sym(c)) if c.is_alphanumeric());
        if runs_on && let Node::Sup { exp: row } | Node::Sub { sub: row } = n {
            part = format!("{}({})", &part[..1], text(row));
        }
        out.push_str(&part);
    }
    out
}

fn node(node: &Node) -> String {
    match node {
        Node::Sym(c) => c.to_string(),
        Node::Frac { num, den } => format!("({})/({})", text(num), text(den)),
        Node::Sup { exp } => format!("^{}", group(exp)),
        Node::Sub { sub } => format!("_{}", group(sub)),
        Node::Sqrt { body } => format!("sqrt({})", text(body)),
        Node::Root { index, body } => format!("root({}, {})", text(index), text(body)),
        Node::Fence { open, body } => format!("{open}{}{}", text(body), closing(*open)),
        Node::Integral { lower, upper, body } => {
            format!("int{}({})", limits(lower, upper), text(body))
        }
        Node::BigOp {
            op,
            lower,
            upper,
            body,
        } => {
            let word = if *op == '∑' { "sum" } else { "prod" };
            format!("{word}{}({})", limits(lower, upper), text(body))
        }
        Node::Limit { sub, body } => format!("lim_({})({})", text(sub), text(body)),
        Node::Vector { body } => format!("vec({})", text(body)),
        Node::Matrix { cols, cells } => {
            let rows: Vec<String> = cells
                .chunks((*cols).max(1))
                .map(|row| {
                    let cells: Vec<String> = row.iter().map(|c| text(c)).collect();
                    format!("{{{}}}", cells.join(", "))
                })
                .collect();
            format!("{{{}}}", rows.join(", "))
        }
    }
}

/// A script's contents, bracketed unless it is a single character.
fn group(row: &Row) -> String {
    match row[..] {
        [Node::Sym(c)] => c.to_string(),
        _ => format!("({})", text(row)),
    }
}

/// The limits of an integral, sum or product; an integral may have none.
fn limits(lower: &Row, upper: &Row) -> String {
    if lower.is_empty() && upper.is_empty() {
        String::new()
    } else {
        format!("_{}^{}", group(lower), group(upper))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::editor::Editor;

    fn of(keys: &str) -> String {
        let mut editor = Editor::default();
        keys.chars().for_each(|c| editor.type_char(c));
        text(&editor.root)
    }

    #[test]
    fn a_script_is_bracketed_before_what_would_join_it() {
        let two = vec![Node::Sym('2')];
        let row = [Node::Sym('x'), Node::Sup { exp: two }, Node::Sym('3')];
        assert_eq!(text(&row), "x^(2)3");
    }

    #[test]
    fn integral_limits_are_written() {
        let row = [Node::Integral {
            lower: vec![Node::Sym('0')],
            upper: vec![Node::Sym('1')],
            body: vec![Node::Sym('x')],
        }];
        assert_eq!(text(&row), "int_0^1(x)");
    }

    #[test]
    fn templates_are_written_in_one_line() {
        assert_eq!(of("a/b"), "(a)/(b)");
        assert_eq!(of("x^2"), "x^2");
        assert_eq!(of("sqrt1+x"), "sqrt(1+x)");
        assert_eq!(of("intx"), "int(x)");
        assert_eq!(of("sumk=1"), "sum_(k=1)^()()");
        assert_eq!(of("mat1"), "{{1, }, {, }}");
        assert_eq!(of("[a]_i"), "[a]_i");
        assert_eq!(of("root3"), "root(3, )");
        assert_eq!(of("prod"), "prod()");
        assert_eq!(of("lim"), "lim_()()");
        assert_eq!(of("veca"), "vec(a)");
    }
}
