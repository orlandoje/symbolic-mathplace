//! The matrix size picker's state, apart from how it is drawn.

/// The size picker the toolbar's Matrix button opens.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MatrixPicker {
    pub rows: usize,
    pub cols: usize,
}

#[derive(Debug, PartialEq)]
pub enum PickerOutcome {
    Stay,
    Close,
    Insert { rows: usize, cols: usize },
}

impl MatrixPicker {
    /// The most rows or columns it offers; a matrix can be grown further after it is inserted.
    pub const MAX: usize = 8;

    /// The pointer is over the cell at `row`, `col` (from 0): the size reaches it.
    pub fn hover(&mut self, row: usize, col: usize) {
        self.rows = (row + 1).clamp(1, Self::MAX);
        self.cols = (col + 1).clamp(1, Self::MAX);
    }

    pub fn key(&mut self, key: &str) -> PickerOutcome {
        match key {
            "escape" => return PickerOutcome::Close,
            "enter" => {
                return PickerOutcome::Insert {
                    rows: self.rows,
                    cols: self.cols,
                };
            }
            "up" => self.rows = self.rows.saturating_sub(1).max(1),
            "down" => self.rows = (self.rows + 1).min(Self::MAX),
            "left" => self.cols = self.cols.saturating_sub(1).max(1),
            "right" => self.cols = (self.cols + 1).min(Self::MAX),
            _ => {}
        }
        PickerOutcome::Stay
    }
}

impl Default for MatrixPicker {
    /// The same as typing `mat`.
    fn default() -> Self {
        Self { rows: 2, cols: 2 }
    }
}
