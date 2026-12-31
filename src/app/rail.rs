//! The rail at the right edge: a tab per side panel, named top to bottom.

use gpui::{
    Context, MouseButton, MouseDownEvent, SharedString, TransformationMatrix, canvas, div,
    prelude::*, px, rgb,
};

use super::View;
use super::theme::*;
use crate::{
    commands::{Action, PANELS, Panel},
    i18n::Msg,
    vertical_text::{VerticalText, vertical_text},
};

impl View {
    pub(super) fn rail(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let mut rail = div()
            .flex()
            .flex_col()
            .flex_none()
            .w(px(RAIL_WIDTH))
            .h_full()
            .gap(px(2.0))
            .py(px(4.0))
            .bg(rgb(MANTLE))
            .border_l_1()
            .border_color(rgb(SURFACE0));
        for panel in PANELS {
            rail = rail.child(self.tab(panel, cx));
        }
        rail
    }

    fn tab(&self, panel: Panel, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let name = Msg::PanelName(panel).text();
        let open = self.panel == Some(panel);
        let color = if open { TEXT } else { SUBTEXT };
        let label = vertical_text(UI_FONT, &name, TAB_TEXT);
        let height = label.as_ref().map_or(0.0, |l| l.height) + 2.0 * TAB_PADDING;
        div()
            .id(SharedString::from(name.clone()))
            .flex()
            .flex_none()
            .h(px(height))
            .cursor_pointer()
            .when(open, |tab| tab.bg(rgb(SURFACE0)))
            .hover(|tab| tab.bg(rgb(SURFACE0)))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |view, _: &MouseDownEvent, _, cx| {
                    if view.palette.is_none() && view.matrix_picker.is_none() {
                        view.run(Action::TogglePanel(panel), cx);
                    }
                    cx.stop_propagation();
                    cx.notify();
                }),
            )
            .child(label_canvas(name, label, color).size_full())
    }
}

/// The turned name, centered in its tab.
fn label_canvas(name: String, label: Option<VerticalText>, color: u32) -> gpui::Canvas<()> {
    canvas(
        |_, _, _| (),
        move |bounds, _, window, cx| {
            let Some(label) = &label else { return };
            let size = gpui::size(px(label.width), px(label.height));
            let origin = bounds.center() - gpui::point(size.width / 2.0, size.height / 2.0);
            // The name is the key under which the drawing is cached.
            if let Err(error) = window.paint_svg(
                gpui::Bounds::new(origin, size),
                format!("tab/{name}").into(),
                Some(label.svg.as_bytes()),
                TransformationMatrix::unit(),
                rgb(color).into(),
                cx,
            ) {
                eprintln!("could not draw the {name} tab: {error}");
            }
        },
    )
}
