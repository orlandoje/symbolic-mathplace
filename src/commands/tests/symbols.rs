use super::*;
use crate::symbols::SYMBOLS;

#[test]
fn every_symbol_has_one_command_that_inserts_it() {
    for symbol in &SYMBOLS {
        let found: Vec<_> = COMMANDS
            .iter()
            .filter(|c| c.symbol().is_some_and(|s| s.ch == symbol.ch))
            .collect();
        assert_eq!(found.len(), 1, "{}", symbol.word);
        assert_ne!(found[0].name(), "Symbol", "{}", symbol.word);
        let mut editor = Editor::default();
        apply(&mut editor, found[0].action);
        assert_eq!(editor.root, [Node::Sym(symbol.ch)], "{}", symbol.word);
    }
}

#[test]
fn no_typed_name_starts_another() {
    for a in &SYMBOLS {
        for b in &SYMBOLS {
            assert!(
                a.ch == b.ch || !b.word.starts_with(a.word),
                "{} {}",
                a.word,
                b.word
            );
        }
    }
}

#[test]
fn operations_rank_above_symbols_unless_one_is_named_exactly() {
    assert_eq!(names("alpha")[0], "Alpha");
    assert_eq!(names("pi")[0], "Pi");
    assert_eq!(names("Gamma")[..2], ["Gamma", "Capital gamma"]);
    assert_eq!(names("sigma")[..2], ["Summation", "Sigma"]);
    // A partial query: every operation found comes before every symbol.
    let found = matching("p");
    let is_symbol = |c: &&Command| c.ranks_as_symbol();
    let first = found.iter().position(is_symbol).unwrap();
    assert!(found[first..].iter().all(is_symbol));
}

#[test]
fn a_typed_name_finds_its_command() {
    assert_eq!(names("\\theta")[0], "Theta");
    assert_eq!(names("\\Gamma")[0], "Capital gamma");
    assert_eq!(names("\\pi")[0], "Pi");
    assert_eq!(names("\\le")[0], "Less or equal");
    assert_eq!(names("times")[0], "Cross product");
    assert_eq!(names("\\cdot")[0], "Dot product");
}

#[test]
fn the_panel_lists_every_symbol_once_in_the_tables_order() {
    let listed: Vec<char> = crate::symbols::SYMBOL_GROUPS
        .into_iter()
        .flat_map(symbol_panel)
        .filter_map(|c| c.symbol().map(|s| s.ch))
        .collect();
    let table: Vec<char> = SYMBOLS.iter().map(|s| s.ch).collect();
    assert_eq!(listed, table);
}
