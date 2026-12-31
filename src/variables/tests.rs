use super::*;

fn key(variables: &mut Variables, name: &str, control: bool) -> bool {
    variables.key(&Key {
        name,
        text: None,
        control,
        shift: false,
        alt: false,
    })
}

fn typed(variables: &mut Variables, text: &str) {
    variables.edit(|editor| {
        text.chars().for_each(|c| editor.type_char(c));
        true
    });
}

/// Adds a row with `name := value`, each typed.
fn define(variables: &mut Variables, name: &str, value: &str) {
    variables.add();
    typed(variables, name);
    variables.focus_on(variables.rows().len() - 1, Field::Value);
    typed(variables, value);
}

fn reads(variables: &Variables, formula: &str) -> Result<meaning::Reading, Msg> {
    let mut editor = Editor::default();
    formula.chars().for_each(|c| editor.type_char(c));
    meaning::read(&editor.root, &variables.definitions()).map_err(|e| e.message)
}

fn means(variables: &Variables, formula: &str) -> String {
    reads(variables, formula).unwrap().expression
}

#[test]
fn values_are_live_and_in_any_order() {
    let mut variables = Variables::default();
    define(&mut variables, "b", "a+1");
    define(&mut variables, "a", "2");
    assert_eq!(means(&variables, "b"), "Plus[2, 1]");
    variables.focus_on(1, Field::Value);
    key(&mut variables, "backspace", false);
    typed(&mut variables, "6");
    assert_eq!(means(&variables, "b"), "Plus[6, 1]");
}

#[test]
fn circles_are_reported_on_the_rows() {
    let mut variables = Variables::default();
    define(&mut variables, "a", "b");
    define(&mut variables, "b", "a");
    assert_eq!(
        variables.error(0),
        Some(Msg::CircularDefinition("a".into()))
    );
    assert_eq!(
        variables.error(1),
        Some(Msg::CircularDefinition("b".into()))
    );
    assert!(reads(&variables, "a").is_err());
    assert_eq!(means(&variables, "c"), "c");
}

#[test]
fn switched_off_variables_are_symbols() {
    let mut variables = Variables::default();
    define(&mut variables, "x", "2");
    variables.toggle(0);
    assert_eq!(means(&variables, "x"), "x");
    assert_eq!(variables.rows().len(), 1);
}

#[test]
fn the_variable_of_an_operator_is_not_replaced() {
    let mut variables = Variables::default();
    define(&mut variables, "x", "2");
    let syms = |text: &str| text.chars().map(Node::Sym).collect::<Row>();
    let read = |row: Row| meaning::read(&row, &variables.definitions()).unwrap();
    let derivative = read(vec![
        Node::Frac {
            num: syms("d"),
            den: syms("dx"),
        },
        Node::Sym('x'),
    ]);
    assert_eq!(derivative.expression, "D[x, {x, 1}]");
    assert_eq!(derivative.kept, ["x"]);
    // The limits of a sum are outside it; its body is about the index.
    let sum = read(vec![Node::BigOp {
        op: '∑',
        lower: syms("x=x"),
        upper: syms("x"),
        body: syms("x"),
    }]);
    assert_eq!(sum.expression, "Sum[x, {x, 2, 2}]");
    let integral = read(vec![Node::Integral {
        lower: syms("0"),
        upper: syms("x"),
        body: syms("xdx"),
    }]);
    assert_eq!(integral.expression, "Integrate[x, {x, 0, 2}]");
}

#[test]
fn bad_and_missing_values_are_errors() {
    let mut variables = Variables::default();
    define(&mut variables, "a", "");
    define(&mut variables, "c", "1=2");
    define(&mut variables, "a", "3");
    define(&mut variables, "ab", "3");
    assert_eq!(reads(&variables, "a").err(), Some(Msg::NoValue("a".into())));
    assert_eq!(variables.error(0), None);
    assert!(matches!(variables.error(1), Some(Msg::InVariable { .. })));
    assert_eq!(variables.error(2), Some(Msg::DuplicateName("a".into())));
    assert_eq!(variables.error(3), Some(Msg::BadName));
}

#[test]
fn values_that_double_each_time_are_stopped() {
    let mut variables = Variables::default();
    let names: Vec<char> = ('a'..='z').filter(|c| !matches!(c, 'e' | 'i')).collect();
    for pair in names.windows(2) {
        variables.add();
        variables.edit(|editor| {
            editor.type_char(pair[0]);
            true
        });
        variables.focus_on(variables.rows().len() - 1, Field::Value);
        variables.edit(|editor| {
            // Spaced by `+` so that no typed word forms.
            for c in [pair[1], '+', pair[1]] {
                editor.type_char(c);
            }
            true
        });
    }
    assert_eq!(reads(&variables, "a").err(), Some(Msg::ExpressionTooLarge));
}

#[test]
fn matrices_and_signs_in_values() {
    let mut variables = Variables::default();
    variables.add();
    typed(&mut variables, "M");
    variables.focus_on(0, Field::Value);
    variables.edit(|editor| {
        editor.insert_matrix(2, 2);
        for c in ['1', '2', '3', '4'] {
            editor.type_char(c);
            editor.key(Key {
                name: "right",
                text: None,
                control: false,
                shift: false,
                alt: false,
            });
        }
        true
    });
    // A power of a variable holding a matrix is decided by the engine.
    assert!(means(&variables, "M^2").starts_with("mpPower[List[List["));
    let mut variables = Variables::default();
    define(&mut variables, "s", "±1");
    assert!(means(&variables, "s").starts_with("mpEither["));
    assert_eq!(means(&variables, "t"), "t");
}

#[test]
fn the_panel_has_its_own_history() {
    let mut variables = Variables::default();
    define(&mut variables, "a", "2");
    variables.toggle(0);
    key(&mut variables, "z", true);
    assert!(variables.rows()[0].on);
    key(&mut variables, "z", true);
    assert!(variables.rows()[0].value.is_empty());
    key(&mut variables, "y", true);
    assert_eq!(variables.rows()[0].value, [Node::Sym('2')]);
    variables.remove(0);
    assert!(variables.focus().is_none());
    variables.undo();
    assert_eq!(variables.rows().len(), 1);
}

#[test]
fn tab_and_enter_move_the_caret() {
    let mut variables = Variables::default();
    variables.add();
    key(&mut variables, "tab", false);
    assert_eq!(variables.focus().unwrap().field, Field::Value);
    key(&mut variables, "enter", false);
    assert!(variables.focus().is_none());
}

fn written(formula: &str) -> Option<Result<Assignment, Msg>> {
    let mut editor = Editor::default();
    // A space stands for the Right arrow, which leaves a subscript.
    for c in formula.chars() {
        if c == ' ' {
            editor.key(Key {
                name: "right",
                text: None,
                control: false,
                shift: false,
                alt: false,
            });
        } else {
            editor.type_char(c);
        }
    }
    assignment(&editor.root).map(|a| a.map_err(|e| e.message))
}

#[test]
fn colon_equals_adds_and_replaces() {
    let mut variables = Variables::default();
    let mut define = |formula| variables.define(written(formula).unwrap().unwrap());
    assert_eq!(define("a:=2"), 0);
    assert_eq!(define("b_1 :=a/3"), 1);
    assert_eq!(define("a:=6"), 0);
    assert_eq!(means(&variables, "a"), "6");
    variables.toggle(0);
    variables.define(written("a:=7").unwrap().unwrap());
    assert!(variables.rows()[0].on);
    variables.undo();
    assert_eq!(variables.rows()[0].value, [Node::Sym('6')]);
}

#[test]
fn only_colon_equals_assigns() {
    assert_eq!(written("a=2"), None);
    for formula in ["2:=a", "e:=2", "ab:=2", ":=2"] {
        assert_eq!(written(formula), Some(Err(Msg::BadName)), "{formula}");
    }
    assert_eq!(written("a:="), Some(Err(Msg::SomethingMissing)));
    assert_eq!(written("a:=b=1"), Some(Err(Msg::ValueIsRelation)));
}

#[test]
fn an_empty_slot_in_an_assignment_is_found_in_the_formula() {
    // `a:=` and a square root with nothing in it.
    let mut row: Row = "a:=".chars().map(Node::Sym).collect();
    row.push(Node::Sqrt { body: Row::new() });
    let error = assignment(&row).unwrap().unwrap_err();
    assert_eq!(error.slot, Some(vec![(3, 0)]));
}

#[test]
fn undo_reaches_the_panel_until_the_formula_is_returned_to() {
    let mut variables = Variables::default();
    define(&mut variables, "a", "2");
    variables.remove(0);
    // No field is left to have the caret, and undo still brings the row back.
    assert!(variables.focus().is_none() && variables.is_active());
    assert!(key(&mut variables, "z", true));
    assert_eq!(variables.rows().len(), 1);
    variables.unfocus();
    assert!(!variables.is_active());
}

#[test]
fn undo_after_a_word_expands_gives_back_its_letters() {
    let mut variables = Variables::default();
    define(&mut variables, "a", "sqrt");
    variables.undo();
    let letters: Row = "sqrt".chars().map(Node::Sym).collect();
    assert_eq!(variables.rows()[0].value, letters);
}

#[test]
fn a_switched_off_row_does_not_take_its_name() {
    let mut variables = Variables::default();
    define(&mut variables, "a", "2");
    define(&mut variables, "a", "3");
    variables.toggle(0);
    assert_eq!(variables.error(1), None);
    assert_eq!(variables.define(written("a:=4").unwrap().unwrap()), 1);
}

#[test]
fn a_formula_that_grows_past_the_limit_is_stopped() {
    // Too long to type here: every keystroke keeps a copy for undo.
    let value: Row = "1234567890".repeat(2500).chars().map(Node::Sym).collect();
    let mut variables = Variables::default();
    variables.define(Assignment {
        name: vec![Node::Sym('a')],
        value,
    });
    assert_eq!(means(&variables, "a").len(), 25_000);
    assert_eq!(
        reads(&variables, "a+a+a").err(),
        Some(Msg::ExpressionTooLarge)
    );
}
