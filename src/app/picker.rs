//! The matrix size picker, opened from the toolbar.

use gpui::{Context, MouseButton, MouseDownEvent, MouseMoveEvent, div, prelude::*, px, rgb};

use super::View;
use super::theme::*;
use crate::{commands::MatrixPicker, i18n::Msg};

impl View {
    /// The size picker: a grid of squares under the Matrix button; the squares from the
    /// corner to the pointer are lit, and a click inserts a matrix that size.
    pub(super) fn matrix_picker_panel(
        &self,
        cx: &mut Context<Self>,
    ) -> Option<impl IntoElement + use<>> {
        let picker = self.matrix_picker?;
        let anchor = self.matrix_anchor;
        let max = MatrixPicker::MAX;
        let cells: Vec<_> = (0..max)
            .map(|r| {
                div().flex().gap(px(3.0)).children((0..max).map(|c| {
                    let lit = r < picker.rows && c < picker.cols;
                    div()
                        .id(("matrix-cell", r * max + c))
                        .size(px(PICKER_CELL))
                        .rounded(px(3.0))
                        .border_1()
                        .border_color(rgb(if lit { BLUE } else { SURFACE2 }))
                        .bg(rgb(if lit { BLUE } else { SURFACE0 }))
                        .cursor_pointer()
                        .on_mouse_move(cx.listener(move |view, _: &MouseMoveEvent, _, cx| {
                            if let Some(picker) = view.matrix_picker.as_mut() {
                                let before = *picker;
                                picker.hover(r, c);
                                if *picker != before {
                                    cx.notify();
                                }
                            }
                        }))
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(move |view, _: &MouseDownEvent, _, cx| {
                                view.insert_matrix(r + 1, c + 1, cx);
                                cx.stop_propagation();
                            }),
                        )
                }))
            })
            .collect();
        Some(
            div()
                .absolute()
                .top_0()
                .left_0()
                .size_full()
                .occlude()
                // A click anywhere outside the picker closes it.
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|view, _: &MouseDownEvent, _, cx| {
                        view.matrix_picker = None;
                        cx.notify();
                    }),
                )
                .child(
                    div()
                        .absolute()
                        .left(anchor.left())
                        .top(anchor.bottom() + px(4.0))
                        .occlude()
                        .w(px(PICKER_WIDTH))
                        .flex()
                        .flex_col()
                        .gap(px(8.0))
                        .p(px(12.0))
                        .bg(rgb(MANTLE))
                        .border_1()
                        .border_color(rgb(BLUE))
                        .rounded(px(8.0))
                        .text_color(rgb(TEXT))
                        .child(
                            Msg::MatrixSize {
                                rows: picker.rows,
                                cols: picker.cols,
                            }
                            .text(),
                        )
                        .child(div().flex().flex_col().gap(px(3.0)).children(cells))
                        .child(
                            div()
                                .text_xs()
                                .text_color(rgb(SUBTEXT))
                                .child(Msg::MatrixPickerHint.text()),
                        ),
                ),
        )
    }
}
