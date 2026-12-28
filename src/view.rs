//! Paints the editor's formula and turns keys and mouse events into editor actions.

use std::rc::Rc;

use gpui::{
    App, Bounds, Context, Decorations, DispatchPhase, Entity, FocusHandle, FontId, GlyphId,
    KeyDownEvent, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels, Point,
    ScrollEvent, TextAlign, TextRun, Window, canvas, div, fill, point, prelude::*, px, rgb, size,
};

use crate::{
    chrome,
    commands::{self, Action, MatrixPicker, Outcome, Palette, PickerOutcome},
    editor::{Editor, Key, MatrixOp},
    i18n::{CommandId, Msg},
    kernel::{self, Answer},
    layout::{Engine, HANDLE, Handle, Layout, Rule},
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
const MANTLE: u32 = 0x181825;
const BLUE: u32 = 0x89b4fa;

/// Commands shown at once in the palette.
const PALETTE_ROWS: usize = 5;
const ROW_HEIGHT: f32 = 36.0;
const TOOLBAR_HEIGHT: f32 = 48.0;
const BUTTON_HEIGHT: f32 = 36.0;
const BUTTON_WIDTH: f32 = 44.0;
const PICKER_CELL: f32 = 22.0;
/// Eight cells and their gaps, and the padding either side.
const PICKER_WIDTH: f32 = 8.0 * PICKER_CELL + 7.0 * 3.0 + 24.0 + 2.0;
/// The box with a full list: the query row, five rows and the padding.
const PALETTE_HEIGHT: f32 = 240.0;
const PREVIEW_WIDTH: f32 = 64.0;
const PREVIEW_SIZE: f32 = 22.0;

/// Space between the formula and its result.
const GAP: f32 = 56.0;

enum Evaluation {
    None,
    Running,
    Done(Answer),
    Failed(Msg),
}

pub struct View {
    engine: Engine<'static>,
    font: FontId,
    focus: FocusHandle,
    editor: Editor,
    /// Where the mouse button went down, while it is held.
    drag_from: Option<Caret>,
    evaluation: Evaluation,
    palette: Option<Palette>,
    toolbars: bool,
    /// The matrix size picker, while the toolbar's Matrix button has it open.
    matrix_picker: Option<MatrixPicker>,
    /// Where the Matrix button is, to put the picker under it.
    matrix_anchor: Bounds<Pixels>,
    /// The pointer, for the buttons that appear around a matrix.
    mouse: Option<Point<Pixels>>,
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
            palette: None,
            toolbars: true,
            matrix_picker: None,
            matrix_anchor: Bounds::default(),
            mouse: None,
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
        let opens = keystroke.key == "f1" || (keystroke.modifiers.control && keystroke.key == "p");
        let handled = if opens {
            self.matrix_picker = None;
            self.palette = self.palette.is_none().then(Palette::default);
            true
        } else if self.matrix_picker.is_some() {
            self.picker_key(&keystroke.key, cx);
            true
        } else if self.palette.is_some() {
            // A chord is not text for the query.
            let chord = keystroke.modifiers.control || keystroke.modifiers.alt;
            let text = keystroke.key_char.as_deref().filter(|_| !chord);
            let word = keystroke.modifiers.control
                && matches!(
                    keystroke.key.as_str(),
                    "backspace" | "delete" | "left" | "right"
                );
            let key = if word {
                format!("ctrl-{}", keystroke.key)
            } else {
                keystroke.key.clone()
            };
            self.palette_key(&key, text, cx);
            true
        } else if keystroke.key == "enter" {
            self.evaluate(cx);
            true
        } else {
            self.edit(|editor| {
                editor.key(Key {
                    name: &keystroke.key,
                    text: keystroke.key_char.as_deref(),
                    control: keystroke.modifiers.control,
                    shift: keystroke.modifiers.shift,
                    alt: keystroke.modifiers.alt,
                })
            })
        };
        if handled {
            // A drag in progress holds positions in the formula as it was.
            self.drag_from = None;
            cx.stop_propagation();
            cx.notify();
        }
    }

    fn picker_key(&mut self, key: &str, cx: &mut Context<Self>) {
        let Some(picker) = self.matrix_picker.as_mut() else {
            return;
        };
        match picker.key(key) {
            PickerOutcome::Stay => {}
            PickerOutcome::Close => self.matrix_picker = None,
            PickerOutcome::Insert { rows, cols } => self.insert_matrix(rows, cols, cx),
        }
    }

    fn insert_matrix(&mut self, rows: usize, cols: usize, cx: &mut Context<Self>) {
        self.matrix_picker = None;
        self.edit(|editor| {
            editor.insert_matrix(rows, cols);
            true
        });
        cx.notify();
    }

    /// Changes the formula; a result belongs to the formula it was computed from.
    fn edit(&mut self, change: impl FnOnce(&mut Editor) -> bool) -> bool {
        let before = self.editor.root.clone();
        let handled = change(&mut self.editor);
        if self.editor.root != before {
            self.evaluation = Evaluation::None;
            self.version += 1;
        }
        handled
    }

    fn palette_key(&mut self, key: &str, text: Option<&str>, cx: &mut Context<Self>) {
        let Some(palette) = self.palette.as_mut() else {
            return;
        };
        match palette.key(key, text) {
            Outcome::Stay => {}
            Outcome::Close => self.palette = None,
            Outcome::Run(action) => {
                self.palette = None;
                self.run(action, cx);
            }
        }
    }

    /// The toolbar: a button per command of each group, groups set apart by a rule.
    fn toolbar(&self, cx: &mut Context<Self>) -> Option<impl IntoElement + use<>> {
        if !self.toolbars {
            return None;
        }
        let font = self.font;
        let mut bar = div()
            .flex()
            .flex_none()
            .items_center()
            .gap(px(2.0))
            .h(px(TOOLBAR_HEIGHT))
            .px(px(8.0))
            .bg(rgb(MANTLE))
            .border_b_1()
            .border_color(rgb(SURFACE0));
        for (g, group) in commands::GROUPS.into_iter().enumerate() {
            if g > 0 {
                bar = bar.child(div().w(px(1.0)).h(px(24.0)).mx(px(6.0)).bg(rgb(SURFACE2)));
            }
            for command in commands::toolbar(group) {
                let preview = command.preview().map(|row| {
                    Rc::new(commands::preview_layout(
                        &self.engine,
                        &row,
                        PREVIEW_SIZE,
                        BUTTON_HEIGHT - 12.0,
                    ))
                });
                let action = command.button_action();
                let is_matrix = command.id == CommandId::Matrix;
                let tip = Msg::Tooltip {
                    name: command.name(),
                    hint: command.hint.into(),
                }
                .text();
                let button = div()
                    .id(("tool", command.id as usize))
                    .flex()
                    .items_center()
                    .justify_center()
                    .h(px(BUTTON_HEIGHT))
                    .rounded(px(6.0))
                    .text_color(rgb(TEXT))
                    .cursor_pointer()
                    .hover(|b| b.bg(rgb(SURFACE0)))
                    .tooltip(move |_, cx| cx.new(|_| Tip(tip.clone())).into())
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |view, _: &MouseDownEvent, _, cx| {
                            // The formula waits while the palette is open.
                            if view.palette.is_none() {
                                view.run(action, cx);
                            }
                            // The formula keeps the keys.
                            cx.stop_propagation();
                            cx.notify();
                        }),
                    );
                // The matrix size picker opens under its button, so the button says where it is.
                let button = if is_matrix {
                    let view = cx.entity();
                    button.relative().child(
                        canvas(
                            |_, _, _| (),
                            move |bounds, _, _, cx| {
                                view.update(cx, |view, _| view.matrix_anchor = bounds);
                            },
                        )
                        .absolute()
                        .size_full(),
                    )
                } else {
                    button
                };
                bar = bar.child(match preview {
                    // Templates and symbols show what they make.
                    Some(_) => button
                        .w(px(BUTTON_WIDTH))
                        .child(preview_canvas(preview, font).size_full()),
                    // Actions are named.
                    None => button.px(px(10.0)).child(command.name()),
                });
            }
        }
        Some(bar)
    }

    /// The size picker: a grid of squares under the Matrix button; the squares from the
    /// corner to the pointer are lit, and a click inserts a matrix that size.
    fn matrix_picker_panel(&self, cx: &mut Context<Self>) -> Option<impl IntoElement + use<>> {
        let picker = self.matrix_picker?;
        let anchor = self.matrix_anchor;
        let max = MatrixPicker::MAX;
        let cells: Vec<_> = (0..max)
            .map(|r| {
                div().flex().gap(px(3.0)).children((0..max).map(|c| {
                    let lit = r < picker.rows && c < picker.cols;
                    div()
                        .id(("matrix-cell", r * max + c))
                        .size(px(PICKER_CELL))
                        .rounded(px(3.0))
                        .border_1()
                        .border_color(rgb(if lit { BLUE } else { SURFACE2 }))
                        .bg(rgb(if lit { BLUE } else { SURFACE0 }))
                        .cursor_pointer()
                        .on_mouse_move(cx.listener(move |view, _: &MouseMoveEvent, _, cx| {
                            if let Some(picker) = view.matrix_picker.as_mut() {
                                let before = *picker;
                                picker.hover(r, c);
                                if *picker != before {
                                    cx.notify();
                                }
                            }
                        }))
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(move |view, _: &MouseDownEvent, _, cx| {
                                view.insert_matrix(r + 1, c + 1, cx);
                                cx.stop_propagation();
                            }),
                        )
                }))
            })
            .collect();
        Some(
            div()
                .absolute()
                .top_0()
                .left_0()
                .size_full()
                .occlude()
                // A click anywhere outside the picker closes it.
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|view, _: &MouseDownEvent, _, cx| {
                        view.matrix_picker = None;
                        cx.notify();
                    }),
                )
                .child(
                    div()
                        .absolute()
                        .left(anchor.left())
                        .top(anchor.bottom() + px(4.0))
                        .occlude()
                        .w(px(PICKER_WIDTH))
                        .flex()
                        .flex_col()
                        .gap(px(8.0))
                        .p(px(12.0))
                        .bg(rgb(MANTLE))
                        .border_1()
                        .border_color(rgb(BLUE))
                        .rounded(px(8.0))
                        .text_color(rgb(TEXT))
                        .child(
                            Msg::MatrixSize {
                                rows: picker.rows,
                                cols: picker.cols,
                            }
                            .text(),
                        )
                        .child(div().flex().flex_col().gap(px(3.0)).children(cells))
                        .child(
                            div()
                                .text_xs()
                                .text_color(rgb(SUBTEXT))
                                .child(Msg::MatrixPickerHint.text()),
                        ),
                ),
        )
    }

    /// A click on a palette row.
    fn palette_choose(&mut self, index: usize, cx: &mut Context<Self>) {
        let Some(palette) = self.palette.as_mut() else {
            return;
        };
        if let Outcome::Run(action) = palette.choose(index) {
            self.palette = None;
            self.run(action, cx);
        }
        cx.notify();
    }

    /// The palette box: the query with a caret, then the matching commands.
    fn palette_panel(
        &self,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Option<impl IntoElement + use<>> {
        let palette = self.palette.as_ref()?;
        let font = self.font;
        let height: f32 = window.viewport_size().height.into();
        let top = ((height - PALETTE_HEIGHT) / 2.0).max(30.0);
        let found = commands::matching(&palette.query);
        // Few rows at a time, so the box fits the smallest window; the chosen row stays in view.
        let first = (palette.selected + 1).saturating_sub(PALETTE_ROWS);
        let rows: Vec<_> = if found.is_empty() {
            vec![
                div()
                    .px(px(12.0))
                    .py(px(6.0))
                    .text_color(rgb(SUBTEXT))
                    .child(Msg::NoMatchingCommand.text())
                    .into_any_element(),
            ]
        } else {
            found
                .iter()
                .enumerate()
                .skip(first)
                .take(PALETTE_ROWS)
                .map(|(i, command)| {
                    let preview = command.preview().map(|row| {
                        Rc::new(commands::preview_layout(
                            &self.engine,
                            &row,
                            PREVIEW_SIZE,
                            ROW_HEIGHT - 8.0,
                        ))
                    });
                    div()
                        .id(("command", i))
                        .flex()
                        .items_center()
                        .gap(px(12.0))
                        .h(px(ROW_HEIGHT))
                        .px(px(12.0))
                        .text_color(rgb(TEXT))
                        .cursor_pointer()
                        .when(i == palette.selected, |row| row.bg(rgb(SURFACE2)))
                        .hover(|row| row.bg(rgb(SURFACE0)))
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(move |view, _: &MouseDownEvent, _, cx| {
                                view.palette_choose(i, cx);
                                cx.stop_propagation();
                            }),
                        )
                        .child(div().flex_1().child(command.name()))
                        .child(preview_canvas(preview, font).w(px(PREVIEW_WIDTH)))
                        .child(div().text_color(rgb(SUBTEXT)).child(command.hint))
                        .into_any_element()
                })
                .collect()
        };
        let query = palette_query(cx.entity(), palette.query.clone(), palette.cursor);
        Some(
            div()
                .absolute()
                .top_0()
                .left_0()
                .size_full()
                .occlude()
                // A click anywhere outside the box closes it.
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|view, _: &MouseDownEvent, _, cx| {
                        view.palette = None;
                        cx.notify();
                    }),
                )
                .flex()
                .justify_center()
                // Top-aligned, not stretched: the box is as tall as its rows. Its top edge
                // is where a full list would be centered, so it does not jump while typing.
                .items_start()
                .pt(px(top))
                .child(
                    div()
                        .id("palette")
                        .w(px(520.0))
                        // Clicks on the box are not clicks on the formula below it.
                        .occlude()
                        .flex()
                        .flex_col()
                        .bg(rgb(MANTLE))
                        .border_1()
                        .border_color(rgb(BLUE))
                        .rounded(px(8.0))
                        .py(px(6.0))
                        .on_scroll(cx.listener(|view, event: &ScrollEvent, _, cx| {
                            // The wheel moves the choice, which scrolls the list.
                            let step = event.delta.pixel_delta(px(ROW_HEIGHT)).y;
                            let key = if step < px(0.0) { "down" } else { "up" };
                            if step != px(0.0)
                                && let Some(palette) = view.palette.as_mut()
                            {
                                palette.key(key, None);
                                cx.notify();
                            }
                        }))
                        .child(
                            div()
                                .px(px(12.0))
                                .py(px(8.0))
                                .flex()
                                .gap(px(8.0))
                                .child(div().text_color(rgb(BLUE)).child("›"))
                                .child(query),
                        )
                        .children(rows),
                ),
        )
    }

    fn run(&mut self, action: Action, cx: &mut Context<Self>) {
        if action == Action::Evaluate {
            self.evaluate(cx);
        } else if action == Action::PickMatrix {
            self.palette = None;
            self.matrix_picker = Some(MatrixPicker::default());
            cx.notify();
        } else if action == Action::ToggleToolbars {
            self.toolbars = !self.toolbars;
            cx.notify();
        } else {
            self.edit(|editor| {
                commands::apply(editor, action);
                true
            });
        }
    }

    fn evaluate(&mut self, cx: &mut Context<Self>) {
        // One engine at a time: its licence allows only a few.
        if self.busy {
            if !matches!(self.evaluation, Evaluation::Running) {
                self.evaluation = Evaluation::Failed(Msg::StillEvaluating);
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
            Evaluation::None => None,
            Evaluation::Running => Some((Msg::Evaluating.text(), SUBTEXT)),
            Evaluation::Failed(message) => Some((message.text(), RED)),
            Evaluation::Done(Answer::Text(text)) => Some((text.clone(), TEXT)),
            Evaluation::Done(Answer::Formula(_)) => None,
        };
        let (status_text, status_color) = status.unwrap_or((String::new(), SUBTEXT));
        div()
            .size_full()
            .flex()
            .flex_col()
            .bg(rgb(BASE))
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::key_down))
            .children(framed.then(|| chrome::title_bar(&Msg::AppName.text())))
            .children(self.toolbar(cx))
            .child(
                canvas(
                    |_, _, _| (),
                    move |bounds, _, window, cx| paint(&view, layout, result, bounds, window, cx),
                )
                .flex_1()
                .w_full(),
            )
            .child(
                // The result of the last action on the left, the standing hint on the right.
                div()
                    .flex()
                    .flex_none()
                    .justify_between()
                    .px(px(16.0))
                    .py(px(10.0))
                    .child(div().text_color(rgb(status_color)).child(status_text))
                    .child(
                        div()
                            .text_color(rgb(SUBTEXT))
                            .child(Msg::EnterEvaluates.text()),
                    ),
            )
            .children(self.matrix_picker_panel(cx))
            .children(self.palette_panel(window, cx))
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
    let pointer = mouse.map(|m| {
        let local = m - origin;
        (f32::from(local.x), f32::from(local.y))
    });
    for (_, handle) in layout.active_handles(caret_matrix.as_ref(), pointer) {
        paint_handle(&handle, origin, window);
    }
    if let Some((x, top, bottom)) = caret {
        let line = Bounds::new(at(x - 1.0, top), size(px(2.0), px(bottom - top)));
        window.paint_quad(fill(line, rgb(ROSEWATER)));
    }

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

/// A row or column button: a rounded square with a plus (add) or a minus (remove).
fn paint_handle(handle: &Handle, origin: Point<Pixels>, window: &mut Window) {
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

/// The query with its caret. It is drawn by hand so that a click can be turned
/// into a position in the text.
fn palette_query(view: Entity<View>, query: String, cursor: usize) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |bounds, _, window, cx| {
            let style = window.text_style();
            let font_size = style.font_size.to_pixels(window.rem_size());
            let height = style.line_height_in_pixels(window.rem_size());
            let shape = |text: &str, color: u32, window: &Window| {
                let run = TextRun {
                    len: text.len(),
                    font: style.font(),
                    color: rgb(color).into(),
                    background_color: None,
                    underline: None,
                    strikethrough: None,
                };
                window
                    .text_system()
                    .shape_line(text.to_string().into(), font_size, &[run], None)
            };
            let origin = point(bounds.left(), bounds.center().y - height / 2.0);
            let (line, caret_x) = if query.is_empty() {
                let hint = shape(&Msg::TypeACommand.text(), SUBTEXT, window);
                // The hint sits after the caret.
                let origin = origin + point(px(6.0), px(0.0));
                hint.paint(origin, height, TextAlign::Left, None, window, cx)
                    .ok();
                (hint, px(0.0))
            } else {
                let line = shape(&query, TEXT, window);
                line.paint(origin, height, TextAlign::Left, None, window, cx)
                    .ok();
                let byte = query
                    .char_indices()
                    .nth(cursor)
                    .map_or(query.len(), |(i, _)| i);
                let x = line.x_for_index(byte);
                (line, x)
            };
            let bar = Bounds::new(
                point(bounds.left() + caret_x - px(1.0), origin.y),
                size(px(2.0), height),
            );
            window.paint_quad(fill(bar, rgb(ROSEWATER)));

            if query.is_empty() {
                return;
            }
            window.on_mouse_event(move |event: &MouseDownEvent, phase, _, cx| {
                if phase != DispatchPhase::Bubble
                    || event.button != MouseButton::Left
                    || !bounds.contains(&event.position)
                {
                    return;
                }
                let byte = line.closest_index_for_x(event.position.x - bounds.left());
                let chars = query[..byte.min(query.len())].chars().count();
                view.update(cx, |view, cx| {
                    if let Some(palette) = view.palette.as_mut() {
                        palette.cursor = chars;
                        cx.notify();
                    }
                });
                cx.stop_propagation();
            });
        },
    )
    .flex_1()
    .h(px(22.0))
}

/// A small formula centered in its box; empty when there is none.
fn preview_canvas(layout: Option<Rc<Layout>>, font: FontId) -> gpui::Canvas<()> {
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

/// A tooltip with one line of text.
struct Tip(String);

impl Render for Tip {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .px(px(8.0))
            .py(px(4.0))
            .bg(rgb(MANTLE))
            .border_1()
            .border_color(rgb(SURFACE2))
            .rounded(px(4.0))
            .text_color(rgb(TEXT))
            .text_sm()
            .child(self.0.clone())
    }
}
