//! Matrix editing: adding and removing rows and columns.

use super::*;

/// A change to a matrix's shape, by absolute position: rows and columns count from 0.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum MatrixOp {
    /// Inserts an empty row so that it becomes row `at` (`at == rows` appends).
    AddRow(usize),
    AddColumn(usize),
    RemoveRow(usize),
    RemoveColumn(usize),
}

/// The same changes, relative to the cell the caret is in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Relative {
    RowBelow,
    RowAbove,
    ColumnRight,
    ColumnLeft,
    /// The cell's own row or column.
    RemoveRow,
    RemoveColumn,
    /// The neighbouring row or column in the direction of the arrow.
    RemoveRowAbove,
    RemoveRowBelow,
    RemoveColumnLeft,
    RemoveColumnRight,
}

/// Where a matrix is: the row that holds it (a path) and its index there.
pub type MatrixAt = (Path, usize);

impl Editor {
    /// Puts an empty matrix at the caret, with the caret in its first cell.
    pub fn insert_matrix(&mut self, rows: usize, cols: usize) {
        self.save();
        self.take_selection();
        self.enter(Node::matrix(rows.max(1), cols.max(1)), 0);
    }

    /// The nearest matrix around the caret, and the row and column of the cell it is in.
    pub fn matrix_at_caret(&self) -> Option<(MatrixAt, usize, usize)> {
        for depth in (0..self.caret.path.len()).rev() {
            let (index, cell) = self.caret.path[depth];
            let path = self.caret.path[..depth].to_vec();
            if let Node::Matrix { cols, .. } = &row_at(&self.root, &path)[index] {
                return Some(((path, index), cell / cols, cell % cols));
            }
        }
        None
    }

    /// Applies a change relative to the current cell; false if the caret is in no matrix
    /// or the change is not possible.
    pub fn matrix_relative(&mut self, change: Relative) -> bool {
        let Some((at, row, col)) = self.matrix_at_caret() else {
            return false;
        };
        let op = match change {
            Relative::RowBelow => MatrixOp::AddRow(row + 1),
            Relative::RowAbove => MatrixOp::AddRow(row),
            Relative::ColumnRight => MatrixOp::AddColumn(col + 1),
            Relative::ColumnLeft => MatrixOp::AddColumn(col),
            Relative::RemoveRow => MatrixOp::RemoveRow(row),
            Relative::RemoveColumn => MatrixOp::RemoveColumn(col),
            // Nothing is there past the edge.
            Relative::RemoveRowAbove if row == 0 => return false,
            Relative::RemoveRowAbove => MatrixOp::RemoveRow(row - 1),
            Relative::RemoveRowBelow => MatrixOp::RemoveRow(row + 1),
            Relative::RemoveColumnLeft if col == 0 => return false,
            Relative::RemoveColumnLeft => MatrixOp::RemoveColumn(col - 1),
            Relative::RemoveColumnRight => MatrixOp::RemoveColumn(col + 1),
        };
        self.matrix_op(&at, op)
    }

    /// Reshapes the matrix at `at`; false if it is not there or the change is impossible
    /// (a matrix keeps at least one row and one column).
    pub fn matrix_op(&mut self, at: &MatrixAt, op: MatrixOp) -> bool {
        let (path, index) = at;
        let Some(Node::Matrix { cols, cells }) = row_at(&self.root, path).get(*index) else {
            return false;
        };
        let (rows, cols) = (cells.len() / cols, *cols);
        let valid = match op {
            MatrixOp::AddRow(r) => r <= rows,
            MatrixOp::AddColumn(c) => c <= cols,
            MatrixOp::RemoveRow(r) => r < rows && rows > 1,
            MatrixOp::RemoveColumn(c) => c < cols && cols > 1,
        };
        if !valid {
            return false;
        }
        self.save();
        self.anchor = None;
        let Node::Matrix {
            cols: new_cols,
            cells,
        } = &mut row_at_mut(&mut self.root, path)[*index]
        else {
            unreachable!()
        };
        let mut grid: Vec<Vec<Row>> = cells.chunks(cols).map(<[Row]>::to_vec).collect();
        match op {
            MatrixOp::AddRow(r) => grid.insert(r, vec![Row::new(); cols]),
            MatrixOp::AddColumn(c) => grid.iter_mut().for_each(|row| row.insert(c, Row::new())),
            MatrixOp::RemoveRow(r) => drop(grid.remove(r)),
            MatrixOp::RemoveColumn(c) => grid.iter_mut().for_each(|row| drop(row.remove(c))),
        }
        *new_cols = grid[0].len();
        let (new_rows, new_cols_value) = (grid.len(), *new_cols);
        *cells = grid.into_iter().flatten().collect();

        // Keep the caret in the cell it was in, if that cell is still there.
        let depth = path.len();
        if self.caret.path.len() > depth
            && self.caret.path[..depth] == path[..]
            && self.caret.path[depth].0 == *index
        {
            let cell = self.caret.path[depth].1;
            let (r, c) = (cell / cols, cell % cols);
            let (mut r2, mut c2, mut gone) = (r, c, false);
            match op {
                MatrixOp::AddRow(at) if r >= at => r2 += 1,
                MatrixOp::AddColumn(at) if c >= at => c2 += 1,
                MatrixOp::RemoveRow(at) if r > at => r2 -= 1,
                MatrixOp::RemoveRow(at) if r == at => {
                    r2 = at.min(new_rows - 1);
                    gone = true;
                }
                MatrixOp::RemoveColumn(at) if c > at => c2 -= 1,
                MatrixOp::RemoveColumn(at) if c == at => {
                    c2 = at.min(new_cols_value - 1);
                    gone = true;
                }
                _ => {}
            }
            self.caret.path[depth].1 = r2 * new_cols_value + c2;
            if gone {
                // What the caret was inside has been removed.
                self.caret.path.truncate(depth + 1);
                self.caret.index = 0;
            }
        }
        true
    }
}

/// Alt + arrows add a row or column next to the cell; with Shift they remove the row or
/// column next to the cell's on that side.
pub(super) fn alt_chord(key: &Key) -> Option<Relative> {
    Some(match (key.name, key.shift) {
        ("down", false) => Relative::RowBelow,
        ("up", false) => Relative::RowAbove,
        ("right", false) => Relative::ColumnRight,
        ("left", false) => Relative::ColumnLeft,
        ("up", true) => Relative::RemoveRowAbove,
        ("down", true) => Relative::RemoveRowBelow,
        ("left", true) => Relative::RemoveColumnLeft,
        ("right", true) => Relative::RemoveColumnRight,
        _ => return None,
    })
}
