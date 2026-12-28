//! The command palette: the box with its query and matching commands.

use std::rc::Rc;

use gpui::{
    Bounds, Context, DispatchPhase, Entity, MouseButton, MouseDownEvent, ScrollEvent, TextAlign,
    TextRun, Window, canvas, div, fill, point, prelude::*, px, rgb, size,
};

use super::View;
use super::paint::preview_canvas;
use super::theme::*;
use crate::{
    commands::{self},
    i18n::Msg,
};

impl View {
    /// The palette box: the query with a caret, then the matching commands.
    pub(super) fn palette_panel(
        &self,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Option<impl IntoElement + use<>> {
        let palette = self.palette.as_ref()?;
        let font = self.font;
        let height: f32 = window.viewport_size().height.into();
        let top = ((height - PALETTE_HEIGHT) / 2.0).max(30.0);
        let found = commands::matching(&palette.query);
        // Few rows at a time, so the box fits the smallest window; the chosen row stays in view.
        let first = (palette.selected + 1).saturating_sub(PALETTE_ROWS);
        let rows: Vec<_> = if found.is_empty() {
            vec![
                div()
                    .px(px(12.0))
                    .py(px(6.0))
                    .text_color(rgb(SUBTEXT))
                    .child(Msg::NoMatchingCommand.text())
                    .into_any_element(),
            ]
        } else {
            found
                .iter()
                .enumerate()
                .skip(first)
                .take(PALETTE_ROWS)
                .map(|(i, command)| {
                    let preview = command.preview().map(|row| {
                        Rc::new(commands::preview_layout(
                            &self.engine,
                            &row,
                            PREVIEW_SIZE,
                            ROW_HEIGHT - 8.0,
                        ))
                    });
                    div()
                        .id(("command", i))
                        .flex()
                        .items_center()
                        .gap(px(12.0))
                        .h(px(ROW_HEIGHT))
                        .px(px(12.0))
                        .text_color(rgb(TEXT))
                        .cursor_pointer()
                        .when(i == palette.selected, |row| row.bg(rgb(SURFACE2)))
                        .hover(|row| row.bg(rgb(SURFACE0)))
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(move |view, _: &MouseDownEvent, _, cx| {
                                view.palette_choose(i, cx);
                                cx.stop_propagation();
                            }),
                        )
                        .child(div().flex_1().child(command.name()))
                        .child(preview_canvas(preview, font).w(px(PREVIEW_WIDTH)))
                        .child(div().text_color(rgb(SUBTEXT)).child(command.hint))
                        .into_any_element()
                })
                .collect()
        };
        let query = palette_query(cx.entity(), palette.query.clone(), palette.cursor);
        Some(
            div()
                .absolute()
                .top_0()
                .left_0()
                .size_full()
                .occlude()
                // A click anywhere outside the box closes it.
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|view, _: &MouseDownEvent, _, cx| {
                        view.palette = None;
                        cx.notify();
                    }),
                )
                .flex()
                .justify_center()
                // Top-aligned, not stretched: the box is as tall as its rows. Its top edge
                // is where a full list would be centered, so it does not jump while typing.
                .items_start()
                .pt(px(top))
                .child(
                    div()
                        .id("palette")
                        .w(px(520.0))
                        // Clicks on the box are not clicks on the formula below it.
                        .occlude()
                        .flex()
                        .flex_col()
                        .bg(rgb(MANTLE))
                        .border_1()
                        .border_color(rgb(BLUE))
                        .rounded(px(8.0))
                        .py(px(6.0))
                        .on_scroll(cx.listener(|view, event: &ScrollEvent, _, cx| {
                            // The wheel moves the choice, which scrolls the list.
                            let step = event.delta.pixel_delta(px(ROW_HEIGHT)).y;
                            let key = if step < px(0.0) { "down" } else { "up" };
                            if step != px(0.0)
                                && let Some(palette) = view.palette.as_mut()
                            {
                                palette.key(key, None);
                                cx.notify();
                            }
                        }))
                        .child(
                            div()
                                .px(px(12.0))
                                .py(px(8.0))
                                .flex()
                                .gap(px(8.0))
                                .child(div().text_color(rgb(BLUE)).child("›"))
                                .child(query),
                        )
                        .children(rows),
                ),
        )
    }
}

/// The query with its caret. It is drawn by hand so that a click can be turned
/// into a position in the text.
pub(super) fn palette_query(view: Entity<View>, query: String, cursor: usize) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |bounds, _, window, cx| {
            let style = window.text_style();
            let font_size = style.font_size.to_pixels(window.rem_size());
            let height = style.line_height_in_pixels(window.rem_size());
            let shape = |text: &str, color: u32, window: &Window| {
                let run = TextRun {
                    len: text.len(),
                    font: style.font(),
                    color: rgb(color).into(),
                    background_color: None,
                    underline: None,
                    strikethrough: None,
                };
                window
                    .text_system()
                    .shape_line(text.to_string().into(), font_size, &[run], None)
            };
            let origin = point(bounds.left(), bounds.center().y - height / 2.0);
            let (line, caret_x) = if query.is_empty() {
                let hint = shape(&Msg::TypeACommand.text(), SUBTEXT, window);
                // The hint sits after the caret.
                let origin = origin + point(px(6.0), px(0.0));
                hint.paint(origin, height, TextAlign::Left, None, window, cx)
                    .ok();
                (hint, px(0.0))
            } else {
                let line = shape(&query, TEXT, window);
                line.paint(origin, height, TextAlign::Left, None, window, cx)
                    .ok();
                let byte = query
                    .char_indices()
                    .nth(cursor)
                    .map_or(query.len(), |(i, _)| i);
                let x = line.x_for_index(byte);
                (line, x)
            };
            let bar = Bounds::new(
                point(bounds.left() + caret_x - px(1.0), origin.y),
                size(px(2.0), height),
            );
            window.paint_quad(fill(bar, rgb(ROSEWATER)));

            if query.is_empty() {
                return;
            }
            window.on_mouse_event(move |event: &MouseDownEvent, phase, _, cx| {
                if phase != DispatchPhase::Bubble
                    || event.button != MouseButton::Left
                    || !bounds.contains(&event.position)
                {
                    return;
                }
                let byte = line.closest_index_for_x(event.position.x - bounds.left());
                let chars = query[..byte.min(query.len())].chars().count();
                view.update(cx, |view, cx| {
                    if let Some(palette) = view.palette.as_mut() {
                        palette.cursor = chars;
                        cx.notify();
                    }
                });
                cx.stop_propagation();
            });
        },
    )
    .flex_1()
    .h(px(22.0))
}
