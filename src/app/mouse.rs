//! The mouse over what can be edited, the formula and the variables' fields: clicks,
//! drags, and the buttons around a matrix.

use std::rc::Rc;

use gpui::{
    Bounds, DispatchPhase, Entity, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent,
    Pixels, Point, Window,
};

use super::View;
use crate::{layout::Layout, variables::Field};

/// A place that is edited like the formula.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Area {
    Formula,
    Field(usize, Field),
}

/// An area as it was painted, to find what the mouse is on.
pub(super) struct Surface {
    pub area: Area,
    pub layout: Rc<Layout>,
    /// Where the layout's baseline origin is in the window.
    pub origin: Point<Pixels>,
    pub bounds: Bounds<Pixels>,
    /// The pointer as this painting saw it.
    pub pointer: Option<Point<Pixels>>,
}

pub(super) fn listen(view: &Entity<View>, surface: Surface, window: &mut Window) {
    let Surface {
        area,
        layout,
        origin,
        bounds,
        pointer: painted,
    } = surface;
    // Only the part that is scrolled into view takes the mouse.
    let visible = bounds.intersect(&window.content_mask().bounds);
    let local = move |position: Point<Pixels>| {
        let local = position - origin;
        (f32::from(local.x), f32::from(local.y))
    };
    let down = view.clone();
    let clicked = layout.clone();
    window.on_mouse_event(move |event: &MouseDownEvent, phase, _, cx| {
        if phase != DispatchPhase::Bubble || !visible.contains(&event.position) {
            return;
        }
        let (x, y) = local(event.position);
        if event.button == MouseButton::Right {
            // The formula's own area, not the toolbar or status line around it.
            let caret = bounds.contains(&event.position).then(|| clicked.hit(x, y));
            if let Some(caret) = caret.flatten() {
                let at = event.position;
                down.update(cx, |view, cx| view.open_menu(area, caret, at, cx));
                cx.stop_propagation();
            }
            return;
        }
        if event.button != MouseButton::Left {
            return;
        }
        // The row and column buttons beside a matrix come first.
        let state = down.read(cx);
        let editor = state.editor_in(area);
        let caret_matrix = editor.and_then(|e| e.matrix_at_caret().map(|(at, _, _)| at));
        // A field shows its buttons only while it has the caret.
        let pressed = (area == Area::Formula || editor.is_some())
            .then(|| clicked.active_handles(caret_matrix.as_ref(), Some((x, y))))
            .into_iter()
            .flatten()
            .find(|(_, h)| x >= h.x && x <= h.x + h.size && y >= h.y && y <= h.y + h.size);
        let caret = clicked.hit(x, y);
        if pressed.is_none() && caret.is_none() {
            return;
        }
        down.update(cx, |view, cx| {
            // The palette and the picker close themselves; what is under them waits.
            if view.palette.is_some() || view.matrix_picker.is_some() || view.menu.is_some() {
                return;
            }
            if let Some((at, handle)) = pressed {
                view.edit_area(area, |editor| editor.matrix_op(&at, handle.op));
                view.drag_from = None;
            } else if let Some(caret) = caret {
                view.drag_from = Some((area, caret.clone()));
                view.edit_area(area, |editor| {
                    editor.click(caret);
                    true
                });
            }
            cx.notify();
        });
        cx.stop_propagation();
    });
    let moved = view.clone();
    window.on_mouse_event(move |event: &MouseMoveEvent, phase, _, cx| {
        if phase != DispatchPhase::Bubble {
            return;
        }
        // The buttons around a matrix follow the pointer.
        let near = |p: Option<Point<Pixels>>| {
            let p = p.filter(|p| visible.contains(p)).map(local);
            layout
                .matrices
                .iter()
                .map(|m| p.is_some_and(|(x, y)| m.is_near(x, y)))
                .collect::<Vec<_>>()
        };
        let changed = near(painted) != near(Some(event.position));
        let (x, y) = local(event.position);
        let dragged = (event.pressed_button == Some(MouseButton::Left))
            .then(|| layout.hit(x, y))
            .flatten();
        moved.update(cx, |view, cx| {
            view.mouse = Some(event.position);
            if changed {
                cx.notify();
            }
            // A drag stays in the area where it began.
            let from = view.drag_from.as_ref().filter(|(began, _)| *began == area);
            if let (Some((_, from)), Some(to)) = (from, dragged) {
                let from = from.clone();
                view.edit_area(area, |editor| {
                    editor.drag(&from, &to);
                    true
                });
                cx.notify();
            }
        });
    });
    let up = view.clone();
    window.on_mouse_event(move |event: &MouseUpEvent, _, _, cx| {
        if event.button == MouseButton::Left {
            up.update(cx, |view, _| view.drag_from = None);
        }
    });
}
