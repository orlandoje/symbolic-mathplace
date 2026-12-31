//! The variables panel: a row per variable, its two fields drawn and edited like the formula.

use std::rc::Rc;

use gpui::{
    Context, Div, MouseButton, MouseDownEvent, Stateful, canvas, div, point, prelude::*, px, rgb,
};

use super::View;
use super::mouse::Area;
use super::paint::paint_editable;
use super::theme::*;
use crate::{
    commands::Action,
    i18n::{CommandId, Msg},
    layout::HANDLE,
    variables::{Field, VariableAction},
};

impl View {
    pub(super) fn variables_panel(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let mut panel = div()
            .id("variables")
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .px(px(8.0))
            .pb(px(8.0))
            .gap(px(4.0))
            .text_color(rgb(TEXT));
        for (row, variable) in self.variables.rows().iter().enumerate() {
            let toggle = button(("switch", row), cx, move |view, cx| {
                view.change_variables(cx, |v| v.toggle(row))
            })
            .child(switch(variable.on));
            let remove = button(("remove", row), cx, move |view, cx| {
                view.change_variables(cx, |v| v.remove(row))
            })
            .child("×");
            panel = panel.child(
                div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .gap(px(4.0))
                    .child(toggle)
                    .child(
                        self.field(row, Field::Name, cx)
                            .w(px(NAME_WIDTH))
                            .flex_none(),
                    )
                    .child(div().flex_none().text_color(rgb(SUBTEXT)).child(":="))
                    .child(self.field(row, Field::Value, cx).flex_1().min_w_0())
                    .child(remove),
            );
            if let Some(error) = self.variables.error(row) {
                panel = panel.child(
                    div()
                        .flex_none()
                        .text_sm()
                        .text_color(rgb(RED))
                        .child(error.text()),
                );
            }
        }
        let add = Msg::CmdName(CommandId::AddVariable).text();
        panel.child(
            button(("add", 0), cx, |view, cx| {
                view.run(Action::Variable(VariableAction::Add), cx)
            })
            .gap(px(6.0))
            .child("+")
            .child(add),
        )
    }

    /// One field: its formula, and the selection and caret while it has them.
    fn field(&self, row: usize, field: Field, cx: &mut Context<Self>) -> Div {
        let content = self.variables.rows()[row].field(field);
        let layout = Rc::new(self.engine.layout(content, FIELD_SIZE));
        let area = Area::Field(row, field);
        let focused = self.editor_in(area).is_some();
        // Room for the buttons around a matrix, which would otherwise be cut off.
        let room_for_handles = if focused && !layout.matrices.is_empty() {
            HANDLE + 2.0 * FIELD_PADDING
        } else {
            0.0
        };
        let height = layout.ascent + layout.descent + 2.0 * FIELD_PADDING + room_for_handles;
        let view = cx.entity();
        div()
            .overflow_hidden()
            .rounded(px(4.0))
            .border_1()
            .border_color(rgb(if focused { BLUE } else { SURFACE0 }))
            .bg(rgb(BASE))
            .child(
                canvas(
                    |_, _, _| (),
                    move |bounds, _, window, cx| {
                        // A long content scrolls so that the caret stays in sight.
                        let room =
                            f32::from(bounds.size.width) - 2.0 * FIELD_PADDING - room_for_handles;
                        let caret = view
                            .read(cx)
                            .editor_in(area)
                            .and_then(|e| layout.caret_line(&e.caret));
                        let scrolled = caret.map_or(0.0, |(x, ..)| (x - room).max(0.0));
                        let origin = point(
                            bounds.left() + px(FIELD_PADDING - scrolled),
                            bounds.top() + px(FIELD_PADDING + layout.ascent),
                        );
                        paint_editable(&view, area, layout.clone(), origin, bounds, window, cx);
                    },
                )
                .w_full()
                .h(px(height)),
            )
    }
}

/// A switch, its knob to the right while on.
fn switch(on: bool) -> Div {
    div()
        .flex()
        .items_center()
        .w(px(SWITCH_WIDTH))
        .h(px(SWITCH_HEIGHT))
        .px(px(2.0))
        .rounded_full()
        .when(on, |track| track.justify_end())
        .bg(rgb(if on { BLUE } else { SURFACE2 }))
        .child(
            div()
                .size(px(SWITCH_HEIGHT - 4.0))
                .rounded_full()
                .bg(rgb(if on { BASE } else { TEXT })),
        )
}

fn button(
    id: (&'static str, usize),
    cx: &mut Context<View>,
    action: impl Fn(&mut View, &mut Context<View>) + 'static,
) -> Stateful<Div> {
    div()
        .id(id)
        .flex()
        .flex_none()
        .items_center()
        .px(px(4.0))
        .rounded(px(4.0))
        .cursor_pointer()
        .hover(|b| b.bg(rgb(SURFACE0)))
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |view, _: &MouseDownEvent, _, cx| {
                if view.palette.is_none() && view.matrix_picker.is_none() {
                    action(view, cx);
                }
                cx.stop_propagation();
                cx.notify();
            }),
        )
}
