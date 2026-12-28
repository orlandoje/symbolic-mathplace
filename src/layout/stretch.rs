//! Stretching a glyph to a height: ready-made sizes, then assembly from parts.

use ttf_parser::GlyphId;

use crate::layout::Layout;
use crate::layout::engine::Engine;

impl Engine<'_> {
    /// A vertically stretched version of `base` at least `target` pixels tall,
    /// and its italic correction.
    pub(in crate::layout) fn stretch(
        &self,
        base: GlyphId,
        target: f32,
        size: f32,
    ) -> (Layout, f32) {
        let italic_of = |id: GlyphId| {
            self.math
                .glyph_info
                .and_then(|i| i.italic_corrections)
                .and_then(|v| v.get(id))
                .map_or(0.0, |v| self.px(v.value as i32, size))
        };
        let variants = self.math.variants;
        let Some((variants, construction)) =
            variants.and_then(|v| Some((v, v.vertical_constructions.get(base)?)))
        else {
            return (self.glyph(base, size), italic_of(base));
        };
        for variant in construction.variants {
            if self.px(variant.advance_measurement as i32, size) >= target {
                let id = variant.variant_glyph;
                return (self.glyph(id, size), italic_of(id));
            }
        }
        let Some(assembly) = construction.assembly else {
            let id = construction
                .variants
                .last()
                .map_or(base, |v| v.variant_glyph);
            return (self.glyph(id, size), italic_of(id));
        };

        // Build the sign from parts, bottom to top, repeating the extenders.
        let overlap = variants.min_connector_overlap as i32;
        let mut repeats = 0;
        let parts = loop {
            let mut parts = Vec::new();
            for part in assembly.parts {
                let count = if part.part_flags.extender() {
                    repeats
                } else {
                    1
                };
                parts.extend(std::iter::repeat_n(part, count));
            }
            let height: i32 = parts.iter().map(|p| p.full_advance as i32 - overlap).sum();
            if self.px(height + overlap, size) >= target || repeats >= 32 {
                break parts;
            }
            repeats += 1;
        };
        let mut out = Layout::default();
        let mut bottom = 0.0;
        for part in &parts {
            let piece = self.glyph(part.glyph_id, size);
            let y = bottom - piece.descent;
            out.place(piece, 0.0, y);
            bottom -= self.px(part.full_advance as i32 - overlap, size);
        }
        let italic = self.px(assembly.italics_correction.value as i32, size);
        (out, italic)
    }
}
