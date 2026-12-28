//! A matrix: aligned columns and rows inside stretched brackets.

use ttf_parser::math;

use crate::layout::engine::{Engine, NodeCx};
use crate::layout::{Layout, MatrixBox};
use crate::model::Row;

impl Engine<'_> {
    pub(in crate::layout) fn matrix(&self, cx: &NodeCx, cols: &usize, cells: &[Row]) -> Layout {
        let size = cx.size;
        let child = |row: &Row, size: f32, slot: usize| cx.child(self, row, size, slot);
        let c = self.constants;
        let units = |v: math::MathValue| self.px(v.value as i32, size);
        let axis = units(c.axis_height());
        let (path, index) = (cx.path, cx.index);
        let layouts: Vec<Layout> = cells
            .iter()
            .enumerate()
            .map(|(i, cell)| child(cell, size, i))
            .collect();
        let rows = cells.len() / cols;
        let column_gap = size;
        let row_gap = size * 0.4;
        let widths: Vec<f32> = (0..*cols)
            .map(|c| {
                (0..rows)
                    .map(|r| layouts[r * cols + c].width)
                    .fold(0.0, f32::max)
            })
            .collect();
        let heights: Vec<(f32, f32)> = (0..rows)
            .map(|r| {
                (0..*cols).fold((0.0f32, 0.0f32), |(a, d), c| {
                    let cell = &layouts[r * cols + c];
                    (a.max(cell.ascent), d.max(cell.descent))
                })
            })
            .collect();
        let total: f32 =
            heights.iter().map(|(a, d)| a + d).sum::<f32>() + row_gap * (rows - 1) as f32;
        // The grid is centered on the math axis, like a fraction.
        let mut y = -(axis + total / 2.0);
        let mut grid = Layout::default();
        let mut layouts = layouts.into_iter();
        for (ascent, descent) in &heights {
            let baseline = y + ascent;
            let mut x = 0.0;
            for column in &widths {
                let cell = layouts.next().expect("a cell per slot");
                let cell_x = x + (column - cell.width) / 2.0;
                grid.place(cell, cell_x, baseline);
                x += column + column_gap;
            }
            grid.width = x - column_gap;
            y += ascent + descent + row_gap;
        }
        let mut out = self.fenced('(', grid, size, axis);
        out.matrices.push(MatrixBox {
            at: (path.clone(), index),
            rows,
            cols: *cols,
            x: 0.0,
            y: -out.ascent,
            width: out.width,
            height: out.ascent + out.descent,
        });
        out
    }
}
