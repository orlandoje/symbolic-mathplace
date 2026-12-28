use crate::layout::*;
use crate::model::{Node, Row};

const SIZE: f32 = 48.0;

fn syms(s: &str) -> Row {
    s.chars().map(Node::Sym).collect()
}

fn matrix(rows: usize, cols: usize, cell: &str) -> Row {
    vec![Node::Matrix {
        cols,
        cells: vec![syms(cell); rows * cols],
    }]
}

fn slot<'a>(l: &'a Layout, path: &[(usize, usize)]) -> &'a Slot {
    l.slots.iter().find(|s| s.path == path).unwrap()
}

#[test]
fn cells_form_aligned_rows_and_columns() {
    let engine = Engine::new(FONT).unwrap();
    let l = engine.layout(&matrix(2, 3, "x"), SIZE);
    let at = |i| slot(&l, &[(0, i)]);
    // Same row: same baseline, left to right.
    assert_eq!(at(0).baseline, at(1).baseline);
    assert!(at(0).left < at(1).left && at(1).left < at(2).left);
    // Same column: same left edge, top to bottom.
    assert_eq!(at(0).left, at(3).left);
    assert!(at(0).baseline < at(3).baseline);
}

#[test]
fn a_column_is_as_wide_as_its_widest_cell_and_cells_are_centered() {
    let engine = Engine::new(FONT).unwrap();
    let row = vec![Node::Matrix {
        cols: 1,
        cells: vec![syms("xxxx"), syms("x")],
    }];
    let l = engine.layout(&row, SIZE);
    let (wide, narrow) = (slot(&l, &[(0, 0)]), slot(&l, &[(0, 1)]));
    let center = |s: &Slot| (s.left + s.right) / 2.0;
    assert!((center(wide) - center(narrow)).abs() < 0.5);
}

#[test]
fn the_grid_sits_on_the_math_axis_inside_stretched_brackets() {
    let engine = Engine::new(FONT).unwrap();
    let l = engine.layout(&matrix(3, 2, "x"), SIZE);
    let first = slot(&l, &[(0, 0)]);
    let last = slot(&l, &[(0, 4)]);
    // Roughly centered on the baseline's axis: not all above or all below.
    assert!(first.baseline < 0.0 && last.baseline > -SIZE * 0.5);
    // The brackets reach past the first and last rows.
    assert!(l.ascent >= first.baseline.abs() && l.descent >= last.baseline - SIZE * 0.1);
    let plain = engine.layout(&syms("x"), SIZE);
    assert!(l.ascent + l.descent > 2.0 * (plain.ascent + plain.descent));
}

#[test]
fn a_matrix_reports_its_box_and_shape() {
    let engine = Engine::new(FONT).unwrap();
    let mut row = syms("a");
    row.extend(matrix(2, 3, "x"));
    let l = engine.layout(&row, SIZE);
    assert_eq!(l.matrices.len(), 1);
    let m = &l.matrices[0];
    assert_eq!((m.rows, m.cols, m.at.1), (2, 3, 1));
    // It starts after the `a` and covers the cells.
    assert!(m.x > 0.0);
    let cell = slot(&l, &[(1, 5)]);
    assert!(cell.right <= m.x + m.width && cell.left >= m.x);
    assert!(m.y < cell.baseline - cell.ascent + 1.0);
}

#[test]
fn a_nested_matrix_is_found_where_it_is() {
    let engine = Engine::new(FONT).unwrap();
    let inner = matrix(1, 1, "x");
    let outer = vec![Node::Matrix {
        cols: 1,
        cells: vec![inner],
    }];
    let l = engine.layout(&outer, SIZE);
    assert_eq!(l.matrices.len(), 2);
    let paths: Vec<_> = l.matrices.iter().map(|m| m.at.0.clone()).collect();
    assert!(paths.contains(&vec![]) && paths.contains(&vec![(0, 0)]));
}

#[test]
fn handles_add_at_the_end_and_remove_only_when_something_stays() {
    let engine = Engine::new(FONT).unwrap();
    let ops = |rows, cols| {
        let l = engine.layout(&matrix(rows, cols, "x"), SIZE);
        l.matrices[0]
            .handles()
            .iter()
            .map(|h| h.op)
            .collect::<Vec<_>>()
    };
    let one = ops(1, 1);
    assert_eq!(one, [MatrixOp::AddColumn(1), MatrixOp::AddRow(1)]);
    let big = ops(2, 3);
    assert!(big.contains(&MatrixOp::AddColumn(3)) && big.contains(&MatrixOp::AddRow(2)));
    assert!(big.contains(&MatrixOp::RemoveColumn(2)) && big.contains(&MatrixOp::RemoveRow(1)));
}

#[test]
fn handles_sit_outside_the_matrix_and_do_not_overlap() {
    let engine = Engine::new(FONT).unwrap();
    let l = engine.layout(&matrix(2, 2, "x"), SIZE);
    let m = &l.matrices[0];
    let handles = m.handles();
    for h in &handles {
        let inside =
            h.x < m.x + m.width && h.x + h.size > m.x && h.y < m.y + m.height && h.y + h.size > m.y;
        assert!(!inside, "{h:?} overlaps the matrix");
    }
    for (i, a) in handles.iter().enumerate() {
        for b in &handles[i + 1..] {
            let overlap = a.x < b.x + b.size
                && b.x < a.x + a.size
                && a.y < b.y + b.size
                && b.y < a.y + a.size;
            assert!(!overlap, "{a:?} overlaps {b:?}");
        }
    }
    // The handles count as near the matrix; far away does not.
    assert!(
        handles
            .iter()
            .all(|h| m.is_near(h.x + h.size / 2.0, h.y + h.size / 2.0))
    );
    assert!(!m.is_near(m.x + m.width + 200.0, m.y));
}

#[test]
fn handles_show_for_the_caret_matrix_or_the_one_under_the_pointer() {
    let engine = Engine::new(FONT).unwrap();
    let mut row = matrix(2, 2, "x");
    row.extend(matrix(2, 2, "y"));
    let l = engine.layout(&row, SIZE);
    let (first, second) = (&l.matrices[0], &l.matrices[1]);
    // Nothing near, nothing shown.
    assert!(l.active_handles(None, None).is_empty());
    assert!(l.active_handles(None, Some((-500.0, -500.0))).is_empty());
    // The caret's matrix shows its handles wherever the pointer is.
    let shown = l.active_handles(Some(&first.at), None);
    assert!(shown.iter().all(|(at, _)| *at == first.at) && shown.len() == 4);
    // The pointer over the second matrix shows the second's.
    let over = (
        second.x + second.width / 2.0,
        second.y + second.height / 2.0,
    );
    let shown = l.active_handles(None, Some(over));
    assert!(shown.iter().all(|(at, _)| *at == second.at) && !shown.is_empty());
}

#[test]
fn clicking_a_cell_puts_the_caret_in_it() {
    let engine = Engine::new(FONT).unwrap();
    let l = engine.layout(&matrix(2, 2, "x"), SIZE);
    let cell = slot(&l, &[(0, 3)]);
    let caret = l
        .hit(
            (cell.left + cell.right) / 2.0,
            cell.baseline - cell.ascent / 2.0,
        )
        .unwrap();
    assert_eq!(caret.path, vec![(0, 3)]);
}
