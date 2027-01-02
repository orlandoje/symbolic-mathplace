//! The toolbar: a button per command of each group.

use std::rc::Rc;

use gpui::{
    Context, Div, MouseButton, MouseDownEvent, SharedString, Stateful, Window, canvas, div,
    prelude::*, px, rgb,
};

use super::View;
use super::paint::preview_canvas;
use super::theme::*;
use crate::{
    commands::{self, Action, Command},
    i18n::{CommandId, Msg},
    layout::Layout,
};

impl View {
    /// The toolbar: a button per command of each group, groups set apart by a rule.
    pub(super) fn toolbar(&self, cx: &mut Context<Self>) -> Option<impl IntoElement + use<>> {
        if !self.toolbars {
            return None;
        }
        let font = self.font;
        let mut bar = div()
            .flex()
            .flex_none()
            .items_center()
            .gap(px(2.0))
            .h(px(TOOLBAR_HEIGHT))
            .px(px(8.0))
            .bg(rgb(MANTLE))
            .border_b_1()
            .border_color(rgb(SURFACE0));
        for (g, group) in commands::GROUPS.into_iter().enumerate() {
            if g > 0 {
                bar = bar.child(div().w(px(1.0)).h(px(24.0)).mx(px(6.0)).bg(rgb(SURFACE2)));
            }
            for command in commands::toolbar(group) {
                let command = command.in_toolbar(self.running.is_some());
                let preview = self.button_preview(command);
                let is_matrix = command.id == CommandId::Matrix;
                let button =
                    self.command_button(command, command.hint, command.button_action(), cx);
                // The matrix size picker opens under its button, so the button says where it is.
                let button = if is_matrix {
                    let view = cx.entity();
                    button.relative().child(
                        canvas(
                            |_, _, _| (),
                            move |bounds, _, _, cx| {
                                view.update(cx, |view, _| view.matrix_anchor = bounds);
                            },
                        )
                        .absolute()
                        .size_full(),
                    )
                } else {
                    button
                };
                bar = bar.child(match preview {
                    // Templates and symbols show what they make.
                    Some(_) => button
                        .w(px(BUTTON_WIDTH))
                        .child(preview_canvas(preview, font).size_full()),
                    // Actions are named. Evaluate and Stop share a width, so nothing
                    // beside them moves when one takes the other's place.
                    None => button
                        .px(px(10.0))
                        .when(
                            matches!(command.id, CommandId::Evaluate | CommandId::Stop),
                            |b| b.w(px(EVALUATE_WIDTH)),
                        )
                        .child(command.name()),
                });
            }
        }
        Some(bar)
    }

    /// What a button shows, for a command that makes something.
    pub(super) fn button_preview(&self, command: &Command) -> Option<Rc<Layout>> {
        command.preview().map(|row| {
            Rc::new(commands::preview_layout(
                &self.engine,
                &row,
                PREVIEW_SIZE,
                BUTTON_HEIGHT - 12.0,
            ))
        })
    }

    /// A button that runs `action`, with the command's name and `hint` as its tooltip.
    pub(super) fn command_button(
        &self,
        command: &Command,
        hint: &str,
        action: Action,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let tip = Msg::Tooltip {
            name: command.name(),
            hint: hint.into(),
        }
        .text();
        div()
            .id(SharedString::from(command.name()))
            .flex()
            .items_center()
            .justify_center()
            .h(px(BUTTON_HEIGHT))
            .rounded(px(6.0))
            .text_color(rgb(TEXT))
            .cursor_pointer()
            .hover(|b| b.bg(rgb(SURFACE0)))
            .tooltip(move |_, cx| cx.new(|_| Tip(tip.clone())).into())
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |view, _: &MouseDownEvent, _, cx| {
                    // The formula waits while the palette or the size picker is open.
                    if view.palette.is_none() && view.matrix_picker.is_none() {
                        view.run(action, cx);
                    }
                    // The formula keeps the keys.
                    cx.stop_propagation();
                    cx.notify();
                }),
            )
    }
}

/// A tooltip with one line of text.
struct Tip(String);

impl Render for Tip {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .px(px(8.0))
            .py(px(4.0))
            .bg(rgb(MANTLE))
            .border_1()
            .border_color(rgb(SURFACE2))
            .rounded(px(4.0))
            .text_color(rgb(TEXT))
            .text_sm()
            .child(self.0.clone())
    }
}
