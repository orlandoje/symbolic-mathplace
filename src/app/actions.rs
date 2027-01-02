//! What commands do to the view: edit the formula, open the picker, switch toolbars.

use gpui::Context;

use super::{Evaluation, View, mouse::Area};
use crate::{
    commands::{self, Action, MatrixPicker, Outcome, Panel},
    editor::Editor,
    variables::{VariableAction, Variables},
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

    /// What has the caret: the field of a variable, or else the formula.
    pub(super) fn focused_editor(&self) -> &Editor {
        match self.variables.focus() {
            Some(focus) => &focus.editor,
            None => &self.editor,
        }
    }

    /// Changes what has the caret: the field of a variable, or else the formula.
    pub(super) fn edit_focused(&mut self, change: impl FnOnce(&mut Editor) -> bool) -> bool {
        if self.variables.focus().is_some() {
            let mut handled = false;
            self.track_variables(|variables| handled = variables.edit(change));
            handled
        } else {
            self.variables.unfocus();
            self.edit(change)
        }
    }

    /// The editor in `area`, while it has the caret.
    pub(super) fn editor_in(&self, area: Area) -> Option<&Editor> {
        match area {
            Area::Formula => (!self.variables.is_active()).then_some(&self.editor),
            Area::Field(row, field) => self
                .variables
                .focus()
                .filter(|f| f.row == row && f.field == field)
                .map(|f| &f.editor),
        }
    }

    /// Gives `area` the caret and changes what is there.
    pub(super) fn edit_area(&mut self, area: Area, change: impl FnOnce(&mut Editor) -> bool) {
        match area {
            Area::Formula => self.variables.unfocus(),
            Area::Field(row, field) => self.variables.focus_on(row, field),
        }
        self.edit_focused(change);
    }

    /// Changes the variables; a result was computed with their values as they were.
    pub(super) fn track_variables(&mut self, change: impl FnOnce(&mut Variables)) {
        let before = self.variables.rows().to_vec();
        change(&mut self.variables);
        if self.variables.rows() != before {
            self.evaluation = Evaluation::None;
            self.version += 1;
        }
    }

    pub(super) fn change_variables(
        &mut self,
        cx: &mut Context<Self>,
        change: impl FnOnce(&mut Variables),
    ) {
        self.track_variables(change);
        cx.notify();
    }

    /// Opens or closes a panel; the caret does not stay in a field that is out of sight.
    pub(super) fn show_panel(&mut self, panel: Option<Panel>) {
        self.panel = panel;
        if panel != Some(Panel::Variables) {
            self.variables.unfocus();
        }
    }

    pub(super) fn run(&mut self, action: Action, cx: &mut Context<Self>) {
        if action == Action::Evaluate {
            self.evaluate(cx);
        } else if action == Action::Cut {
            self.cut(cx);
        } else if action == Action::Copy {
            self.copy(cx);
        } else if action == Action::Paste {
            self.paste(cx);
        } else if action == Action::Stop {
            self.stop();
        } else if action == Action::PickMatrix {
            self.palette = None;
            self.matrix_picker = Some(MatrixPicker::default());
            cx.notify();
        } else if action == Action::ToggleToolbars {
            self.toolbars = !self.toolbars;
            cx.notify();
        } else if let Action::TogglePanel(panel) = action {
            self.show_panel(panel.toggle(self.panel));
            cx.notify();
        } else if let Action::Variable(change) = action {
            if change == VariableAction::Add {
                self.show_panel(Some(Panel::Variables));
            }
            self.change_variables(cx, |variables| variables.run(change));
        } else if matches!(action, Action::Undo | Action::Redo) && self.variables.is_active() {
            // The panel has one history for all its fields.
            self.change_variables(cx, |variables| {
                if action == Action::Undo {
                    variables.undo();
                } else {
                    variables.redo();
                }
            });
        } else {
            self.edit_focused(|editor| {
                commands::apply(editor, action);
                true
            });
        }
    }

    pub(super) fn insert_matrix(&mut self, rows: usize, cols: usize, cx: &mut Context<Self>) {
        self.matrix_picker = None;
        self.edit_focused(|editor| {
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
