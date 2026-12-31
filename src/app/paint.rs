//! Painting the formula, its result and the caret.

use std::rc::Rc;

use gpui::{
    App, Bounds, Entity, FontId, GlyphId, Pixels, Point, Window, canvas, fill, point, prelude::*,
    px, rgb, size,
};

use super::View;
use super::theme::*;
use crate::{
    editor::MatrixOp,
    layout::{HANDLE, Handle, Layout, Rule},
};

pub(super) fn paint(
    view: &Entity<View>,
    layout: Rc<Layout>,
    result: Option<Rc<Layout>>,
    bounds: Bounds<Pixels>,
    window: &mut Window,
    cx: &mut App,
) {
    let state = view.read(cx);
    let font = state.font;
    let editor = &state.editor;
    // While the variables panel is being worked in, the formula shows no caret.
    let focused = !state.variables.is_active();
    let selection = editor
        .selection()
        .filter(|_| focused)
        .and_then(|range| layout.selection_box(&editor.caret.path, range));
    let caret = focused.then(|| layout.caret_line(&editor.caret)).flatten();
    let caret_matrix = editor.matrix_at_caret().map(|(at, _, _)| at);
    let mouse = state.mouse;
    // The formula and its result are centered together.
    let below = result.as_ref().map_or(0.0, |r| GAP + r.ascent + r.descent);
    let height = layout.ascent + layout.descent + below;
    let top = bounds.center().y - px(height / 2.0);
    // Where the formula's baseline origin sits in the window.
    let origin = point(
        bounds.center().x - px(layout.width / 2.0),
        top + px(layout.ascent),
    );

    paint_selection(selection, origin, window);
    paint_formula(&layout, origin, font, window);
    if let Some(result) = result {
        let line = px(layout.descent + GAP / 2.0);
        let divider = Bounds::new(
            point(bounds.left() + px(40.0), origin.y + line),
            size(bounds.size.width - px(80.0), px(1.0)),
        );
        window.paint_quad(fill(divider, rgb(SURFACE0)));
        let below = point(
            bounds.center().x - px(result.width / 2.0),
            origin.y + px(layout.descent + GAP + result.ascent),
        );
        paint_formula(&result, below, font, window);
    }
    let pointer = mouse.map(|m| {
        let local = m - origin;
        (f32::from(local.x), f32::from(local.y))
    });
    for (_, handle) in layout.active_handles(caret_matrix.as_ref(), pointer) {
        paint_handle(&handle, origin, window);
    }
    paint_caret(caret, origin, window);
    super::mouse::listen(view, layout, origin, bounds, window);
}

/// The highlight behind a selection, given as `Layout::selection_box` does.
pub(super) fn paint_selection(
    selection: Option<(f32, f32, f32, f32)>,
    origin: Point<Pixels>,
    window: &mut Window,
) {
    if let Some((left, right, top, bottom)) = selection {
        let highlight = Bounds::new(
            origin + point(px(left), px(top)),
            size(px(right - left), px(bottom - top)),
        );
        window.paint_quad(fill(highlight, rgb(SURFACE2)));
    }
}

/// The caret line, given as `Layout::caret_line` does.
pub(super) fn paint_caret(
    caret: Option<(f32, f32, f32)>,
    origin: Point<Pixels>,
    window: &mut Window,
) {
    if let Some((x, top, bottom)) = caret {
        let line = Bounds::new(
            origin + point(px(x - 1.0), px(top)),
            size(px(2.0), px(bottom - top)),
        );
        window.paint_quad(fill(line, rgb(ROSEWATER)));
    }
}

/// A row or column button: a rounded square with a plus (add) or a minus (remove).
pub(super) fn paint_handle(handle: &Handle, origin: Point<Pixels>, window: &mut Window) {
    let at = |x: f32, y: f32| origin + point(px(x), px(y));
    let square = Bounds::new(
        at(handle.x, handle.y),
        size(px(handle.size), px(handle.size)),
    );
    window.paint_quad(fill(square, rgb(SURFACE2)).corner_radii(px(4.0)));
    let adds = matches!(handle.op, MatrixOp::AddRow(_) | MatrixOp::AddColumn(_));
    let (center_x, center_y) = (handle.x + handle.size / 2.0, handle.y + handle.size / 2.0);
    let arm = HANDLE * 0.28;
    let bar = |x: f32, y: f32, w: f32, h: f32, window: &mut Window| {
        window.paint_quad(fill(Bounds::new(at(x, y), size(px(w), px(h))), rgb(TEXT)));
    };
    bar(center_x - arm, center_y - 1.0, 2.0 * arm, 2.0, window);
    if adds {
        bar(center_x - 1.0, center_y - arm, 2.0, 2.0 * arm, window);
    }
}

/// Paints the placeholders, glyphs and rules of a layout at its baseline origin.
pub(super) fn paint_formula(
    layout: &Layout,
    origin: Point<Pixels>,
    font: FontId,
    window: &mut Window,
) {
    let at = |x: f32, y: f32| origin + point(px(x), px(y));
    let area = |r: &Rule| Bounds::new(at(r.x, r.y), size(px(r.width), px(r.height)));
    for r in &layout.placeholders {
        window.paint_quad(fill(area(r), rgb(SURFACE0)));
    }
    for g in &layout.glyphs {
        let id = GlyphId(g.id.into());
        if let Err(error) = window.paint_glyph(at(g.x, g.y), font, id, px(g.size), rgb(TEXT).into())
        {
            eprintln!("could not paint glyph {}: {error}", g.id);
        }
    }
    for r in &layout.rules {
        window.paint_quad(fill(area(r), rgb(TEXT)));
    }
}

/// A small formula centered in its box; empty when there is none.
pub(super) fn preview_canvas(layout: Option<Rc<Layout>>, font: FontId) -> gpui::Canvas<()> {
    canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            if let Some(layout) = &layout {
                // Centered in its box, on the middle of its height.
                let origin = point(
                    bounds.center().x - px(layout.width / 2.0),
                    bounds.center().y + px((layout.ascent - layout.descent) / 2.0),
                );
                paint_formula(layout, origin, font, window);
            }
        },
    )
    .h_full()
    .flex_none()
}
