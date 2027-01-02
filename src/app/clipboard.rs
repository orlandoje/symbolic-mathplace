//! The system clipboard: what is put there and what is pasted from it.

use gpui::{ClipboardItem, Context};

use super::{Evaluation, View};
use crate::{i18n::Msg, plain};

impl View {
    pub(super) fn copy(&mut self, cx: &mut Context<Self>) {
        self.put(self.focused_editor().copy(), cx);
    }

    pub(super) fn cut(&mut self, cx: &mut Context<Self>) {
        let mut cut = None;
        self.edit_focused(|editor| {
            cut = editor.cut();
            true
        });
        self.put(cut, cx);
    }

    /// Writes the text of `nodes` to the clipboard and keeps the nodes themselves.
    fn put(&mut self, nodes: Option<crate::model::Row>, cx: &mut Context<Self>) {
        if let Some(nodes) = nodes {
            let text = plain::text(&nodes);
            cx.write_to_clipboard(ClipboardItem::new_string(text.clone()));
            self.copied = Some((text, nodes));
        }
        cx.notify();
    }

    pub(super) fn paste(&mut self, cx: &mut Context<Self>) {
        let Some(text) = cx.read_from_clipboard().and_then(|item| item.text()) else {
            return;
        };
        // What this window copied comes back with its structure.
        let own = self
            .copied
            .as_ref()
            .filter(|(copied, _)| *copied == text)
            .map(|(_, nodes)| nodes.clone());
        let mut fits = true;
        self.edit_focused(|editor| {
            match own {
                Some(nodes) => fits = editor.paste(nodes),
                None => fits = editor.paste_text(&text),
            }
            true
        });
        if !fits {
            self.evaluation = Evaluation::Failed(Msg::PasteTooBig);
        }
        cx.notify();
    }
}
