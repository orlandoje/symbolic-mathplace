//! Keyboard: which part gets a key press.

use gpui::{Context, KeyDownEvent, Window};

use super::View;
use crate::{
    commands::{Action, Outcome, Palette, PickerOutcome},
    editor::Key,
};

impl View {
    pub(super) fn key_down(
        &mut self,
        event: &KeyDownEvent,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let keystroke = &event.keystroke;
        if keystroke.modifiers.platform {
            return;
        }
        let opens = keystroke.key == "f1" || (keystroke.modifiers.control && keystroke.key == "p");
        // The menu goes with any key; Esc does nothing else.
        if self.menu.take().is_some() {
            cx.notify();
            if keystroke.key == "escape" {
                cx.stop_propagation();
                return;
            }
        }
        let handled = if opens {
            self.matrix_picker = None;
            self.palette = self.palette.is_none().then(Palette::default);
            true
        } else if self.matrix_picker.is_some() {
            self.picker_key(&keystroke.key, cx);
            true
        } else if self.palette.is_some() {
            // A chord is not text for the query.
            let chord = keystroke.modifiers.control || keystroke.modifiers.alt;
            let text = keystroke.key_char.as_deref().filter(|_| !chord);
            let word = keystroke.modifiers.control
                && matches!(
                    keystroke.key.as_str(),
                    "backspace" | "delete" | "left" | "right"
                );
            let key = if word {
                format!("ctrl-{}", keystroke.key)
            } else {
                keystroke.key.clone()
            };
            self.palette_key(&key, text, cx);
            true
        } else if keystroke.key == "escape" && self.running.is_some() {
            self.stop();
            true
        } else {
            let key = Key {
                name: &keystroke.key,
                text: keystroke.key_char.as_deref(),
                control: keystroke.modifiers.control,
                shift: keystroke.modifiers.shift,
                alt: keystroke.modifiers.alt,
            };
            let mut handled = false;
            if self.variables.is_active() && clipboard_chord(&key).is_none() {
                self.track_variables(|variables| handled = variables.key(&key));
            }
            if handled {
                true
            } else if let Some(action) = clipboard_chord(&key) {
                self.run(action, cx);
                true
            } else if key.name == "enter" {
                self.evaluate(cx);
                true
            } else {
                self.edit(|editor| editor.key(key))
            }
        };
        if handled {
            // A drag in progress holds positions in the formula as it was.
            self.drag_from = None;
            cx.stop_propagation();
            cx.notify();
        }
    }

    pub(super) fn picker_key(&mut self, key: &str, cx: &mut Context<Self>) {
        let Some(picker) = self.matrix_picker.as_mut() else {
            return;
        };
        match picker.key(key) {
            PickerOutcome::Stay => {}
            PickerOutcome::Close => self.matrix_picker = None,
            PickerOutcome::Insert { rows, cols } => self.insert_matrix(rows, cols, cx),
        }
    }

    pub(super) fn palette_key(&mut self, key: &str, text: Option<&str>, cx: &mut Context<Self>) {
        let Some(palette) = self.palette.as_mut() else {
            return;
        };
        match palette.key(key, text) {
            Outcome::Stay => {}
            Outcome::Close => self.palette = None,
            Outcome::Run(action) => {
                self.palette = None;
                self.run(action, cx);
            }
        }
    }
}

fn clipboard_chord(key: &Key) -> Option<Action> {
    if !key.control || key.shift || key.alt {
        return None;
    }
    match key.name {
        "x" => Some(Action::Cut),
        "c" => Some(Action::Copy),
        "v" => Some(Action::Paste),
        _ => None,
    }
}
