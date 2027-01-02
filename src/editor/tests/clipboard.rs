use super::*;
use crate::editor::PASTE_LIMIT;

#[test]
fn copy_takes_only_a_selection_and_keeps_its_structure() {
    let mut editor = typed("x^2");
    assert_eq!(editor.copy(), None);
    editor.select_all();
    let copied = editor.copy().unwrap();
    assert_eq!(copied, editor.root);
    assert_eq!(editor.selection(), Some(0..2));
}

#[test]
fn cut_and_paste_are_one_undo_step_each() {
    let mut editor = typed("abc");
    editor.select_all();
    let cut = editor.cut().unwrap();
    assert!(editor.root.is_empty());
    editor.undo();
    assert_eq!(editor.root, typed("abc").root);
    editor.redo();
    editor.paste(cut.clone());
    editor.paste(cut);
    assert_eq!(editor.root, typed("abcabc").root);
    assert_eq!(editor.caret.index, 6);
    editor.undo();
    assert_eq!(editor.root, typed("abc").root);
}

#[test]
fn paste_replaces_the_selection() {
    let mut editor = typed("abc");
    editor.select_all();
    editor.paste(typed("y").root);
    assert_eq!(editor.root, typed("y").root);
}

#[test]
fn text_from_outside_is_read_as_typed_in_one_step() {
    let mut editor = typed("y");
    assert!(editor.paste_text("+ sqrt\n(x)"));
    assert_eq!(editor.root, typed("y+sqrt(x)").root);
    editor.undo();
    assert_eq!(editor.root, typed("y").root);
}

#[test]
fn too_long_a_text_is_refused() {
    let mut editor = typed("y");
    assert!(!editor.paste_text(&"1".repeat(PASTE_LIMIT + 1)));
    assert_eq!(editor.root, typed("y").root);
}

#[test]
fn a_caret_in_or_at_the_edge_of_the_selection_is_covered() {
    let mut editor = typed("x^2");
    let inside = editor.caret.clone();
    editor.select_all();
    assert!(editor.covers(&inside));
    assert!(editor.covers(&Caret {
        path: vec![(1, 0)],
        index: 0
    }));
    editor.click(inside.clone());
    assert!(!editor.covers(&inside));
}

#[test]
fn a_paste_that_nests_too_deeply_changes_nothing() {
    let mut editor = typed("y");
    assert!(!editor.paste_text(&"(".repeat(100)));
    assert_eq!(editor.root, typed("y").root);
    assert_eq!(editor.caret.index, 1);
    editor.paste_text(&"(".repeat(40));
    editor.select_all();
    let deep = editor.copy().unwrap();
    // Into the innermost of the pasted brackets: `y` comes before the first.
    let mut path = vec![(0, 0); 40];
    path[0] = (1, 0);
    editor.click(Caret { path, index: 0 });
    let before = editor.root.clone();
    assert!(!editor.paste(deep));
    assert_eq!(editor.root, before);
}

#[test]
fn a_paste_that_changes_nothing_keeps_redo() {
    let mut editor = typed("ab");
    editor.undo();
    assert!(editor.paste_text(")"));
    editor.redo();
    assert_eq!(editor.root, typed("ab").root);
}
