//! Copy, cut and paste. The clipboard itself is the app's.

use super::*;

/// The most characters of outside text that are read into a formula.
pub const PASTE_LIMIT: usize = 2000;

/// The deepest templates a paste may leave: the formula is walked recursively.
const DEPTH_LIMIT: usize = 64;

/// How many templates are inside one another at the deepest point.
fn depth(row: &[Node]) -> usize {
    row.iter()
        .flat_map(Node::slots)
        .map(|slot| 1 + depth(slot))
        .max()
        .unwrap_or(0)
}

impl Editor {
    /// The selected nodes, if any.
    pub fn copy(&self) -> Option<Row> {
        Some(self.row()[self.selection()?].to_vec())
    }

    /// Removes the selected nodes and returns them.
    pub fn cut(&mut self) -> Option<Row> {
        self.selection()?;
        self.save();
        Some(self.take_selection())
    }

    /// Puts `nodes` at the caret, in place of the selection; false if that would nest
    /// too deeply.
    pub fn paste(&mut self, nodes: Row) -> bool {
        if nodes.is_empty() {
            return true;
        }
        self.pasting(|editor, _| {
            editor.take_selection();
            nodes.into_iter().for_each(|node| editor.insert(node));
            depth(&editor.root) <= DEPTH_LIMIT
        })
    }

    /// Reads `text` as if it were typed; false if it is too long or nests too deeply.
    pub fn paste_text(&mut self, text: &str) -> bool {
        if text.chars().nth(PASTE_LIMIT).is_some() {
            return false;
        }
        let mut typed = text
            .chars()
            .filter(|c| !c.is_control() && !c.is_whitespace())
            .peekable();
        if typed.peek().is_none() {
            return true;
        }
        self.pasting(|editor, steps| {
            editor.take_selection();
            typed.all(|c| {
                editor.type_char(c);
                // Only the step back to before the paste is kept.
                editor.undo.truncate(steps);
                depth(&editor.root) <= DEPTH_LIMIT
            })
        })
    }

    /// Makes `change` one undo step. If it says no, or the formula stays as it was,
    /// undo and redo are left alone.
    fn pasting(&mut self, change: impl FnOnce(&mut Self, usize) -> bool) -> bool {
        let redo = std::mem::take(&mut self.redo);
        let anchor = self.anchor;
        self.save();
        let steps = self.undo.len();
        let fits = change(self, steps);
        self.undo.truncate(steps);
        let unchanged = self.undo.last().is_some_and(|(root, _)| *root == self.root);
        if !fits || unchanged {
            if let Some((root, caret)) = self.undo.pop()
                && !fits
            {
                (self.root, self.caret, self.anchor) = (root, caret, anchor);
            }
            self.redo = redo;
        }
        fits
    }

    /// Whether a click at `at` is on the selection.
    pub fn covers(&self, at: &Caret) -> bool {
        let Some(range) = self.selection() else {
            return false;
        };
        let depth = self.caret.path.len();
        if !at.path.starts_with(&self.caret.path) {
            return false;
        }
        match at.path.get(depth) {
            Some(&(node, _)) => range.contains(&node),
            None => (range.start..=range.end).contains(&at.index),
        }
    }
}
