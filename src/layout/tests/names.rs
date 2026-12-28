use crate::layout::*;
use crate::model::{Node, Row};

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
