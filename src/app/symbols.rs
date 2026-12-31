//! The side panel: every symbol as a button, by group.

use std::rc::Rc;

use gpui::{Context, MouseButton, MouseDownEvent, SharedString, div, prelude::*, px, rgb};

use super::View;
use super::paint::preview_canvas;
use super::theme::*;
use super::toolbar::Tip;
use crate::{
    commands::{self, COMMANDS},
    i18n::Msg,
    symbols::SYMBOL_GROUPS,
};

impl View {
    pub(super) fn symbol_panel(&self, cx: &mut Context<Self>) -> Option<impl IntoElement + use<>> {
        if !self.symbols {
            return None;
        }
        let font = self.font;
        let mut panel = div()
            .id("symbols")
            .flex()
            .flex_col()
            .flex_none()
            .w(px(SYMBOLS_WIDTH))
            .h_full()
            .overflow_y_scroll()
            .p(px(8.0))
            .gap(px(4.0))
            .bg(rgb(MANTLE))
            .border_l_1()
            .border_color(rgb(SURFACE0));
        for group in SYMBOL_GROUPS {
            let mut grid = div().flex().flex_none().flex_wrap().gap(px(2.0));
            for command in COMMANDS.iter() {
                if command.symbol().is_none_or(|s| s.group != group) {
                    continue;
                }
                let preview = command.preview().map(|row| {
                    Rc::new(commands::preview_layout(
                        &self.engine,
                        &row,
                        PREVIEW_SIZE,
                        BUTTON_HEIGHT - 12.0,
                    ))
                });
                let action = command.action;
                let tip = Msg::Tooltip {
                    name: command.name(),
                    hint: command.symbol().map_or("", |s| s.word).into(),
                }
                .text();
                grid = grid.child(
                    div()
                        .id(SharedString::from(command.name()))
                        .w(px(BUTTON_HEIGHT))
                        .h(px(BUTTON_HEIGHT))
                        .rounded(px(6.0))
                        .cursor_pointer()
                        .hover(|b| b.bg(rgb(SURFACE0)))
                        .tooltip(move |_, cx| cx.new(|_| Tip(tip.clone())).into())
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(move |view, _: &MouseDownEvent, _, cx| {
                                if view.palette.is_none() && view.matrix_picker.is_none() {
                                    view.run(action, cx);
                                }
                                // The formula keeps the keys.
                                cx.stop_propagation();
                                cx.notify();
                            }),
                        )
                        .child(preview_canvas(preview, font).size_full()),
                );
            }
            panel = panel
                .child(
                    div()
                        .flex_none()
                        .text_sm()
                        .text_color(rgb(SUBTEXT))
                        .child(Msg::SymbolHeading(group).text()),
                )
                .child(grid);
        }
        Some(panel)
    }
}
