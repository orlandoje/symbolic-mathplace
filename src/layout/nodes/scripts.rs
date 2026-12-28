//! Superscripts and subscripts, placed against the node before them.

use ttf_parser::math;

use crate::layout::Layout;
use crate::layout::engine::{Engine, NodeCx};
use crate::model::Row;

impl Engine<'_> {
    pub(in crate::layout) fn superscript(&self, cx: &NodeCx, exp: &Row) -> Layout {
        let size = cx.size;
        let child = |row: &Row, size: f32, slot: usize| cx.child(self, row, size, slot);
        let c = self.constants;
        let units = |v: math::MathValue| self.px(v.value as i32, size);
        let script = size * c.script_percent_scale_down() as f32 / 100.0;
        let base_ascent = cx.base.0;
        let exp = child(exp, script, 0);
        let up = units(c.superscript_shift_up())
            .max(base_ascent - units(c.superscript_baseline_drop_max()))
            .max(exp.descent + units(c.superscript_bottom_min()));
        let mut out = Layout::default();
        out.place(exp, 0.0, -up);
        out.width += units(c.space_after_script());
        out
    }

    pub(in crate::layout) fn subscript(&self, cx: &NodeCx, sub: &Row) -> Layout {
        let size = cx.size;
        let child = |row: &Row, size: f32, slot: usize| cx.child(self, row, size, slot);
        let c = self.constants;
        let units = |v: math::MathValue| self.px(v.value as i32, size);
        let script = size * c.script_percent_scale_down() as f32 / 100.0;
        let base_descent = cx.base.1;
        let sub = child(sub, script, 0);
        let down = units(c.subscript_shift_down())
            .max(base_descent + units(c.subscript_baseline_drop_min()))
            .max(sub.ascent - units(c.subscript_top_max()));
        let mut out = Layout::default();
        out.place(sub, 0.0, down);
        out.width += units(c.space_after_script());
        out
    }
}
