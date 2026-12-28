//! A fraction: numerator over denominator around a rule.

use ttf_parser::math;

use crate::layout::engine::{Engine, NodeCx};
use crate::layout::{Layout, MIN_RULE, Rule};
use crate::model::Row;

impl Engine<'_> {
    pub(in crate::layout) fn fraction(&self, cx: &NodeCx, num: &Row, den: &Row) -> Layout {
        let size = cx.size;
        let child = |row: &Row, size: f32, slot: usize| cx.child(self, row, size, slot);
        let c = self.constants;
        let units = |v: math::MathValue| self.px(v.value as i32, size);
        let axis = units(c.axis_height());
        let num = child(num, size, 0);
        let den = child(den, size, 1);
        let rule = units(c.fraction_rule_thickness()).max(MIN_RULE);
        let up = units(c.fraction_numerator_display_style_shift_up())
            .max(axis + rule / 2.0 + units(c.fraction_num_display_style_gap_min()) + num.descent);
        let down = units(c.fraction_denominator_display_style_shift_down())
            .max(units(c.fraction_denom_display_style_gap_min()) + den.ascent - axis + rule / 2.0);
        let pad = size * 0.1;
        let width = num.width.max(den.width) + 2.0 * pad;
        let mut out = Layout::default();
        let (num_x, den_x) = ((width - num.width) / 2.0, (width - den.width) / 2.0);
        out.place(num, num_x, -up);
        out.place(den, den_x, down);
        out.rules.push(Rule {
            x: 0.0,
            y: -axis - rule / 2.0,
            width,
            height: rule,
        });
        out.width = width;
        out
    }
}
