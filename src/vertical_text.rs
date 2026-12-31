//! A line of text turned to read top to bottom, as SVG: GPUI cannot rotate text itself.

use std::fmt::Write;

use ttf_parser::{Face, OutlineBuilder};

/// The drawing and its size in pixels.
pub struct VerticalText {
    pub svg: String,
    pub width: f32,
    pub height: f32,
}

/// `text` set in `font` at `size` pixels; nothing if the font cannot be read.
pub fn vertical_text(font: &[u8], text: &str, size: f32) -> Option<VerticalText> {
    let face = Face::parse(font, 0).ok()?;
    let mut path = Path::default();
    for c in text.chars() {
        let id = face.glyph_index(c).unwrap_or_default();
        face.outline_glyph(id, &mut path);
        path.x += f32::from(face.glyph_hor_advance(id).unwrap_or(0));
    }
    let scale = size / f32::from(face.units_per_em());
    let descent = -f32::from(face.descender());
    let (length, across) = (path.x, f32::from(face.ascender()) + descent);
    let (width, height) = (across * scale, length * scale);
    // Font units grow upward and the line runs along x; turned a quarter clockwise, x goes
    // down and the letters' tops face right.
    let svg = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{width}\" height=\"{height}\" \
         viewBox=\"0 0 {across} {length}\">\
         <path transform=\"matrix(0 1 1 0 {descent} 0)\" d=\"{}\"/></svg>",
        path.data
    );
    Some(VerticalText { svg, width, height })
}

/// The glyph outlines as SVG path data, each glyph moved along by `x`.
#[derive(Default)]
struct Path {
    data: String,
    x: f32,
}

impl OutlineBuilder for Path {
    fn move_to(&mut self, x: f32, y: f32) {
        // Writing to a string cannot fail.
        let _ = write!(self.data, "M{} {y}", x + self.x);
    }

    fn line_to(&mut self, x: f32, y: f32) {
        let _ = write!(self.data, "L{} {y}", x + self.x);
    }

    fn quad_to(&mut self, x1: f32, y1: f32, x: f32, y: f32) {
        let _ = write!(self.data, "Q{} {y1} {} {y}", x1 + self.x, x + self.x);
    }

    fn curve_to(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, x: f32, y: f32) {
        let _ = write!(
            self.data,
            "C{} {y1} {} {y2} {} {y}",
            x1 + self.x,
            x2 + self.x,
            x + self.x
        );
    }

    fn close(&mut self) {
        self.data.push('Z');
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FONT: &[u8] = include_bytes!("../assets/fonts/IBMPlexSans-Regular.ttf");

    #[test]
    fn the_text_stands_on_end_and_is_drawn() {
        let label = vertical_text(FONT, "Symbols", 14.0).unwrap();
        assert!(label.height > 2.0 * label.width);
        let tree = resvg::usvg::Tree::from_str(&label.svg, &Default::default()).unwrap();
        let drawn = tree.root().abs_bounding_box();
        // Turned the right way, the letters fall inside the picture.
        assert!(drawn.left() >= 0.0 && drawn.top() >= 0.0);
        assert!(drawn.width() > 0.0 && drawn.height() > drawn.width());
        assert!(drawn.right() <= tree.size().width() + 0.5);
        assert!(drawn.bottom() <= tree.size().height() + 0.5);
    }
}
