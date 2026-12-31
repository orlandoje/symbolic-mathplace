use super::*;

fn syms(text: &str) -> Row {
    text.chars().map(Node::Sym).collect()
}

/// The left and right edges of a glyph.
fn ink(engine: &Engine, g: &Glyph) -> (f32, f32) {
    let b = engine.face.glyph_bounding_box(GlyphId(g.id)).unwrap();
    (
        g.x + engine.px(b.x_min.into(), g.size),
        g.x + engine.px(b.x_max.into(), g.size),
    )
}

#[test]
fn the_arrow_spans_its_box() {
    let engine = Engine::new(FONT).unwrap();
    for name in ["a", "abcdefgh"] {
        let row = vec![Node::Vector { body: syms(name) }];
        let l = engine.layout(&row, SIZE);
        let body = slot(&l, &[(0, 0)]);
        // The arrow is what sits wholly above the letters' own glyphs.
        let top = l.glyphs.iter().map(|g| g.y).fold(f32::MAX, f32::min);
        let arrow: Vec<_> = l.glyphs.iter().filter(|g| g.y < 0.0).collect();
        assert!(top < 0.0 && !arrow.is_empty(), "{name}");
        let left = arrow
            .iter()
            .map(|g| ink(&engine, g).0)
            .fold(f32::MAX, f32::min);
        let right = arrow
            .iter()
            .map(|g| ink(&engine, g).1)
            .fold(f32::MIN, f32::max);
        assert!(left <= body.left + 1.0, "{name}: {left} {}", body.left);
        assert!(right >= body.right - 1.0, "{name}: {right} {}", body.right);
        for g in arrow {
            let (_, _, descent) = engine.metrics(GlyphId(g.id), g.size);
            assert!(g.y + descent <= body.baseline - body.ascent + 1.0, "{name}");
        }
    }
}

#[test]
fn the_bars_cover_a_tall_body() {
    let engine = Engine::new(FONT).unwrap();
    let row = vec![Node::Fence {
        open: '|',
        body: vec![Node::Frac {
            num: vec![Node::Frac {
                num: syms("a"),
                den: syms("b"),
            }],
            den: syms("c"),
        }],
    }];
    let l = engine.layout(&row, SIZE);
    let body = slot(&l, &[(0, 0)]);
    let (mut top, mut bottom) = (f32::MAX, f32::MIN);
    for g in l.glyphs.iter().filter(|g| g.x == 0.0) {
        let (_, ascent, descent) = engine.metrics(GlyphId(g.id), g.size);
        top = top.min(g.y - ascent);
        bottom = bottom.max(g.y + descent);
    }
    assert!(top <= body.baseline - body.ascent + 1.0);
    assert!(bottom >= body.baseline + body.descent - 1.0);
}
