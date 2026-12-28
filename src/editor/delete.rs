//! Deleting: a selection, a character, or a template at its edge.

use super::*;

impl Editor {
    pub(super) fn delete(&mut self, forward: bool) {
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
    pub(super) fn delete_at_edge(&mut self, forward: bool) {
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
