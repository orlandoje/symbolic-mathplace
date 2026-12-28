//! The title bar and resize edges, for compositors that draw none (such as WSLg's).

use gpui::{CursorStyle, Div, MouseButton, ResizeEdge, Stateful, Window, div, prelude::*, px, rgb};

// Catppuccin Mocha.
const MANTLE: u32 = 0x181825;
const TEXT: u32 = 0xcdd6f4;
const BASE: u32 = 0x1e1e2e;
const SURFACE0: u32 = 0x313244;
const RED: u32 = 0xf38ba8;

const HEIGHT: f32 = 34.0;
/// Thickness of the invisible strips that resize the window.
const EDGE: f32 = 6.0;

pub fn title_bar(title: &str) -> Div {
    div()
        .flex()
        .flex_none()
        .items_center()
        .justify_between()
        .h(px(HEIGHT))
        .bg(rgb(MANTLE))
        .text_color(rgb(TEXT))
        .text_sm()
        .on_mouse_down(MouseButton::Left, |event, window, cx| {
            cx.stop_propagation();
            if event.click_count == 2 {
                window.zoom_window();
            } else {
                window.start_window_move();
            }
        })
        .child(div().pl(px(12.0)).child(title.to_string()))
        .child(
            div()
                .flex()
                .h_full()
                .child(button("minimize", "–", SURFACE0, TEXT, |w| {
                    w.minimize_window()
                }))
                .child(button("maximize", "□", SURFACE0, TEXT, |w| {
                    w.zoom_window()
                }))
                .child(button("close", "×", RED, BASE, |w| w.remove_window())),
        )
}

fn button<F>(
    id: &'static str,
    label: &'static str,
    hover: u32,
    hover_text: u32,
    action: F,
) -> Stateful<Div>
where
    F: Fn(&mut Window) + 'static,
{
    div()
        .id(id)
        .flex()
        .items_center()
        .justify_center()
        .w(px(44.0))
        .h_full()
        .text_lg()
        .hover(move |style| style.bg(rgb(hover)).text_color(rgb(hover_text)))
        // Keeps the press from starting a window move.
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .on_click(move |_, window, _| action(window))
        .child(label)
}

/// Strips along the borders and corners; add them last so they are on top.
pub fn resize_edges() -> impl Iterator<Item = Div> {
    use CursorStyle::*;
    use ResizeEdge as E;
    let strip = |edge: ResizeEdge, cursor: CursorStyle| {
        div()
            .absolute()
            // So that what lies under an edge does not react to the pointer.
            .occlude()
            .cursor(cursor)
            .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                cx.stop_propagation();
                window.start_window_resize(edge);
            })
    };
    let corner = px(EDGE * 2.0);
    let edge = px(EDGE);
    // Corners come after sides so that they win where the two overlap.
    [
        strip(E::Top, ResizeUpDown)
            .top_0()
            .left_0()
            .right_0()
            .h(edge),
        strip(E::Bottom, ResizeUpDown)
            .bottom_0()
            .left_0()
            .right_0()
            .h(edge),
        strip(E::Left, ResizeLeftRight)
            .left_0()
            .top_0()
            .bottom_0()
            .w(edge),
        strip(E::Right, ResizeLeftRight)
            .right_0()
            .top_0()
            .bottom_0()
            .w(edge),
        strip(E::TopLeft, ResizeUpLeftDownRight)
            .top_0()
            .left_0()
            .size(corner),
        strip(E::TopRight, ResizeUpRightDownLeft)
            .top_0()
            .right_0()
            .size(corner),
        strip(E::BottomLeft, ResizeUpRightDownLeft)
            .bottom_0()
            .left_0()
            .size(corner),
        strip(E::BottomRight, ResizeUpLeftDownRight)
            .bottom_0()
            .right_0()
            .size(corner),
    ]
    .into_iter()
}
