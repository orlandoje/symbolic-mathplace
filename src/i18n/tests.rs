use super::*;

#[test]
fn messages_carry_their_details() {
    assert_eq!(Msg::Unexpected('x').text(), "Unexpected “x”");
    assert_eq!(Msg::NoAnswerAfter(30).text(), "No answer after 30 seconds");
    assert_eq!(Msg::Raw("Not activated.".into()).text(), "Not activated.");
}

#[test]
fn a_tooltip_names_the_command_and_its_key() {
    let tip = |hint: &str| {
        Msg::Tooltip {
            name: "Undo".into(),
            hint: hint.into(),
        }
        .text()
    };
    assert_eq!(tip("Ctrl+Z"), "Undo  (Ctrl+Z)");
    assert_eq!(tip(""), "Undo");
}

#[test]
fn display_is_the_text() {
    assert_eq!(Msg::AppName.to_string(), "Mathplace");
}

#[test]
fn the_locale_round_trips() {
    set_locale(Locale::En);
    assert_eq!(locale(), Locale::En);
    assert_eq!(Locale::default(), Locale::En);
}
