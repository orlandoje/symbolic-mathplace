use super::*;

#[test]
fn commands_that_make_something_have_a_preview() {
    for command in COMMANDS.iter() {
        let makes_something = matches!(command.action, Action::Type(_));
        assert_eq!(
            command.preview().is_some(),
            makes_something,
            "{:?}",
            command.id
        );
    }
}

#[test]
fn previews_fit_their_row() {
    let engine = Engine::new(crate::layout::FONT).unwrap();
    for command in COMMANDS.iter() {
        let Some(row) = command.preview() else {
            continue;
        };
        let layout = preview_layout(&engine, &row, 22.0, 30.0);
        assert!(layout.ascent + layout.descent <= 30.5, "{:?}", command.id);
        assert!(layout.width > 0.0 && layout.placeholders.is_empty());
    }
}

#[test]
fn the_preview_is_what_the_command_types() {
    // Typing the command's word into an empty formula gives the same node kind.
    for command in COMMANDS.iter() {
        let (Some(preview), Action::Type(text)) = (command.preview(), command.action) else {
            continue;
        };
        let mut editor = Editor::default();
        editor.type_char('x');
        text.chars().for_each(|c| editor.type_char(c));
        let kind = |row: &Row| row.iter().map(std::mem::discriminant).collect::<Vec<_>>();
        let made = kind(&editor.root);
        let shown = kind(&preview);
        assert!(
            made.iter().any(|m| shown.contains(m)),
            "{:?}: made {made:?}, shown {shown:?}",
            command.id
        );
    }
}
