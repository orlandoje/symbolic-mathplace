//! The dock beside the rail, over the formula's area: the open panel's title, a close button
//! and its body.

use gpui::{Context, MouseButton, MouseDownEvent, div, prelude::*, px, rgb};

use super::View;
use super::theme::*;
use crate::{commands::Panel, i18n::Msg};

impl View {
    pub(super) fn dock(&self, cx: &mut Context<Self>) -> Option<impl IntoElement + use<>> {
        let panel = self.panel?;
        let body = match panel {
            Panel::Symbols => self.symbol_panel(cx),
        };
        let close = div()
            .id("close-panel")
            .px(px(6.0))
            .rounded(px(4.0))
            .cursor_pointer()
            .hover(|b| b.bg(rgb(SURFACE0)))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|view, _: &MouseDownEvent, _, cx| {
                    if view.palette.is_none() && view.matrix_picker.is_none() {
                        view.panel = None;
                    }
                    cx.stop_propagation();
                    cx.notify();
                }),
            )
            .child("×");
        Some(
            div()
                .flex()
                .flex_col()
                .absolute()
                .top_0()
                .right_0()
                .w(px(DOCK_WIDTH))
                .h_full()
                .occlude()
                // A click on the dock is not a click on the formula under it.
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .bg(rgb(MANTLE))
                .border_l_1()
                .border_color(rgb(SURFACE0))
                .child(
                    div()
                        .flex()
                        .flex_none()
                        .justify_between()
                        .items_center()
                        .px(px(8.0))
                        .py(px(6.0))
                        .text_color(rgb(TEXT))
                        .child(Msg::PanelName(panel).text())
                        .child(close),
                )
                .child(body),
        )
    }
}
