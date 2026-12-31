//! The layout engine: measures glyphs and lays rows out left to right.

use ttf_parser::{Face, GlyphId, math};

use super::{Glyph, Layout, Rule, Slot};
use crate::model::{Node, Path, Row, function_at};
use crate::symbols::is_binary_operator;

pub struct Engine<'a> {
    pub(super) face: Face<'a>,
    pub(super) math: math::Table<'a>,
    pub(super) constants: math::Constants<'a>,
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
    pub(super) fn px(&self, units: i32, size: f32) -> f32 {
        units as f32 * size / self.face.units_per_em() as f32
    }

    pub(super) fn glyph_id(&self, c: char) -> GlyphId {
        self.face.glyph_index(c).unwrap_or(GlyphId(0))
    }

    /// (advance, ascent, descent) of a glyph in pixels.
    pub(super) fn metrics(&self, id: GlyphId, size: f32) -> (f32, f32, f32) {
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

    pub(super) fn glyph(&self, id: GlyphId, size: f32) -> Layout {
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

    pub(super) fn row(&self, row: &Row, size: f32, path: Path) -> Layout {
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
            let gap = size * 4.0 / 18.0;
            // `:=` is spaced as one sign: before the colon and after the `=`.
            let colon = |n: Option<&Node>| n == Some(&Node::Sym(':'));
            let equals = |n: Option<&Node>| n == Some(&Node::Sym('='));
            let (before, after) = if colon(Some(node)) && equals(row.get(i + 1)) && i > 0 {
                (gap, 0.0)
            } else if equals(Some(node)) && i > 1 && colon(row.get(i - 1)) {
                (0.0, gap)
            } else if binary {
                (gap, gap)
            } else {
                (0.0, 0.0)
            };
            if !matches!(node, Node::Sup { .. } | Node::Sub { .. }) {
                base = (child.ascent, child.descent);
            }
            let width = child.width;
            out.place(child, x + before, 0.0);
            x += before + width + after;
            // A name and a bare argument are set a little apart.
            if i + 1 == name_end
                && matches!(
                    row.get(i + 1),
                    Some(Node::Sym(_) | Node::Frac { .. } | Node::Sqrt { .. } | Node::Root { .. })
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

    pub(super) fn node(
        &self,
        node: &Node,
        size: f32,
        path: &Path,
        index: usize,
        base: (f32, f32),
    ) -> Layout {
        let cx = NodeCx {
            size,
            path,
            index,
            base,
        };
        match node {
            Node::Sym(ch) => self.glyph(self.glyph_id(italic(*ch)), size),
            Node::Frac { num, den } => self.fraction(&cx, num, den),
            Node::Sup { exp } => self.superscript(&cx, exp),
            Node::Sub { sub } => self.subscript(&cx, sub),
            Node::Sqrt { body } => self.root(&cx, None, body),
            Node::Root { index, body } => self.root(&cx, Some(index), body),
            Node::Fence { open, body } => self.fence(&cx, open, body),
            Node::Vector { body } => self.vector(&cx, body),
            Node::Matrix { cols, cells } => self.matrix(&cx, cols, cells),
            Node::BigOp {
                op,
                lower,
                upper,
                body,
            } => self.big_operator(&cx, op, lower, upper, body),
            Node::Limit { sub, body } => self.limit(&cx, sub, body),
            Node::Integral { lower, upper, body } => self.integral(&cx, lower, upper, body),
        }
    }
}

/// What a node's layout needs to know about where it sits.
pub(super) struct NodeCx<'p> {
    pub size: f32,
    pub path: &'p Path,
    pub index: usize,
    /// What a script attaches to: the (ascent, descent) of the node before it.
    pub base: (f32, f32),
}

impl NodeCx<'_> {
    /// The layout of one of the node's slots.
    pub fn child(&self, engine: &Engine, row: &Row, size: f32, slot: usize) -> Layout {
        let mut path = self.path.clone();
        path.push((self.index, slot));
        engine.row(row, size, path)
    }
}

/// Single letters are variables, drawn with the Unicode mathematical italic letters.
pub(super) fn italic(c: char) -> char {
    match c {
        // Constants are upright, as are Greek capitals.
        'e' | 'i' | 'π' => c,
        'α'..='ω' => char::from_u32(0x1D6FC + (c as u32 - 'α' as u32)).unwrap_or(c),
        'h' => 'ℎ',
        'a'..='z' => char::from_u32(0x1D44E + (c as u32 - 'a' as u32)).unwrap_or(c),
        'A'..='Z' => char::from_u32(0x1D434 + (c as u32 - 'A' as u32)).unwrap_or(c),
        '-' => '−',
        '*' => '⋅',
        _ => c,
    }
}

pub(super) fn is_operator(node: &Node) -> bool {
    matches!(node, Node::Sym(c) if is_binary_operator(*c))
}
