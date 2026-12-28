//! The row and column buttons beside a matrix.

use super::*;

/// A matrix's place in the layout: the row that holds it, its index there, and its box.
#[derive(Debug, Clone)]
pub struct MatrixBox {
    pub at: MatrixAt,
    pub rows: usize,
    pub cols: usize,
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

/// A row or column button beside a matrix.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Handle {
    pub x: f32,
    pub y: f32,
    pub size: f32,
    pub op: MatrixOp,
}

/// Side of a handle, and the gap between handles and to the matrix.
pub const HANDLE: f32 = 18.0;
const HANDLE_GAP: f32 = 4.0;

impl MatrixBox {
    /// The four buttons: add and remove a column to the right (stacked), add and remove
    /// a row below (side by side). A removal that would empty the matrix is left out.
    pub fn handles(&self) -> Vec<Handle> {
        let right = self.x + self.width + HANDLE_GAP;
        let middle = self.y + self.height / 2.0;
        let below = self.y + self.height + HANDLE_GAP;
        let center = self.x + self.width / 2.0;
        let mut handles = vec![
            Handle {
                x: right,
                y: middle + HANDLE_GAP / 2.0,
                size: HANDLE,
                op: MatrixOp::AddColumn(self.cols),
            },
            Handle {
                x: center + HANDLE_GAP / 2.0,
                y: below,
                size: HANDLE,
                op: MatrixOp::AddRow(self.rows),
            },
        ];
        if self.cols > 1 {
            handles.push(Handle {
                x: right,
                y: middle - HANDLE - HANDLE_GAP / 2.0,
                size: HANDLE,
                op: MatrixOp::RemoveColumn(self.cols - 1),
            });
        }
        if self.rows > 1 {
            handles.push(Handle {
                x: center - HANDLE - HANDLE_GAP / 2.0,
                y: below,
                size: HANDLE,
                op: MatrixOp::RemoveRow(self.rows - 1),
            });
        }
        handles
    }

    /// Whether `(x, y)` is near enough to the matrix, handles included, to show them.
    pub fn is_near(&self, x: f32, y: f32) -> bool {
        let margin = HANDLE + 2.0 * HANDLE_GAP;
        x >= self.x - HANDLE_GAP
            && x <= self.x + self.width + margin
            && y >= self.y - HANDLE_GAP
            && y <= self.y + self.height + margin
    }
}
