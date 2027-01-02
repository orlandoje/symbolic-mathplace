//! Editing operations on a formula. No GPUI types, so all of it is unit-tested.

use std::ops::Range;

use crate::model::{Caret, Node, Path, Row, closing, function_at, row_at, row_at_mut};

/// A key press, as far as the editor cares.
#[derive(Clone)]
pub struct Key<'a> {
    pub name: &'a str,
    /// The text the key produces, after the keyboard layout and dead keys.
    pub text: Option<&'a str>,
    pub control: bool,
    pub shift: bool,
    pub alt: bool,
}

#[derive(Default)]
pub struct Editor {
    pub root: Row,
    pub caret: Caret,
    /// The other end of the selection, in the caret's row.
    anchor: Option<usize>,
    undo: Vec<(Row, Caret)>,
    redo: Vec<(Row, Caret)>,
}

/// Words that turn into a template or symbol as soon as they are typed.
const WORDS: [&str; 12] = [
    "sqrt", "root", "int", "inf", "pi", "sum", "prod", "lim", "mat", "vec", "dot", "cross",
];

impl Editor {
    /// An editor of what is already written, the caret at its end.
    pub fn of(root: Row) -> Self {
        let caret = Caret {
            path: Vec::new(),
            index: root.len(),
        };
        Self {
            root,
            caret,
            ..Self::default()
        }
    }

    /// Handles a key; returns false if the editor has no use for it.
    pub fn key(&mut self, key: Key) -> bool {
        if let (true, Some(change)) = (key.alt && !key.control, alt_chord(&key)) {
            // Inside a matrix the chord is ours even if it cannot be applied.
            return self.matrix_relative(change) || self.matrix_at_caret().is_some();
        }
        match (key.control, key.name) {
            (true, "z") if key.shift => self.redo(),
            (true, "z") => self.undo(),
            (true, "y") => self.redo(),
            (true, "a") => self.select_all(),
            (false, "left") => self.left(key.shift),
            (false, "right") => self.right(key.shift),
            (false, "up") => self.vertical(true),
            (false, "down") => self.vertical(false),
            (false, "home") => self.jump(0, key.shift),
            (false, "end") => self.jump(self.row().len(), key.shift),
            (false, "tab") => self.next_empty(!key.shift),
            (false, "backspace") => self.delete(false),
            (false, "delete") => self.delete(true),
            _ => {
                let Some(text) = key.text else { return false };
                let typed: Vec<char> = text
                    .chars()
                    .filter(|c| !c.is_control() && !c.is_whitespace())
                    .collect();
                if key.control || typed.is_empty() {
                    return false;
                }
                typed.into_iter().for_each(|c| self.type_char(c));
            }
        }
        true
    }

    pub fn selection(&self) -> Option<Range<usize>> {
        let anchor = self.anchor?;
        let range = anchor.min(self.caret.index)..anchor.max(self.caret.index);
        (!range.is_empty()).then_some(range)
    }

    fn row(&self) -> &Row {
        row_at(&self.root, &self.caret.path)
    }

    fn row_mut(&mut self) -> &mut Row {
        row_at_mut(&mut self.root, &self.caret.path)
    }

    /// How many formulas undo can go back to.
    pub fn saved(&self) -> usize {
        self.undo.len()
    }

    /// Those from number `from` on, oldest first.
    pub fn saved_after(&self, from: usize) -> &[(Row, Caret)] {
        self.undo.get(from..).unwrap_or_default()
    }

    /// Remembers the current formula before a change.
    fn save(&mut self) {
        self.undo.push((self.root.clone(), self.caret.clone()));
        self.redo.clear();
    }

    pub fn undo(&mut self) {
        if let Some((root, caret)) = self.undo.pop() {
            self.redo.push((
                std::mem::replace(&mut self.root, root),
                std::mem::replace(&mut self.caret, caret),
            ));
            self.anchor = None;
        }
    }

    pub fn redo(&mut self) {
        if let Some((root, caret)) = self.redo.pop() {
            self.undo.push((
                std::mem::replace(&mut self.root, root),
                std::mem::replace(&mut self.caret, caret),
            ));
            self.anchor = None;
        }
    }

    pub fn click(&mut self, caret: Caret) {
        self.caret = caret;
        self.anchor = None;
    }

    /// Extends the selection to `to`, growing to whole templates when the two
    /// ends are in different rows.
    pub fn drag(&mut self, from: &Caret, to: &Caret) {
        let common = from
            .path
            .iter()
            .zip(&to.path)
            .take_while(|(a, b)| a == b)
            .count();
        // The range a caret covers in the common row.
        let span = |c: &Caret| match c.path.get(common) {
            Some(&(node, _)) => (node, node + 1),
            None => (c.index, c.index),
        };
        let (a, b) = (span(from), span(to));
        let forward = a.0 <= b.0;
        let (anchor, index) = if forward {
            (a.0, b.1.max(a.1))
        } else {
            (a.1, b.0)
        };
        self.caret = Caret {
            path: from.path[..common].to_vec(),
            index,
        };
        self.anchor = (anchor != index).then_some(anchor);
    }

    /// Empties the formula; undo brings it back.
    pub fn clear(&mut self) {
        if self.root.is_empty() {
            return;
        }
        self.save();
        self.root.clear();
        self.caret = Caret::default();
        self.anchor = None;
    }

    pub fn select_all(&mut self) {
        self.caret = Caret {
            path: Vec::new(),
            index: self.root.len(),
        };
        self.anchor = Some(0);
    }

    /// Removes the selected nodes and returns them.
    fn take_selection(&mut self) -> Row {
        let Some(range) = self.selection() else {
            self.anchor = None;
            return Vec::new();
        };
        self.anchor = None;
        self.caret.index = range.start;
        self.row_mut().drain(range).collect()
    }
}

mod clipboard;
mod delete;
mod matrix;
mod movement;
mod typing;

#[cfg(test)]
pub use clipboard::PASTE_LIMIT;
use matrix::alt_chord;
pub use matrix::{MatrixAt, MatrixOp, Relative};

#[cfg(test)]
mod tests;
