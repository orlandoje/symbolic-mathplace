//! Math layout: formula tree + OpenType MATH font -> positioned glyphs, rules and caret slots.
//! Coordinates are in pixels, y grows downward, and y = 0 is the baseline of the outer row.

use std::ops::Range;

use ttf_parser::{Face, GlyphId, math};

use crate::editor::{MatrixAt, MatrixOp};
use crate::model::{Caret, Node, Path, Row, closing, function_at};

/// The thinnest a line is drawn, in pixels: at small sizes a hair-thin fraction bar
/// or root bar would not show at all.
const MIN_RULE: f32 = 1.0;

pub const FONT: &[u8] = include_bytes!("../assets/fonts/STIXTwoMath-Regular.otf");
#[derive(Debug, Clone)]
pub struct Glyph {
    pub id: u16,
    pub x: f32,
    pub y: f32,
    pub size: f32,
}

#[derive(Debug, Clone)]
pub struct Rule {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

/// The clickable area of one row, with one caret stop before each node and one at the end.
#[derive(Debug, Clone)]
pub struct Slot {
    pub path: Path,
    pub baseline: f32,
    pub ascent: f32,
    pub descent: f32,
    pub stops: Vec<f32>,
    pub left: f32,
    pub right: f32,
    /// How far outside the row a click still counts as inside it.
    pub reach: f32,
}

#[derive(Default, Debug)]
pub struct Layout {
    pub width: f32,
    pub ascent: f32,
    pub descent: f32,
    pub glyphs: Vec<Glyph>,
    pub rules: Vec<Rule>,
    pub slots: Vec<Slot>,
    /// Boxes marking empty slots.
    pub placeholders: Vec<Rule>,
    /// Where each matrix is, for its row and column buttons.
    pub matrices: Vec<MatrixBox>,
}

/// A matrix's place in the layout: the row that holds it, its index there, and its box.
#[derive(Debug, Clone)]
pub struct MatrixBox {
    pub at: MatrixAt,
    pub rows: usize,
    pub cols: usize,
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

/// A row or column button beside a matrix.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Handle {
    pub x: f32,
    pub y: f32,
    pub size: f32,
    pub op: MatrixOp,
}

/// Side of a handle, and the gap between handles and to the matrix.
pub const HANDLE: f32 = 18.0;
const HANDLE_GAP: f32 = 4.0;

impl MatrixBox {
    /// The four buttons: add and remove a column to the right (stacked), add and remove
    /// a row below (side by side). A removal that would empty the matrix is left out.
    pub fn handles(&self) -> Vec<Handle> {
        let right = self.x + self.width + HANDLE_GAP;
        let middle = self.y + self.height / 2.0;
        let below = self.y + self.height + HANDLE_GAP;
        let center = self.x + self.width / 2.0;
        let mut handles = vec![
            Handle {
                x: right,
                y: middle + HANDLE_GAP / 2.0,
                size: HANDLE,
                op: MatrixOp::AddColumn(self.cols),
            },
            Handle {
                x: center + HANDLE_GAP / 2.0,
                y: below,
                size: HANDLE,
                op: MatrixOp::AddRow(self.rows),
            },
        ];
        if self.cols > 1 {
            handles.push(Handle {
                x: right,
                y: middle - HANDLE - HANDLE_GAP / 2.0,
                size: HANDLE,
                op: MatrixOp::RemoveColumn(self.cols - 1),
            });
        }
        if self.rows > 1 {
            handles.push(Handle {
                x: center - HANDLE - HANDLE_GAP / 2.0,
                y: below,
                size: HANDLE,
                op: MatrixOp::RemoveRow(self.rows - 1),
            });
        }
        handles
    }

    /// Whether `(x, y)` is near enough to the matrix, handles included, to show them.
    pub fn is_near(&self, x: f32, y: f32) -> bool {
        let margin = HANDLE + 2.0 * HANDLE_GAP;
        x >= self.x - HANDLE_GAP
            && x <= self.x + self.width + margin
            && y >= self.y - HANDLE_GAP
            && y <= self.y + self.height + margin
    }
}
impl Layout {
    /// Appends `child` with its origin at (dx, dy), as child `slot` of node `node`.
    fn place(&mut self, child: Layout, dx: f32, dy: f32) {
        self.width = self.width.max(dx + child.width);
        self.ascent = self.ascent.max(child.ascent - dy);
        self.descent = self.descent.max(child.descent + dy);
        self.glyphs.extend(child.glyphs.into_iter().map(|mut g| {
            g.x += dx;
            g.y += dy;
            g
        }));
        self.rules.extend(child.rules.into_iter().map(|mut r| {
            r.x += dx;
            r.y += dy;
            r
        }));
        self.placeholders
            .extend(child.placeholders.into_iter().map(|mut r| {
                r.x += dx;
                r.y += dy;
                r
            }));
        self.matrices
            .extend(child.matrices.into_iter().map(|mut m| {
                m.x += dx;
                m.y += dy;
                m
            }));
        self.slots.extend(child.slots.into_iter().map(|mut s| {
            s.baseline += dy;
            s.left += dx;
            s.right += dx;
            s.stops.iter_mut().for_each(|x| *x += dx);
            s
        }));
    }

    /// The buttons to show now: those of the matrix the caret is in, and of any matrix the
    /// pointer (in layout coordinates) is near.
    pub fn active_handles(
        &self,
        caret: Option<&MatrixAt>,
        pointer: Option<(f32, f32)>,
    ) -> Vec<(MatrixAt, Handle)> {
        self.matrices
            .iter()
            .filter(|m| caret == Some(&m.at) || pointer.is_some_and(|(x, y)| m.is_near(x, y)))
            .flat_map(|m| m.handles().into_iter().map(|h| (m.at.clone(), h)))
            .collect()
    }

    /// Finds the caret position for a click: the smallest slot under the point
    /// (or the nearest one), then the closest stop in it.
    pub fn hit(&self, x: f32, y: f32) -> Option<Caret> {
        let distance = |s: &Slot| {
            let dx = (s.left - x).max(x - s.right).max(0.0);
            let dy = (s.baseline - s.ascent - y)
                .max(y - s.baseline - s.descent)
                .max(0.0);
            (dx.hypot(dy) - s.reach).max(0.0)
        };
        let area = |s: &Slot| (s.right - s.left) * (s.ascent + s.descent);
        let slot = self.slots.iter().min_by(|a, b| {
            distance(a)
                .total_cmp(&distance(b))
                .then(area(a).total_cmp(&area(b)))
        })?;
        let (index, _) = slot
            .stops
            .iter()
            .enumerate()
            .min_by(|a, b| (a.1 - x).abs().total_cmp(&(b.1 - x).abs()))?;
        Some(Caret {
            path: slot.path.clone(),
            index,
        })
    }

    /// The highlight for a selected range as (left, right, top, bottom).
    pub fn selection_box(&self, path: &Path, range: Range<usize>) -> Option<(f32, f32, f32, f32)> {
        let slot = self.slots.iter().find(|s| s.path == *path)?;
        Some((
            *slot.stops.get(range.start)?,
            *slot.stops.get(range.end)?,
            slot.baseline - slot.ascent,
            slot.baseline + slot.descent,
        ))
    }

    /// The caret line as (x, top, bottom).
    pub fn caret_line(&self, caret: &Caret) -> Option<(f32, f32, f32)> {
        let slot = self.slots.iter().find(|s| s.path == caret.path)?;
        let x = *slot.stops.get(caret.index)?;
        Some((x, slot.baseline - slot.ascent, slot.baseline + slot.descent))
    }
}

pub struct Engine<'a> {
    face: Face<'a>,
    math: math::Table<'a>,
    constants: math::Constants<'a>,
}

impl<'a> Engine<'a> {
    pub fn new(data: &'a [u8]) -> anyhow::Result<Self> {
        let face = Face::parse(data, 0)?;
        let math = face
            .tables()
            .math
            .ok_or_else(|| anyhow::anyhow!("font has no MATH table"))?;
        let constants = math
            .constants
            .ok_or_else(|| anyhow::anyhow!("font has no MATH constants"))?;
        Ok(Self {
            face,
            math,
            constants,
        })
    }

    pub fn layout(&self, row: &Row, size: f32) -> Layout {
        self.row(row, size, Vec::new())
    }

    /// Font units to pixels.
    fn px(&self, units: i32, size: f32) -> f32 {
        units as f32 * size / self.face.units_per_em() as f32
    }

    fn glyph_id(&self, c: char) -> GlyphId {
        self.face.glyph_index(c).unwrap_or(GlyphId(0))
    }

    /// (advance, ascent, descent) of a glyph in pixels.
    fn metrics(&self, id: GlyphId, size: f32) -> (f32, f32, f32) {
        let advance = self.face.glyph_hor_advance(id).unwrap_or(0);
        let (top, bottom) = self
            .face
            .glyph_bounding_box(id)
            .map_or((0, 0), |b| (b.y_max as i32, b.y_min as i32));
        (
            self.px(advance as i32, size),
            self.px(top, size),
            self.px(-bottom, size),
        )
    }

    fn glyph(&self, id: GlyphId, size: f32) -> Layout {
        let (width, ascent, descent) = self.metrics(id, size);
        Layout {
            width,
            ascent,
            descent,
            glyphs: vec![Glyph {
                id: id.0,
                x: 0.0,
                y: 0.0,
                size,
            }],
            ..Default::default()
        }
    }

    fn row(&self, row: &Row, size: f32, path: Path) -> Layout {
        let mut out = Layout::default();
        let mut x = 0.0;
        let mut stops = vec![x];
        // What a script attaches to: the (ascent, descent) of the node before it.
        let mut base = (size * 0.45, 0.0);
        // Where the function name being drawn ends.
        let mut name_end = 0;
        for (i, node) in row.iter().enumerate() {
            if i >= name_end
                && let Some((name, _)) = function_at(row, i)
            {
                name_end = i + name.len();
            }
            // A script whose base was deleted gets a box where the base goes.
            let is_script = |n: &Node| matches!(n, Node::Sup { .. } | Node::Sub { .. });
            let orphan = is_script(node)
                && row[..i]
                    .iter()
                    .rev()
                    .find(|n| !is_script(n))
                    .is_none_or(is_operator);
            if orphan && (i == 0 || !is_script(&row[i - 1])) {
                out.placeholders.push(Rule {
                    x,
                    y: -size * 0.6,
                    width: size * 0.45,
                    height: size * 0.65,
                });
                x += size * 0.5;
            }
            let child = match node {
                Node::Sym(c) if i < name_end => self.glyph(self.glyph_id(*c), size),
                _ => self.node(node, size, &path, i, base),
            };
            let binary = is_operator(node)
                && i > 0
                && !is_operator(&row[i - 1])
                && row[i - 1] != Node::Sym(',');
            let space = if binary { size * 4.0 / 18.0 } else { 0.0 };
            if !matches!(node, Node::Sup { .. } | Node::Sub { .. }) {
                base = (child.ascent, child.descent);
            }
            let width = child.width;
            out.place(child, x + space, 0.0);
            x += width + 2.0 * space;
            // A name and a bare argument are set a little apart.
            if i + 1 == name_end
                && matches!(
                    row.get(i + 1),
                    Some(Node::Sym(_) | Node::Frac { .. } | Node::Sqrt { .. })
                )
            {
                x += size * 3.0 / 18.0;
            }
            stops.push(x);
        }
        // Even a short row is tall enough to click and to show a caret.
        out.ascent = out.ascent.max(size * 0.7);
        out.descent = out.descent.max(size * 0.2);
        if row.is_empty() {
            x = size * 0.55;
            stops = vec![x / 2.0];
            out.placeholders.push(Rule {
                x: size * 0.05,
                y: -size * 0.6,
                width: size * 0.45,
                height: size * 0.65,
            });
        }
        out.width = x;
        out.slots.push(Slot {
            path,
            baseline: 0.0,
            ascent: out.ascent,
            descent: out.descent,
            stops,
            left: 0.0,
            right: x,
            reach: size * 0.15,
        });
        out
    }

    fn node(
        &self,
        node: &Node,
        size: f32,
        path: &Path,
        index: usize,
        (base_ascent, base_descent): (f32, f32),
    ) -> Layout {
        let child = |row: &Row, size: f32, slot: usize| {
            let mut p = path.clone();
            p.push((index, slot));
            self.row(row, size, p)
        };
        let c = self.constants;
        let script = size * c.script_percent_scale_down() as f32 / 100.0;
        let units = |v: math::MathValue| self.px(v.value as i32, size);
        let axis = units(c.axis_height());
        match node {
            Node::Sym(ch) => self.glyph(self.glyph_id(italic(*ch)), size),
            Node::Frac { num, den } => {
                let num = child(num, size, 0);
                let den = child(den, size, 1);
                let rule = units(c.fraction_rule_thickness()).max(MIN_RULE);
                let up = units(c.fraction_numerator_display_style_shift_up()).max(
                    axis + rule / 2.0 + units(c.fraction_num_display_style_gap_min()) + num.descent,
                );
                let down = units(c.fraction_denominator_display_style_shift_down()).max(
                    units(c.fraction_denom_display_style_gap_min()) + den.ascent - axis
                        + rule / 2.0,
                );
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
            Node::Sup { exp } => {
                let exp = child(exp, script, 0);
                let up = units(c.superscript_shift_up())
                    .max(base_ascent - units(c.superscript_baseline_drop_max()))
                    .max(exp.descent + units(c.superscript_bottom_min()));
                let mut out = Layout::default();
                out.place(exp, 0.0, -up);
                out.width += units(c.space_after_script());
                out
            }
            Node::Sub { sub } => {
                let sub = child(sub, script, 0);
                let down = units(c.subscript_shift_down())
                    .max(base_descent + units(c.subscript_baseline_drop_min()))
                    .max(sub.ascent - units(c.subscript_top_max()));
                let mut out = Layout::default();
                out.place(sub, 0.0, down);
                out.width += units(c.space_after_script());
                out
            }
            Node::Sqrt { body } => {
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
            Node::Fence { open, body } => {
                let body = child(body, size, 0);
                self.fenced(*open, body, size, axis)
            }
            Node::Matrix { cols, cells } => {
                let layouts: Vec<Layout> = cells
                    .iter()
                    .enumerate()
                    .map(|(i, cell)| child(cell, size, i))
                    .collect();
                let rows = cells.len() / cols;
                let column_gap = size;
                let row_gap = size * 0.4;
                let widths: Vec<f32> = (0..*cols)
                    .map(|c| {
                        (0..rows)
                            .map(|r| layouts[r * cols + c].width)
                            .fold(0.0, f32::max)
                    })
                    .collect();
                let heights: Vec<(f32, f32)> = (0..rows)
                    .map(|r| {
                        (0..*cols).fold((0.0f32, 0.0f32), |(a, d), c| {
                            let cell = &layouts[r * cols + c];
                            (a.max(cell.ascent), d.max(cell.descent))
                        })
                    })
                    .collect();
                let total: f32 =
                    heights.iter().map(|(a, d)| a + d).sum::<f32>() + row_gap * (rows - 1) as f32;
                // The grid is centered on the math axis, like a fraction.
                let mut y = -(axis + total / 2.0);
                let mut grid = Layout::default();
                let mut layouts = layouts.into_iter();
                for (ascent, descent) in &heights {
                    let baseline = y + ascent;
                    let mut x = 0.0;
                    for column in &widths {
                        let cell = layouts.next().expect("a cell per slot");
                        let cell_x = x + (column - cell.width) / 2.0;
                        grid.place(cell, cell_x, baseline);
                        x += column + column_gap;
                    }
                    grid.width = x - column_gap;
                    y += ascent + descent + row_gap;
                }
                let mut out = self.fenced('(', grid, size, axis);
                out.matrices.push(MatrixBox {
                    at: (path.clone(), index),
                    rows,
                    cols: *cols,
                    x: 0.0,
                    y: -out.ascent,
                    width: out.width,
                    height: out.ascent + out.descent,
                });
                out
            }
            Node::BigOp {
                op,
                lower,
                upper,
                body,
            } => {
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
            Node::Limit { sub, body } => {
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
            Node::Integral { lower, upper, body } => {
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
    }
    /// `body` between a pair of brackets stretched to its height.
    fn fenced(&self, open: char, body: Layout, size: f32, axis: f32) -> Layout {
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

    /// A vertically stretched version of `base` at least `target` pixels tall,
    /// and its italic correction.
    fn stretch(&self, base: GlyphId, target: f32, size: f32) -> (Layout, f32) {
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

/// Single letters are variables, drawn with the Unicode mathematical italic letters.
fn italic(c: char) -> char {
    match c {
        // Constants are upright.
        'e' | 'i' => c,
        'h' => 'ℎ',
        'a'..='z' => char::from_u32(0x1D44E + (c as u32 - 'a' as u32)).unwrap_or(c),
        'A'..='Z' => char::from_u32(0x1D434 + (c as u32 - 'A' as u32)).unwrap_or(c),
        '-' => '−',
        '*' => '⋅',
        _ => c,
    }
}

fn is_operator(node: &Node) -> bool {
    matches!(node, Node::Sym('+' | '-' | '=' | '<' | '>' | '*'))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// ∫₀¹ x²/(x+1) dx
    fn sample() -> Row {
        use Node::*;
        let syms = |s: &str| s.chars().map(Sym).collect::<Row>();
        vec![Integral {
            lower: syms("0"),
            upper: syms("1"),
            body: vec![
                Frac {
                    num: vec![Sym('x'), Sup { exp: syms("2") }],
                    den: syms("x+1"),
                },
                Sym('d'),
                Sym('x'),
            ],
        }]
    }

    const SIZE: f32 = 100.0;
    const NUM: [(usize, usize); 2] = [(0, 2), (0, 0)];
    const DEN: [(usize, usize); 2] = [(0, 2), (0, 1)];

    fn layout() -> Layout {
        Engine::new(FONT).unwrap().layout(&sample(), SIZE)
    }

    fn slot<'a>(layout: &'a Layout, path: &[(usize, usize)]) -> &'a Slot {
        layout.slots.iter().find(|s| s.path == path).unwrap()
    }

    #[test]
    fn fraction_stacks_around_its_rule() {
        let l = layout();
        let rule = &l.rules[0];
        let (num, den) = (slot(&l, &NUM), slot(&l, &DEN));
        assert!(num.baseline + num.descent <= rule.y);
        assert!(den.baseline - den.ascent >= rule.y + rule.height);
    }

    #[test]
    fn integral_sign_covers_its_body() {
        let engine = Engine::new(FONT).unwrap();
        let l = engine.layout(&sample(), SIZE);
        let body = slot(&l, &[(0, 2)]);
        // The sign is what sits at the left edge.
        let (mut top, mut bottom) = (f32::MAX, f32::MIN);
        for g in l.glyphs.iter().filter(|g| g.x == 0.0) {
            let (_, ascent, descent) = engine.metrics(GlyphId(g.id), g.size);
            top = top.min(g.y - ascent);
            bottom = bottom.max(g.y + descent);
        }
        assert!(top <= body.baseline - body.ascent + 1.0);
        assert!(bottom >= body.baseline + body.descent - 1.0);
    }

    #[test]
    fn integral_sign_stretches_past_the_ready_made_sizes() {
        let engine = Engine::new(FONT).unwrap();
        for target in [2.0 * SIZE, 8.0 * SIZE] {
            let (sign, _) = engine.stretch(engine.glyph_id('∫'), target, SIZE);
            assert!(sign.ascent + sign.descent >= target);
        }
    }

    #[test]
    fn a_near_miss_stays_in_the_nearby_slot() {
        let l = layout();
        for path in [&[(0, 0)][..], &[(0, 1)][..]] {
            let s = slot(&l, path);
            let right = s.stops[s.stops.len() - 1];
            let caret = l.hit(right + 5.0, s.baseline - 1.0).unwrap();
            assert_eq!((caret.path.as_slice(), caret.index), (path, 1));
        }
        let body = slot(&l, &[(0, 2)]);
        let end = body.stops[body.stops.len() - 1];
        let above_dx = l.hit(end - 1.0, body.baseline - SIZE * 0.75).unwrap();
        assert_eq!(above_dx.path, body.path);
        assert_eq!(above_dx.index, body.stops.len() - 1);
    }
    #[test]
    fn click_picks_the_slot_and_the_nearer_side() {
        let l = layout();
        for path in [&NUM[..], &DEN[..]] {
            let s = slot(&l, path);
            let y = s.baseline - 1.0;
            let first = l.hit(s.stops[0] + 1.0, y).unwrap();
            assert_eq!((first.path.as_slice(), first.index), (path, 0));
            let last = l.hit(s.stops[s.stops.len() - 1] - 1.0, y).unwrap();
            assert_eq!(last.index, s.stops.len() - 1);
        }
    }

    #[test]
    fn click_on_an_exponent_goes_into_the_exponent() {
        let l = layout();
        let exp = slot(&l, &[(0, 2), (0, 0), (1, 0)]);
        let caret = l
            .hit(exp.stops[0] + 1.0, exp.baseline - exp.ascent / 2.0)
            .unwrap();
        assert_eq!(caret.path, exp.path);
    }

    #[test]
    fn empty_slots_show_a_box_that_can_be_clicked() {
        let engine = Engine::new(FONT).unwrap();
        let row = vec![Node::Frac {
            num: vec![],
            den: vec![],
        }];
        let l = engine.layout(&row, SIZE);
        assert_eq!(l.placeholders.len(), 2);
        for (i, path) in [vec![(0, 0)], vec![(0, 1)]].into_iter().enumerate() {
            let b = &l.placeholders[i];
            let caret = l.hit(b.x + b.width / 2.0, b.y + b.height / 2.0).unwrap();
            assert_eq!(caret, Caret { path, index: 0 });
        }
    }

    #[test]
    fn roots_and_fences_cover_their_contents() {
        let engine = Engine::new(FONT).unwrap();
        let tall = vec![Node::Frac {
            num: vec![Node::Sym('a')],
            den: vec![Node::Sym('b')],
        }];
        let inner = engine.layout(&tall, SIZE);
        let root = engine.layout(&vec![Node::Sqrt { body: tall.clone() }], SIZE);
        assert!(root.ascent >= inner.ascent && root.descent >= inner.descent - 1.0);
        let fence = Node::Fence {
            open: '(',
            body: tall,
        };
        let fenced = engine.layout(&vec![fence], SIZE);
        assert!(fenced.ascent + fenced.descent >= 0.9 * (inner.ascent + inner.descent));
    }

    fn big_sum(lower: &str, upper: &str, body: Row) -> Row {
        let syms = |s: &str| s.chars().map(Node::Sym).collect::<Row>();
        vec![Node::BigOp {
            op: '∑',
            lower: syms(lower),
            upper: syms(upper),
            body,
        }]
    }

    #[test]
    fn sum_limits_sit_above_and_below_the_sign_centered() {
        let engine = Engine::new(FONT).unwrap();
        let l = engine.layout(&big_sum("k=1", "n", vec![Node::Sym('k')]), SIZE);
        let lower = slot(&l, &[(0, 0)]);
        let upper = slot(&l, &[(0, 1)]);
        assert!(upper.baseline < 0.0 && lower.baseline > 0.0);
        let center = |s: &Slot| (s.left + s.right) / 2.0;
        assert!(lower.right - lower.left > upper.right - upper.left);
        assert!((center(lower) - center(upper)).abs() < 1.0);
        // The body is to the right of both limits.
        let body = slot(&l, &[(0, 2)]);
        assert!(body.left >= lower.right.max(upper.right) - 1.0);
    }

    #[test]
    fn sum_sign_covers_a_tall_body() {
        let engine = Engine::new(FONT).unwrap();
        let fraction = |num: Row, den: Row| vec![Node::Frac { num, den }];
        let tall = fraction(
            fraction(vec![Node::Sym('a')], vec![Node::Sym('b')]),
            fraction(vec![Node::Sym('c')], vec![Node::Sym('d')]),
        );
        let plain = engine.layout(&big_sum("", "", vec![Node::Sym('k')]), SIZE);
        let with = engine.layout(&big_sum("", "", tall.clone()), SIZE);
        let body = engine.layout(&tall, SIZE);
        assert!(with.ascent >= body.ascent && with.descent >= body.descent - 1.0);
        // The sign is drawn at display size: taller than the text-size letter.
        let letter = engine.layout(&vec![Node::Sym('∑')], SIZE);
        let sign = slot(&plain, &[(0, 2)]);
        assert!(plain.ascent + plain.descent > letter.ascent + letter.descent);
        assert!(sign.left > 0.0);
    }

    #[test]
    fn a_limit_sets_its_subscript_below_the_name() {
        let engine = Engine::new(FONT).unwrap();
        let row = vec![Node::Limit {
            sub: vec![Node::Sym('x'), Node::Sym('→'), Node::Sym('0')],
            body: vec![Node::Sym('x')],
        }];
        let l = engine.layout(&row, SIZE);
        assert!(slot(&l, &[(0, 0)]).baseline > slot(&l, &[(0, 1)]).baseline);
        assert!(slot(&l, &[(0, 1)]).left > slot(&l, &[(0, 0)]).left);
    }

    #[test]
    fn lines_stay_visible_at_small_sizes() {
        let engine = Engine::new(FONT).unwrap();
        let fraction = vec![Node::Frac {
            num: vec![Node::Sym('a')],
            den: vec![Node::Sym('b')],
        }];
        let root = vec![Node::Sqrt {
            body: vec![Node::Sym('x')],
        }];
        for row in [fraction, root] {
            for size in [8.0, 12.0, 14.0, 22.0, SIZE] {
                let layout = engine.layout(&row, size);
                assert!(!layout.rules.is_empty());
                assert!(
                    layout.rules.iter().all(|r| r.height >= 1.0),
                    "size {size}: {:?}",
                    layout.rules
                );
            }
        }
    }

    #[test]
    fn only_binary_operators_are_spaced() {
        let engine = Engine::new(FONT).unwrap();
        let width = |text: &str| {
            let row: Row = text.chars().map(Node::Sym).collect();
            engine.layout(&row, SIZE).width
        };
        assert!(width("a-b") - width("ab") > width("-b") - width("b") + 1.0);
    }

    #[test]
    fn a_script_without_a_base_shows_a_box() {
        let engine = Engine::new(FONT).unwrap();
        let boxes = |row: Row| engine.layout(&row, SIZE).placeholders.len();
        let sup = || Node::Sup {
            exp: vec![Node::Sym('2')],
        };
        assert_eq!(boxes(vec![sup()]), 1);
        assert_eq!(boxes(vec![Node::Sym('+'), sup()]), 1);
        assert_eq!(boxes(vec![Node::Sym('x'), sup()]), 0);
    }

    #[test]
    fn selection_spans_its_nodes() {
        let l = layout();
        let body = slot(&l, &[(0, 2)]);
        let (left, right, _, _) = l
            .selection_box(&body.path, 0..body.stops.len() - 1)
            .unwrap();
        assert_eq!((left, right), (body.left, body.right));
    }
}

#[cfg(test)]
mod name_tests {
    use super::*;

    #[test]
    fn function_names_are_upright_and_set_apart() {
        let engine = Engine::new(FONT).unwrap();
        let layout = |text: &str| {
            let row: Row = text.chars().map(Node::Sym).collect();
            engine.layout(&row, 100.0)
        };
        let upright = |c| engine.glyph_id(c).0;
        let ids = |l: &Layout| l.glyphs.iter().map(|g| g.id).collect::<Vec<_>>();
        assert_eq!(ids(&layout("sin")), ['s', 'i', 'n'].map(upright));
        assert_ne!(ids(&layout("sn"))[0], upright('s'));
        let name = layout("sin").width;
        assert!(layout("sinx").width - name > layout("x").width + 1.0);
    }
}

#[cfg(test)]
mod matrix_tests {
    use super::*;

    const SIZE: f32 = 48.0;

    fn syms(s: &str) -> Row {
        s.chars().map(Node::Sym).collect()
    }

    fn matrix(rows: usize, cols: usize, cell: &str) -> Row {
        vec![Node::Matrix {
            cols,
            cells: vec![syms(cell); rows * cols],
        }]
    }

    fn slot<'a>(l: &'a Layout, path: &[(usize, usize)]) -> &'a Slot {
        l.slots.iter().find(|s| s.path == path).unwrap()
    }

    #[test]
    fn cells_form_aligned_rows_and_columns() {
        let engine = Engine::new(FONT).unwrap();
        let l = engine.layout(&matrix(2, 3, "x"), SIZE);
        let at = |i| slot(&l, &[(0, i)]);
        // Same row: same baseline, left to right.
        assert_eq!(at(0).baseline, at(1).baseline);
        assert!(at(0).left < at(1).left && at(1).left < at(2).left);
        // Same column: same left edge, top to bottom.
        assert_eq!(at(0).left, at(3).left);
        assert!(at(0).baseline < at(3).baseline);
    }

    #[test]
    fn a_column_is_as_wide_as_its_widest_cell_and_cells_are_centered() {
        let engine = Engine::new(FONT).unwrap();
        let row = vec![Node::Matrix {
            cols: 1,
            cells: vec![syms("xxxx"), syms("x")],
        }];
        let l = engine.layout(&row, SIZE);
        let (wide, narrow) = (slot(&l, &[(0, 0)]), slot(&l, &[(0, 1)]));
        let center = |s: &Slot| (s.left + s.right) / 2.0;
        assert!((center(wide) - center(narrow)).abs() < 0.5);
    }

    #[test]
    fn the_grid_sits_on_the_math_axis_inside_stretched_brackets() {
        let engine = Engine::new(FONT).unwrap();
        let l = engine.layout(&matrix(3, 2, "x"), SIZE);
        let first = slot(&l, &[(0, 0)]);
        let last = slot(&l, &[(0, 4)]);
        // Roughly centered on the baseline's axis: not all above or all below.
        assert!(first.baseline < 0.0 && last.baseline > -SIZE * 0.5);
        // The brackets reach past the first and last rows.
        assert!(l.ascent >= first.baseline.abs() && l.descent >= last.baseline - SIZE * 0.1);
        let plain = engine.layout(&syms("x"), SIZE);
        assert!(l.ascent + l.descent > 2.0 * (plain.ascent + plain.descent));
    }

    #[test]
    fn a_matrix_reports_its_box_and_shape() {
        let engine = Engine::new(FONT).unwrap();
        let mut row = syms("a");
        row.extend(matrix(2, 3, "x"));
        let l = engine.layout(&row, SIZE);
        assert_eq!(l.matrices.len(), 1);
        let m = &l.matrices[0];
        assert_eq!((m.rows, m.cols, m.at.1), (2, 3, 1));
        // It starts after the `a` and covers the cells.
        assert!(m.x > 0.0);
        let cell = slot(&l, &[(1, 5)]);
        assert!(cell.right <= m.x + m.width && cell.left >= m.x);
        assert!(m.y < cell.baseline - cell.ascent + 1.0);
    }

    #[test]
    fn a_nested_matrix_is_found_where_it_is() {
        let engine = Engine::new(FONT).unwrap();
        let inner = matrix(1, 1, "x");
        let outer = vec![Node::Matrix {
            cols: 1,
            cells: vec![inner],
        }];
        let l = engine.layout(&outer, SIZE);
        assert_eq!(l.matrices.len(), 2);
        let paths: Vec<_> = l.matrices.iter().map(|m| m.at.0.clone()).collect();
        assert!(paths.contains(&vec![]) && paths.contains(&vec![(0, 0)]));
    }

    #[test]
    fn handles_add_at_the_end_and_remove_only_when_something_stays() {
        let engine = Engine::new(FONT).unwrap();
        let ops = |rows, cols| {
            let l = engine.layout(&matrix(rows, cols, "x"), SIZE);
            l.matrices[0]
                .handles()
                .iter()
                .map(|h| h.op)
                .collect::<Vec<_>>()
        };
        let one = ops(1, 1);
        assert_eq!(one, [MatrixOp::AddColumn(1), MatrixOp::AddRow(1)]);
        let big = ops(2, 3);
        assert!(big.contains(&MatrixOp::AddColumn(3)) && big.contains(&MatrixOp::AddRow(2)));
        assert!(big.contains(&MatrixOp::RemoveColumn(2)) && big.contains(&MatrixOp::RemoveRow(1)));
    }

    #[test]
    fn handles_sit_outside_the_matrix_and_do_not_overlap() {
        let engine = Engine::new(FONT).unwrap();
        let l = engine.layout(&matrix(2, 2, "x"), SIZE);
        let m = &l.matrices[0];
        let handles = m.handles();
        for h in &handles {
            let inside = h.x < m.x + m.width
                && h.x + h.size > m.x
                && h.y < m.y + m.height
                && h.y + h.size > m.y;
            assert!(!inside, "{h:?} overlaps the matrix");
        }
        for (i, a) in handles.iter().enumerate() {
            for b in &handles[i + 1..] {
                let overlap = a.x < b.x + b.size
                    && b.x < a.x + a.size
                    && a.y < b.y + b.size
                    && b.y < a.y + a.size;
                assert!(!overlap, "{a:?} overlaps {b:?}");
            }
        }
        // The handles count as near the matrix; far away does not.
        assert!(
            handles
                .iter()
                .all(|h| m.is_near(h.x + h.size / 2.0, h.y + h.size / 2.0))
        );
        assert!(!m.is_near(m.x + m.width + 200.0, m.y));
    }

    #[test]
    fn handles_show_for_the_caret_matrix_or_the_one_under_the_pointer() {
        let engine = Engine::new(FONT).unwrap();
        let mut row = matrix(2, 2, "x");
        row.extend(matrix(2, 2, "y"));
        let l = engine.layout(&row, SIZE);
        let (first, second) = (&l.matrices[0], &l.matrices[1]);
        // Nothing near, nothing shown.
        assert!(l.active_handles(None, None).is_empty());
        assert!(l.active_handles(None, Some((-500.0, -500.0))).is_empty());
        // The caret's matrix shows its handles wherever the pointer is.
        let shown = l.active_handles(Some(&first.at), None);
        assert!(shown.iter().all(|(at, _)| *at == first.at) && shown.len() == 4);
        // The pointer over the second matrix shows the second's.
        let over = (
            second.x + second.width / 2.0,
            second.y + second.height / 2.0,
        );
        let shown = l.active_handles(None, Some(over));
        assert!(shown.iter().all(|(at, _)| *at == second.at) && !shown.is_empty());
    }

    #[test]
    fn clicking_a_cell_puts_the_caret_in_it() {
        let engine = Engine::new(FONT).unwrap();
        let l = engine.layout(&matrix(2, 2, "x"), SIZE);
        let cell = slot(&l, &[(0, 3)]);
        let caret = l
            .hit(
                (cell.left + cell.right) / 2.0,
                cell.baseline - cell.ascent / 2.0,
            )
            .unwrap();
        assert_eq!(caret.path, vec![(0, 3)]);
    }
}
