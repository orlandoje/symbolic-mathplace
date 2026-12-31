//! Typing: characters, templates and the words that turn into them.

use super::*;
use crate::symbols::{SYMBOLS, is_binary_operator};

impl Editor {
    pub(super) fn insert(&mut self, node: Node) {
        let index = self.caret.index;
        self.row_mut().insert(index, node);
        self.caret.index += 1;
    }

    /// Inserts a template and puts the caret in its `slot`.
    pub(super) fn enter(&mut self, node: Node, slot: usize) {
        let index = self.caret.index;
        self.row_mut().insert(index, node);
        self.caret.path.push((index, slot));
        self.caret.index = self.row().len();
    }

    pub fn type_char(&mut self, c: char) {
        match c {
            '/' => self.fraction(),
            '^' | '_' => self.script(c),
            '|' if self.closes_bars() => self.close(c),
            '(' | '[' | '{' | '|' => {
                self.save();
                let body = self.take_selection();
                let wrapped = !body.is_empty();
                self.enter(Node::Fence { open: c, body }, 0);
                if wrapped {
                    self.leave();
                }
            }
            ')' | ']' | '}' => self.close(c),
            '>' if self.selection().is_none()
                && self.caret.index > 0
                && self.row()[self.caret.index - 1] == Node::Sym('-') =>
            {
                // `->` is an arrow.
                self.save();
                let at = self.caret.index - 1;
                self.row_mut()[at] = Node::Sym('→');
            }
            _ => {
                self.save();
                self.take_selection();
                self.insert(Node::Sym(c));
                self.expand_word();
            }
        }
    }

    /// Moves the caret to just after the node that holds it.
    pub(super) fn leave(&mut self) {
        if let Some((node, _)) = self.caret.path.pop() {
            self.caret.index = node + 1;
        }
    }

    pub(super) fn close(&mut self, c: char) {
        for depth in (0..self.caret.path.len()).rev() {
            let (node, _) = self.caret.path[depth];
            let row = row_at(&self.root, &self.caret.path[..depth]);
            if matches!(row[node], Node::Fence { open, .. } if closing(open) == c) {
                self.caret.path.truncate(depth);
                self.caret.index = node + 1;
                self.anchor = None;
                return;
            }
        }
    }

    /// Whether `|` ends the bars around the caret rather than opening new ones: they are
    /// the nearest brackets, and a value stands before the caret.
    fn closes_bars(&self) -> bool {
        // A function name is not a value yet: its argument may be in bars.
        let name_before = (0..self.caret.index).any(|i| {
            function_at(self.row(), i).is_some_and(|(name, _)| i + name.len() == self.caret.index)
        });
        let value_before = self.caret.index > 0
            && !name_before
            && !matches!(
                self.row()[self.caret.index - 1],
                Node::Sym(c) if c == ',' || is_binary_operator(c)
            );
        let nearest = (0..self.caret.path.len()).rev().find_map(|depth| {
            let row = row_at(&self.root, &self.caret.path[..depth]);
            match row[self.caret.path[depth].0] {
                Node::Fence { open, .. } => Some(open),
                _ => None,
            }
        });
        self.selection().is_none() && value_before && nearest == Some('|')
    }

    pub(super) fn fraction(&mut self) {
        self.save();
        let mut num = self.take_selection();
        if num.is_empty() {
            let end = self.caret.index;
            let start = self.row()[..end]
                .iter()
                .rposition(is_separator)
                .map_or(0, |i| i + 1);
            num = self.row_mut().drain(start..end).collect();
            self.caret.index = start;
        }
        let slot = usize::from(!num.is_empty());
        let frac = Node::Frac {
            num,
            den: Vec::new(),
        };
        self.enter(frac, slot);
    }

    pub(super) fn script(&mut self, c: char) {
        self.save();
        let selected = self.take_selection();
        match selected.len() {
            0 => {}
            1 => selected.into_iter().for_each(|n| self.insert(n)),
            _ => self.insert(Node::Fence {
                open: '(',
                body: selected,
            }),
        }
        // A second power or subscript continues the first instead of sitting beside it.
        let previous = self.caret.index.checked_sub(1).map(|i| &self.row()[i]);
        if matches!(
            (c, previous),
            ('^', Some(Node::Sup { .. })) | ('_', Some(Node::Sub { .. }))
        ) {
            self.left(false);
            return;
        }
        let node = if c == '^' {
            Node::Sup { exp: Vec::new() }
        } else {
            Node::Sub { sub: Vec::new() }
        };
        self.enter(node, 0);
    }

    /// Turns `\name` before the caret into its symbol. True if the letters are, or may
    /// still become, such a name, so that no plain word is taken out of them.
    fn expand_symbol(&mut self) -> bool {
        let end = self.caret.index;
        let mut letters = String::new();
        let mut start = end;
        while start > 0
            && let Node::Sym(c) = self.row()[start - 1]
            && c.is_ascii_alphabetic()
        {
            letters.insert(0, c);
            start -= 1;
        }
        if start == 0 || self.row()[start - 1] != Node::Sym('\\') {
            return false;
        }
        let word = format!("\\{letters}");
        if let Some(symbol) = SYMBOLS.iter().find(|s| s.word == word) {
            // Undoing the expansion gives back the typed letters.
            self.save();
            self.row_mut().drain(start - 1..end);
            self.caret.index = start - 1;
            self.insert(Node::Sym(symbol.ch));
            return true;
        }
        SYMBOLS.iter().any(|s| s.word.starts_with(&word))
    }

    pub(super) fn expand_word(&mut self) {
        if self.expand_symbol() {
            return;
        }
        let end = self.caret.index;
        let Some(word) = WORDS.into_iter().find(|word| {
            let length = word.len();
            end >= length
                && self.row()[end - length..end]
                    .iter()
                    .zip(word.chars())
                    .all(|(node, c)| *node == Node::Sym(c))
        }) else {
            return;
        };
        // Letters that belong to a function name stay: `sin t` holds no `int`.
        let start = end - word.len();
        let in_name = (0..start)
            .any(|i| function_at(self.row(), i).is_some_and(|(name, _)| i + name.len() > start));
        if in_name {
            return;
        }
        // Undoing the expansion gives back the typed letters.
        self.save();
        // `\sqrt` is the same as `sqrt`.
        let backslash = start > 0 && self.row()[start - 1] == Node::Sym('\\');
        let start = start - usize::from(backslash);
        self.row_mut().drain(start..end);
        self.caret.index = start;
        match word {
            "sqrt" => self.enter(Node::Sqrt { body: Vec::new() }, 0),
            "root" => {
                let node = Node::Root {
                    index: Vec::new(),
                    body: Vec::new(),
                };
                self.enter(node, 0);
            }
            "int" => {
                let integral = Node::Integral {
                    lower: Vec::new(),
                    upper: Vec::new(),
                    body: Vec::new(),
                };
                self.enter(integral, 2);
            }
            "sum" | "prod" => {
                let op = if word == "sum" { '∑' } else { '∏' };
                let node = Node::BigOp {
                    op,
                    lower: Vec::new(),
                    upper: Vec::new(),
                    body: Vec::new(),
                };
                self.enter(node, 0);
            }
            "lim" => {
                let node = Node::Limit {
                    sub: Vec::new(),
                    body: Vec::new(),
                };
                self.enter(node, 0);
            }
            "mat" => self.enter(Node::matrix(2, 2), 0),
            "vec" => self.enter(Node::Vector { body: Vec::new() }, 0),
            "dot" => self.insert(Node::Sym('·')),
            "cross" => self.insert(Node::Sym('×')),
            "inf" => self.insert(Node::Sym('∞')),
            _ => self.insert(Node::Sym('π')),
        }
    }
}

/// Whether a fraction's numerator stops at this node.
pub(super) fn is_separator(node: &Node) -> bool {
    matches!(node, Node::Sym(c) if *c == ',' || is_binary_operator(*c))
        || matches!(
            node,
            Node::Integral { .. } | Node::BigOp { .. } | Node::Limit { .. }
        )
}
