//! Editing operations on a formula. No GPUI types, so all of it is unit-tested.

use std::ops::Range;

use crate::model::{Caret, Node, Path, Row, closing, function_at, row_at, row_at_mut};

/// A key press, as far as the editor cares.
pub struct Key<'a> {
    pub name: &'a str,
    /// The text the key produces, after the keyboard layout and dead keys.
    pub text: Option<&'a str>,
    pub control: bool,
    pub shift: bool,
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
const WORDS: [&str; 7] = ["sqrt", "int", "inf", "pi", "sum", "prod", "lim"];

impl Editor {
    /// Handles a key; returns false if the editor has no use for it.
    pub fn key(&mut self, key: Key) -> bool {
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

    fn insert(&mut self, node: Node) {
        let index = self.caret.index;
        self.row_mut().insert(index, node);
        self.caret.index += 1;
    }

    /// Inserts a template and puts the caret in its `slot`.
    fn enter(&mut self, node: Node, slot: usize) {
        let index = self.caret.index;
        self.row_mut().insert(index, node);
        self.caret.path.push((index, slot));
        self.caret.index = self.row().len();
    }

    pub fn type_char(&mut self, c: char) {
        match c {
            '/' => self.fraction(),
            '^' | '_' => self.script(c),
            '(' | '[' | '{' => {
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
    fn leave(&mut self) {
        if let Some((node, _)) = self.caret.path.pop() {
            self.caret.index = node + 1;
        }
    }

    fn close(&mut self, c: char) {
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

    fn fraction(&mut self) {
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

    fn script(&mut self, c: char) {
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

    fn expand_word(&mut self) {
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
        self.row_mut().drain(start..end);
        self.caret.index = start;
        match word {
            "sqrt" => self.enter(Node::Sqrt { body: Vec::new() }, 0),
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
            "inf" => self.insert(Node::Sym('∞')),
            _ => self.insert(Node::Sym('π')),
        }
    }

    fn start_selection(&mut self, shift: bool) {
        if shift {
            self.anchor.get_or_insert(self.caret.index);
        }
    }

    /// Drops the selection, putting the caret at its start or end.
    fn collapse(&mut self, to_end: bool) -> bool {
        let range = self.selection();
        self.anchor = None;
        match range {
            Some(range) => {
                self.caret.index = if to_end { range.end } else { range.start };
                true
            }
            None => false,
        }
    }

    fn left(&mut self, shift: bool) {
        if !shift && self.collapse(false) {
            return;
        }
        self.start_selection(shift);
        if shift {
            if self.caret.index > 0 {
                self.caret.index -= 1;
            } else if let Some((node, _)) = self.caret.path.pop() {
                self.caret.index = node;
                self.anchor = Some(node + 1);
            }
            return;
        }
        if self.caret.index > 0 {
            let i = self.caret.index - 1;
            let slots = self.row()[i].slots().len();
            if slots == 0 {
                self.caret.index = i;
            } else {
                self.caret.path.push((i, slots - 1));
                self.caret.index = self.row().len();
            }
        } else if let Some((node, slot)) = self.caret.path.pop() {
            if slot > 0 {
                self.caret.path.push((node, slot - 1));
                self.caret.index = self.row().len();
            } else {
                self.caret.index = node;
            }
        }
    }

    fn right(&mut self, shift: bool) {
        if !shift && self.collapse(true) {
            return;
        }
        self.start_selection(shift);
        if shift {
            if self.caret.index < self.row().len() {
                self.caret.index += 1;
            } else if let Some((node, _)) = self.caret.path.pop() {
                self.caret.index = node + 1;
                self.anchor = Some(node);
            }
            return;
        }
        if self.caret.index < self.row().len() {
            let i = self.caret.index;
            if self.row()[i].slots().is_empty() {
                self.caret.index += 1;
            } else {
                self.caret.path.push((i, 0));
                self.caret.index = 0;
            }
        } else if let Some((node, slot)) = self.caret.path.pop() {
            let slots = row_at(&self.root, &self.caret.path)[node].slots().len();
            if slot + 1 < slots {
                self.caret.path.push((node, slot + 1));
                self.caret.index = 0;
            } else {
                self.caret.index = node + 1;
            }
        }
    }

    fn jump(&mut self, index: usize, shift: bool) {
        if shift {
            self.start_selection(true);
        } else {
            self.anchor = None;
        }
        self.caret.index = index;
    }

    /// Up and down between the slots of the nearest enclosing fraction or integral.
    fn vertical(&mut self, up: bool) {
        for depth in (0..self.caret.path.len()).rev() {
            let (node, slot) = self.caret.path[depth];
            let target = match &row_at(&self.root, &self.caret.path[..depth])[node] {
                Node::Frac { .. } if up && slot == 1 => 0,
                Node::Frac { .. } if !up && slot == 0 => 1,
                Node::Integral { .. } | Node::BigOp { .. } if up && slot != 1 => 1,
                Node::Integral { .. } | Node::BigOp { .. } if !up && slot != 0 => 0,
                Node::Limit { .. } if up && slot == 0 => 1,
                Node::Limit { .. } if !up && slot == 1 => 0,
                _ => continue,
            };
            self.caret.path.truncate(depth);
            self.caret.path.push((node, target));
            self.caret.index = self.caret.index.min(self.row().len());
            self.anchor = None;
            return;
        }
    }

    fn next_empty(&mut self, forward: bool) {
        fn collect(row: &Row, path: &mut Path, out: &mut Vec<Path>) {
            for (i, node) in row.iter().enumerate() {
                for (s, child) in node.slots().into_iter().enumerate() {
                    path.push((i, s));
                    if child.is_empty() {
                        out.push(path.clone());
                    }
                    collect(child, path, out);
                    path.pop();
                }
            }
        }
        let mut empty = Vec::new();
        collect(&self.root, &mut Vec::new(), &mut empty);
        // Where a row's caret stands in document order.
        let key = |path: &Path, index: usize| {
            let mut key: Vec<(usize, usize)> = path
                .iter()
                .flat_map(|&(node, slot)| [(node, 1), (slot, 0)])
                .collect();
            key.push((index, 0));
            key
        };
        let here = key(&self.caret.path, self.caret.index);
        let found = if forward {
            let after = empty.iter().find(|p| key(p, 0) > here);
            after.or(empty.first())
        } else {
            let before = empty.iter().rev().find(|p| key(p, 0) < here);
            before.or(empty.last())
        };
        if let Some(path) = found {
            self.caret = Caret {
                path: path.clone(),
                index: 0,
            };
            self.anchor = None;
        }
    }

    fn delete(&mut self, forward: bool) {
        if self.selection().is_some() {
            self.save();
            self.take_selection();
            return;
        }
        self.anchor = None;
        let index = self.caret.index;
        let at_edge = if forward {
            index == self.row().len()
        } else {
            index == 0
        };
        if at_edge {
            self.delete_at_edge(forward);
            return;
        }
        let target = if forward { index } else { index - 1 };
        let node = &self.row()[target];
        if node.slots().iter().all(|slot| slot.is_empty()) {
            self.save();
            self.row_mut().remove(target);
            self.caret.index = target;
        } else if forward {
            self.caret.path.push((target, 0));
            self.caret.index = 0;
        } else {
            let last = node.slots().len() - 1;
            self.caret.path.push((target, last));
            self.caret.index = self.row().len();
        }
    }

    /// Backspace at the start of a slot, or Delete at its end.
    fn delete_at_edge(&mut self, forward: bool) {
        let Some(&(node, slot)) = self.caret.path.last() else {
            return;
        };
        let parent = &self.caret.path[..self.caret.path.len() - 1];
        let slots = row_at(&self.root, parent)[node].slots();
        let empty = slots.iter().all(|s| s.is_empty());
        let count = slots.len();
        let outermost = if forward {
            slot + 1 == count
        } else {
            slot == 0
        };
        if !empty && !outermost {
            // Step into the neighbouring slot.
            if forward {
                self.right(false);
            } else {
                self.left(false);
            }
            return;
        }
        // Dissolve the template, keeping what its slots held.
        let kept: Vec<Row> = slots.into_iter().cloned().collect();
        self.save();
        self.caret.path.pop();
        let before: usize = kept[..if forward { count } else { slot }]
            .iter()
            .map(Vec::len)
            .sum();
        self.row_mut()
            .splice(node..=node, kept.into_iter().flatten());
        self.caret.index = node + before;
    }
}

/// Whether a fraction's numerator stops at this node.
fn is_separator(node: &Node) -> bool {
    matches!(
        node,
        Node::Sym('+' | '-' | '=' | '<' | '>' | ',' | '*')
            | Node::Integral { .. }
            | Node::BigOp { .. }
            | Node::Limit { .. }
    )
}

#[cfg(test)]
mod tests;
