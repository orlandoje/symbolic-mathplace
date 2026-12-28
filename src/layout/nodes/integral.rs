//! An integral: the stretched sign, its bounds and the body.

use ttf_parser::math;

use crate::layout::Layout;
use crate::layout::engine::{Engine, NodeCx};
use crate::model::Row;

impl Engine<'_> {
    pub(in crate::layout) fn integral(
        &self,
        cx: &NodeCx,
        lower: &Row,
        upper: &Row,
        body: &Row,
    ) -> Layout {
        let size = cx.size;
        let child = |row: &Row, size: f32, slot: usize| cx.child(self, row, size, slot);
        let c = self.constants;
        let units = |v: math::MathValue| self.px(v.value as i32, size);
        let axis = units(c.axis_height());
        let script = size * c.script_percent_scale_down() as f32 / 100.0;
        let body = child(body, size, 2);
        let lower = child(lower, script, 0);
        let upper = child(upper, script, 1);
        // The sign is centered on the math axis and must cover the body.
        let target = self
            .px(c.display_operator_min_height() as i32, size)
            .max(2.0 * (body.ascent - axis).max(body.descent + axis));
        let base = self.glyph_id('∫');
        let (sign, italic_correction) = self.stretch(base, target, size);
        let shift = (sign.ascent - sign.descent) / 2.0 - axis;
        let top = shift - sign.ascent;
        let bottom = shift + sign.descent;
        let sign_width = sign.width;
        let mut out = Layout::default();
        out.place(sign, 0.0, shift);
        let upper_y = top + upper.ascent / 2.0;
        let lower_y = bottom;
        out.place(upper, sign_width + size * 0.05, upper_y);
        out.place(lower, sign_width - italic_correction, lower_y);
        let body_x = out.width + size * 0.15;
        out.place(body, body_x, 0.0);
        out
    }
}
