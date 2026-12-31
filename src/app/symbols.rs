//! The side panel: every symbol as a button, by group.

use gpui::{Context, div, prelude::*, px, rgb};

use super::View;
use super::paint::preview_canvas;
use super::theme::*;
use crate::{commands, i18n::Msg, symbols::SYMBOL_GROUPS};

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
            for command in commands::symbol_panel(group) {
                let preview = self.button_preview(command);
                let word = command.symbol().map_or("", |s| s.word);
                let button = self.command_button(command, word, command.action, cx);
                grid = grid.child(
                    button
                        .w(px(BUTTON_HEIGHT))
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
