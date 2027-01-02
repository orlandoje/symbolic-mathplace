use super::*;

#[test]
fn the_context_menu_dims_what_cannot_be_done() {
    let enabled = |editor: &Editor, clipboard| {
        context_menu(editor, clipboard)
            .into_iter()
            .map(|(c, on)| (c.id, on))
            .collect::<Vec<_>>()
    };
    let mut editor = Editor::default();
    assert_eq!(
        enabled(&editor, false),
        [
            (CommandId::Cut, false),
            (CommandId::Copy, false),
            (CommandId::Paste, false),
            (CommandId::SelectAll, false),
        ]
    );
    editor.type_char('x');
    editor.select_all();
    assert!(enabled(&editor, true).iter().all(|&(_, on)| on));
}
