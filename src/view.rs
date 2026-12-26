//! Paints the editor's formula and turns keys and mouse events into editor actions.

use std::rc::Rc;

use gpui::{
    App, Bounds, Context, Decorations, DispatchPhase, Entity, FocusHandle, FontId, GlyphId,
    KeyDownEvent, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels, Point, Window,
    canvas, div, fill, point, prelude::*, px, rgb, size,
};

use crate::{
    chrome,
    editor::{Editor, Key},
    layout::{Engine, Layout, Rule},
    model::Caret,
};

const FONT_SIZE: f32 = 48.0;

// Catppuccin Mocha.
const BASE: u32 = 0x1e1e2e;
const TEXT: u32 = 0xcdd6f4;
const ROSEWATER: u32 = 0xf5e0dc;
const SURFACE0: u32 = 0x313244;
const SURFACE2: u32 = 0x585b70;

pub struct View {
    engine: Engine<'static>,
    font: FontId,
    focus: FocusHandle,
    editor: Editor,
    /// Where the mouse button went down, while it is held.
    drag_from: Option<Caret>,
}

impl View {
    pub fn new(engine: Engine<'static>, font: FontId, cx: &mut Context<Self>) -> Self {
        Self {
            engine,
            font,
            focus: cx.focus_handle(),
            editor: Editor::default(),
            drag_from: None,
        }
    }

    pub fn focus(&self, window: &mut Window, cx: &mut Context<Self>) {
        window.focus(&self.focus, cx);
    }

    fn key_down(&mut self, event: &KeyDownEvent, _: &mut Window, cx: &mut Context<Self>) {
        let keystroke = &event.keystroke;
        if keystroke.modifiers.platform {
            return;
        }
        let handled = self.editor.key(Key {
            name: &keystroke.key,
            text: keystroke.key_char.as_deref(),
            control: keystroke.modifiers.control,
            shift: keystroke.modifiers.shift,
        });
        if handled {
            // A drag in progress holds positions in the formula as it was.
            self.drag_from = None;
            cx.stop_propagation();
            cx.notify();
        }
    }
}

impl Render for View {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // Draw our own frame only where the compositor draws none.
        let framed = matches!(window.window_decorations(), Decorations::Client { .. });
        let resizable = framed && !window.is_maximized();
        let view = cx.entity();
        let layout = Rc::new(self.engine.layout(&self.editor.root, FONT_SIZE));
        div()
            .size_full()
            .flex()
            .flex_col()
            .bg(rgb(BASE))
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::key_down))
            .children(framed.then(|| chrome::title_bar("Mathplace")))
            .child(
                canvas(
                    |_, _, _| (),
                    move |bounds, _, window, cx| paint(&view, layout, bounds, window, cx),
                )
                .flex_1()
                .w_full(),
            )
            .children(resizable.then(chrome::resize_edges).into_iter().flatten())
    }
}

fn paint(
    view: &Entity<View>,
    layout: Rc<Layout>,
    bounds: Bounds<Pixels>,
    window: &mut Window,
    cx: &mut App,
) {
    let state = view.read(cx);
    let font = state.font;
    let editor = &state.editor;
    let selection = editor
        .selection()
        .and_then(|range| layout.selection_box(&editor.caret.path, range));
    let caret = layout.caret_line(&editor.caret);
    // Where the formula's baseline origin sits in the window.
    let origin = bounds.center()
        - point(
            px(layout.width / 2.0),
            px((layout.descent - layout.ascent) / 2.0),
        );
    let at = |x: f32, y: f32| origin + point(px(x), px(y));
    let area = |r: &Rule| Bounds::new(at(r.x, r.y), size(px(r.width), px(r.height)));

    if let Some((left, right, top, bottom)) = selection {
        let highlight = Bounds::new(at(left, top), size(px(right - left), px(bottom - top)));
        window.paint_quad(fill(highlight, rgb(SURFACE2)));
    }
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
    if let Some((x, top, bottom)) = caret {
        let line = Bounds::new(at(x - 1.0, top), size(px(2.0), px(bottom - top)));
        window.paint_quad(fill(line, rgb(ROSEWATER)));
    }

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
        let Some(caret) = hit_down(event.position) else {
            return;
        };
        down.update(cx, |view, cx| {
            view.drag_from = Some(caret.clone());
            view.editor.click(caret);
            cx.notify();
        });
    });
    let moved = view.clone();
    window.on_mouse_event(move |event: &MouseMoveEvent, phase, _, cx| {
        if phase != DispatchPhase::Bubble || event.pressed_button != Some(MouseButton::Left) {
            return;
        }
        let Some(to) = hit(event.position) else {
            return;
        };
        moved.update(cx, |view, cx| {
            if let Some(from) = &view.drag_from {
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
