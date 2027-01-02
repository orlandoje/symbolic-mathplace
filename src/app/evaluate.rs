//! Sending the formula to the engine and showing what comes back.

use gpui::Context;

use super::{Evaluation, View};
use crate::{
    i18n::Msg,
    kernel, meaning,
    model::Caret,
    variables::{self, Assignment},
};

impl View {
    /// Says why the formula cannot be read, moving the caret to the empty slot if that is why.
    fn refuse(&mut self, error: meaning::Error) {
        if let Some(path) = error.slot {
            self.variables.unfocus();
            self.editor.click(Caret { path, index: 0 });
        }
        self.evaluation = Evaluation::Failed(error.message);
    }

    /// Stores the variable and clears the formula; the formula's own undo brings it back.
    fn define(&mut self, assignment: Assignment) {
        let mut row = 0;
        self.track_variables(|variables| row = variables.define(assignment));
        self.variables.unfocus();
        self.edit(|editor| {
            editor.clear();
            true
        });
        // The panel may be closed, so what is wrong with the row is said here too.
        self.evaluation = match self.variables.error(row) {
            Some(message) => Evaluation::Failed(message),
            None => Evaluation::None,
        };
    }

    /// Ends the evaluation under way; its task then says so.
    pub(super) fn stop(&self) {
        if let Some(run) = &self.running {
            run.stop();
        }
    }

    pub(super) fn evaluate(&mut self, cx: &mut Context<Self>) {
        // `name := value` needs no engine.
        if let Some(assignment) = variables::assignment(&self.editor.root) {
            match assignment {
                Ok(assignment) => self.define(assignment),
                Err(error) => self.refuse(error),
            }
            return;
        }
        // One engine at a time: its licence allows only a few.
        if self.running.is_some() {
            if !matches!(self.evaluation, Evaluation::Running) {
                self.evaluation = Evaluation::Failed(Msg::StillEvaluating);
            }
            return;
        }
        let read = meaning::read(&self.editor.root, &self.variables.definitions());
        let reading = match read {
            Ok(reading) => reading,
            Err(error) => return self.refuse(error),
        };
        let expression = reading.expression;
        self.notice =
            (!reading.kept.is_empty()).then(|| Msg::AlsoVariables(reading.kept.join(", ")));
        self.evaluation = Evaluation::Running;
        let run = kernel::Run::default();
        let job = run.job(expression);
        self.running = Some(run);
        let version = self.version;
        let task = cx.background_executor().spawn(async move { job() });
        cx.spawn(async move |view, cx| {
            let outcome = task.await;
            // The window may be gone by now; then there is nothing to update.
            let _ = view.update(cx, |view, cx| {
                view.running = None;
                // A stop is said even of a formula since changed.
                if view.version != version && !matches!(outcome, Err(Msg::Stopped)) {
                    // Clear the notice of the evaluation, unless something else was said since.
                    if matches!(
                        view.evaluation,
                        Evaluation::Running | Evaluation::Failed(Msg::StillEvaluating)
                    ) {
                        view.evaluation = Evaluation::None;
                    }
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
