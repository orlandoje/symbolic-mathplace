use serde_json::{Value, json};

use super::answer::*;
use super::*;
use crate::model::Node;
use crate::{editor::Editor, meaning};

fn evaluate(expression: &str) -> Result<Answer, Msg> {
    Run::default().job(expression.into())()
}

fn s(text: &str) -> Value {
    json!(text.chars().map(|c| c as u32).collect::<Vec<_>>())
}

fn syms(text: &str) -> Row {
    text.chars().map(Node::Sym).collect()
}

#[test]
fn boxes_become_a_formula() {
    let boxes = json!([
        "row",
        [
            ["frac", s("1"), ["sqrt", s("π")]],
            s(" "),
            s("log"),
            s("("),
            ["sup", s("x"), s("2")],
            s(")"),
        ]
    ]);
    assert_eq!(
        formula(&boxes).unwrap(),
        vec![
            Node::Frac {
                num: syms("1"),
                den: vec![Node::Sqrt { body: syms("π") }],
            },
            Node::Sym('l'),
            Node::Sym('o'),
            Node::Sym('g'),
            Node::Fence {
                open: '(',
                body: vec![Node::Sym('x'), Node::Sup { exp: syms("2") }],
            },
        ]
    );
}

#[test]
fn a_grid_becomes_a_matrix_without_doubled_brackets() {
    let boxes = json!([
        "row",
        [
            s("("),
            s("\u{2060}"),
            [
                "grid",
                [[s("1"), ["sup", s("x"), s("2")]], [s("3"), s("4")]]
            ],
            s("\u{2060}"),
            s(")"),
        ]
    ]);
    assert_eq!(
        formula(&boxes).unwrap(),
        vec![Node::Matrix {
            cols: 2,
            cells: vec![
                syms("1"),
                vec![Node::Sym('x'), Node::Sup { exp: syms("2") }],
                syms("3"),
                syms("4"),
            ],
        }]
    );
}

#[test]
fn a_ragged_or_empty_grid_is_shown_as_text() {
    let ragged = json!(["grid", [[s("1"), s("2")], [s("3")]]]);
    assert_eq!(formula(&ragged), None);
    assert_eq!(formula(&json!(["grid", []])), None);
}

#[test]
fn special_characters_are_translated_or_refused() {
    assert_eq!(formula(&s("\u{f74d}\u{f74e}\u{f7c1}")), None);
    assert_eq!(
        formula(&s("\u{f74d}\u{f74e}\u{f81c}")).unwrap(),
        syms("eiC")
    );
}

#[test]
fn an_integral_takes_the_rest_of_its_row() {
    let boxes = json!([
        "row",
        [["subsup", s("∫"), s("0"), s("1")], s("x"), s("\u{f74c}"),]
    ]);
    assert_eq!(
        formula(&boxes).unwrap(),
        vec![Node::Integral {
            lower: syms("0"),
            upper: syms("1"),
            body: syms("xd"),
        }]
    );
}

#[test]
fn output_is_read_after_any_messages() {
    let ok = format!("Solve::warn: x\nmp:[{},{}]\n", s("2"), s("2"));
    assert_eq!(read(&ok), Ok(Answer::Formula(syms("2"))));
    let text = format!("mp:[\"$Failed\",{}]", s("CubeRoot[x]"));
    assert_eq!(read(&text), Ok(Answer::Text("CubeRoot[x]".into())));
    assert_eq!(
        read("\nNot activated.\n"),
        Err(Msg::Raw("Not activated.".into()))
    );
}

#[test]
fn the_expression_is_substituted_once() {
    assert!(program("Plus[1, 2]").contains("value = Plus[1, 2];"));
}

/// A process that would outlast the test if nothing ended it.
#[cfg(unix)]
fn sleeper() -> std::process::Command {
    let mut command = std::process::Command::new("sleep");
    command.arg("600");
    command
}

#[cfg(unix)]
#[test]
fn stopping_or_dropping_a_run_ends_its_process() {
    for drop_it in [false, true] {
        let run = Run::default();
        let state = run.0.clone();
        let worker = std::thread::spawn(move || finish(sleeper(), &state));
        while run.0.lock().unwrap().child.is_none() && !worker.is_finished() {
            std::thread::yield_now();
        }
        if drop_it {
            drop(run);
        } else {
            run.stop();
        }
        assert_eq!(worker.join().unwrap(), Err(Msg::Stopped));
    }
}

#[cfg(unix)]
#[test]
fn a_run_stopped_before_it_starts_starts_nothing() {
    let run = Run::default();
    run.stop();
    assert_eq!(finish(sleeper(), &run.0), Err(Msg::Stopped));
    assert!(run.0.lock().unwrap().child.is_none());
}

#[test]
#[ignore = "needs an activated Wolfram Engine"]
fn the_engine_can_be_stopped() {
    let run = Run::default();
    let job = run.job("Pause[600]".into());
    let worker = std::thread::spawn(job);
    std::thread::sleep(std::time::Duration::from_secs(10));
    run.stop();
    assert_eq!(worker.join().unwrap(), Err(Msg::Stopped));
}

#[test]
#[ignore = "needs an activated Wolfram Engine"]
fn the_engine_answers() {
    let evaluate_typed = |keys: &str| {
        let mut editor = Editor::default();
        keys.chars().for_each(|c| editor.type_char(c));
        let expression = meaning::expression(&editor.root).unwrap();
        evaluate(&expression).unwrap_or_else(|e| panic!("{keys}: {e}"))
    };
    assert_eq!(evaluate_typed("1+1"), Answer::Formula(syms("2")));
    assert_eq!(evaluate_typed("C+C"), {
        let two_c = syms("2C");
        Answer::Formula(two_c)
    });
    for keys in ["x^2", "intsinxdx", "sin(pi/3", "lnx+e^x", "x<1"] {
        let mut editor = Editor::default();
        keys.chars().for_each(|c| editor.type_char(c));
        let expression = meaning::expression(&editor.root).expect(keys);
        let answer = evaluate(&expression);
        assert!(
            matches!(answer, Ok(Answer::Formula(_))),
            "{keys}: {answer:?}"
        );
    }
    for expression in [
        "Equal[Power[x, 2], 9]",
        "Equal[Power[x, 2], -1]",
        "Integrate[Divide[1, Sqrt[Plus[1, Power[x, 2]]]], x]",
        "Integrate[Divide[1, x], x]",
        "Integrate[Divide[1, x], {x, 0, 1}]",
        "Plus[Erf[z], Times[Sqrt[Pi], Log[2, x]]]",
    ] {
        let answer = evaluate(expression);
        println!("{expression} -> {answer:?}");
        assert!(matches!(answer, Ok(Answer::Formula(_))), "{expression}");
    }
}

#[test]
fn precision_marks_are_dropped_from_numbers() {
    assert_eq!(formula(&s("2.5`")).unwrap(), syms("2.5"));
    assert_eq!(formula(&s("1.2`20.")).unwrap(), syms("1.2"));
}

#[test]
#[ignore = "needs an activated Wolfram Engine"]
fn the_engine_answers_in_decimals_and_in_text() {
    let decimal = evaluate("Plus[1.5, 1]");
    assert_eq!(decimal, Ok(Answer::Formula(syms("2.5"))));
    let matrix = evaluate("CubeRoot[x]");
    assert!(matches!(matrix, Ok(Answer::Text(_))), "{matrix:?}");
    println!("{:?}", evaluate("Times[1.0, Power[10, 20]]"));
}

#[test]
fn large_numbers_are_drawn_as_powers_of_ten() {
    let mut expected = syms("1×10");
    expected.push(Node::Sup { exp: syms("20") });
    assert_eq!(formula(&s("1.`*^20")).unwrap(), expected);
}

#[test]
#[ignore = "needs an activated Wolfram Engine"]
fn the_engine_sums_and_takes_limits() {
    let pi_squared_over_six = vec![Node::Frac {
        num: vec![Node::Sym('π'), Node::Sup { exp: syms("2") }],
        den: syms("6"),
    }];
    for (keys, expected) in [
        ("sumk=1>inf>1/k^2", pi_squared_over_six),
        ("limx→0>sinx/x", syms("1")),
    ] {
        let mut editor = Editor::default();
        for c in keys.chars() {
            if c == '>' {
                editor.key(crate::editor::Key {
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
        let expression = meaning::expression(&editor.root).expect(keys);
        assert_eq!(
            evaluate(&expression),
            Ok(Answer::Formula(expected)),
            "{keys}"
        );
    }
}

#[test]
#[ignore = "needs an activated Wolfram Engine"]
fn the_engine_works_with_matrices() {
    // det of [[1,2],[3,4]] is -2; the inverse of [[1,2],[3,4]] is a matrix; a product too.
    let run =
        |expression: &str| evaluate(expression).unwrap_or_else(|e| panic!("{expression}: {e}"));
    assert_eq!(
        run("Det[List[List[1, 2], List[3, 4]]]"),
        Answer::Formula(syms("-2"))
    );
    let Answer::Formula(row) = run("Times[2, List[List[1, 2], List[3, 4]]]") else {
        panic!("not a formula")
    };
    assert!(
        matches!(&row[..], [Node::Matrix { cols: 2, cells }] if cells.len() == 4),
        "{row:?}"
    );
    let Answer::Formula(row) = run("Inverse[List[List[1, 2], List[3, 4]]]") else {
        panic!("not a formula")
    };
    assert!(
        matches!(&row[..], [Node::Matrix { cols: 2, .. }]),
        "{row:?}"
    );
}

#[test]
fn an_engine_refusal_is_said_in_words() {
    assert_eq!(
        read("mp:[\"error\",\"SideBySide\"]"),
        Err(Msg::VectorsSideBySide)
    );
    assert_eq!(
        read("mp:[\"error\",\"CrossNeedsThree\"]"),
        Err(Msg::CrossNeedsThree)
    );
}

#[test]
fn vector_boxes_become_a_formula() {
    let boxes = json!([
        "row",
        [["vec", s("a")], s("\u{f4a0}"), ["abs", ["vec", s("b")]]]
    ]);
    assert_eq!(
        formula(&boxes).unwrap(),
        vec![
            Node::Vector { body: syms("a") },
            Node::Sym('×'),
            Node::Fence {
                open: '|',
                body: vec![Node::Vector { body: syms("b") }],
            },
        ]
    );
}

#[test]
#[ignore = "needs an activated Wolfram Engine"]
fn the_engine_works_with_vectors() {
    let answer = |keys: &str| {
        let mut editor = Editor::default();
        for c in keys.chars() {
            if c == '>' {
                editor.key(crate::editor::Key {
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
        let expression = meaning::expression(&editor.root).expect(keys);
        evaluate(&expression)
    };
    let row = |keys: &str| match answer(keys) {
        Ok(Answer::Formula(row)) => row,
        other => panic!("{keys}: {other:?}"),
    };
    let fence = |open: char, body: Row| vec![Node::Fence { open, body }];
    let vec = |name: &str| Node::Vector { body: syms(name) };
    let squared = || {
        let mut row = fence('|', vec![vec("a")]);
        row.push(Node::Sup { exp: syms("2") });
        row
    };

    assert_eq!(row("(1,2,3)>dot(4,5,6)"), syms("32"));
    assert_eq!(row("(1,0,0)>cross(0,1,0)"), fence('(', syms("0,0,1")));
    assert_eq!(row("|(3,4)"), syms("5"));
    assert_eq!(row("|-2"), syms("2"));
    assert_eq!(row("veca>dotveca"), squared());
    assert_eq!(row("veca>crossveca"), syms("0"));
    assert_eq!(row("veca>crossveca>+vecb"), vec![vec("b")]);
    assert_eq!(row("veca>*veca"), squared());
    assert_eq!(row("(1,2,3)>*(4,5,6)"), syms("32"));
    assert_eq!(row("2*(1,2)"), fence('(', syms("2,4")));
    // A matrix times a vector is still a vector, which `*` can dot.
    assert_eq!(row("(mat1>0>0>1>(1,2)>)>*(3,4)"), syms("11"));
    // Distribution.
    let mut sum = squared();
    sum.push(Node::Sym('+'));
    sum.extend([vec("a"), Node::Sym('·'), vec("b")]);
    assert_eq!(row("veca>dot(veca>+vecb>)"), sum);
    assert_eq!(row("vecb>crossveca>+veca>crossvecb"), syms("0"));
    assert_eq!(row("(1,2)>+(3,4)"), fence('(', syms("4,6")));
    assert_eq!(row("2(1,2)"), fence('(', syms("2,4")));
    let mut sum = fence('(', syms("1,2,3"));
    sum.extend([Node::Sym('+'), vec("a")]);
    assert_eq!(row("veca>+(1,2,3)"), sum);
    let mut sum = fence('(', syms("1,0,0"));
    sum.extend([Node::Sym('·'), vec("a"), Node::Sym('+'), Node::Sym('1')]);
    assert_eq!(row("(veca>+(1,2,3)>)>dot(1,0,0)"), sum);
    let product = vec![Node::Sym('2'), vec("a"), Node::Sym('×'), vec("b")];
    assert_eq!(row("2veca>crossvecb"), product);
    let length = fence('|', vec![vec("a"), Node::Sym('+'), vec("b")]);
    assert_eq!(row("|veca>+vecb"), length);
    assert_eq!(row("d/dx>(x,x^2>>)"), fence('(', syms("1,2x")));
    // Components beside an arrow: their own product is still 14.
    let dotted = row("(veca>+(1,2,3)>)>dot(veca>+(1,2,3)>)");
    assert!(
        dotted.contains(&Node::Sym('1')) && dotted.contains(&Node::Sym('4')),
        "{dotted:?}"
    );
    // No solution stays an empty list.
    assert_eq!(row("x=x+1"), fence('{', vec![]));

    let product = vec![Node::Matrix {
        cols: 2,
        cells: ["7", "10", "15", "22"].map(syms).to_vec(),
    }];
    assert_eq!(row("{{1,2>,{3,4>>{{1,2>,{3,4"), product);
    assert_eq!(row("mat1>2>3>4>mat1>2>3>4"), product);

    // A one-column matrix is the same vector.
    let column = Node::Matrix {
        cols: 1,
        cells: vec![syms("1"), syms("2"), syms("3")],
    };
    let expression = meaning::expression(&vec![column.clone(), Node::Sym('·'), column]).unwrap();
    assert_eq!(evaluate(&expression), Ok(Answer::Formula(syms("14"))));
    assert_eq!(
        evaluate("mpDot[List[List[1], List[2]], List[List[3], List[4]]]"),
        Ok(Answer::Formula(syms("11")))
    );

    for (keys, error) in [
        ("(1,2)>(3,4)", Msg::VectorsSideBySide),
        ("veca>vecb", Msg::VectorsSideBySide),
        ("(1,2)>cross(3,4)", Msg::CrossNeedsThree),
        ("(1,2)>dot(3,4,5)", Msg::VectorSizes),
        ("xdoty", Msg::NeedsVectors),
        ("veca>+1", Msg::NumberAndVector),
        ("(1,2)>+1", Msg::NumberAndVector),
        ("veca>^2", Msg::VectorPower),
        ("1/veca", Msg::DivideByVector),
        ("(veca>+(1,2)>)>crossvecb", Msg::CrossNeedsThree),
        ("sqrtveca", Msg::NotSupportedForVectors),
        ("sin(veca>)", Msg::NotSupportedForVectors),
    ] {
        assert_eq!(answer(keys), Err(error), "{keys}");
    }
}

#[test]
#[ignore = "needs an activated Wolfram Engine"]
fn symbols_evaluate() {
    let syms = |text: &str| text.chars().map(Node::Sym).collect::<Row>();
    let run = |text: &str| evaluate(&meaning::expression(&syms(text)).unwrap()).unwrap();
    assert_eq!(run("θ+θ"), Answer::Formula(syms("2θ")));
    assert_eq!(
        run("2±1"),
        Answer::Formula(vec![Node::Fence {
            open: '{',
            body: syms("3,1"),
        }])
    );
    let braces = |text: &str| {
        Answer::Formula(vec![Node::Fence {
            open: '{',
            body: syms(text),
        }])
    };
    assert_eq!(run("x≤1"), Answer::Formula(syms("x≤1")));
    assert_eq!(run("x≥1"), Answer::Formula(syms("x≥1")));
    assert_eq!(run("x≠1"), Answer::Formula(syms("x-1≠0")));
    assert_eq!(run("x=±2"), braces("x=2,x=-2"));
    assert_eq!(run("Γ=1"), Answer::Formula(syms("Γ=1")));
    // A Greek vector.
    let alpha = Node::Vector { body: syms("α") };
    let square = vec![alpha.clone(), Node::Sym('·'), alpha];
    println!(
        "{:?}",
        evaluate(&meaning::expression(&square).unwrap()).unwrap()
    );
}

#[test]
#[ignore = "needs Wolfram Engine"]
fn subscripted_names_come_back_as_subscripts() {
    let row = vec![
        Node::Sym('f'),
        Node::Sub { sub: syms("x,y") },
        Node::Sym('+'),
        Node::Sym('f'),
        Node::Sub { sub: syms("x,y") },
    ];
    let answer = evaluate(&meaning::expression(&row).unwrap()).unwrap();
    let mut expected = syms("2");
    expected.extend([Node::Sym('f'), Node::Sub { sub: syms("x,y") }]);
    assert_eq!(answer, Answer::Formula(expected));
}

#[test]
#[ignore = "needs Wolfram Engine"]
fn a_variable_holding_a_matrix_takes_matrix_powers() {
    let cells = ["1", "1", "1", "1"].map(syms).to_vec();
    let square = vec![
        Node::Matrix { cols: 2, cells },
        Node::Sup { exp: syms("2") },
    ];
    // M is the square of a matrix, not written as a matrix itself.
    let m = meaning::Definition {
        symbol: "M".into(),
        label: "M".into(),
        value: &square,
    };
    let formula = vec![Node::Sym('M'), Node::Sup { exp: syms("2") }];
    let reading = meaning::read(&formula, &[m]).unwrap();
    // M is [[1, 2], [0, 1]], so M² is [[1, 4], [0, 1]]; entry by entry it would be
    // M⁴ is all eights; the square of M², entry by entry, would be all fours.
    let cells = ["8", "8", "8", "8"].map(syms).to_vec();
    assert_eq!(
        evaluate(&reading.expression).unwrap(),
        Answer::Formula(vec![Node::Matrix { cols: 2, cells }])
    );
}
