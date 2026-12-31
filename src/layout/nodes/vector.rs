//! A symbolic vector: its name under an arrow as wide as it is.

use crate::layout::Layout;
use crate::layout::engine::{Engine, NodeCx};
use crate::model::Row;

impl Engine<'_> {
    pub(in crate::layout) fn vector(&self, cx: &NodeCx, body: &Row) -> Layout {
        let size = cx.size;
        let body = cx.child(self, body, size, 0);
        let gap = size * 0.04;
        // The combining arrow has stretched forms in the math font.
        let arrow = self.widen(self.glyph_id('\u{20d7}'), body.width, size);
        let dy = -(body.ascent + gap) - arrow.descent;
        // An arrow wider than the name is centered over it.
        let spare = (arrow.width - body.width).max(0.0);
        let mut out = Layout::default();
        out.place(arrow, 0.0, dy);
        out.place(body, spare / 2.0, 0.0);
        out
    }
}
