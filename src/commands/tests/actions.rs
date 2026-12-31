use super::*;

#[test]
fn commands_change_the_formula_like_the_keys_do() {
    let mut editor = Editor::default();
    apply(&mut editor, Action::Type("sum"));
    assert_eq!(editor.root.len(), 1);
    // Undoing the expansion gives back the typed letters.
    apply(&mut editor, Action::Undo);
    assert_eq!(editor.root.len(), 3);
    apply(&mut editor, Action::Redo);
    assert_eq!(editor.root.len(), 1);
    apply(&mut editor, Action::Clear);
    assert!(editor.root.is_empty());
    // Clearing can be undone.
    apply(&mut editor, Action::Undo);
    assert_eq!(editor.root.len(), 1);
}

#[test]
fn a_fraction_takes_what_is_before_it() {
    let mut editor = Editor::default();
    apply(&mut editor, Action::Type("ab"));
    apply(&mut editor, Action::Type("/"));
    assert!(matches!(editor.root[..], [crate::model::Node::Frac { .. }]));
    apply(&mut editor, Action::Clear);
    apply(&mut editor, Action::Type("xy"));
    apply(&mut editor, Action::SelectAll);
    assert_eq!(editor.selection(), Some(0..2));
}

#[test]
fn every_template_command_makes_its_template() {
    use crate::model::Node;
    let expected = |id: CommandId, node: &Node| match id {
        CommandId::Fraction => matches!(node, Node::Frac { .. }),
        CommandId::Power => matches!(node, Node::Sup { .. }),
        CommandId::Index => matches!(node, Node::Sub { .. }),
        CommandId::SquareRoot => matches!(node, Node::Sqrt { .. }),
        CommandId::NthRoot => matches!(node, Node::Root { .. }),
        CommandId::Integral => matches!(node, Node::Integral { .. }),
        CommandId::Summation => matches!(node, Node::BigOp { op: '∑', .. }),
        CommandId::Product => matches!(node, Node::BigOp { op: '∏', .. }),
        CommandId::Limit => matches!(node, Node::Limit { .. }),
        CommandId::Matrix => matches!(node, Node::Matrix { .. }),
        CommandId::Pi => *node == Node::Sym('π'),
        CommandId::Infinity => *node == Node::Sym('∞'),
        CommandId::Vector => matches!(node, Node::Vector { .. }),
        CommandId::AbsoluteValue => matches!(node, Node::Fence { open: '|', .. }),
        CommandId::DotProduct => *node == Node::Sym('·'),
        CommandId::CrossProduct => *node == Node::Sym('×'),
        CommandId::Symbol(c) => *node == Node::Sym(c),
        CommandId::DefineVariable => *node == Node::Sym(':'),
        other => panic!("{other:?} is not a template"),
    };
    for command in COMMANDS
        .iter()
        .filter(|c| matches!(c.action, Action::Type(_)))
    {
        let mut by_command = Editor::default();
        let mut by_hand = Editor::default();
        for editor in [&mut by_command, &mut by_hand] {
            // A fraction or script needs something before it.
            editor.type_char('x');
        }
        apply(&mut by_command, command.action);
        let Action::Type(text) = command.action else {
            unreachable!()
        };
        text.chars().for_each(|c| by_hand.type_char(c));
        assert_eq!(by_command.root, by_hand.root, "{:?}", command.id);
        assert!(
            by_command.root.iter().any(|n| expected(command.id, n)),
            "{:?}",
            command.id
        );
    }
}

#[test]
fn matrix_commands_work_on_the_matrix_around_the_caret() {
    let mut editor = Editor::default();
    apply(&mut editor, Action::Type("mat"));
    apply(&mut editor, Action::Matrix(Relative::RowBelow));
    apply(&mut editor, Action::Matrix(Relative::ColumnRight));
    assert!(matches!(&editor.root[..], [Node::Matrix { cols: 3, cells }] if cells.len() == 9));
    apply(&mut editor, Action::Matrix(Relative::RemoveRow));
    apply(&mut editor, Action::Matrix(Relative::RemoveColumn));
    assert!(matches!(&editor.root[..], [Node::Matrix { cols: 2, cells }] if cells.len() == 4));
    // Outside any matrix they do nothing.
    let mut plain = Editor::default();
    apply(&mut plain, Action::Type("x"));
    apply(&mut plain, Action::Matrix(Relative::RowBelow));
    assert_eq!(plain.root.len(), 1);
}
