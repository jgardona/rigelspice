//! The canvas of the Symbol Editor: it looks and behaves as the schematic canvas does (feature
//! 034, contracts/user-interface.md, "Canvas").

use eframe::egui::{
    self, CornerRadius, Key, Modifiers, PointerButton, Pos2, Rect, Sense, Stroke, StrokeKind,
    TextStyle, Ui, Vec2, vec2,
};
use rigelspice_core::geometry::Orientation;
use rigelspice_core::symbol::edit::{self, FINE_STEP, Hit, Selection};
use rigelspice_core::symbol::{Point, UNITS_PER_GRID, geometry};

use super::dialogs::EditorDialog;
use super::tools::{self, SymbolTool};
use super::{Drag, EditorState};
use crate::app::symbols::SymbolDocument;
use crate::ui::canvas::View;
use crate::ui::canvas::interaction::draw_grid;
use crate::ui::canvas::symbols::{Palette, Pen, custom};

/// Width of symbol strokes, in grid units.
const STROKE: f32 = 0.1;
/// How near the pointer must be to take an element, in points.
const REACH: f32 = 6.0;
/// Side of a resize handle, in points.
const HANDLE_SIZE: f32 = 8.0;
/// Radius of the dot at the connection point of a pin, in points.
const PIN_DOT: f32 = 3.5;

/// The position of a screen point in symbol units.
fn units(view: View, canvas: Rect, screen: Pos2) -> (f32, f32) {
    let p = view.to_grid(canvas, screen) * UNITS_PER_GRID as f32;
    (p.x, p.y)
}

fn snapped((x, y): (f32, f32), step: i32) -> Point {
    Point::new(edit::snap(x, step), edit::snap(y, step))
}

fn screen(view: View, canvas: Rect, p: Point) -> Pos2 {
    let (x, y) = geometry::to_grid(p);
    view.to_screen(canvas, vec2(x, y))
}

/// The element at a screen position.
fn hit_at(state: &EditorState, doc: &SymbolDocument, canvas: Rect, at: Pos2) -> Option<Hit> {
    let p = state.view.to_grid(canvas, at);
    edit::hit(&doc.symbol, (p.x, p.y), REACH / state.view.zoom)
}

/// The item whose handles are shown: the only thing selected.
fn single_item(selection: &Selection) -> Option<usize> {
    match (selection.items.len(), selection.pins.len()) {
        (1, 0) => selection.items.first().copied(),
        _ => None,
    }
}

/// The handle of the single selected item at a screen position.
fn handle_at(
    state: &EditorState,
    doc: &SymbolDocument,
    canvas: Rect,
    at: Pos2,
) -> Option<(usize, usize)> {
    let item = single_item(&state.selection)?;
    edit::handles(doc.symbol.items.get(item)?)
        .into_iter()
        .enumerate()
        .map(|(handle, p)| (handle, screen(state.view, canvas, p).distance(at)))
        .filter(|&(_, distance)| distance <= REACH)
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(handle, _)| (item, handle))
}

fn fit(state: &mut EditorState, doc: &SymbolDocument, canvas: Rect) {
    // An empty symbol is shown about its origin.
    let ((x0, y0), (x1, y1)) = geometry::bounds(&doc.symbol).unwrap_or(((-4.0, -4.0), (4.0, 4.0)));
    state.view.fit(canvas, vec2(x0, y0), vec2(x1, y1));
}

fn start_drag(state: &mut EditorState, doc: &SymbolDocument, canvas: Rect, from: Pos2, add: bool) {
    if let Some((item, handle)) = handle_at(state, doc, canvas, from) {
        state.drag = Some(Drag::Resize {
            before: Box::new(doc.symbol.clone()),
            item,
            handle,
        });
        return;
    }
    state.drag = Some(match hit_at(state, doc, canvas, from) {
        Some(hit) => {
            if !state.selection.contains(hit) {
                if add {
                    state.selection.toggle(hit);
                } else {
                    state.selection = Selection::of(hit);
                }
            }
            Drag::Move {
                before: Box::new(doc.symbol.clone()),
                from,
                moved: Point::default(),
            }
        }
        None => Drag::Area { from, add },
    });
}

fn drag_to(state: &mut EditorState, doc: &mut SymbolDocument, canvas: Rect, to: Pos2) {
    let view = state.view;
    match &mut state.drag {
        Some(Drag::Move { from, moved, .. }) => {
            let step = state.selection.step();
            let by = (to - *from) / view.zoom * UNITS_PER_GRID as f32;
            let total = snapped((by.x, by.y), step);
            let next = Point::new(total.x - moved.x, total.y - moved.y);
            let made = edit::translate(&mut doc.symbol, &state.selection, next);
            moved.x += made.x;
            moved.y += made.y;
        }
        Some(Drag::Resize {
            before,
            item,
            handle,
        }) => {
            let to = snapped(units(view, canvas, to), FINE_STEP);
            let resized = before
                .items
                .get(*item)
                .and_then(|original| edit::resized(original, *handle, to));
            if let (Some(resized), Some(shown)) = (resized, doc.symbol.items.get_mut(*item)) {
                *shown = resized;
            }
        }
        _ => {}
    }
}

fn end_drag(state: &mut EditorState, doc: &mut SymbolDocument, canvas: Rect, at: Option<Pos2>) {
    match state.drag.take() {
        Some(Drag::Move { before, .. } | Drag::Resize { before, .. }) => doc.commit(*before),
        Some(Drag::Area { from, add }) => {
            if let Some(to) = at {
                let (a, b) = (
                    state.view.to_grid(canvas, from),
                    state.view.to_grid(canvas, to),
                );
                let inside = edit::inside(&doc.symbol, (a.x, a.y), (b.x, b.y));
                if add {
                    state.selection.items.extend(inside.items);
                    state.selection.pins.extend(inside.pins);
                } else {
                    state.selection = inside;
                }
            }
        }
        Some(Drag::Pan) | None => {}
    }
}

/// `Esc`, the arrow keys and `R`.
fn keys(ui: &mut Ui, state: &mut EditorState, doc: &mut SymbolDocument) {
    let (esc, turn, arrow) = ui.input_mut(|i| {
        let esc = i.consume_key(Modifiers::NONE, Key::Escape);
        let turn = i.consume_key(Modifiers::NONE, Key::R);
        let arrow = [
            (Key::ArrowLeft, (-1, 0)),
            (Key::ArrowRight, (1, 0)),
            (Key::ArrowUp, (0, -1)),
            (Key::ArrowDown, (0, 1)),
        ]
        .into_iter()
        .find(|&(key, _)| i.consume_key(Modifiers::NONE, key))
        .map(|(_, direction)| direction);
        (esc, turn, arrow)
    });
    if esc {
        // Out of the tool first; a second time out of the selection.
        if state.tool() == SymbolTool::Select {
            state.selection = Selection::default();
        } else {
            state.choose(SymbolTool::Select);
        }
    }
    if turn {
        state.rotate(doc);
    }
    if let Some((x, y)) = arrow {
        let step = state.selection.step();
        let by = Point::new(x * step, y * step);
        doc.apply(|s| edit::translate(s, &state.selection, by));
    }
}

/// Shows the canvas and handles its input. `blocked` says that a dialog or a list has the
/// keyboard. Returns a message for the status bar.
pub fn show(
    ui: &mut Ui,
    state: &mut EditorState,
    doc: &mut SymbolDocument,
    palette: &Palette,
    blocked: bool,
) -> Option<String> {
    let (rect, response) = ui.allocate_exact_size(ui.available_size(), Sense::click_and_drag());
    state.canvas_rect = Some(rect);
    if state.fit_request {
        state.fit_request = false;
        fit(state, doc, rect);
    }
    let mut message = None;
    let pointer = response.hover_pos();
    let (shift, space, scroll, press) = ui.input(|i| {
        (
            i.modifiers.shift,
            i.key_down(Key::Space),
            i.smooth_scroll_delta.y,
            i.pointer.press_origin(),
        )
    });
    if response.hovered()
        && scroll != 0.0
        && let Some(p) = pointer
    {
        state.view.zoom_around(rect, p, (scroll * 0.0015).exp());
    }
    let step = match state.tool() {
        SymbolTool::Pin => UNITS_PER_GRID,
        _ => FINE_STEP,
    };
    state.hover = pointer.map(|p| snapped(units(state.view, rect, p), step));
    if !blocked && !ui.ctx().egui_wants_keyboard_input() {
        keys(ui, state, doc);
    }

    // Panning: middle drag, or Space + primary drag.
    let panning = response.dragged_by(PointerButton::Middle)
        || (space && response.dragged_by(PointerButton::Primary));
    if panning {
        state.view.offset += response.drag_delta();
        state.drag = Some(Drag::Pan);
    } else if state.tool() == SymbolTool::Select {
        if response.drag_started_by(PointerButton::Primary)
            && let Some(from) = press
        {
            start_drag(state, doc, rect, from, shift);
        }
        if response.dragged_by(PointerButton::Primary)
            && let Some(to) = response.interact_pointer_pos()
        {
            drag_to(state, doc, rect, to);
        }
    }
    if response.drag_stopped() {
        end_drag(state, doc, rect, response.interact_pointer_pos());
    }

    if !space
        && response.clicked_by(PointerButton::Primary)
        && let Some(p) = pointer
    {
        if state.tool() != SymbolTool::Select {
            let step = if state.tool() == SymbolTool::Pin {
                UNITS_PER_GRID
            } else {
                FINE_STEP
            };
            let exact = units(state.view, rect, p);
            message = tools::click(state, doc, snapped(exact, step), exact);
        } else if response.double_clicked() {
            state.dialog = match hit_at(state, doc, rect, p) {
                Some(Hit::Pin(i)) => EditorDialog::pin(&doc.symbol, i),
                Some(Hit::Item(i)) => EditorDialog::text(&doc.symbol, i),
                None => None,
            };
        } else {
            match hit_at(state, doc, rect, p) {
                Some(hit) if shift => state.selection.toggle(hit),
                Some(hit) => state.selection = Selection::of(hit),
                None if !shift => state.selection = Selection::default(),
                None => {}
            }
        }
    }

    draw(ui, state, doc, rect, palette, pointer);
    message
}

fn draw(
    ui: &Ui,
    state: &EditorState,
    doc: &SymbolDocument,
    rect: Rect,
    palette: &Palette,
    pointer: Option<Pos2>,
) {
    let painter = ui.painter_at(rect);
    let view = state.view;
    painter.rect_filled(rect, CornerRadius::ZERO, palette.background);
    draw_grid(&painter, &view, rect, palette);

    // The origin.
    let origin = view.to_screen(rect, Vec2::ZERO);
    let mark = Stroke::new(1.0, palette.label);
    painter.circle_stroke(origin, 6.0, mark);
    painter.line_segment([origin - vec2(10.0, 0.0), origin + vec2(10.0, 0.0)], mark);
    painter.line_segment([origin - vec2(0.0, 10.0), origin + vec2(0.0, 10.0)], mark);

    let width = (STROKE * view.zoom).max(1.0);
    let pen = |color| {
        Pen::new(
            &painter,
            origin,
            view.zoom,
            Orientation::default(),
            Stroke::new(width, color),
        )
    };
    let (plain, chosen) = (pen(palette.symbol), pen(palette.selected));
    for (i, item) in doc.symbol.items.iter().enumerate() {
        let selected = state.selection.items.contains(&i);
        custom::draw_item(if selected { &chosen } else { &plain }, item);
    }
    for (i, pin) in doc.symbol.pins.iter().enumerate() {
        let selected = state.selection.pins.contains(&i);
        custom::draw_pin_name(if selected { &chosen } else { &plain }, pin);
        let color = if selected {
            palette.selected
        } else {
            palette.wire
        };
        painter.circle_filled(screen(view, rect, pin.at), PIN_DOT, color);
    }

    if let Some(i) = single_item(&state.selection)
        && let Some(item) = doc.symbol.items.get(i)
    {
        for p in edit::handles(item) {
            let square = Rect::from_center_size(screen(view, rect, p), Vec2::splat(HANDLE_SIZE));
            painter.rect_filled(square, CornerRadius::ZERO, palette.selected);
        }
    }
    if let (Some(Drag::Area { from, .. }), Some(to)) = (&state.drag, pointer) {
        painter.rect_stroke(
            Rect::from_two_pos(*from, to),
            0.0,
            Stroke::new(1.0, palette.selected),
            StrokeKind::Middle,
        );
    }
    if let (Some(at), Some(p)) = (state.hover, pointer)
        && state.tool() != SymbolTool::Select
    {
        if let Some(item) = tools::preview(state, at, units(view, rect, p)) {
            custom::draw_item(&chosen, &item);
        }
        let p = screen(view, rect, at);
        let cross = Stroke::new(1.0, palette.selected);
        painter.line_segment([p - vec2(5.0, 0.0), p + vec2(5.0, 0.0)], cross);
        painter.line_segment([p - vec2(0.0, 5.0), p + vec2(0.0, 5.0)], cross);
    }
    if let Some(hint) = state.tool().hint() {
        // On a pill of the canvas color, as the schematic's hint.
        let galley =
            painter.layout_no_wrap(hint, TextStyle::Body.resolve(ui.style()), palette.text);
        let at = rect.left_top() + vec2(8.0, 6.0);
        painter.rect_filled(
            Rect::from_min_size(at, galley.size()).expand(4.0),
            egui::CornerRadius::same(4),
            palette.background.gamma_multiply(0.92),
        );
        painter.galley(at, galley, palette.text);
    }
}
