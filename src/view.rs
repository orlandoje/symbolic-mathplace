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
    kernel::{self, Answer},
    layout::{Engine, Layout, Rule},
    meaning,
    model::Caret,
};

const FONT_SIZE: f32 = 48.0;

// Catppuccin Mocha.
const BASE: u32 = 0x1e1e2e;
const TEXT: u32 = 0xcdd6f4;
const ROSEWATER: u32 = 0xf5e0dc;
const SURFACE0: u32 = 0x313244;
const SURFACE2: u32 = 0x585b70;
const SUBTEXT: u32 = 0xa6adc8;
const RED: u32 = 0xf38ba8;

/// Space between the formula and its result.
const GAP: f32 = 56.0;

enum Evaluation {
    None,
    Running,
    Done(Answer),
    Failed(String),
}

pub struct View {
    engine: Engine<'static>,
    font: FontId,
    focus: FocusHandle,
    editor: Editor,
    /// Where the mouse button went down, while it is held.
    drag_from: Option<Caret>,
    evaluation: Evaluation,
    /// Whether an engine process is at work, even for a formula since changed.
    busy: bool,
    /// Counts changes, so that a late answer to an old formula is dropped.
    version: u64,
}

impl View {
    pub fn new(engine: Engine<'static>, font: FontId, cx: &mut Context<Self>) -> Self {
        Self {
            engine,
            font,
            focus: cx.focus_handle(),
            editor: Editor::default(),
            drag_from: None,
            evaluation: Evaluation::None,
            busy: false,
            version: 0,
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
        let handled = if keystroke.key == "enter" {
            self.evaluate(cx);
            true
        } else {
            let before = self.editor.root.clone();
            let handled = self.editor.key(Key {
                name: &keystroke.key,
                text: keystroke.key_char.as_deref(),
                control: keystroke.modifiers.control,
                shift: keystroke.modifiers.shift,
            });
            // A result belongs to the formula it was computed from.
            if self.editor.root != before {
                self.evaluation = Evaluation::None;
                self.version += 1;
            }
            handled
        };
        if handled {
            // A drag in progress holds positions in the formula as it was.
            self.drag_from = None;
            cx.stop_propagation();
            cx.notify();
        }
    }

    fn evaluate(&mut self, cx: &mut Context<Self>) {
        // One engine at a time: its licence allows only a few.
        if self.busy {
            if !matches!(self.evaluation, Evaluation::Running) {
                self.evaluation =
                    Evaluation::Failed("Still evaluating the previous formula".into());
            }
            return;
        }
        let expression = match meaning::expression(&self.editor.root) {
            Ok(expression) => expression,
            Err(error) => {
                if let Some(path) = error.slot {
                    self.editor.click(Caret { path, index: 0 });
                }
                self.evaluation = Evaluation::Failed(error.message);
                return;
            }
        };
        self.evaluation = Evaluation::Running;
        self.busy = true;
        let version = self.version;
        let run = cx
            .background_executor()
            .spawn(async move { kernel::evaluate(&expression) });
        cx.spawn(async move |view, cx| {
            let outcome = run.await;
            // The window may be gone by now; then there is nothing to update.
            let _ = view.update(cx, |view, cx| {
                view.busy = false;
                if view.version != version {
                    // Clear the "still evaluating" notice.
                    view.evaluation = Evaluation::None;
                    cx.notify();
                    return;
                }
                view.evaluation = match outcome {
                    Ok(answer) => Evaluation::Done(answer),
                    Err(message) => Evaluation::Failed(message),
                };
                cx.notify();
            });
        })
        .detach();
    }
}

impl Render for View {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // Draw our own frame only where the compositor draws none.
        let framed = matches!(window.window_decorations(), Decorations::Client { .. });
        let resizable = framed && !window.is_maximized();
        let view = cx.entity();
        let layout = Rc::new(self.engine.layout(&self.editor.root, FONT_SIZE));
        let result = match &self.evaluation {
            Evaluation::Done(Answer::Formula(row)) => {
                let mut result = self.engine.layout(row, FONT_SIZE);
                // A result is read-only: an absent integral limit is just absent.
                result.placeholders.clear();
                Some(Rc::new(result))
            }
            _ => None,
        };
        let status = match &self.evaluation {
            Evaluation::None => Some(("Enter evaluates".to_string(), SUBTEXT)),
            Evaluation::Running => Some(("Evaluating…".to_string(), SUBTEXT)),
            Evaluation::Failed(message) => Some((message.clone(), RED)),
            Evaluation::Done(Answer::Text(text)) => Some((text.clone(), TEXT)),
            Evaluation::Done(Answer::Formula(_)) => None,
        };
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
                    move |bounds, _, window, cx| paint(&view, layout, result, bounds, window, cx),
                )
                .flex_1()
                .w_full(),
            )
            .children(status.map(|(text, color)| {
                div()
                    .flex_none()
                    .px(px(16.0))
                    .py(px(10.0))
                    .text_color(rgb(color))
                    .child(text)
            }))
            .children(resizable.then(chrome::resize_edges).into_iter().flatten())
    }
}

fn paint(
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
    let selection = editor
        .selection()
        .and_then(|range| layout.selection_box(&editor.caret.path, range));
    let caret = layout.caret_line(&editor.caret);
    // The formula and its result are centered together.
    let below = result.as_ref().map_or(0.0, |r| GAP + r.ascent + r.descent);
    let height = layout.ascent + layout.descent + below;
    let top = bounds.center().y - px(height / 2.0);
    // Where the formula's baseline origin sits in the window.
    let origin = point(
        bounds.center().x - px(layout.width / 2.0),
        top + px(layout.ascent),
    );
    let at = |x: f32, y: f32| origin + point(px(x), px(y));

    if let Some((left, right, top, bottom)) = selection {
        let highlight = Bounds::new(at(left, top), size(px(right - left), px(bottom - top)));
        window.paint_quad(fill(highlight, rgb(SURFACE2)));
    }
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

/// Paints the placeholders, glyphs and rules of a layout at its baseline origin.
fn paint_formula(layout: &Layout, origin: Point<Pixels>, font: FontId, window: &mut Window) {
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
