use super::*;

#[test]
fn words_make_the_arrow_box_and_the_operators() {
    let editor = typed("veca");
    assert_eq!(show(&editor.root), "vec(a)");
    assert_eq!(editor.caret.path, [(0, 0)]);
    assert_eq!(show(&typed("adotbcrossc").root), "a·b×c");
    // A fraction stops at them.
    assert_eq!(show(&typed("adotb/2").root), "a·frac(b,2)");
}

#[test]
fn bars_open_and_close() {
    assert_eq!(show(&typed("|x|+1").root), "|x|+1");
    assert_eq!(show(&typed("||x|-1|y").root), "||x|-1|y");
    assert_eq!(show(&typed("2|a/b|").root), "2|frac(a,b)|");
    // A function name is no value: bars after it open.
    assert_eq!(show(&typed("|sin|x||").root), "|sin|x||");
    // Inside brackets the bars are new ones.
    assert_eq!(show(&typed("|(|y|)|").root), "|(|y|)|");
    let mut editor = typed("xy");
    press(&mut editor, "ctrl-a");
    editor.type_char('|');
    assert_eq!(show(&editor.root), "|xy|");
    assert_eq!(editor.caret.index, 1);
}

#[test]
fn caret_moves_through_the_arrow_box_and_the_bars() {
    for text in ["veca", "|a"] {
        let mut editor = typed(text);
        press(&mut editor, "right");
        assert_eq!((editor.caret.path.len(), editor.caret.index), (0, 1));
        press(&mut editor, "left");
        assert_eq!((editor.caret.path.len(), editor.caret.index), (1, 1));
        press(&mut editor, "left");
        press(&mut editor, "left");
        assert_eq!((editor.caret.path.len(), editor.caret.index), (0, 0));
    }
}

#[test]
fn deleting_the_arrow_box_and_the_bars() {
    for (text, filled) in [("veca", "vec(a)"), ("|a", "|a|")] {
        // Backspace after it steps in; at the start of the slot it dissolves.
        let mut editor = typed(text);
        press(&mut editor, "right");
        press(&mut editor, "backspace");
        assert_eq!(show(&editor.root), filled);
        press(&mut editor, "home");
        press(&mut editor, "backspace");
        assert_eq!(show(&editor.root), "a");
        press(&mut editor, "ctrl-z");
        assert_eq!(show(&editor.root), filled);
        // An empty one is removed.
        press(&mut editor, "end");
        press(&mut editor, "backspace");
        press(&mut editor, "right");
        press(&mut editor, "backspace");
        assert_eq!(show(&editor.root), "");
    }
}
