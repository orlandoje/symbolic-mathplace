use super::*;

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
