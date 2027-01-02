use super::*;

#[test]
fn every_template_has_a_command_and_a_button() {
    let samples = [
        Node::Frac {
            num: vec![],
            den: vec![],
        },
        Node::Sup { exp: vec![] },
        Node::Sub { sub: vec![] },
        Node::Sqrt { body: vec![] },
        Node::Root {
            index: vec![],
            body: vec![],
        },
        Node::Integral {
            lower: vec![],
            upper: vec![],
            body: vec![],
        },
        Node::BigOp {
            op: '∑',
            lower: vec![],
            upper: vec![],
            body: vec![],
        },
        Node::BigOp {
            op: '∏',
            lower: vec![],
            upper: vec![],
            body: vec![],
        },
        Node::Limit {
            sub: vec![],
            body: vec![],
        },
        Node::Vector { body: vec![] },
    ];
    for node in samples {
        let id = made_by(&node).expect("a template has a command");
        let command = COMMANDS.iter().find(|c| c.id == id).expect("in COMMANDS");
        assert!(command.preview().is_some(), "{id:?} has no preview");
        assert_eq!(command.toolbar, Some(Group::Templates), "{id:?}");
    }
}

#[test]
fn the_toolbar_is_grouped_in_order() {
    let ids = |g| toolbar(g).map(|c| c.id).collect::<Vec<_>>();
    assert_eq!(
        ids(Group::Edit),
        [CommandId::Evaluate, CommandId::Undo, CommandId::Redo]
    );
    assert_eq!(ids(Group::Templates).len(), 12);
    assert_eq!(
        ids(Group::Symbols),
        [
            CommandId::Pi,
            CommandId::Infinity,
            CommandId::DotProduct,
            CommandId::CrossProduct
        ]
    );
    // Every command's id appears once.
    for command in COMMANDS.iter() {
        assert_eq!(COMMANDS.iter().filter(|c| c.id == command.id).count(), 1);
    }
}

#[test]
fn stop_takes_the_place_of_evaluate_while_the_engine_runs() {
    for command in toolbar(Group::Edit) {
        assert_eq!(command.in_toolbar(false).id, command.id);
        let running = command.in_toolbar(true).id;
        match command.id {
            CommandId::Evaluate => assert_eq!(running, CommandId::Stop),
            id => assert_eq!(running, id),
        }
    }
}

#[test]
fn every_group_has_buttons_and_is_listed() {
    for group in [Group::Edit, Group::Templates, Group::Symbols] {
        assert!(GROUPS.contains(&group), "{group:?} is not in GROUPS");
        assert!(toolbar(group).next().is_some(), "{group:?} is empty");
    }
    // Each button runs its command's own action.
    for group in GROUPS {
        for command in toolbar(group) {
            assert_eq!(command.toolbar, Some(group));
        }
    }
}

#[test]
fn the_toolbar_asks_for_a_size_but_the_palette_inserts_two_by_two() {
    let matrix = COMMANDS.iter().find(|c| c.id == CommandId::Matrix).unwrap();
    assert_eq!(matrix.button_action(), Action::PickMatrix);
    assert_eq!(matrix.action, Action::Type("mat"));
    // Every other command's button does what its palette entry does.
    for command in COMMANDS.iter().filter(|c| c.id != CommandId::Matrix) {
        assert_eq!(command.button_action(), command.action);
    }
}

#[test]
fn every_panel_has_a_command_that_opens_and_closes_it() {
    for panel in PANELS {
        assert!(
            COMMANDS
                .iter()
                .any(|c| c.action == Action::TogglePanel(panel))
        );
        assert_eq!(panel.toggle(None), Some(panel));
        assert_eq!(panel.toggle(Some(panel)), None);
    }
}
