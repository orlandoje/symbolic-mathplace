//! Stretching a glyph to a height or a width: ready-made sizes, then assembly from parts.

use ttf_parser::GlyphId;

use crate::layout::engine::Engine;
use crate::layout::{Glyph, Layout};

impl Engine<'_> {
    /// A horizontally stretched version of `base`, its ink at least `target` pixels wide,
    /// with the ink starting at x = 0 and `width` covering it.
    pub(in crate::layout) fn widen(&self, base: GlyphId, target: f32, size: f32) -> Layout {
        // (left edge, width, ascent, descent) of a glyph's ink.
        let ink = |id: GlyphId| {
            let b = self.face.glyph_bounding_box(id);
            let (left, right, top, bottom) = b.map_or((0, 0, 0, 0), |b| {
                (
                    b.x_min.into(),
                    b.x_max.into(),
                    b.y_max.into(),
                    b.y_min.into(),
                )
            });
            (
                self.px(left, size),
                self.px(right - left, size),
                self.px(top, size),
                self.px(-bottom, size),
            )
        };
        let variants = self.math.variants;
        let construction = variants.and_then(|v| Some((v, v.horizontal_constructions.get(base)?)));
        let ready = construction.and_then(|(_, c)| {
            c.variants
                .into_iter()
                .map(|v| v.variant_glyph)
                .find(|&id| ink(id).1 >= target)
        });
        let mut parts = Vec::new();
        let mut overlap = 0;
        if ready.is_none()
            && ink(base).1 < target
            && let Some((variants, construction)) = construction
            && let Some(assembly) = construction.assembly
        {
            overlap = variants.min_connector_overlap as i32;
            for repeats in 1..=64 {
                parts.clear();
                for part in assembly.parts {
                    let count = if part.part_flags.extender() {
                        repeats
                    } else {
                        1
                    };
                    parts.extend(std::iter::repeat_n(part, count));
                }
                let width: i32 = parts.iter().map(|p| p.full_advance as i32 - overlap).sum();
                if self.px(width + overlap, size) >= target {
                    break;
                }
            }
        }
        // Where each glyph starts, and the glyph.
        let mut pieces = Vec::new();
        if parts.is_empty() {
            pieces.push((0.0, ready.unwrap_or(base)));
        } else {
            let mut x = 0.0;
            for part in parts {
                pieces.push((x, part.glyph_id));
                x += self.px(part.full_advance as i32 - overlap, size);
            }
        }
        let left = ink(pieces[0].1).0;
        let mut out = Layout::default();
        for (x, id) in pieces {
            let (ink_left, width, ascent, descent) = ink(id);
            out.width = out.width.max(x + ink_left + width - left);
            out.ascent = out.ascent.max(ascent);
            // A mark sits wholly above the baseline, so its descent is negative.
            out.descent = if out.glyphs.is_empty() {
                descent
            } else {
                out.descent.max(descent)
            };
            out.glyphs.push(Glyph {
                id: id.0,
                x: x - left,
                y: 0.0,
                size,
            });
        }
        out
    }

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
