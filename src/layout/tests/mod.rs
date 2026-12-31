use super::*;
use crate::model::{Node, Row};
use ttf_parser::GlyphId;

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
fn colon_equals_is_spaced_as_one_sign() {
    let engine = Engine::new(FONT).unwrap();
    let stops = |text: &str| {
        let row: Row = text.chars().map(Node::Sym).collect();
        engine.layout(&row, SIZE).slots[0].stops.clone()
    };
    let spaced = stops("a:=2");
    let (colon, equals) = (spaced[2] - spaced[1], spaced[3] - spaced[2]);
    // Each half has its space on the outside only.
    assert!(colon > stops(":")[1] + 1.0);
    assert!(equals > stops("=")[1] + 1.0);
    assert!(colon + equals < stops(":")[1] + stops("a=2")[2] - stops("a=2")[1] + 1.0);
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

mod matrix;
mod names;

#[test]
fn a_root_index_sits_in_the_crook_of_the_sign() {
    let engine = Engine::new(FONT).unwrap();
    let syms = |s: &str| s.chars().map(Node::Sym).collect::<Row>();
    for index in ["3", "n+100"] {
        let row = vec![Node::Root {
            index: syms(index),
            body: syms("x"),
        }];
        let l = engine.layout(&row, SIZE);
        let (index, body) = (slot(&l, &[(0, 0)]), slot(&l, &[(0, 1)]));
        assert!(index.left >= 0.0 && index.right < body.left);
        assert!(index.baseline < 0.0, "raised");
        // Above the bottom of the sign, the lowest of what is drawn.
        assert!(index.baseline + index.descent < l.descent);
        assert!(index.baseline - index.ascent >= -l.ascent);
        // Smaller than the body.
        assert!(index.ascent < body.ascent);
    }
}
mod vectors;
