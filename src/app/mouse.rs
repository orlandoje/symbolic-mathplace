//! The mouse over the formula: clicks, drags, and the buttons around a matrix.

use std::rc::Rc;

use gpui::{
    Bounds, DispatchPhase, Entity, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent,
    Pixels, Point, Window,
};

use super::View;
use crate::layout::Layout;

pub(super) fn listen(
    view: &Entity<View>,
    layout: Rc<Layout>,
    origin: Point<Pixels>,
    bounds: Bounds<Pixels>,
    window: &mut Window,
) {
    let handle_layout = layout.clone();
    let handle_layout_for_move = layout.clone();
    let hit = move |position: Point<Pixels>| {
        let local = position - origin;
        layout.hit(local.x.into(), local.y.into())
    };
    let down = view.clone();
    let hit_down = hit.clone();
    window.on_mouse_event(move |event: &MouseDownEvent, phase, _, cx| {
        if phase != DispatchPhase::Bubble
            || event.button != MouseButton::Left
            || !bounds.contains(&event.position)
        {
            return;
        }
        // The row and column buttons beside a matrix come first.
        let local = event.position - origin;
        let (x, y) = (f32::from(local.x), f32::from(local.y));
        let caret_matrix = down.read(cx).editor.matrix_at_caret().map(|(at, _, _)| at);
        let pressed = handle_layout
            .active_handles(caret_matrix.as_ref(), Some((x, y)))
            .into_iter()
            .find(|(_, h)| x >= h.x && x <= h.x + h.size && y >= h.y && y <= h.y + h.size);
        if let Some((at, handle)) = pressed {
            down.update(cx, |view, cx| {
                if view.palette.is_none() && view.matrix_picker.is_none() {
                    view.variables.unfocus();
                    view.edit(|editor| editor.matrix_op(&at, handle.op));
                    view.drag_from = None;
                    cx.notify();
                }
            });
            cx.stop_propagation();
            return;
        }
        let Some(caret) = hit_down(event.position) else {
            return;
        };
        down.update(cx, |view, cx| {
            // The palette closes itself (see its backdrop); the formula waits.
            if view.palette.is_some() {
                return;
            }
            view.variables.unfocus();
            view.drag_from = Some(caret.clone());
            view.editor.click(caret);
            cx.notify();
        });
    });
    let moved = view.clone();
    let moved_layout = handle_layout_for_move;
    let has_matrices = !moved_layout.matrices.is_empty();
    window.on_mouse_event(move |event: &MouseMoveEvent, phase, _, cx| {
        if phase != DispatchPhase::Bubble {
            return;
        }
        // The buttons around a matrix follow the pointer.
        moved.update(cx, |view, cx| {
            let near = |p: Option<Point<Pixels>>| {
                moved_layout
                    .matrices
                    .iter()
                    .map(|m| {
                        p.is_some_and(|p| {
                            let local = p - origin;
                            m.is_near(f32::from(local.x), f32::from(local.y))
                        })
                    })
                    .collect::<Vec<_>>()
            };
            let changed = has_matrices && near(view.mouse) != near(Some(event.position));
            view.mouse = Some(event.position);
            if changed {
                cx.notify();
            }
        });
        if event.pressed_button != Some(MouseButton::Left) {
            return;
        }
        let Some(to) = hit(event.position) else {
            return;
        };
        moved.update(cx, |view, cx| {
            // A drag that began in a variable's field stays there.
            let in_formula = view.variables.focus().is_none();
            if let Some(from) = view.drag_from.as_ref().filter(|_| in_formula) {
                view.editor.drag(from, &to);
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
