use super::*;
use crate::editor::Editor;
use crate::editor::Key;
use crate::i18n::Msg;

/// Types a formula; `>` presses the right arrow.
fn typed(keys: &str) -> Row {
    let mut editor = Editor::default();
    for c in keys.chars() {
        if c == '>' {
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
    editor.root
}

fn means(keys: &str) -> String {
    expression(&typed(keys)).unwrap_or_else(|e| panic!("{keys}: {}", e.message))
}

fn error(keys: &str) -> Error {
    expression(&typed(keys)).expect_err(keys)
}

#[test]
fn arithmetic_and_implicit_multiplication() {
    assert_eq!(means("2x+1"), "Plus[Times[2, x], 1]");
    assert_eq!(means("-ab"), "Times[-1, Times[a, b]]");
    assert_eq!(means("2(x-1)"), "Times[2, Plus[x, Times[-1, 1]]]");
    assert_eq!(means("3*-2.5"), "Times[3, Times[-1, 2.5]]");
    assert_eq!(means("x^2>!"), "Factorial[Power[x, 2]]");
    assert_eq!(means("a/b"), "Divide[a, b]");
    assert_eq!(means("sqrtx"), "Sqrt[x]");
    assert_eq!(means("{1,2}"), "List[1, 2]");
}

#[test]
fn constants_and_reserved_letters() {
    assert_eq!(means("e^x"), "Power[E, x]");
    assert_eq!(means("ipi"), "Times[I, Pi]");
    assert_eq!(means("inf"), "Infinity");
    assert_eq!(means("C+n"), "Plus[\\[FormalCapitalC], n]");
}

#[test]
fn relations() {
    assert_eq!(means("x^2>=9"), "Equal[Power[x, 2], 9]");
    assert_eq!(means("x<1"), "Less[x, 1]");
    assert!(error("a=b=c").message == Msg::OnlyOneRelation);
}

#[test]
fn functions() {
    assert_eq!(means("sin(x)^2>"), "Power[Sin[x], 2]");
    assert_eq!(means("sin^2>x"), "Power[Sin[x], 2]");
    assert_eq!(means("sin^-1>x"), "ArcSin[x]");
    assert_eq!(means("sin2x"), "Sin[Times[2, x]]");
    assert_eq!(means("sinxcosx"), "Times[Sin[x], Cos[x]]");
    assert_eq!(means("arctan(1)"), "ArcTan[1]");
    assert_eq!(means("lnx+1"), "Plus[Log[x], 1]");
    assert_eq!(means("log_2>8"), "Log[2, 8]");
    assert!(error("sin").message == Msg::NeedsArgument("sin".into()));
}

#[test]
fn derivatives() {
    assert_eq!(means("d/dx>x^3"), "D[Power[x, 3], {x, 1}]");
    assert_eq!(means("d^2>/dx^2>>x"), "D[x, {x, 2}]");
    assert_eq!(means("d(x+1)>/dx"), "D[Plus[x, 1], {x, 1}]");
    assert!(error("d^2>/dx>x").message == Msg::OrdersDoNotMatch);
    assert!(error("d/dx").message == Msg::NothingToDifferentiate);
}

#[test]
fn integrals() {
    // `int` leaves the caret in the body; Right from its end leaves the integral.
    assert_eq!(means("intxdx"), "Integrate[x, x]");
    assert_eq!(means("intdx/x"), "Integrate[Divide[1, x], x]");
    let mut row = typed("intx^2>dx");
    let Node::Integral { lower, .. } = &mut row[0] else {
        panic!("no integral")
    };
    lower.push(Node::Sym('0'));
    assert_eq!(expression(&row).unwrap_err().slot, Some(vec![(0, 1)]));
    let Node::Integral { upper, .. } = &mut row[0] else {
        unreachable!()
    };
    upper.push(Node::Sym('1'));
    assert_eq!(
        expression(&row).unwrap(),
        "Integrate[Power[x, 2], {x, 0, 1}]"
    );
    assert!(error("intx").message == Msg::NeedsDifferential);
}

#[test]
fn empty_slots_are_reported_where_they_are() {
    assert_eq!(error("1/").slot, Some(vec![(0, 1)]));
    assert_eq!(error("x^").slot, Some(vec![(1, 0)]));
    assert_eq!(error("x+").slot, None);
    assert!(expression(&Vec::new()).is_err());
}

#[test]
fn nothing_typed_reaches_the_engine_as_code() {
    for keys in ["a;Run", "x\"", "a`b", "ñ"] {
        assert!(expression(&typed(keys)).is_err(), "{keys}");
    }
}

#[test]
fn empty_lists_orders_and_inverse_hyperbolics() {
    assert_eq!(error("{").slot, Some(vec![(0, 0)]));
    assert_eq!(error("d^>/dx>x").slot, Some(vec![(0, 0), (1, 0)]));
    assert_eq!(means("sinh^-1>x"), "ArcSinh[x]");
}

#[test]
fn sums_products_and_limits() {
    assert_eq!(means("sumk=1>n>k^2"), "Sum[Power[k, 2], {k, 1, n}]");
    assert_eq!(
        means("sumk=1>inf>1/k"),
        "Sum[Divide[1, k], {k, 1, Infinity}]"
    );
    assert_eq!(means("prodk=1>n>k"), "Product[k, {k, 1, n}]");
    assert_eq!(
        means("limx→0>sinx/x"),
        "Limit[Divide[Sin[x], x], Rule[x, 0]]"
    );
    assert_eq!(means("limx→0>x"), "Limit[x, Rule[x, 0]]");
}

#[test]
fn sums_and_limits_report_what_is_wrong() {
    assert!(error("sumk>n>k").message == Msg::BadBound('='));
    assert!(error("sum1=k>n>k").message == Msg::BadBound('='));
    assert_eq!(error("sum>n>k").slot, Some(vec![(0, 0)]));
    assert_eq!(error("sumk=1>>k").slot, Some(vec![(0, 1)]));
    assert_eq!(error("sumk=1>n>").slot, Some(vec![(0, 2)]));
    assert!(error("limx=0>x").message == Msg::BadBound('→'));
}

#[test]
fn a_bound_without_a_value_points_at_its_slot() {
    assert_eq!(error("sumk=>n>k").slot, Some(vec![(0, 0)]));
    assert_eq!(error("limx→>x").slot, Some(vec![(0, 0)]));
    assert_eq!(error("prod>n>k").slot, Some(vec![(0, 0)]));
}

#[test]
fn matrices_are_lists_of_rows() {
    assert_eq!(means("mat1>2>3>4"), "List[List[1, 2], List[3, 4]]");
    assert_eq!(
        means("mat1>x^2>>a/b>>-1"),
        "List[List[1, Power[x, 2]], List[Divide[a, b], Times[-1, 1]]]"
    );
    // A matrix is a value like any other.
    assert_eq!(
        means("2mat1>2>3>4"),
        "mpTimes[2, List[List[1, 2], List[3, 4]]]"
    );
}

#[test]
fn an_empty_matrix_cell_is_reported_where_it_is() {
    assert_eq!(error("mat1>2>3").slot, Some(vec![(0, 3)]));
    assert_eq!(error("mat").slot, Some(vec![(0, 0)]));
}

#[test]
fn a_power_of_a_matrix_is_the_matrix_power() {
    assert_eq!(
        means("mat1>2>3>4>^2"),
        "MatrixPower[List[List[1, 2], List[3, 4]], 2]"
    );
    assert_eq!(
        means("mat1>2>3>4>^-1"),
        "MatrixPower[List[List[1, 2], List[3, 4]], Times[-1, 1]]"
    );
    // Other powers are unchanged.
    assert_eq!(means("x^2"), "Power[x, 2]");
}

#[test]
fn an_nth_root_is_the_principal_root() {
    assert_eq!(means("root3>x"), "Power[x, Divide[1, 3]]");
    assert_eq!(
        means("2rootn+1>x>^2"),
        "Times[2, Power[Power[x, Divide[1, Plus[n, 1]]], 2]]"
    );
    // An empty slot moves the caret there.
    assert_eq!(error("root3").slot, Some(vec![(0, 1)]));
    assert_eq!(error("root>x").slot, Some(vec![(0, 0)]));
}

#[test]
fn vectors_and_bars() {
    assert_eq!(means("veca"), "mpVec[97]");
    assert_eq!(means("veca>dotvecb"), "mpDot[mpVec[97], mpVec[98]]");
    assert_eq!(means("(1,2,3)"), "List[1, 2, 3]");
    assert_eq!(means("|x|"), "Abs[x]");
    assert_eq!(means("|(3,4)"), "mpAbs[List[3, 4]]");
    assert_eq!(means("veca>+vecb"), "mpPlus[mpVec[97], mpVec[98]]");
    assert_eq!(
        means("veca>-vecb"),
        "mpPlus[mpVec[97], mpTimes[-1, mpVec[98]]]"
    );
    assert_eq!(means("2veca>/3"), "mpDivide[mpTimes[2, mpVec[97]], 3]");
    assert_eq!(means("(1,2)^2"), "mpPower[List[1, 2], 2]");
}

#[test]
fn dot_and_cross_join_what_is_on_each_side() {
    // Scalars go with the vector after them; what follows that vector multiplies the result.
    assert_eq!(
        means("veca>dot2vecb>vecc"),
        "mpTimes[mpDot[mpVec[97], mpTimes[2, mpVec[98]]], mpVec[99]]"
    );
    assert_eq!(
        means("2veca>crossvecb"),
        "mpCross[mpTimes[2, mpVec[97]], mpVec[98]]"
    );
    assert_eq!(error("dota").message, Msg::Unexpected('·'));
    assert_eq!(error("adot").message, Msg::SomethingMissing);
}

#[test]
fn a_star_between_vectors_is_a_dot_product() {
    assert_eq!(means("veca>*vecb"), "mpDot[mpVec[97], mpVec[98]]");
    assert_eq!(
        means("veca>*2vecb"),
        "mpDot[mpVec[97], mpTimes[2, mpVec[98]]]"
    );
    assert_eq!(means("veca>*2"), "mpTimes[mpVec[97], 2]");
    assert_eq!(means("2*veca"), "mpTimes[2, mpVec[97]]");
    assert_eq!(means("a*bc"), "Times[a, b, c]");
}

#[test]
fn a_one_column_matrix_is_a_vector() {
    let column = vec![Node::Matrix {
        cols: 1,
        cells: vec![typed("1"), typed("2")],
    }];
    assert_eq!(expression(&column).unwrap(), "List[1, 2]");
}

#[test]
fn matrices_side_by_side_are_a_matrix_product() {
    assert_eq!(
        means("{{1,2>,{3,4>>*{{1,2>,{3,4"),
        "mpStar[List[List[1, 2], List[3, 4]], List[List[1, 2], List[3, 4]]]"
    );
    assert_eq!(
        means("{{1,2>,{3,4>>{{1,2>,{3,4"),
        "mpTimes[List[List[1, 2], List[3, 4]], List[List[1, 2], List[3, 4]]]"
    );
}

#[test]
fn a_length_or_a_dot_product_in_any_form_is_a_number() {
    for before in ["-|veca>>", "|veca>>/2>", "sqrtveca>dotveca>>", "(2|veca>>)"] {
        let meaning = means(&format!("vecc>dot{before}vecb"));
        // The whole right side, `b` included, is inside the dot product.
        assert!(
            meaning.starts_with("mpDot[mpVec[99], "),
            "{before}: {meaning}"
        );
    }
    assert_eq!(
        means("veca>dot2*-vecb"),
        "mpDot[mpVec[97], mpTimes[2, mpTimes[-1, mpVec[98]]]]"
    );
    assert_eq!(means("sqrtveca"), "Sqrt[mpNumber[mpVec[97]]]");
}

#[test]
fn an_arrow_takes_one_letter() {
    assert_eq!(error("vec").slot, Some(vec![(0, 0)]));
    assert_eq!(error("vec12").message, Msg::VectorNeedsName);
}

fn read(text: &str) -> String {
    expression(&text.chars().map(Node::Sym).collect()).unwrap()
}

#[test]
fn greek_letters_are_variables() {
    assert_eq!(read("θ"), "\\:03b8");
    assert_eq!(read("2Γ"), "Times[2, \\:0393]");
    assert_eq!(read("π"), "Pi");
}

#[test]
fn further_relations() {
    assert_eq!(read("x≤1"), "LessEqual[x, 1]");
    assert_eq!(read("x≥1"), "GreaterEqual[x, 1]");
    assert_eq!(read("x≠1"), "Unequal[x, 1]");
}

#[test]
fn plus_or_minus_is_read_both_ways() {
    assert_eq!(read("±2"), "mpEither[2, Times[-1, 2]]");
    assert_eq!(read("x=±2"), "Or[Equal[x, 2], Equal[x, Times[-1, 2]]]");
    let root = vec![Node::Sqrt {
        body: "1±x".chars().map(Node::Sym).collect(),
    }];
    assert_eq!(
        expression(&root).unwrap(),
        "mpEither[Sqrt[Plus[1, x]], Sqrt[Plus[1, Times[-1, x]]]]"
    );
}

#[test]
fn greek_variables_work_in_every_place() {
    let syms = |text: &str| text.chars().map(Node::Sym).collect::<Row>();
    let reads = |node: Node| expression(&vec![node]).unwrap();
    let integral = Node::Integral {
        lower: vec![],
        upper: vec![],
        body: syms("θdθ"),
    };
    assert_eq!(reads(integral), "Integrate[\\:03b8, \\:03b8]");
    let derivative = vec![
        Node::Frac {
            num: syms("d"),
            den: syms("dθ"),
        },
        Node::Sym('θ'),
    ];
    assert_eq!(expression(&derivative).unwrap(), "D[\\:03b8, {\\:03b8, 1}]");
    let sum = Node::BigOp {
        op: '∑',
        lower: syms("ν=1"),
        upper: syms("Λ"),
        body: syms("ν"),
    };
    assert_eq!(reads(sum), "Sum[\\:03bd, {\\:03bd, 1, \\:039b}]");
    let limit = Node::Limit {
        sub: syms("θ→0"),
        body: syms("θ"),
    };
    assert_eq!(reads(limit), "Limit[\\:03b8, Rule[\\:03b8, 0]]");
    let vector = Node::Vector { body: syms("α") };
    assert_eq!(reads(vector), "mpVec[945]");
}

#[test]
fn subscripted_names() {
    assert_eq!(means("a_0"), "Subscript[a, \"\\:0030\"]");
    assert_eq!(
        means("2f_x,y"),
        "Times[2, Subscript[f, \"\\:0078\\:002c\\:0079\"]]"
    );
    assert_eq!(means("e_1>^2"), "Power[Subscript[e, \"\\:0031\"], 2]");
    assert_eq!(means("log_2>x"), "Log[2, x]");
    assert_eq!(error("a_1+1").message, Msg::SubscriptContents);
}

#[test]
fn subscripted_names_under_operators() {
    let a1 = "Subscript[a, \"\\:0031\"]";
    assert_eq!(means("inta_1>da_1"), format!("Integrate[{a1}, {a1}]"));
    assert_eq!(means("d/da_1>>a"), format!("D[a, {{{a1}, 1}}]"));
    assert_eq!(means("suma_1>=1>2>k"), format!("Sum[k, {{{a1}, 1, 2}}]"));
}
