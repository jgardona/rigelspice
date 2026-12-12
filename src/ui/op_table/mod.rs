//! The operating-point table of the bottom panel (spec 029): sections, aligned values, a filter,
//! an order, a readout of the picked row and a comparison with a reference. The rows and what is
//! done to them are in [`model`]; this module only draws and keeps the designer's choices.

pub mod model;

use std::collections::BTreeSet;

use eframe::egui::{
    self, Align2, Color32, FontId, Id, Key, Modifiers, Rect, Role, Sense, TextEdit, TextStyle, Ui,
    WidgetInfo, pos2, vec2,
};

use model::{
    Column, Direction, NO_DATA, OpRow, Order, Reference, RowChange, Section, SignalKind, change_of,
    exact_text, filter, missing_rows, next_order, order, sections_of, value_parts,
};

/// The fewest significant digits the grid can show.
pub const MIN_DIGITS: usize = 3;
/// The most significant digits the grid can show.
pub const MAX_DIGITS: usize = 9;
/// The digits the grid starts with.
pub const DEFAULT_DIGITS: usize = 4;

/// What the table's text box for the filter is called, and its id.
const FILTER_ID: &str = "op_table_filter";

/// The designer's choices about the table; they outlive the runs but are not saved.
#[derive(Clone, Debug)]
pub struct OpTableState {
    /// Matches the start of a word of a name; empty shows every row.
    pub filter: String,
    /// The order of the rows; `None` is the circuit's.
    pub order: Order,
    /// The sections that are collapsed.
    pub collapsed: BTreeSet<SignalKind>,
    /// Significant digits of the grid, from [`MIN_DIGITS`] to [`MAX_DIGITS`].
    pub digits: usize,
    /// The name of the picked row, in lower case.
    pub selected: Option<String>,
    /// The operating point that the designer kept to compare with.
    pub reference: Option<Reference>,
}

impl Default for OpTableState {
    fn default() -> Self {
        Self {
            filter: String::new(),
            order: None,
            collapsed: BTreeSet::new(),
            digits: DEFAULT_DIGITS,
            selected: None,
            reference: None,
        }
    }
}

impl OpTableState {
    /// Releases the selection when its signal is not among `rows` any more, and keeps it, so
    /// that it shows the new value, when it is. Returns whether it was released.
    pub fn resolve(&mut self, rows: &[OpRow]) -> bool {
        let gone = self
            .selected
            .as_ref()
            .is_some_and(|s| !rows.iter().any(|r| r.name.eq_ignore_ascii_case(s)));
        if gone {
            self.selected = None;
        }
        gone
    }

    /// Forgets what belongs to one circuit, as when another file is opened.
    pub fn forget_circuit(&mut self) {
        self.selected = None;
        self.reference = None;
    }
}

/// What the table draws.
#[derive(Clone, Copy, Debug)]
pub struct OpTableInput<'a> {
    /// The rows of the operating point.
    pub rows: &'a [OpRow],
    /// The netlist that gave them, to tell whether a reference is of another circuit.
    pub netlist: &'a str,
}

/// One line of the scrolling list.
enum Line<'a> {
    Title(SignalKind, usize),
    Row(&'a OpRow),
    Missing(&'a OpRow),
}

/// The widths of the columns, in points.
struct Columns {
    name: f32,
    mantissa: f32,
    slot: f32,
    kind: f32,
    reference: bool,
    gap: f32,
}

impl Columns {
    fn value_width(&self) -> f32 {
        self.mantissa + self.slot
    }
    /// The left edges of Name, Value, Kind, Reference and Difference.
    fn lefts(&self, origin: f32) -> [f32; 5] {
        let name = origin;
        let value = name + self.name + self.gap;
        let kind = value + self.value_width() + self.gap;
        let reference = kind + self.kind + self.gap;
        let difference = reference + self.value_width() + self.gap;
        [name, value, kind, reference, difference]
    }
    fn total(&self) -> f32 {
        let lefts = self.lefts(0.0);
        if self.reference {
            lefts[4] + self.value_width() + self.gap + 40.0
        } else {
            lefts[2] + self.kind
        }
    }
}

/// Draws the table. A click on a row sets `state.selected`; everything else the designer does
/// is in `state` too.
pub fn show(ui: &mut Ui, input: OpTableInput<'_>, state: &mut OpTableState) {
    // A little room above and to the left of the toolbar and the rows.
    egui::Frame::new()
        .inner_margin(egui::Margin {
            left: PADDING as i8,
            top: PADDING as i8,
            ..egui::Margin::ZERO
        })
        .show(ui, |ui| show_padded(ui, input, state));
}

/// The room left above and to the left of the table, in points.
const PADDING: f32 = 5.0;

/// The toolbar, the list and the readout, inside the padding.
fn show_padded(ui: &mut Ui, input: OpTableInput<'_>, state: &mut OpTableState) {
    let filter_id = Id::unique(FILTER_ID);
    let filter_focused = ui.memory(|m| m.has_focus(filter_id));
    header(ui, input, state, filter_id);
    if state.selected.is_some()
        && !filter_focused
        && ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape))
    {
        state.selected = None;
    }
    // The reference is taken out while the list is drawn, which changes the rest of the state.
    let reference = state.reference.take();
    body(ui, input, state, reference.as_ref());
    state.reference = reference;
}

/// The list, the heads of its columns and the readout.
fn body(
    ui: &mut Ui,
    input: OpTableInput<'_>,
    state: &mut OpTableState,
    reference: Option<&Reference>,
) {
    if input.rows.is_empty() {
        ui.label("No signal to show: give the nodes labels and run again.");
        return;
    }

    let change_key = |row: &OpRow| match reference.map(|r| change_of(row, r)) {
        Some(RowChange::Changed { delta, .. }) => Some(delta),
        _ => None,
    };
    let mut sections: Vec<Section> = filter(sections_of(input.rows), &state.filter);
    for section in &mut sections {
        order(&mut section.rows, state.order, change_key);
    }
    if sections.is_empty() {
        ui.horizontal(|ui| {
            ui.label("No row matches");
            if ui.button("Clear filter").clicked() {
                state.filter.clear();
            }
        });
        return;
    }
    let missing: Vec<&OpRow> = reference
        .map(|r| missing_rows(input.rows, r))
        .unwrap_or_default();

    let mut lines: Vec<Line<'_>> = Vec::new();
    for section in &sections {
        lines.push(Line::Title(section.kind, section.rows.len()));
        if state.collapsed.contains(&section.kind) {
            continue;
        }
        lines.extend(section.rows.iter().map(Line::Row));
        lines.extend(
            missing
                .iter()
                .filter(|r| r.kind == section.kind)
                .map(|r| Line::Missing(r)),
        );
    }

    let font = TextStyle::Monospace.resolve(ui.style());
    let char_w = ui
        .painter()
        .layout_no_wrap("0".to_owned(), font.clone(), Color32::PLACEHOLDER)
        .size()
        .x;
    let columns = Columns {
        name: 20.0 * char_w,
        mantissa: (state.digits as f32 + 6.0) * char_w,
        slot: 6.0 * char_w,
        kind: 9.0 * char_w,
        reference: reference.is_some(),
        gap: 12.0,
    };
    column_heads(ui, state, &columns);

    let row_h = ui.text_style_height(&TextStyle::Monospace) + 3.0;
    // The readout line is only for a picked row. It is a panel of its own at the foot, so that
    // the list takes exactly what is left.
    readout(ui, input, state);
    let list_h = ui.available_height().max(0.0);
    egui::ScrollArea::both()
        .id_salt("op_table_scroll")
        .max_height(list_h)
        .auto_shrink([false, false])
        .show_rows(ui, row_h, lines.len(), |ui, range| {
            ui.spacing_mut().item_spacing.y = 0.0;
            ui.set_min_width(columns.total() + 24.0);
            for line in &lines[range] {
                match line {
                    Line::Title(kind, count) => {
                        title_line(ui, state, *kind, *count, row_h, &font);
                    }
                    Line::Row(row) => {
                        let cell = Cell {
                            row,
                            missing: false,
                            reference,
                        };
                        data_line(ui, state, &cell, &columns, row_h, &font);
                    }
                    Line::Missing(row) => {
                        let cell = Cell {
                            row,
                            missing: true,
                            reference,
                        };
                        data_line(ui, state, &cell, &columns, row_h, &font);
                    }
                }
            }
            // An empty click on the list releases the selection.
            let rest = ui.available_rect_before_wrap();
            if ui
                .interact(rest, Id::unique("op_table_empty"), Sense::click())
                .clicked()
            {
                state.selected = None;
            }
        });
}

/// The line with the filter, the digits and the reference buttons.
fn header(ui: &mut Ui, input: OpTableInput<'_>, state: &mut OpTableState, filter_id: Id) {
    ui.horizontal(|ui| {
        ui.label("Filter");
        ui.add(
            TextEdit::singleline(&mut state.filter)
                .id(filter_id)
                .desired_width(140.0)
                .hint_text("name"),
        );
        ui.label("Digits");
        ui.add(egui::DragValue::new(&mut state.digits).range(MIN_DIGITS..=MAX_DIGITS));
        ui.separator();
        if state.reference.is_some() {
            if ui.button("Clear reference").clicked() {
                state.reference = None;
            }
            if ui.button("Replace reference").clicked() {
                state.reference = Some(Reference::new(input.rows, input.netlist));
            }
            if state
                .reference
                .as_ref()
                .is_some_and(|r| r.netlist != input.netlist)
            {
                ui.weak("circuit differs");
            }
        } else if ui.button("Set as reference").clicked() {
            state.reference = Some(Reference::new(input.rows, input.netlist));
        }
        if state.selected.is_none() {
            ui.separator();
            ui.weak("Click a row to read its exact value");
        }
    });
}

/// The heads of the columns; a click orders by one.
fn column_heads(ui: &mut Ui, state: &mut OpTableState, columns: &Columns) {
    let h = ui.text_style_height(&TextStyle::Button) + 2.0;
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), h), Sense::hover());
    let lefts = columns.lefts(rect.left() + 8.0);
    let mut heads = vec![
        (Column::Name, "Name", lefts[0], columns.name),
        (Column::Value, "Value", lefts[1], columns.value_width()),
        (Column::Kind, "Kind", lefts[2], columns.kind),
    ];
    if columns.reference {
        heads.push((
            Column::Difference,
            "Difference",
            lefts[4],
            columns.value_width(),
        ));
    }
    for (column, label, left, width) in heads {
        let cell = Rect::from_min_size(pos2(left, rect.top()), vec2(width, h));
        let response = ui.interact(cell, Id::unique(("op_head", label)), Sense::click());
        response.widget_info(|| WidgetInfo::labeled(Role::Button, true, label));
        let arrow = match state.order {
            Some((c, Direction::Ascending)) if c == column => " ▲",
            Some((c, Direction::Descending)) if c == column => " ▼",
            _ => "",
        };
        let color = if response.hovered() {
            ui.visuals().strong_text_color()
        } else {
            ui.visuals().text_color()
        };
        ui.painter().text(
            pos2(cell.left(), cell.center().y),
            Align2::LEFT_CENTER,
            format!("{label}{arrow}"),
            TextStyle::Button.resolve(ui.style()),
            color,
        );
        if response.clicked() {
            state.order = next_order(state.order, column);
        }
    }
    if columns.reference {
        let cell = Rect::from_min_size(pos2(lefts[3], rect.top()), vec2(columns.value_width(), h));
        ui.painter().text(
            pos2(cell.left(), cell.center().y),
            Align2::LEFT_CENTER,
            "Reference",
            TextStyle::Button.resolve(ui.style()),
            ui.visuals().weak_text_color(),
        );
    }
}

fn title_line(
    ui: &mut Ui,
    state: &mut OpTableState,
    kind: SignalKind,
    count: usize,
    row_h: f32,
    font: &FontId,
) {
    let (rect, response) =
        ui.allocate_exact_size(vec2(ui.available_width(), row_h), Sense::click());
    let open = !state.collapsed.contains(&kind);
    let label = format!("{} ({count})", kind.title());
    response.widget_info(|| WidgetInfo::labeled(Role::Button, true, &label));
    if response.hovered() {
        ui.painter()
            .rect_filled(rect, 2.0, ui.visuals().widgets.hovered.weak_bg_fill);
    }
    let arrow = if open { "▾" } else { "▸" };
    ui.painter().text(
        pos2(rect.left() + 8.0, rect.center().y),
        Align2::LEFT_CENTER,
        format!("{arrow} {label}"),
        FontId::proportional(font.size),
        ui.visuals().strong_text_color(),
    );
    if response.clicked() {
        if open {
            state.collapsed.insert(kind);
        } else {
            state.collapsed.remove(&kind);
        }
    }
}

/// A row of the list with what it is compared with.
struct Cell<'a> {
    row: &'a OpRow,
    /// A row of the reference that the run does not have.
    missing: bool,
    reference: Option<&'a Reference>,
}

fn data_line(
    ui: &mut Ui,
    state: &mut OpTableState,
    cell: &Cell<'_>,
    columns: &Columns,
    row_h: f32,
    font: &FontId,
) {
    let Cell {
        row,
        missing,
        reference,
    } = *cell;
    let (rect, response) =
        ui.allocate_exact_size(vec2(ui.available_width(), row_h), Sense::click());
    let selected = state
        .selected
        .as_ref()
        .is_some_and(|s| s.eq_ignore_ascii_case(&row.name));
    let (mantissa, slot) = value_parts(row.value, state.digits, row.unit);
    let change = reference.map(|r| change_of(row, r));
    let mut label = format!("{} {} {}", row.name, mantissa, slot)
        .trim_end()
        .to_owned();
    match (missing, change) {
        (true, _) => label.push_str(", missing"),
        (_, Some(RowChange::New)) => label.push_str(", new"),
        (_, Some(RowChange::Changed { delta, percent })) => {
            let (m, s) = value_parts(Some(delta), state.digits, row.unit);
            label.push_str(&format!(
                ", changed by {}{m} {s}",
                if delta > 0.0 { "+" } else { "" }
            ));
            if let Some(p) = percent {
                label.push_str(&format!(" ({p:+.1}%)"));
            }
        }
        _ => {}
    }
    response.widget_info(|| WidgetInfo::selected(Role::Button, true, selected, &label));
    let visuals = ui.visuals();
    if selected {
        ui.painter()
            .rect_filled(rect, 2.0, visuals.selection.bg_fill);
    } else if response.hovered() {
        ui.painter()
            .rect_filled(rect, 2.0, visuals.widgets.hovered.weak_bg_fill);
    }
    let (weak, text) = if selected {
        // On the selection's fill, both read in the color that the selection gives its text.
        (
            visuals.selection.stroke.color,
            visuals.selection.stroke.color,
        )
    } else if missing {
        (visuals.weak_text_color(), visuals.weak_text_color())
    } else {
        (visuals.weak_text_color(), visuals.text_color())
    };
    let lefts = columns.lefts(rect.left() + 8.0);
    let at = |x: f32| pos2(x, rect.center().y);
    let painter = ui.painter();
    {
        let clip = Rect::from_min_size(pos2(lefts[0], rect.top()), vec2(columns.name, row_h));
        painter.with_clip_rect(clip).text(
            at(lefts[0]),
            Align2::LEFT_CENTER,
            &row.name,
            font.clone(),
            text,
        );
    }
    let value_cell = |left: f32, mantissa: &str, slot: &str, color: Color32| {
        painter.text(
            at(left + columns.mantissa),
            Align2::RIGHT_CENTER,
            mantissa,
            font.clone(),
            color,
        );
        painter.text(
            at(left + columns.mantissa + 4.0),
            Align2::LEFT_CENTER,
            slot,
            font.clone(),
            weak,
        );
    };
    if !missing {
        let color = if mantissa == NO_DATA { weak } else { text };
        value_cell(lefts[1], &mantissa, &slot, color);
    } else {
        value_cell(lefts[1], "", "", weak);
    }
    painter.text(
        at(lefts[2]),
        Align2::LEFT_CENTER,
        row.kind.label(),
        font.clone(),
        weak,
    );
    if let Some(reference) = reference {
        if missing {
            let (m, s) = value_parts(row.value, state.digits, row.unit);
            value_cell(lefts[3], &m, &s, weak);
            painter.text(
                at(lefts[4]),
                Align2::LEFT_CENTER,
                "missing",
                font.clone(),
                weak,
            );
        } else {
            match change.unwrap_or(RowChange::Same) {
                RowChange::New => {
                    painter.text(at(lefts[4]), Align2::LEFT_CENTER, "new", font.clone(), weak);
                }
                change => {
                    if let Some(old) = reference.find(&row.name) {
                        let (m, s) = value_parts(old.value, state.digits, old.unit);
                        value_cell(lefts[3], &m, &s, weak);
                    }
                    if let RowChange::Changed { delta, percent } = change {
                        let (m, s) = value_parts(Some(delta), state.digits, row.unit);
                        let mut text_delta =
                            format!("{}{m} {s}", if delta > 0.0 { "+" } else { "" });
                        if let Some(p) = percent {
                            text_delta.push_str(&format!("  ({p:+.1}%)"));
                        }
                        let accent = accent(ui.visuals().dark_mode);
                        ui.painter().rect_filled(
                            Rect::from_min_size(rect.left_top(), vec2(3.0, row_h)),
                            0.0,
                            accent,
                        );
                        ui.painter().text(
                            at(lefts[4]),
                            Align2::LEFT_CENTER,
                            text_delta,
                            font.clone(),
                            accent,
                        );
                    }
                }
            }
        }
    }
    response
        .clone()
        .on_hover_text(exact_text(row.value, row.unit));
    if response.clicked() && !missing {
        state.selected = Some(row.name.to_lowercase());
    }
}

/// The color that marks a changed row, readable on both themes.
fn accent(dark: bool) -> Color32 {
    if dark {
        Color32::from_rgb(255, 190, 80)
    } else {
        Color32::from_rgb(170, 90, 0)
    }
}

/// The line at the foot, for a picked row: its exact value, to copy.
fn readout(ui: &mut Ui, input: OpTableInput<'_>, state: &OpTableState) {
    let Some(row) = state
        .selected
        .as_ref()
        .and_then(|s| input.rows.iter().find(|r| r.name.eq_ignore_ascii_case(s)))
    else {
        return;
    };
    egui::Panel::bottom("op_table_readout")
        .resizable(false)
        .show_separator_line(true)
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                let text = format!("{} = {}", row.name, exact_text(row.value, row.unit));
                ui.monospace(&text);
                if ui.button("Copy").clicked() {
                    ui.ctx().copy_text(text);
                }
            });
        });
}
