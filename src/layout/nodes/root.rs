//! Roots: the radical sign, the bar over the body and the index of an n-th root.

use ttf_parser::math;

use crate::layout::engine::{Engine, NodeCx};
use crate::layout::{Layout, MIN_RULE, Rule};
use crate::model::Row;

impl Engine<'_> {
    pub(in crate::layout) fn root(&self, cx: &NodeCx, index: Option<&Row>, body: &Row) -> Layout {
        let size = cx.size;
        let child = |row: &Row, size: f32, slot: usize| cx.child(self, row, size, slot);
        let c = self.constants;
        let units = |v: math::MathValue| self.px(v.value as i32, size);
        // The body is the last slot: the only one, or the one after the index.
        let body = child(body, size, usize::from(index.is_some()));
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
        let mut x = 0.0;
        if let Some(index) = index {
            let small = size * c.script_script_percent_scale_down() as f32 / 100.0;
            let index = child(index, small, 0);
            // The font says how far up the sign the bottom of the index sits.
            let raise = c.radical_degree_bottom_raise_percent() as f32 / 100.0;
            let bottom = dy + sign.descent - raise * (sign.ascent + sign.descent);
            let before = units(c.radical_kern_before_degree());
            // The kern after is negative: the sign tucks in under the index.
            x = (before + index.width + units(c.radical_kern_after_degree())).max(0.0);
            let baseline = bottom - index.descent;
            out.place(index, before, baseline);
        }
        out.place(sign, x, dy);
        out.place(body, x + sign_width, 0.0);
        out.rules.push(Rule {
            x: x + sign_width,
            y: top,
            width,
            height: rule,
        });
        out.ascent = out.ascent.max(units(c.radical_extra_ascender()) - top);
        out
    }
}
