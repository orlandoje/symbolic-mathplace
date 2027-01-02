use super::*;

#[test]
fn typing_filters_and_resets_the_choice() {
    let mut palette = Palette::default();
    palette.key("down", None);
    palette.key("down", None);
    assert_eq!(palette.selected, 2);
    typed_into(&mut palette, "su");
    assert_eq!(palette.query, "su");
    assert_eq!(palette.selected, 0);
    palette.key("backspace", None);
    assert_eq!(palette.query, "s");
}

#[test]
fn the_choice_stays_inside_the_list() {
    let mut palette = Palette::default();
    palette.key("up", None);
    assert_eq!(palette.selected, 0);
    for _ in 0..COMMANDS.len() + 3 {
        palette.key("down", None);
    }
    assert_eq!(palette.selected, COMMANDS.len() - 1);
    typed_into(&mut palette, "sum");
    assert_eq!(palette.selected, 0);
    palette.key("down", None);
    palette.key("down", None);
    assert!(palette.selected < matching("sum").len());
}

#[test]
fn enter_runs_the_chosen_command_and_escape_closes() {
    let mut palette = Palette::default();
    typed_into(&mut palette, "undo");
    assert_eq!(palette.key("enter", None), Outcome::Run(Action::Undo));
    assert_eq!(palette.key("escape", None), Outcome::Close);
    let mut none = Palette::default();
    typed_into(&mut none, "zzz");
    assert_eq!(none.key("enter", None), Outcome::Stay);
}

#[test]
fn control_characters_and_chords_are_not_typed() {
    let mut palette = Palette::default();
    palette.key("z", Some("\u{1a}"));
    palette.key("a", None);
    assert_eq!(palette.query, "");
}

#[test]
fn a_click_runs_the_command_under_it() {
    let mut palette = Palette::default();
    typed_into(&mut palette, "undo");
    assert_eq!(palette.choose(0), Outcome::Run(Action::Undo));
    assert_eq!(palette.choose(9), Outcome::Stay);
    let mut all = Palette::default();
    assert_eq!(all.choose(3), Outcome::Run(Action::Redo));
    assert_eq!(all.selected, 3);
}

#[test]
fn control_backspace_deletes_a_word() {
    let mut palette = Palette::default();
    typed_into(&mut palette, "square root");
    palette.selected = 3;
    palette.key("ctrl-backspace", None);
    assert_eq!(palette.query, "square ");
    assert_eq!(palette.selected, 0);
    palette.key("ctrl-backspace", None);
    assert_eq!(palette.query, "");
    // Nothing to delete is not an error.
    palette.key("ctrl-backspace", None);
    assert_eq!(palette.query, "");
    typed_into(&mut palette, "sum  ");
    palette.key("ctrl-backspace", None);
    assert_eq!(palette.query, "");
}

#[test]
fn the_caret_moves_by_letter_and_by_word() {
    let mut palette = Palette::default();
    typed_into(&mut palette, "square root");
    assert_eq!(palette.cursor, 11);
    palette.key("left", None);
    palette.key("left", None);
    assert_eq!(palette.cursor, 9);
    palette.key("ctrl-left", None);
    assert_eq!(palette.cursor, 7);
    palette.key("ctrl-left", None);
    assert_eq!(palette.cursor, 0);
    palette.key("left", None);
    assert_eq!(palette.cursor, 0);
    palette.key("ctrl-right", None);
    assert_eq!(palette.cursor, 6);
    palette.key("ctrl-right", None);
    assert_eq!(palette.cursor, 11);
    palette.key("right", None);
    assert_eq!(palette.cursor, 11);
    palette.key("home", None);
    assert_eq!(palette.cursor, 0);
    palette.key("end", None);
    assert_eq!(palette.cursor, 11);
}

#[test]
fn typing_and_deleting_happen_at_the_caret() {
    let mut palette = Palette::default();
    typed_into(&mut palette, "sqre");
    palette.key("left", None);
    palette.key("left", None);
    typed_into(&mut palette, "ua");
    assert_eq!((palette.query.as_str(), palette.cursor), ("square", 4));
    palette.key("backspace", None);
    assert_eq!((palette.query.as_str(), palette.cursor), ("squre", 3));
    palette.key("delete", None);
    assert_eq!((palette.query.as_str(), palette.cursor), ("sque", 3));
    palette.key("end", None);
    palette.key("delete", None);
    assert_eq!(palette.query, "sque");
    palette.key("home", None);
    palette.key("backspace", None);
    assert_eq!((palette.query.as_str(), palette.cursor), ("sque", 0));
}

#[test]
fn control_deletes_whole_words_around_the_caret() {
    let mut palette = Palette::default();
    typed_into(&mut palette, "one two three");
    palette.key("ctrl-left", None);
    palette.key("ctrl-backspace", None);
    assert_eq!((palette.query.as_str(), palette.cursor), ("one three", 4));
    palette.key("ctrl-delete", None);
    assert_eq!((palette.query.as_str(), palette.cursor), ("one ", 4));
}

#[test]
fn text_with_accents_is_edited_by_character() {
    let mut palette = Palette::default();
    typed_into(&mut palette, "año");
    palette.key("left", None);
    palette.key("backspace", None);
    assert_eq!((palette.query.as_str(), palette.cursor), ("ao", 1));
}
