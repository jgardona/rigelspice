//! The list of library parts in the parameter popup: a search field and the parts grouped by
//! library (feature 010, contracts/ui.md, "Component dialog"). Only the visible rows are drawn,
//! so that a frame costs the same however many parts there are.

use std::collections::BTreeSet;
use std::sync::Arc;

use eframe::egui::{
    self, EventFilter, Key, Modifiers, Rect, Response, Role, ScrollArea, Sense, Shape, Stroke,
    StrokeKind, TextEdit, TextStyle, Ui, WidgetInfo, pos2, vec2,
};
use rigelspice_core::library::{ModelLibrary, Row};
use rigelspice_core::schematic::{LibraryPart, PartSymbol};

use super::{modal, theme};

/// The width of the picker in points.
pub const WIDTH: f32 = 300.0;
/// How many rows the list shows at once.
const ROWS_SHOWN: f32 = 10.0;
/// Room above and below the text of a row.
const ROW_PADDING: f32 = 2.0;
/// Where the text of a group row begins, after its triangle.
const GROUP_INDENT: f32 = 18.0;
/// Where the text of a part row begins.
const PART_INDENT: f32 = 30.0;

/// A row, named so that it can be found again when the rows change.
#[derive(Clone, Debug, PartialEq, Eq)]
enum RowKey {
    Group(String),
    Part(String, String),
}

impl RowKey {
    fn of(row: &Row<'_>) -> Self {
        match row {
            Row::Group { name, .. } => Self::Group((*name).to_owned()),
            Row::Part(e) => Self::Part(e.part.library().to_owned(), e.part.name().to_owned()),
        }
    }
}

/// How a row is brought into view.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Reveal {
    /// To the middle of the list, when the popup opens.
    Middle,
    /// Just far enough, when the keyboard moves to it.
    Nearest,
}

/// The state of the picker.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PickerState {
    /// The search text.
    pub search: String,
    /// The groups the user opened.
    pub open: BTreeSet<String>,
    /// The row the keyboard is at.
    cursor: Option<RowKey>,
    /// The cursor row still has to be brought into view.
    reveal: Option<Reveal>,
    /// How far the list is scrolled, in whole points.
    offset: u32,
    /// The list was clicked and takes the keyboard in the next frame.
    take_focus: bool,
}

impl PickerState {
    /// Opens the group of `part` and brings its row into view.
    pub fn reveal(&mut self, part: &LibraryPart) {
        self.open.insert(part.library().to_owned());
        self.cursor = Some(RowKey::Part(
            part.library().to_owned(),
            part.name().to_owned(),
        ));
        self.reveal = Some(Reveal::Middle);
    }

    /// Opens a closed group, or closes an open one.
    fn toggle(&mut self, group: &str) {
        if !self.open.remove(group) {
            self.open.insert(group.to_owned());
        }
    }

    /// Does what choosing `row` does: a group opens or closes, a part is returned.
    fn activate(&mut self, row: &Row<'_>) -> Option<Arc<LibraryPart>> {
        self.cursor = Some(RowKey::of(row));
        match row {
            Row::Group { name, .. } => {
                self.toggle(name);
                None
            }
            Row::Part(e) => Some(Arc::clone(&e.part)),
        }
    }
}

/// The search field with its **Clear** button.
fn search_field(ui: &mut Ui, search: &mut String) {
    ui.horizontal(|ui| {
        let button = modal::BUTTON_SIZE.x + ui.spacing().item_spacing.x;
        // The field moves its cursor with the left and right arrows only, so that up and down
        // lead on to the list.
        let keys = EventFilter {
            horizontal_arrows: true,
            ..EventFilter::default()
        };
        let field = ui.add(
            TextEdit::singleline(search)
                .event_filter(keys)
                .hint_text("Search parts…")
                .desired_width(WIDTH - button - 8.0),
        );
        ui.ctx()
            .accesskit_node_builder(field.id, |node| node.set_label("Search parts"));
        if ui
            .add_enabled(!search.is_empty(), modal::button("Clear"))
            .clicked()
        {
            search.clear();
        }
    });
}

/// Draws one row and returns what happened to it.
fn draw_row(ui: &mut Ui, row: &Row<'_>, height: f32, selected: bool, cursor: bool) -> Response {
    let width = ui.available_width();
    let (rect, response) = ui.allocate_exact_size(vec2(width, height), Sense::CLICK);
    let (label, text, indent, state) = match row {
        Row::Group { name, open } => (format!("Group {name}"), *name, GROUP_INDENT, *open),
        Row::Part(e) => (
            e.part.name().to_owned(),
            e.part.name(),
            PART_INDENT,
            selected,
        ),
    };
    response.widget_info(|| WidgetInfo::selected(Role::Button, true, state, &label));
    if !ui.is_rect_visible(rect) {
        return response;
    }
    let visuals = ui.visuals();
    let painter = ui.painter().with_clip_rect(rect.intersect(ui.clip_rect()));
    let color = if selected {
        painter.rect_filled(rect, 2.0, visuals.selection.bg_fill);
        visuals.selection.stroke.color
    } else {
        if response.hovered() {
            painter.rect_filled(rect, 2.0, visuals.widgets.hovered.weak_bg_fill);
        }
        visuals.text_color()
    };
    if cursor {
        // On the filled row of the chosen part the ring has the color of its text.
        let mut ring = visuals.selection.stroke;
        if !selected {
            ring.color = theme::ACCENT;
        }
        painter.rect_stroke(rect, 2.0, ring, StrokeKind::Inside);
    }
    if let Row::Group { open, .. } = row {
        let c = pos2(rect.left() + 9.0, rect.center().y);
        let points = if *open {
            [vec2(-4.0, -2.0), vec2(4.0, -2.0), vec2(0.0, 3.0)]
        } else {
            [vec2(-2.0, -4.0), vec2(3.0, 0.0), vec2(-2.0, 4.0)]
        };
        painter.add(Shape::convex_polygon(
            points.map(|p| c + p).to_vec(),
            color,
            Stroke::NONE,
        ));
    }
    painter.text(
        pos2(rect.left() + indent, rect.center().y),
        egui::Align2::LEFT_CENTER,
        text,
        TextStyle::Body.resolve(ui.style()),
        color,
    );
    response
}

/// Moves the cursor with the arrow keys and chooses its row with Enter, while the list has the
/// keyboard.
fn keyboard(ui: &mut Ui, state: &mut PickerState, rows: &[Row<'_>]) -> Option<Arc<LibraryPart>> {
    let (up, down, enter) = ui.input_mut(|i| {
        (
            i.consume_key(Modifiers::NONE, Key::ArrowUp),
            i.consume_key(Modifiers::NONE, Key::ArrowDown),
            i.consume_key(Modifiers::NONE, Key::Enter),
        )
    });
    let at = state
        .cursor
        .as_ref()
        .and_then(|key| rows.iter().position(|r| RowKey::of(r) == *key));
    if up || down {
        let next = match at {
            None => 0,
            Some(i) if down => (i + 1).min(rows.len().saturating_sub(1)),
            Some(i) => i.saturating_sub(1),
        };
        state.cursor = rows.get(next).map(RowKey::of);
        state.reveal = Some(Reveal::Nearest);
    }
    match at.and_then(|i| rows.get(i)) {
        Some(row) if enter && !up && !down => state.activate(row),
        _ => None,
    }
}

/// The list of rows.
fn list(
    ui: &mut Ui,
    state: &mut PickerState,
    rows: &[Row<'_>],
    selected: Option<&LibraryPart>,
) -> Option<Arc<LibraryPart>> {
    let id = ui.make_persistent_id("part_list");
    let mut chosen = None;
    let focused = ui.memory(|m| m.has_focus(id));
    if focused {
        let arrows = EventFilter {
            vertical_arrows: true,
            ..EventFilter::default()
        };
        ui.memory_mut(|m| m.set_focus_lock_filter(id, arrows));
        chosen = keyboard(ui, state, rows);
    }
    let row_height = (ui.text_style_height(&TextStyle::Body) + 2.0 * ROW_PADDING).ceil();
    let height = row_height * ROWS_SHOWN;
    let selected = selected.map(|p| RowKey::Part(p.library().to_owned(), p.name().to_owned()));
    let frame = egui::Frame::new()
        .stroke(ui.visuals().widgets.noninteractive.bg_stroke)
        .inner_margin(1);
    let mut clicked = false;
    let shown = frame.show(ui, |ui| {
        ui.set_width(WIDTH - 2.0);
        ui.spacing_mut().item_spacing.y = 0.0;
        let mut area = ScrollArea::vertical()
            .id_salt("part_rows")
            .max_height(height)
            .min_scrolled_height(height)
            .auto_shrink([false, false]);
        let at = state
            .cursor
            .as_ref()
            .and_then(|key| rows.iter().position(|r| RowKey::of(r) == *key));
        // A row is looked for until it is there, as the library may still be on its way.
        if let (Some(reveal), Some(i)) = (state.reveal, at) {
            let top = i as f32 * row_height;
            let offset = state.offset as f32;
            let wanted = match reveal {
                Reveal::Middle => top - (height - row_height) / 2.0,
                Reveal::Nearest => offset.clamp(top + row_height - height, top),
            };
            area = area.vertical_scroll_offset(wanted.max(0.0).floor());
            state.reveal = None;
        }
        let output = area.show_rows(ui, row_height, rows.len(), |ui, range| {
            for row in rows.get(range).unwrap_or_default() {
                let key = Some(RowKey::of(row));
                let is_cursor = focused && state.cursor == key;
                let response = draw_row(ui, row, row_height, selected == key, is_cursor);
                if response.clicked() {
                    clicked = true;
                    chosen = state.activate(row).or(chosen.take());
                }
            }
        });
        state.offset = output.state.clamped_offset().y.max(0.0) as u32;
    });
    let area: Rect = shown.response.rect;
    ui.interact(area, id, Sense::focusable_noninteractive());
    // egui takes the focus from a widget it does not see in the frame.
    ui.ctx().check_for_id_clash(id, area, "part list");
    // In the frame of the click, egui takes the focus back when something asks about the
    // list, because the click was on a row and not on the list itself.
    if std::mem::take(&mut state.take_focus) {
        ui.memory_mut(|m| m.request_focus(id));
    }
    if clicked {
        state.take_focus = true;
        ui.ctx().request_repaint();
    }
    chosen
}

/// Shows the picker for parts of `symbol`, with `selected` marked, and returns the part chosen
/// in this frame. Without a library it says that the library is on its way.
pub fn show(
    ui: &mut Ui,
    state: &mut PickerState,
    library: Option<&ModelLibrary>,
    symbol: PartSymbol,
    selected: Option<&LibraryPart>,
) -> Option<Arc<LibraryPart>> {
    ui.set_max_width(WIDTH);
    let Some(library) = library else {
        ui.label("Loading library…");
        return None;
    };
    search_field(ui, &mut state.search);
    let search = state.search.clone();
    let open = state.open.clone();
    let rows = library.rows(symbol, &search, &open);
    if rows.is_empty() {
        ui.label("No part matches");
        return None;
    }
    list(ui, state, &rows, selected)
}
