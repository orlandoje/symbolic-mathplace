//! The window's content: the view, and what it is made of.

mod actions;
mod chrome;
mod clipboard;
mod dock;
mod evaluate;
mod keys;
mod menu;
mod mouse;
mod paint;
mod palette;
mod picker;
mod rail;
mod symbols;
mod theme;
mod toolbar;
mod variables;

pub use theme::{UI_FONT, UI_FONT_FAMILY};

use std::rc::Rc;

use gpui::{
    Bounds, Context, Decorations, FocusHandle, FontId, Pixels, Point, Window, canvas, div,
    prelude::*, px, rgb,
};

use crate::{
    commands::{MatrixPicker, Palette, Panel},
    editor::Editor,
    i18n::Msg,
    kernel::{self, Answer},
    layout::Engine,
    model::{Caret, Row},
    variables::Variables,
};
use theme::*;

enum Evaluation {
    None,
    Running,
    Done(Answer),
    Failed(Msg),
}

pub struct View {
    engine: Engine<'static>,
    font: FontId,
    focus: FocusHandle,
    editor: Editor,
    /// The variables and their panel; while one of its fields has the caret, keys and
    /// commands go there instead of to the formula.
    variables: Variables,
    /// Said beside the result of the last evaluation.
    notice: Option<Msg>,
    /// Where the mouse button went down, while it is held.
    drag_from: Option<(mouse::Area, Caret)>,
    evaluation: Evaluation,
    palette: Option<Palette>,
    toolbars: bool,
    /// The side panel open in the dock, if any.
    panel: Option<Panel>,
    /// The right-click menu, while open.
    menu: Option<menu::ContextMenu>,
    /// What was last copied here: the text put on the clipboard, and its nodes.
    copied: Option<(String, Row)>,
    /// The matrix size picker, while the toolbar's Matrix button has it open.
    matrix_picker: Option<MatrixPicker>,
    /// Where the Matrix button is, to put the picker under it.
    matrix_anchor: Bounds<Pixels>,
    /// The pointer, for the buttons that appear around a matrix.
    mouse: Option<Point<Pixels>>,
    /// The engine process at work, even for a formula since changed.
    running: Option<kernel::Run>,
    /// Counts changes, so that a late answer to an old formula is dropped.
    version: u64,
}

impl View {
    pub fn new(engine: Engine<'static>, font: FontId, cx: &mut Context<Self>) -> Self {
        Self {
            engine,
            font,
            focus: cx.focus_handle(),
            editor: Editor::default(),
            variables: Variables::default(),
            notice: None,
            drag_from: None,
            evaluation: Evaluation::None,
            palette: None,
            toolbars: true,
            panel: None,
            menu: None,
            copied: None,
            matrix_picker: None,
            matrix_anchor: Bounds::default(),
            mouse: None,
            running: None,
            version: 0,
        }
    }

    pub fn focus(&self, window: &mut Window, cx: &mut Context<Self>) {
        window.focus(&self.focus, cx);
    }
}

impl Render for View {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // Draw our own frame only where the compositor draws none.
        let framed = matches!(window.window_decorations(), Decorations::Client { .. });
        let resizable = framed && !window.is_maximized();
        let view = cx.entity();
        let layout = Rc::new(self.engine.layout(&self.editor.root, FONT_SIZE));
        let result = match &self.evaluation {
            Evaluation::Done(Answer::Formula(row)) => {
                let mut result = self.engine.layout(row, FONT_SIZE);
                // A result is read-only: an absent integral limit is just absent.
                result.placeholders.clear();
                Some(Rc::new(result))
            }
            _ => None,
        };
        let status = match &self.evaluation {
            Evaluation::None => None,
            Evaluation::Running => Some((Msg::Evaluating.text(), SUBTEXT)),
            Evaluation::Failed(message) => Some((message.text(), RED)),
            Evaluation::Done(Answer::Text(text)) => Some((text.clone(), TEXT)),
            Evaluation::Done(Answer::Formula(_)) => None,
        };
        let (status_text, status_color) = status.unwrap_or((String::new(), SUBTEXT));
        let notice = match self.evaluation {
            Evaluation::Done(_) => self.notice.as_ref().map(Msg::text),
            _ => None,
        };
        div()
            .size_full()
            .flex()
            .flex_col()
            .bg(rgb(BASE))
            .font_family(UI_FONT_FAMILY)
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::key_down))
            .children(framed.then(|| chrome::title_bar(&Msg::AppName.text())))
            .children(self.toolbar(cx))
            .child(
                div()
                    .flex()
                    .flex_1()
                    .min_h_0()
                    .child(
                        // The dock floats over the formula's area, so opening it moves nothing.
                        div()
                            .relative()
                            .flex_1()
                            .h_full()
                            .child(
                                canvas(
                                    |_, _, _| (),
                                    move |bounds, _, window, cx| {
                                        paint::paint(&view, layout, result, bounds, window, cx)
                                    },
                                )
                                .size_full(),
                            )
                            .children(self.dock(cx)),
                    )
                    .child(self.rail(cx)),
            )
            .child(
                // The result of the last action on the left, the standing hint on the right.
                div()
                    .flex()
                    .flex_none()
                    .justify_between()
                    .px(px(16.0))
                    .py(px(10.0))
                    .gap(px(16.0))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .min_w_0()
                            .child(div().text_color(rgb(status_color)).child(status_text))
                            .children(notice.map(|n| div().text_color(rgb(SUBTEXT)).child(n))),
                    )
                    .child(
                        div()
                            .text_color(rgb(SUBTEXT))
                            .child(Msg::EnterEvaluates.text()),
                    ),
            )
            .children(self.matrix_picker_panel(cx))
            .children(self.context_menu_panel(window, cx))
            .children(self.palette_panel(window, cx))
            .children(resizable.then(chrome::resize_edges).into_iter().flatten())
    }
}
