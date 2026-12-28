use super::*;

fn press(editor: &mut Editor, name: &str) {
    let (control, name) = match name.strip_prefix("ctrl-") {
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
            Node::Limit { sub, body } => format!("lim({},{})", show(sub), show(body)),
        })
        .collect()
}

#[test]
fn fraction_takes_the_preceding_term() {
    assert_eq!(show(&typed("a+2x^2").root), "a+2xsup(2)");
    let mut editor = typed("a+2x");
    editor.type_char('/');
    editor.type_char('3');
    assert_eq!(show(&editor.root), "a+frac(2x,3)");
    assert_eq!(show(&typed("/1").root), "frac(1,)");
}

#[test]
fn scripts_and_fences() {
    assert_eq!(show(&typed("x_1").root), "xsub(1)");
    assert_eq!(show(&typed("(x+1)^2").root), "(x+1)sup(2)");
    assert_eq!(show(&typed("[a]+{b}").root), "[a]+{b}");
    // A closing key with no matching fence does nothing.
    assert_eq!(show(&typed("a)").root), "a");
}

#[test]
fn words_become_templates_and_undo_gives_the_letters_back() {
    assert_eq!(show(&typed("sqrtx").root), "sqrt(x)");
    assert_eq!(show(&typed("pi+inf").root), "π+∞");
    let mut editor = typed("int");
    editor.type_char('x');
    assert_eq!(show(&editor.root), "int(,,x)");
    let mut editor = typed("pi");
    editor.undo();
    assert_eq!(show(&editor.root), "pi");
}

#[test]
fn arrows_walk_through_every_slot_and_back() {
    let mut editor = typed("a/b");
    press(&mut editor, "home");
    press(&mut editor, "left");
    press(&mut editor, "left");
    press(&mut editor, "left");
    assert_eq!(editor.caret, Caret::default());
    let mut visited = vec![editor.caret.clone()];
    loop {
        press(&mut editor, "right");
        if visited.last() == Some(&editor.caret) {
            break;
        }
        visited.push(editor.caret.clone());
    }
    assert_eq!(visited.len(), 6);
    for expected in visited.iter().rev().skip(1) {
        press(&mut editor, "left");
        assert_eq!(&editor.caret, expected);
    }
}

#[test]
fn up_down_home_and_end() {
    let mut editor = typed("a/b");
    press(&mut editor, "up");
    assert_eq!(editor.caret.path, vec![(0, 0)]);
    press(&mut editor, "down");
    assert_eq!(editor.caret.path, vec![(0, 1)]);
    press(&mut editor, "home");
    assert_eq!(editor.caret.index, 0);
    press(&mut editor, "end");
    assert_eq!(editor.caret.index, 1);
    let mut editor = typed("int");
    press(&mut editor, "up");
    assert_eq!(editor.caret.path, vec![(0, 1)]);
    press(&mut editor, "down");
    assert_eq!(editor.caret.path, vec![(0, 0)]);
}

#[test]
fn tab_visits_the_empty_slots_in_order() {
    let mut editor = typed("int");
    let mut paths = Vec::new();
    for _ in 0..3 {
        press(&mut editor, "tab");
        paths.push(editor.caret.path.clone());
    }
    assert_eq!(paths, vec![vec![(0, 0)], vec![(0, 1)], vec![(0, 2)]]);
    press(&mut editor, "shift-tab");
    assert_eq!(editor.caret.path, vec![(0, 1)]);
}

#[test]
fn backspace_steps_in_then_removes_or_dissolves() {
    let mut editor = typed("x^2");
    press(&mut editor, "right");
    press(&mut editor, "backspace"); // into the exponent
    assert_eq!(show(&editor.root), "xsup(2)");
    press(&mut editor, "backspace");
    press(&mut editor, "backspace"); // the empty script goes
    assert_eq!(show(&editor.root), "x");

    let mut editor = typed("ab/cd");
    press(&mut editor, "home");
    press(&mut editor, "backspace"); // start of denominator: to the numerator
    assert_eq!(editor.caret.path, vec![(0, 0)]);
    press(&mut editor, "home");
    press(&mut editor, "backspace"); // start of numerator: dissolve
    assert_eq!(show(&editor.root), "abcd");
    assert_eq!(editor.caret, Caret::default());
}

#[test]
fn delete_works_forward() {
    let mut editor = typed("ab");
    press(&mut editor, "home");
    press(&mut editor, "delete");
    assert_eq!(show(&editor.root), "b");

    let mut editor = typed("(ab");
    press(&mut editor, "delete"); // end of the fence: dissolve
    assert_eq!(show(&editor.root), "ab");
    assert_eq!(editor.caret.index, 2);
}

#[test]
fn selection_is_replaced_wrapped_or_grown() {
    let mut editor = typed("abc");
    press(&mut editor, "shift-left");
    press(&mut editor, "shift-left");
    assert_eq!(editor.selection(), Some(1..3));
    editor.type_char('/');
    assert_eq!(show(&editor.root), "afrac(bc,)");

    let mut editor = typed("ab");
    press(&mut editor, "ctrl-a");
    editor.type_char('(');
    assert_eq!(show(&editor.root), "(ab)");
    assert_eq!(editor.caret.path, Path::new());

    let mut editor = typed("a+b");
    press(&mut editor, "ctrl-a");
    editor.type_char('^');
    assert_eq!(show(&editor.root), "(a+b)sup()");

    // Shift past the edge of a slot takes the whole template.
    let mut editor = typed("x+(a");
    press(&mut editor, "shift-left");
    press(&mut editor, "shift-left");
    assert_eq!(
        (editor.caret.path.len(), editor.selection()),
        (0, Some(2..3))
    );
    press(&mut editor, "backspace");
    assert_eq!(show(&editor.root), "x+");
}

#[test]
fn dragging_across_rows_selects_whole_templates() {
    let mut editor = typed("x+a/b");
    let inside = editor.caret.clone();
    let start = Caret::default();
    editor.drag(&start, &inside);
    assert_eq!(editor.selection(), Some(0..3));
    editor.drag(&inside, &start);
    assert_eq!(editor.selection(), Some(0..3));
    editor.drag(&inside, &inside);
    assert_eq!(editor.selection(), None);
}

#[test]
fn undo_and_redo() {
    let mut editor = typed("ab");
    press(&mut editor, "ctrl-z");
    assert_eq!(show(&editor.root), "a");
    press(&mut editor, "ctrl-y");
    assert_eq!(show(&editor.root), "ab");
    press(&mut editor, "ctrl-z");
    press(&mut editor, "ctrl-shift-z");
    assert_eq!(show(&editor.root), "ab");
    press(&mut editor, "ctrl-z");
    editor.type_char('c');
    press(&mut editor, "ctrl-y");
    assert_eq!(show(&editor.root), "ac");
}

#[test]
fn keys_type_their_text_but_shortcuts_and_controls_do_not() {
    let mut editor = Editor::default();
    let key = |name, text, control| Key {
        name,
        text,
        control,
        shift: false,
    };
    assert!(editor.key(key("6", Some("^"), false)));
    assert!(!editor.key(key("c", Some("c"), true)));
    assert!(!editor.key(key("escape", Some("\u{1b}"), false)));
    assert!(!editor.key(key("shift", None, false)));
    assert_eq!(show(&editor.root), "sup()");
}

#[test]
fn typing_replaces_the_selection() {
    let mut editor = typed("abc");
    press(&mut editor, "shift-left");
    press(&mut editor, "shift-left");
    editor.type_char('z');
    assert_eq!(show(&editor.root), "az");
}

#[test]
fn shift_right_selects() {
    let mut editor = typed("abc");
    press(&mut editor, "home");
    press(&mut editor, "shift-right");
    press(&mut editor, "shift-right");
    assert_eq!(editor.selection(), Some(0..2));
}

#[test]
fn delete_steps_into_a_filled_template() {
    let mut editor = typed("a/b");
    press(&mut editor, "right");
    press(&mut editor, "home");
    press(&mut editor, "delete");
    assert_eq!(show(&editor.root), "frac(a,b)");
    assert_eq!(
        editor.caret,
        Caret {
            path: vec![(0, 0)],
            index: 0
        }
    );
}

#[test]
fn a_second_script_continues_the_first() {
    let mut editor = typed("x^2");
    press(&mut editor, "right");
    editor.type_char('^');
    editor.type_char('3');
    assert_eq!(show(&editor.root), "xsup(23)");
}

#[test]
fn words_do_not_expand_across_a_function_name() {
    for text in ["sint", "sinf", "expi"] {
        assert_eq!(show(&typed(text).root), text);
    }
    assert_eq!(show(&typed("sinpi").root), "sinπ");
}

#[test]
fn sums_products_and_limits_open_from_their_names() {
    assert_eq!(show(&typed("sum").root), "∑(,,)");
    assert_eq!(show(&typed("prod").root), "∏(,,)");
    assert_eq!(show(&typed("lim").root), "lim(,)");
    // The caret starts in the lower slot, where the bound is written.
    assert_eq!(show(&typed("sumk=1").root), "∑(k=1,,)");
    assert_eq!(show(&typed("limx->0").root), "lim(x→0,)");
}

#[test]
fn the_new_words_follow_a_function_name() {
    assert_eq!(show(&typed("sinprod").root), "sin∏(,,)");
}

#[test]
fn typing_an_arrow() {
    assert_eq!(show(&typed("a->b").root), "a→b");
    // Undo gives back the `-` and `>` in one step.
    let mut editor = typed("a->");
    editor.undo();
    assert_eq!(show(&editor.root), "a-");
    // With a selection, `>` replaces it as any symbol does.
    let mut editor = typed("a-");
    editor.select_all();
    editor.type_char('>');
    assert_eq!(show(&editor.root), ">");
}

#[test]
fn products_and_limits_are_removed_like_sums() {
    for word in ["prod", "lim"] {
        let mut editor = typed(word);
        press(&mut editor, "backspace");
        assert_eq!(show(&editor.root), "", "{word}");
    }
}

#[test]
fn up_and_down_move_between_the_slots_of_a_sum() {
    let mut editor = typed("sumk=1");
    press(&mut editor, "up");
    assert_eq!(editor.caret.path, vec![(0, 1)]);
    press(&mut editor, "down");
    assert_eq!(editor.caret.path, vec![(0, 0)]);
    let mut editor = typed("limx->0");
    press(&mut editor, "right");
    assert_eq!(editor.caret.path, vec![(0, 1)]);
}

#[test]
fn a_fraction_stops_at_a_sum_and_a_limit() {
    let mut editor = typed("sumk=1");
    press(&mut editor, "right");
    press(&mut editor, "right");
    press(&mut editor, "right");
    assert!(editor.caret.path.is_empty());
    editor.type_char('/');
    assert_eq!(show(&editor.root), "∑(k=1,,)frac(,)");
}

#[test]
fn an_empty_sum_is_removed_by_backspace() {
    let mut editor = typed("sum");
    press(&mut editor, "backspace");
    assert_eq!(show(&editor.root), "");
}

#[test]
fn clear_empties_the_formula_and_can_be_undone() {
    let mut editor = typed("a/b+c");
    editor.clear();
    assert_eq!(show(&editor.root), "");
    assert_eq!(editor.caret, Caret::default());
    editor.undo();
    assert_eq!(show(&editor.root), "frac(a,b+c)");
}

#[test]
fn clearing_an_empty_formula_leaves_no_undo_step() {
    let mut editor = typed("x");
    editor.undo();
    editor.clear();
    editor.undo();
    editor.redo();
    assert_eq!(show(&editor.root), "x");
}
