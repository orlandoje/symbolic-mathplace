//! Sending the formula to the engine and showing what comes back.

use gpui::Context;

use super::{Evaluation, View};
use crate::{i18n::Msg, kernel, meaning, model::Caret};

impl View {
    pub(super) fn evaluate(&mut self, cx: &mut Context<Self>) {
        // One engine at a time: its licence allows only a few.
        if self.busy {
            if !matches!(self.evaluation, Evaluation::Running) {
                self.evaluation = Evaluation::Failed(Msg::StillEvaluating);
            }
            return;
        }
        let read = meaning::read(&self.editor.root, &self.variables.definitions());
        let reading = match read {
            Ok(reading) => reading,
            Err(error) => {
                if let Some(path) = error.slot {
                    self.variables.unfocus();
                    self.editor.click(Caret { path, index: 0 });
                }
                self.evaluation = Evaluation::Failed(error.message);
                return;
            }
        };
        let expression = reading.expression;
        self.notice =
            (!reading.kept.is_empty()).then(|| Msg::AlsoVariables(reading.kept.join(", ")));
        self.evaluation = Evaluation::Running;
        self.busy = true;
        let version = self.version;
        let run = cx
            .background_executor()
            .spawn(async move { kernel::evaluate(&expression) });
        cx.spawn(async move |view, cx| {
            let outcome = run.await;
            // The window may be gone by now; then there is nothing to update.
            let _ = view.update(cx, |view, cx| {
                view.busy = false;
                if view.version != version {
                    // Clear the "still evaluating" notice.
                    view.evaluation = Evaluation::None;
                    cx.notify();
                    return;
                }
                view.evaluation = match outcome {
                    Ok(answer) => Evaluation::Done(answer),
                    Err(message) => Evaluation::Failed(message),
                };
                cx.notify();
            });
        })
        .detach();
    }
}
