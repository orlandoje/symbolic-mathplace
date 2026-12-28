//! Math layout: formula tree + OpenType MATH font -> positioned glyphs, rules and caret slots.
//! Coordinates are in pixels, y grows downward, and y = 0 is the baseline of the outer row.

use std::ops::Range;

use crate::editor::{MatrixAt, MatrixOp};
use crate::model::{Caret, Path};

/// The thinnest a line is drawn, in pixels: at small sizes a hair-thin fraction bar
/// or root bar would not show at all.
const MIN_RULE: f32 = 1.0;

pub const FONT: &[u8] = include_bytes!("../../assets/fonts/STIXTwoMath-Regular.otf");
#[derive(Debug, Clone)]
pub struct Glyph {
    pub id: u16,
    pub x: f32,
    pub y: f32,
    pub size: f32,
}

#[derive(Debug, Clone)]
pub struct Rule {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

/// The clickable area of one row, with one caret stop before each node and one at the end.
#[derive(Debug, Clone)]
pub struct Slot {
    pub path: Path,
    pub baseline: f32,
    pub ascent: f32,
    pub descent: f32,
    pub stops: Vec<f32>,
    pub left: f32,
    pub right: f32,
    /// How far outside the row a click still counts as inside it.
    pub reach: f32,
}

#[derive(Default, Debug)]
pub struct Layout {
    pub width: f32,
    pub ascent: f32,
    pub descent: f32,
    pub glyphs: Vec<Glyph>,
    pub rules: Vec<Rule>,
    pub slots: Vec<Slot>,
    /// Boxes marking empty slots.
    pub placeholders: Vec<Rule>,
    /// Where each matrix is, for its row and column buttons.
    pub matrices: Vec<MatrixBox>,
}

mod engine;
mod handles;
mod nodes;
mod stretch;
#[cfg(test)]
mod tests;

pub use engine::Engine;
pub use handles::{HANDLE, Handle, MatrixBox};

impl Layout {
    /// Appends `child` with its origin at (dx, dy), as child `slot` of node `node`.
    fn place(&mut self, child: Layout, dx: f32, dy: f32) {
        self.width = self.width.max(dx + child.width);
        self.ascent = self.ascent.max(child.ascent - dy);
        self.descent = self.descent.max(child.descent + dy);
        self.glyphs.extend(child.glyphs.into_iter().map(|mut g| {
            g.x += dx;
            g.y += dy;
            g
        }));
        self.rules.extend(child.rules.into_iter().map(|mut r| {
            r.x += dx;
            r.y += dy;
            r
        }));
        self.placeholders
            .extend(child.placeholders.into_iter().map(|mut r| {
                r.x += dx;
                r.y += dy;
                r
            }));
        self.matrices
            .extend(child.matrices.into_iter().map(|mut m| {
                m.x += dx;
                m.y += dy;
                m
            }));
        self.slots.extend(child.slots.into_iter().map(|mut s| {
            s.baseline += dy;
            s.left += dx;
            s.right += dx;
            s.stops.iter_mut().for_each(|x| *x += dx);
            s
        }));
    }

    /// The buttons to show now: those of the matrix the caret is in, and of any matrix the
    /// pointer (in layout coordinates) is near.
    pub fn active_handles(
        &self,
        caret: Option<&MatrixAt>,
        pointer: Option<(f32, f32)>,
    ) -> Vec<(MatrixAt, Handle)> {
        self.matrices
            .iter()
            .filter(|m| caret == Some(&m.at) || pointer.is_some_and(|(x, y)| m.is_near(x, y)))
            .flat_map(|m| m.handles().into_iter().map(|h| (m.at.clone(), h)))
            .collect()
    }

    /// Finds the caret position for a click: the smallest slot under the point
    /// (or the nearest one), then the closest stop in it.
    pub fn hit(&self, x: f32, y: f32) -> Option<Caret> {
        let distance = |s: &Slot| {
            let dx = (s.left - x).max(x - s.right).max(0.0);
            let dy = (s.baseline - s.ascent - y)
                .max(y - s.baseline - s.descent)
                .max(0.0);
            (dx.hypot(dy) - s.reach).max(0.0)
        };
        let area = |s: &Slot| (s.right - s.left) * (s.ascent + s.descent);
        let slot = self.slots.iter().min_by(|a, b| {
            distance(a)
                .total_cmp(&distance(b))
                .then(area(a).total_cmp(&area(b)))
        })?;
        let (index, _) = slot
            .stops
            .iter()
            .enumerate()
            .min_by(|a, b| (a.1 - x).abs().total_cmp(&(b.1 - x).abs()))?;
        Some(Caret {
            path: slot.path.clone(),
            index,
        })
    }

    /// The highlight for a selected range as (left, right, top, bottom).
    pub fn selection_box(&self, path: &Path, range: Range<usize>) -> Option<(f32, f32, f32, f32)> {
        let slot = self.slots.iter().find(|s| s.path == *path)?;
        Some((
            *slot.stops.get(range.start)?,
            *slot.stops.get(range.end)?,
            slot.baseline - slot.ascent,
            slot.baseline + slot.descent,
        ))
    }

    /// The caret line as (x, top, bottom).
    pub fn caret_line(&self, caret: &Caret) -> Option<(f32, f32, f32)> {
        let slot = self.slots.iter().find(|s| s.path == caret.path)?;
        let x = *slot.stops.get(caret.index)?;
        Some((x, slot.baseline - slot.ascent, slot.baseline + slot.descent))
    }
}
