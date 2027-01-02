use super::*;

fn press(editor: &mut Editor, name: &str) {
    let (control, name) = match name.strip_prefix("ctrl-") {
        Some(rest) => (true, rest),
        None => (false, name),
    };
    let (alt, name) = match name.strip_prefix("alt-") {
        Some(rest) => (true, rest),
        None => (false, name),
    };
    let (shift, name) = match name.strip_prefix("shift-") {
        Some(rest) => (true, rest),
        None => (false, name),
    };
    editor.key(Key {
        name,
        text: None,
        control,
        shift,
        alt,
    });
}

fn typed(text: &str) -> Editor {
    let mut editor = Editor::default();
    text.chars().for_each(|c| editor.type_char(c));
    editor
}

/// A compact spelling of a row.
fn show(row: &Row) -> String {
    row.iter()
        .map(|node| match node {
            Node::Sym(c) => c.to_string(),
            Node::Frac { num, den } => format!("frac({},{})", show(num), show(den)),
            Node::Sup { exp } => format!("sup({})", show(exp)),
            Node::Sub { sub } => format!("sub({})", show(sub)),
            Node::Sqrt { body } => format!("sqrt({})", show(body)),
            Node::Root { index, body } => format!("root({},{})", show(index), show(body)),
            Node::Fence { open, body } => format!("{open}{}{}", show(body), closing(*open)),
            Node::Integral { lower, upper, body } => {
                format!("int({},{},{})", show(lower), show(upper), show(body))
            }
            Node::BigOp {
                op,
                lower,
                upper,
                body,
            } => format!("{op}({},{},{})", show(lower), show(upper), show(body)),
            Node::Vector { body } => format!("vec({})", show(body)),
            Node::Limit { sub, body } => format!("lim({},{})", show(sub), show(body)),
            Node::Matrix { cols, cells } => format!(
                "mat{cols}({})",
                cells.iter().map(show).collect::<Vec<_>>().join(";")
            ),
        })
        .collect()
}

mod clipboard;
mod editing;
mod matrix;
mod symbols;
mod vectors;
