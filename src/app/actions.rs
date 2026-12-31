//! What commands do to the view: edit the formula, open the picker, switch toolbars.

use gpui::Context;

use super::{Evaluation, View};
use crate::{
    commands::{self, Action, MatrixPicker, Outcome},
    editor::Editor,
};

impl View {
    /// Changes the formula; a result belongs to the formula it was computed from.
    pub(super) fn edit(&mut self, change: impl FnOnce(&mut Editor) -> bool) -> bool {
        let before = self.editor.root.clone();
        let handled = change(&mut self.editor);
        if self.editor.root != before {
            self.evaluation = Evaluation::None;
            self.version += 1;
        }
        handled
    }

    pub(super) fn run(&mut self, action: Action, cx: &mut Context<Self>) {
        if action == Action::Evaluate {
            self.evaluate(cx);
        } else if action == Action::PickMatrix {
            self.palette = None;
            self.matrix_picker = Some(MatrixPicker::default());
            cx.notify();
        } else if action == Action::ToggleToolbars {
            self.toolbars = !self.toolbars;
            cx.notify();
        } else if let Action::TogglePanel(panel) = action {
            self.panel = panel.toggle(self.panel);
            cx.notify();
        } else {
            self.edit(|editor| {
                commands::apply(editor, action);
                true
            });
        }
    }

    pub(super) fn insert_matrix(&mut self, rows: usize, cols: usize, cx: &mut Context<Self>) {
        self.matrix_picker = None;
        self.edit(|editor| {
            editor.insert_matrix(rows, cols);
            true
        });
        cx.notify();
    }

    /// A click on a palette row.
    pub(super) fn palette_choose(&mut self, index: usize, cx: &mut Context<Self>) {
        let Some(palette) = self.palette.as_mut() else {
            return;
        };
        if let Outcome::Run(action) = palette.choose(index) {
            self.palette = None;
            self.run(action, cx);
        }
        cx.notify();
    }
}
