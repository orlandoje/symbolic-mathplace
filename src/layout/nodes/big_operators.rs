//! Sums, products and limits, with their limits above and below.

use ttf_parser::math;

use crate::layout::Layout;
use crate::layout::engine::{Engine, NodeCx};
use crate::model::Row;

impl Engine<'_> {
    pub(in crate::layout) fn big_operator(
        &self,
        cx: &NodeCx,
        op: &char,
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
        let target = self
            .px(c.display_operator_min_height() as i32, size)
            .max(1.2 * (body.ascent - axis).max(body.descent + axis) * 2.0);
        let (sign, _) = self.stretch(self.glyph_id(*op), target, size);
        let shift = (sign.ascent - sign.descent) / 2.0 - axis;
        let top = shift - sign.ascent;
        let bottom = shift + sign.descent;
        let width = sign.width.max(lower.width).max(upper.width);
        let upper_y = top - units(c.upper_limit_gap_min()) - upper.descent;
        let lower_y = bottom + units(c.lower_limit_gap_min()) + lower.ascent;
        let mut out = Layout::default();
        let (upper_x, lower_x) = ((width - upper.width) / 2.0, (width - lower.width) / 2.0);
        out.place(upper, upper_x, upper_y);
        out.place(lower, lower_x, lower_y);
        let sign_x = (width - sign.width) / 2.0;
        out.place(sign, sign_x, shift);
        out.place(body, width + size * 0.15, 0.0);
        out
    }

    pub(in crate::layout) fn limit(&self, cx: &NodeCx, sub: &Row, body: &Row) -> Layout {
        let size = cx.size;
        let child = |row: &Row, size: f32, slot: usize| cx.child(self, row, size, slot);
        let c = self.constants;
        let units = |v: math::MathValue| self.px(v.value as i32, size);
        let script = size * c.script_percent_scale_down() as f32 / 100.0;
        let body = child(body, size, 1);
        let sub = child(sub, script, 0);
        let mut name = Layout::default();
        for letter in "lim".chars() {
            let glyph = self.glyph(self.glyph_id(letter), size);
            let (x, advance) = (name.width, glyph.width);
            name.place(glyph, x, 0.0);
            name.width = x + advance;
        }
        let width = name.width.max(sub.width);
        let sub_y = name.descent + units(c.lower_limit_gap_min()) + sub.ascent;
        let mut out = Layout::default();
        let sub_x = (width - sub.width) / 2.0;
        out.place(sub, sub_x, sub_y);
        let name_x = (width - name.width) / 2.0;
        out.place(name, name_x, 0.0);
        out.place(body, width + size * 0.2, 0.0);
        out
    }
}
