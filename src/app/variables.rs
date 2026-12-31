//! The variables panel: a row per variable, its two fields drawn and edited like the formula.

use std::rc::Rc;

use gpui::{
    Bounds, Context, DispatchPhase, Div, Entity, MouseButton, MouseDownEvent, MouseMoveEvent,
    Stateful, canvas, div, point, prelude::*, px, rgb,
};

use super::View;
use super::paint::{paint_caret, paint_formula, paint_handle, paint_selection};
use super::theme::*;
use crate::{
    commands::Action,
    editor::MatrixAt,
    i18n::{CommandId, Msg},
    layout::{HANDLE, Layout},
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
            let check = button(
                ("check", row),
                if variable.on { "☑" } else { "☐" },
                cx,
                move |view, cx| view.change_variables(cx, |v| v.toggle(row)),
            );
            let remove = button(("remove", row), "×", cx, move |view, cx| {
                view.change_variables(cx, |v| v.remove(row))
            });
            panel = panel.child(
                div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .gap(px(4.0))
                    .child(check)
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
            button(("add", 0), "+", cx, |view, cx| {
                view.run(Action::Variable(VariableAction::Add), cx)
            })
            .gap(px(6.0))
            .child(add),
        )
    }

    /// One field: its formula, and the selection and caret while it has them.
    fn field(&self, row: usize, field: Field, cx: &mut Context<Self>) -> Div {
        let content = self.variables.rows()[row].field(field);
        let layout = Rc::new(self.engine.layout(content, FIELD_SIZE));
        let focus = self
            .variables
            .focus()
            .filter(|f| f.row == row && f.field == field);
        let selection = focus.and_then(|f| {
            let range = f.editor.selection()?;
            layout.selection_box(&f.editor.caret.path, range)
        });
        let caret = focus.and_then(|f| layout.caret_line(&f.editor.caret));
        let focused = focus.is_some();
        let caret_matrix = focus.and_then(|f| f.editor.matrix_at_caret().map(|(at, _, _)| at));
        // Room for the buttons around a matrix, which would otherwise be cut off.
        let room_for_handles = if focused && !layout.matrices.is_empty() {
            HANDLE + 2.0 * FIELD_PADDING
        } else {
            0.0
        };
        let height = layout.ascent + layout.descent + 2.0 * FIELD_PADDING + room_for_handles;
        let view = cx.entity();
        let font = self.font;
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
                        let scrolled = caret.map_or(0.0, |(x, ..)| (x - room).max(0.0));
                        let origin = point(
                            bounds.left() + px(FIELD_PADDING - scrolled),
                            bounds.top() + px(FIELD_PADDING + layout.ascent),
                        );
                        paint_selection(selection, origin, window);
                        paint_formula(&layout, origin, font, window);
                        if focused {
                            let pointer = view.read(cx).mouse.map(|m| {
                                let local = m - origin;
                                (f32::from(local.x), f32::from(local.y))
                            });
                            for (_, handle) in layout.active_handles(caret_matrix.as_ref(), pointer)
                            {
                                paint_handle(&handle, origin, window);
                            }
                        }
                        paint_caret(caret, origin, window);
                        let shown = Shown {
                            row,
                            field,
                            layout: layout.clone(),
                            origin,
                            caret_matrix: caret_matrix.clone(),
                        };
                        listen(&view, shown, bounds, window);
                    },
                )
                .w_full()
                .h(px(height)),
            )
    }
}

/// A field as it was painted, to find what a click is on.
struct Shown {
    row: usize,
    field: Field,
    layout: Rc<Layout>,
    origin: gpui::Point<gpui::Pixels>,
    caret_matrix: Option<MatrixAt>,
}

/// Clicks and drags in a field.
fn listen(
    view: &Entity<View>,
    shown: Shown,
    bounds: Bounds<gpui::Pixels>,
    window: &mut gpui::Window,
) {
    let Shown {
        row,
        field,
        layout,
        origin,
        caret_matrix,
    } = shown;
    // Only the part of the field that is scrolled into view takes clicks.
    let visible = bounds.intersect(&window.content_mask().bounds);
    let buttons = layout.clone();
    let no_matrices = layout.matrices.is_empty();
    let hit = move |position: gpui::Point<gpui::Pixels>| {
        let local = position - origin;
        layout.hit(local.x.into(), local.y.into())
    };
    let down = view.clone();
    let hit_down = hit.clone();
    window.on_mouse_event(move |event: &MouseDownEvent, phase, _, cx| {
        if phase != DispatchPhase::Bubble
            || event.button != MouseButton::Left
            || !visible.contains(&event.position)
        {
            return;
        }
        let local = event.position - origin;
        let (x, y) = (f32::from(local.x), f32::from(local.y));
        let pressed = buttons
            .active_handles(caret_matrix.as_ref(), Some((x, y)))
            .into_iter()
            .find(|(_, h)| x >= h.x && x <= h.x + h.size && y >= h.y && y <= h.y + h.size);
        if let Some((at, handle)) = pressed {
            down.update(cx, |view, cx| {
                if view.palette.is_none() && view.matrix_picker.is_none() {
                    view.variables.focus_on(row, field);
                    view.edit_focused(|editor| editor.matrix_op(&at, handle.op));
                    view.drag_from = None;
                    cx.notify();
                }
            });
            cx.stop_propagation();
            return;
        }
        let Some(caret) = hit_down(event.position) else {
            return;
        };
        down.update(cx, |view, cx| {
            if view.palette.is_some() || view.matrix_picker.is_some() {
                return;
            }
            view.variables.focus_on(row, field);
            view.variables.edit(|editor| {
                editor.click(caret.clone());
                true
            });
            view.drag_from = Some(caret);
            cx.notify();
        });
        cx.stop_propagation();
    });
    let moved = view.clone();
    let has_matrices = !no_matrices;
    window.on_mouse_event(move |event: &MouseMoveEvent, phase, _, cx| {
        // The buttons around a matrix follow the pointer.
        if phase == DispatchPhase::Bubble && has_matrices && visible.contains(&event.position) {
            moved.update(cx, |view, cx| {
                view.mouse = Some(event.position);
                cx.notify();
            });
        }
        if phase != DispatchPhase::Bubble || event.pressed_button != Some(MouseButton::Left) {
            return;
        }
        let Some(to) = hit(event.position) else {
            return;
        };
        moved.update(cx, |view, cx| {
            let here = view
                .variables
                .focus()
                .is_some_and(|f| f.row == row && f.field == field);
            if let Some(from) = view.drag_from.clone().filter(|_| here) {
                view.variables.edit(|editor| {
                    editor.drag(&from, &to);
                    true
                });
                cx.notify();
            }
        });
    });
}

fn button(
    id: (&'static str, usize),
    label: &'static str,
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
        .child(label)
}
