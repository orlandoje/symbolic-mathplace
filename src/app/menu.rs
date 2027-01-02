//! The right-click menu over what can be edited.

use gpui::{Context, MouseButton, MouseDownEvent, Pixels, Point, Window, div, prelude::*, px, rgb};

use super::View;
use super::mouse::Area;
use super::theme::*;
use crate::{commands, model::Caret};

/// The open menu.
#[derive(Clone, Copy)]
pub(super) struct ContextMenu {
    /// Where the pointer was.
    pub at: Point<Pixels>,
    /// Whether there was text to paste.
    pub clipboard: bool,
}

impl View {
    /// Opens the menu for `area`; a click outside the selection moves the caret first.
    pub(super) fn open_menu(
        &mut self,
        area: Area,
        caret: Caret,
        at: Point<Pixels>,
        cx: &mut Context<Self>,
    ) {
        if self.palette.is_some() || self.matrix_picker.is_some() {
            return;
        }
        let keep = self.editor_in(area).is_some_and(|e| e.covers(&caret));
        if !keep {
            self.edit_area(area, |editor| {
                editor.click(caret);
                true
            });
        }
        let clipboard = cx.read_from_clipboard().and_then(|i| i.text()).is_some();
        self.menu = Some(ContextMenu { at, clipboard });
        self.drag_from = None;
        cx.notify();
    }

    pub(super) fn context_menu_panel(
        &self,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Option<impl IntoElement + use<>> {
        let menu = self.menu?;
        let entries = commands::context_menu(self.focused_editor(), menu.clipboard);
        // Kept inside the window.
        let viewport = window.viewport_size();
        let height = entries.len() as f32 * ROW_HEIGHT + 14.0;
        let left = menu.at.x.min(viewport.width - px(MENU_WIDTH)).max(px(0.0));
        let top = menu.at.y.min(viewport.height - px(height)).max(px(0.0));
        let rows = entries.into_iter().enumerate().map(|(i, (command, on))| {
            let action = command.action;
            div()
                .id(("menu", i))
                .flex()
                .items_center()
                .justify_between()
                .h(px(ROW_HEIGHT))
                .px(px(12.0))
                .text_color(rgb(if on { TEXT } else { SURFACE2 }))
                .when(on, |row| {
                    row.cursor_pointer().hover(|r| r.bg(rgb(SURFACE0)))
                })
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |view, _: &MouseDownEvent, _, cx| {
                        if on {
                            view.menu = None;
                            view.run(action, cx);
                            cx.notify();
                        }
                        cx.stop_propagation();
                    }),
                )
                .child(command.name())
                .child(
                    div()
                        .text_color(rgb(if on { SUBTEXT } else { SURFACE2 }))
                        .child(command.hint),
                )
        });
        Some(
            div()
                .absolute()
                .top_0()
                .left_0()
                .size_full()
                .occlude()
                // Any click outside closes it; a right-click goes on to open it anew.
                .on_any_mouse_down(cx.listener(|view, event: &MouseDownEvent, _, cx| {
                    view.menu = None;
                    if event.button != MouseButton::Right {
                        cx.stop_propagation();
                    }
                    cx.notify();
                }))
                .child(
                    div()
                        .absolute()
                        .left(left)
                        .top(top)
                        .occlude()
                        .w(px(MENU_WIDTH))
                        .flex()
                        .flex_col()
                        .py(px(6.0))
                        .bg(rgb(MANTLE))
                        .border_1()
                        .border_color(rgb(BLUE))
                        .rounded(px(8.0))
                        // A click between the entries keeps it open.
                        .on_any_mouse_down(|_, _, cx| cx.stop_propagation())
                        .children(rows),
                ),
        )
    }
}
