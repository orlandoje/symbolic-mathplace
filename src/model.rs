//! The formula tree. Every editable child of a node is itself a `Row` (a slot).

#[derive(Clone, Debug, PartialEq)]
pub enum Node {
    Sym(char),
    Frac {
        num: Row,
        den: Row,
    },
    /// A power of the node before it, so the base needs no slot of its own.
    Sup {
        exp: Row,
    },
    /// A subscript of the node before it.
    Sub {
        sub: Row,
    },
    Sqrt {
        body: Row,
    },
    Fence {
        open: char,
        body: Row,
    },
    Integral {
        lower: Row,
        upper: Row,
        body: Row,
    },
}

pub type Row = Vec<Node>;

/// Which child rows lead to a row: (node index, slot index) per level.
pub type Path = Vec<(usize, usize)>;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Caret {
    pub path: Path,
    pub index: usize,
}

impl Node {
    pub fn slots(&self) -> Vec<&Row> {
        match self {
            Node::Sym(_) => vec![],
            Node::Frac { num, den } => vec![num, den],
            Node::Sup { exp } => vec![exp],
            Node::Sub { sub } => vec![sub],
            Node::Sqrt { body } | Node::Fence { body, .. } => vec![body],
            Node::Integral { lower, upper, body } => vec![lower, upper, body],
        }
    }

    pub fn slot_mut(&mut self, slot: usize) -> &mut Row {
        match (self, slot) {
            (Node::Frac { num, .. }, 0) => num,
            (Node::Frac { den, .. }, 1) => den,
            (Node::Sup { exp }, 0) => exp,
            (Node::Sub { sub }, 0) => sub,
            (Node::Sqrt { body } | Node::Fence { body, .. }, 0) => body,
            (Node::Integral { lower, .. }, 0) => lower,
            (Node::Integral { upper, .. }, 1) => upper,
            (Node::Integral { body, .. }, 2) => body,
            (node, slot) => unreachable!("no slot {slot} in {node:?}"),
        }
    }
}

pub fn closing(open: char) -> char {
    match open {
        '[' => ']',
        '{' => '}',
        _ => ')',
    }
}

pub fn row_at<'a>(mut row: &'a Row, path: &[(usize, usize)]) -> &'a Row {
    for &(node, slot) in path {
        row = row[node].slots()[slot];
    }
    row
}

pub fn row_at_mut<'a>(mut row: &'a mut Row, path: &[(usize, usize)]) -> &'a mut Row {
    for &(node, slot) in path {
        row = row[node].slot_mut(slot);
    }
    row
}
