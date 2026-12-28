//! A square root: the radical sign and the bar over the body.

use ttf_parser::math;

use crate::layout::engine::{Engine, NodeCx};
use crate::layout::{Layout, MIN_RULE, Rule};
use crate::model::Row;

impl Engine<'_> {
    pub(in crate::layout) fn root(&self, cx: &NodeCx, body: &Row) -> Layout {
        let size = cx.size;
        let child = |row: &Row, size: f32, slot: usize| cx.child(self, row, size, slot);
        let c = self.constants;
        let units = |v: math::MathValue| self.px(v.value as i32, size);
        let body = child(body, size, 0);
        let rule = units(c.radical_rule_thickness()).max(MIN_RULE);
        let gap = units(c.radical_display_style_vertical_gap());
        let target = body.ascent + body.descent + gap + rule;
        let (sign, _) = self.stretch(self.glyph_id('√'), target, size);
        // Any height the sign has to spare is shared above and below.
        let spare = (sign.ascent + sign.descent - target).max(0.0);
        let top = -(body.ascent + gap + spare / 2.0 + rule);
        let dy = top + sign.ascent;
        let sign_width = sign.width;
        let width = body.width;
        let mut out = Layout::default();
        out.place(sign, 0.0, dy);
        out.place(body, sign_width, 0.0);
        out.rules.push(Rule {
            x: sign_width,
            y: top,
            width,
            height: rule,
        });
        out.ascent = out.ascent.max(units(c.radical_extra_ascender()) - top);
        out
    }
}
