use super::*;

fn typed(text: &str) -> Row {
    let mut editor = Editor::default();
    text.chars().for_each(|c| editor.type_char(c));
    editor.root
}

fn syms(text: &str) -> Row {
    text.chars().map(Node::Sym).collect()
}

#[test]
fn a_backslash_name_becomes_its_symbol() {
    assert_eq!(typed("\\theta"), syms("θ"));
    assert_eq!(typed("\\epsilon"), syms("ε"));
    assert_eq!(typed("\\Gamma+\\le"), syms("Γ+≤"));
    assert_eq!(typed("2\\pi\\psi"), syms("2πψ"));
    assert_eq!(typed("\\inf"), syms("∞"));
}

#[test]
fn plain_words_stay_letters_and_templates_still_expand() {
    assert_eq!(typed("theta"), syms("theta"));
    assert_eq!(typed("pi"), syms("π"));
    assert_eq!(typed("sqrt").len(), 1);
    // Only symbols are typed with a backslash.
    assert_eq!(typed("\\sqrt")[0], Node::Sym('\\'));
}
