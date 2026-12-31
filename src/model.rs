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
    /// An n-th root: `index` is the n.
    Root {
        index: Row,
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
    /// A sum (Σ) or product (Π): the lower slot reads `k=1`.
    BigOp {
        op: char,
        lower: Row,
        upper: Row,
        body: Row,
    },
    /// A limit: the `sub` slot reads `x→a`.
    Limit {
        sub: Row,
        body: Row,
    },
    /// A symbolic vector: an arrow over its name.
    Vector {
        body: Row,
    },
    /// A grid of cells, row by row; a row holds `cols` cells.
    Matrix {
        cols: usize,
        cells: Vec<Row>,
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
    /// An empty matrix of `rows` by `cols` cells.
    pub fn matrix(rows: usize, cols: usize) -> Node {
        Node::Matrix {
            cols,
            cells: vec![Row::new(); rows * cols],
        }
    }

    pub fn slots(&self) -> Vec<&Row> {
        match self {
            Node::Sym(_) => vec![],
            Node::Frac { num, den } => vec![num, den],
            Node::Root { index, body } => vec![index, body],
            Node::Sup { exp } => vec![exp],
            Node::Sub { sub } => vec![sub],
            Node::Sqrt { body } | Node::Fence { body, .. } | Node::Vector { body } => vec![body],
            Node::Integral { lower, upper, body }
            | Node::BigOp {
                lower, upper, body, ..
            } => {
                vec![lower, upper, body]
            }
            Node::Limit { sub, body } => vec![sub, body],
            Node::Matrix { cells, .. } => cells.iter().collect(),
        }
    }

    pub fn slot_mut(&mut self, slot: usize) -> &mut Row {
        match (self, slot) {
            (Node::Frac { num, .. }, 0) => num,
            (Node::Frac { den, .. }, 1) => den,
            (Node::Root { index, .. }, 0) => index,
            (Node::Root { body, .. }, 1) => body,
            (Node::Sup { exp }, 0) => exp,
            (Node::Sub { sub }, 0) => sub,
            (Node::Sqrt { body } | Node::Fence { body, .. } | Node::Vector { body }, 0) => body,
            (Node::Integral { lower, .. } | Node::BigOp { lower, .. }, 0) => lower,
            (Node::Integral { upper, .. } | Node::BigOp { upper, .. }, 1) => upper,
            (Node::Integral { body, .. } | Node::BigOp { body, .. }, 2) => body,
            (Node::Limit { sub, .. }, 0) => sub,
            (Node::Limit { body, .. }, 1) => body,
            (Node::Matrix { cells, .. }, slot) if slot < cells.len() => &mut cells[slot],
            _ => unreachable!("slot {slot} is out of range"),
        }
    }
}

pub fn closing(open: char) -> char {
    match open {
        '[' => ']',
        '{' => '}',
        '|' => '|',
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

/// Function names and their Wolfram heads; a name comes before any it starts with.
const FUNCTIONS: [(&str, &str); 18] = [
    ("arcsin", "ArcSin"),
    ("arccos", "ArcCos"),
    ("arctan", "ArcTan"),
    ("arcsec", "ArcSec"),
    ("arccsc", "ArcCsc"),
    ("arccot", "ArcCot"),
    ("sinh", "Sinh"),
    ("cosh", "Cosh"),
    ("tanh", "Tanh"),
    ("sin", "Sin"),
    ("cos", "Cos"),
    ("tan", "Tan"),
    ("sec", "Sec"),
    ("csc", "Csc"),
    ("cot", "Cot"),
    ("log", "Log"),
    ("exp", "Exp"),
    ("ln", "Log"),
];

/// Further names that only take a plain argument.
const MORE_FUNCTIONS: [(&str, &str); 2] = [("erfc", "Erfc"), ("erf", "Erf")];

/// The function whose name is spelled by the symbols starting at `start`.
pub fn function_at(row: &[Node], start: usize) -> Option<(&'static str, &'static str)> {
    FUNCTIONS
        .into_iter()
        .chain(MORE_FUNCTIONS)
        .find(|(name, _)| {
            row.get(start..start + name.len()).is_some_and(|nodes| {
                nodes
                    .iter()
                    .zip(name.chars())
                    .all(|(node, c)| *node == Node::Sym(c))
            })
        })
}
