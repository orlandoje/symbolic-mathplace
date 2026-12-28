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
            Node::Matrix { cols, cells } => format!(
                "mat{cols}({})",
                cells.iter().map(show).collect::<Vec<_>>().join(";")
            ),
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
        alt: false,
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

fn grid(editor: &Editor) -> (usize, usize) {
    match &editor.root[..] {
        [Node::Matrix { cols, cells }] => (cells.len() / cols, *cols),
        other => panic!("not one matrix: {other:?}"),
    }
}

/// A 2x2 matrix holding 1 2 / 3 4, with the caret in the first cell.
fn filled() -> Editor {
    let mut editor = Editor::default();
    editor.insert_matrix(2, 2);
    for (i, digit) in "1234".chars().enumerate() {
        editor.caret.path = vec![(0, i)];
        editor.caret.index = 0;
        editor.type_char(digit);
    }
    editor.caret = Caret {
        path: vec![(0, 0)],
        index: 1,
    };
    editor
}

#[test]
fn typing_mat_opens_a_two_by_two_matrix() {
    let editor = typed("mat");
    assert_eq!(show(&editor.root), "mat2(;;;)");
    assert_eq!(editor.caret.path, vec![(0, 0)]);
    // Undoing the expansion gives back the letters.
    let mut editor = typed("mat");
    editor.undo();
    assert_eq!(show(&editor.root), "mat");
}

#[test]
fn a_matrix_of_any_size_can_be_inserted() {
    let mut editor = Editor::default();
    editor.insert_matrix(3, 4);
    assert_eq!(grid(&editor), (3, 4));
    assert_eq!(editor.caret.path, vec![(0, 0)]);
    editor.undo();
    assert!(editor.root.is_empty());
    // Zero is not a size.
    editor.insert_matrix(0, 0);
    assert_eq!(grid(&editor), (1, 1));
}

#[test]
fn arrows_walk_the_cells_in_reading_order_and_up_down_go_by_row() {
    let mut editor = filled();
    press(&mut editor, "right");
    assert_eq!(editor.caret.path, vec![(0, 1)]);
    press(&mut editor, "down");
    assert_eq!(editor.caret.path, vec![(0, 3)]);
    press(&mut editor, "up");
    assert_eq!(editor.caret.path, vec![(0, 1)]);
    editor.caret.path = vec![(0, 0)];
    press(&mut editor, "down");
    assert_eq!(editor.caret.path, vec![(0, 2)]);
    // Down from the last row leaves the matrix's rows alone.
    press(&mut editor, "down");
    assert_eq!(editor.caret.path, vec![(0, 2)]);
}

#[test]
fn tab_visits_empty_cells() {
    let mut editor = typed("mat");
    press(&mut editor, "tab");
    assert_eq!(editor.caret.path, vec![(0, 1)]);
}

#[test]
fn alt_arrows_add_rows_and_columns_next_to_the_cell() {
    let mut editor = filled();
    press(&mut editor, "alt-down");
    assert_eq!(grid(&editor), (3, 2));
    assert_eq!(show(&editor.root), "mat2(1;2;;;3;4)");
}

#[test]
fn a_row_is_added_below_or_above_and_the_caret_stays_in_its_cell() {
    let mut editor = filled();
    editor.caret.path = vec![(0, 3)];
    editor.caret.index = 1;
    press(&mut editor, "alt-down");
    assert_eq!(show(&editor.root), "mat2(1;2;3;4;;)");
    assert_eq!(editor.caret.path, vec![(0, 3)]);
    press(&mut editor, "alt-up");
    assert_eq!(show(&editor.root), "mat2(1;2;;;3;4;;)");
    // The caret followed its cell (4) down to row 2.
    assert_eq!(editor.caret.path, vec![(0, 5)]);
}

#[test]
fn a_column_is_added_right_or_left() {
    let mut editor = filled();
    press(&mut editor, "alt-right");
    assert_eq!(show(&editor.root), "mat3(1;;2;3;;4)");
    assert_eq!(editor.caret.path, vec![(0, 0)]);
    press(&mut editor, "alt-left");
    assert_eq!(show(&editor.root), "mat4(;1;;2;;3;;4)");
    // The caret followed the 1.
    assert_eq!(editor.caret.path, vec![(0, 1)]);
}

#[test]
fn shift_arrows_remove_the_neighbour_in_that_direction() {
    // 3x3 holding 1..9; the caret in the middle cell (5).
    let mut editor = Editor::default();
    editor.insert_matrix(3, 3);
    for (i, digit) in "123456789".chars().enumerate() {
        editor.caret.path = vec![(0, i)];
        editor.caret.index = 0;
        editor.type_char(digit);
    }
    editor.caret = Caret {
        path: vec![(0, 4)],
        index: 1,
    };
    press(&mut editor, "alt-shift-up");
    assert_eq!(show(&editor.root), "mat3(4;5;6;7;8;9)");
    // The caret followed its cell (5) up a row.
    assert_eq!(editor.caret.path, vec![(0, 1)]);
    press(&mut editor, "alt-shift-down");
    assert_eq!(show(&editor.root), "mat3(4;5;6)");
    press(&mut editor, "alt-shift-left");
    assert_eq!(show(&editor.root), "mat2(5;6)");
    assert_eq!(editor.caret.path, vec![(0, 0)]);
    press(&mut editor, "alt-shift-right");
    assert_eq!(show(&editor.root), "mat1(5)");
}

#[test]
fn nothing_is_removed_past_the_edge_or_when_one_is_left() {
    let mut editor = filled();
    editor.caret.path = vec![(0, 0)];
    // The first row has nothing above it; the first column nothing to its left.
    press(&mut editor, "alt-shift-up");
    press(&mut editor, "alt-shift-left");
    assert_eq!(show(&editor.root), "mat2(1;2;3;4)");
    // The last row has nothing below it.
    editor.caret.path = vec![(0, 3)];
    press(&mut editor, "alt-shift-down");
    press(&mut editor, "alt-shift-right");
    assert_eq!(show(&editor.root), "mat2(1;2;3;4)");
    // Removing the one neighbour leaves one row; then there is none to remove.
    editor.caret.path = vec![(0, 0)];
    press(&mut editor, "alt-shift-down");
    assert_eq!(grid(&editor), (1, 2));
    press(&mut editor, "alt-shift-down");
    assert_eq!(grid(&editor), (1, 2));
}

#[test]
fn the_cells_own_row_and_column_can_be_removed_from_the_palette() {
    let mut editor = filled();
    editor.caret.path = vec![(0, 0)];
    assert!(editor.matrix_relative(Relative::RemoveRow));
    assert_eq!(show(&editor.root), "mat2(3;4)");
    // The caret moved to the row that took its place.
    assert_eq!(editor.caret.path, vec![(0, 0)]);
    assert!(editor.matrix_relative(Relative::RemoveColumn));
    assert_eq!(grid(&editor), (1, 1));
    // One row and column always stay.
    assert!(!editor.matrix_relative(Relative::RemoveRow));
}

#[test]
fn matrix_changes_can_be_undone() {
    let mut editor = filled();
    let before = show(&editor.root);
    press(&mut editor, "alt-down");
    press(&mut editor, "alt-right");
    editor.undo();
    editor.undo();
    assert_eq!(show(&editor.root), before);
}

#[test]
fn the_alt_chords_do_nothing_outside_a_matrix() {
    let mut editor = typed("x");
    let before = show(&editor.root);
    let handled = editor.key(Key {
        name: "down",
        text: None,
        control: false,
        shift: false,
        alt: true,
    });
    assert!(!handled);
    assert_eq!(show(&editor.root), before);
}

#[test]
fn a_matrix_inside_a_cell_is_reshaped_on_its_own() {
    let mut editor = Editor::default();
    editor.insert_matrix(1, 1);
    editor.insert_matrix(1, 1);
    assert_eq!(editor.caret.path, vec![(0, 0), (0, 0)]);
    press(&mut editor, "alt-down");
    assert_eq!(show(&editor.root), "mat1(mat1(;))");
    editor.caret.path = vec![(0, 0), (0, 0)];
    press(&mut editor, "alt-down");
    assert_eq!(show(&editor.root), "mat1(mat1(;;))");
}

#[test]
fn handles_add_and_remove_at_the_end() {
    let mut editor = filled();
    let at = (Vec::new(), 0);
    assert!(editor.matrix_op(&at, MatrixOp::AddColumn(2)));
    assert!(editor.matrix_op(&at, MatrixOp::AddRow(2)));
    assert_eq!(grid(&editor), (3, 3));
    assert!(editor.matrix_op(&at, MatrixOp::RemoveRow(2)));
    assert!(editor.matrix_op(&at, MatrixOp::RemoveColumn(2)));
    assert_eq!(show(&editor.root), "mat2(1;2;3;4)");
    assert!(!editor.matrix_op(&at, MatrixOp::AddRow(5)), "past the end");
    assert!(
        !editor.matrix_op(&(Vec::new(), 7), MatrixOp::AddRow(0)),
        "no such matrix"
    );
}

#[test]
fn backspace_on_an_empty_matrix_removes_it_and_a_filled_one_keeps_its_contents() {
    let mut editor = typed("mat");
    press(&mut editor, "backspace");
    assert_eq!(show(&editor.root), "");
    let mut editor = filled();
    editor.caret.path = vec![(0, 0)];
    editor.caret.index = 0;
    press(&mut editor, "backspace");
    assert_eq!(show(&editor.root), "1234");
}

#[test]
fn a_matrix_is_a_value_a_fraction_can_take() {
    let mut editor = typed("mat");
    press(&mut editor, "alt-down");
    editor.caret = Caret {
        path: vec![],
        index: 1,
    };
    editor.type_char('/');
    assert_eq!(show(&editor.root), "frac(mat2(;;;;;),)");
}

#[test]
fn other_alt_keys_are_left_alone() {
    let mut editor = typed("mat");
    let handled = editor.key(Key {
        name: "x",
        text: Some("x"),
        control: false,
        shift: false,
        alt: true,
    });
    // Not a matrix chord: it reaches the normal path, which types the text.
    assert!(handled);
    assert_eq!(show(&editor.root), "mat2(x;;;)");
}
