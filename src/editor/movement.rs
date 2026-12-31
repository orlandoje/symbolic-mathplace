//! Moving the caret and growing the selection.

use super::*;

impl Editor {
    pub(super) fn start_selection(&mut self, shift: bool) {
        if shift {
            self.anchor.get_or_insert(self.caret.index);
        }
    }

    /// Drops the selection, putting the caret at its start or end.
    pub(super) fn collapse(&mut self, to_end: bool) -> bool {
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

    pub(super) fn left(&mut self, shift: bool) {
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

    pub(super) fn right(&mut self, shift: bool) {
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

    pub(super) fn jump(&mut self, index: usize, shift: bool) {
        if shift {
            self.start_selection(true);
        } else {
            self.anchor = None;
        }
        self.caret.index = index;
    }

    /// Up and down between the slots of the nearest enclosing fraction or integral.
    pub(super) fn vertical(&mut self, up: bool) {
        for depth in (0..self.caret.path.len()).rev() {
            let (node, slot) = self.caret.path[depth];
            let target = match &row_at(&self.root, &self.caret.path[..depth])[node] {
                Node::Frac { .. } if up && slot == 1 => 0,
                Node::Frac { .. } if !up && slot == 0 => 1,
                Node::Integral { .. } | Node::BigOp { .. } if up && slot != 1 => 1,
                Node::Integral { .. } | Node::BigOp { .. } if !up && slot != 0 => 0,
                Node::Root { .. } if up && slot == 1 => 0,
                Node::Root { .. } if !up && slot == 0 => 1,
                Node::Limit { .. } if up && slot == 0 => 1,
                Node::Limit { .. } if !up && slot == 1 => 0,
                Node::Matrix { cols, .. } if up && slot >= *cols => slot - cols,
                Node::Matrix { cols, cells } if !up && slot + cols < cells.len() => slot + cols,
                _ => continue,
            };
            self.caret.path.truncate(depth);
            self.caret.path.push((node, target));
            self.caret.index = self.caret.index.min(self.row().len());
            self.anchor = None;
            return;
        }
    }

    pub(super) fn next_empty(&mut self, forward: bool) {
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
}
