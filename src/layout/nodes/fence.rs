//! Brackets stretched to the height of what they hold.

use ttf_parser::math;

use crate::layout::Layout;
use crate::layout::engine::{Engine, NodeCx};
use crate::model::{Row, closing};

impl Engine<'_> {
    pub(in crate::layout) fn fence(&self, cx: &NodeCx, open: &char, body: &Row) -> Layout {
        let size = cx.size;
        let child = |row: &Row, size: f32, slot: usize| cx.child(self, row, size, slot);
        let c = self.constants;
        let units = |v: math::MathValue| self.px(v.value as i32, size);
        let axis = units(c.axis_height());
        let body = child(body, size, 0);
        self.fenced(*open, body, size, axis)
    }

    /// `body` between a pair of brackets stretched to its height.
    pub(in crate::layout) fn fenced(
        &self,
        open: char,
        body: Layout,
        size: f32,
        axis: f32,
    ) -> Layout {
        let target = 1.9 * (body.ascent - axis).max(body.descent + axis);
        let fence = |ch: char| {
            let base = self.glyph_id(ch);
            let plain = self.glyph(base, size);
            if target <= plain.ascent + plain.descent {
                return (plain, 0.0);
            }
            let (sign, _) = self.stretch(base, target, size);
            let shift = (sign.ascent - sign.descent) / 2.0 - axis;
            (sign, shift)
        };
        let (left, left_dy) = fence(open);
        let (right, right_dy) = fence(closing(open));
        let body_x = left.width;
        let right_x = body_x + body.width;
        let mut out = Layout::default();
        out.place(left, 0.0, left_dy);
        out.place(body, body_x, 0.0);
        out.place(right, right_x, right_dy);
        out
    }
}
