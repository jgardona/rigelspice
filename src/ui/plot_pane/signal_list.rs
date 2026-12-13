//! The **Signals** button of the plot header and the list it opens, where the displayed signals
//! are chosen (spec 004, contracts/ui.md).

use std::borrow::Cow;

use eframe::egui::{
    self, Align, Button, Color32, EventFilter, Frame, Key, Layout, Modifiers, Popup,
    PopupCloseBehavior, Rect, RichText, ScrollArea, Sense, TextEdit, TextStyle, TextWrapMode, Ui,
    vec2,
};
use rigelspice_core::signal::listing::{SignalEntry, SignalGroup, arrange};
use rigelspice_core::sim::PlotData;

use super::axes::Side;
use super::palette;
use super::placement::{PlacementIndex, SignalPlacement};
use super::view::PlotView;

/// The width of the list, unless longer names or a narrower window ask for another.
const MIN_WIDTH: f32 = 300.0;
/// The height of the list in a window that has room for it.
const MAX_HEIGHT: f32 = 480.0;
/// The side of the square that shows the color of a displayed signal.
const SWATCH: f32 = 12.0;
/// Room kept between the list and the edges of the window.
const MARGIN: f32 = 8.0;

/// The signals that the list offers: those of `plot` and the math signals.
fn entries(view: &PlotView, plot: &PlotData) -> Vec<SignalEntry> {
    let results = plot.vectors.iter().map(|v| SignalEntry {
        name: v.name.clone(),
        group: SignalGroup::from(&v.quantity),
        available: true,
    });
    let math = view.math.iter().map(|m| SignalEntry {
        name: m.name.clone(),
        group: SignalGroup::Math,
        available: m.available(plot),
    });
    results.chain(math).collect()
}

/// What the list calls a signal.
fn label(entry: &SignalEntry) -> Cow<'_, str> {
    if entry.available {
        Cow::Borrowed(&entry.name)
    } else {
        Cow::Owned(format!("{} (unavailable)", entry.name))
    }
}

/// The button, with the number of displayed and of available signals, and its list.
pub(super) fn button(ui: &mut Ui, view: &mut PlotView, plot: &PlotData) {
    let names = || {
        let math = view.math.iter().map(|m| &m.name);
        plot.vectors.iter().map(|v| &v.name).chain(math)
    };
    let available = names().count();
    let displayed = names().filter(|n| view.selected.contains(n)).count();
    let response = ui.button(format!("Signals {displayed}/{available}"));
    let id = Popup::default_response_id(&response);
    if response.clicked() && !Popup::is_id_open(ui.ctx(), id) {
        view.filter.clear();
        view.list_needs_focus = true;
    }
    let anchor = response.rect;
    let shown = Popup::menu(&response)
        .close_behavior(PopupCloseBehavior::CloseOnClickOutside)
        .show(|ui| list(ui, view, plot, anchor));
    if shown.is_none() {
        return;
    }
    view.signal_list_open = Popup::is_id_open(ui.ctx(), id);
    // The key that closed the list does nothing else (research R3).
    if !view.signal_list_open && ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
        response.request_focus();
    }
}

/// The width that `text` takes on one line.
fn text_width(ui: &Ui, text: &str) -> f32 {
    let font = TextStyle::Button.resolve(ui.style());
    ui.painter()
        .layout_no_wrap(text.to_owned(), font, Color32::WHITE)
        .size()
        .x
}

/// The width of the **Only** button of a row.
fn only_width(ui: &Ui) -> f32 {
    text_width(ui, "Only") + 2.0 * ui.spacing().button_padding.x
}

/// The width of one side of the axis toggle: that of the wider letter, so that both sides, in
/// every row, take the same room.
fn side_width(ui: &Ui) -> f32 {
    text_width(ui, "L").max(text_width(ui, "R")) + 2.0 * ui.spacing().button_padding.x
}

/// The width of the plot selector, wide enough for its longest name and the arrow.
fn plot_box_width(ui: &Ui, view: &PlotView) -> f32 {
    let longest = view
        .slot_names()
        .iter()
        .map(|name| text_width(ui, name))
        .fold(0.0, f32::max);
    // The button is its name, a gap and the arrow of a submenu, with the padding of a button
    // (measured against egui's submenu button; the test of the columns pins it down).
    longest
        + ui.spacing().icon_width
        + ui.spacing().item_spacing.x
        + 4.0 * ui.spacing().button_padding.x
}

/// What the plot selector and the axis toggle of a displayed signal take, with their spacing
/// (spec 026, FR-011).
fn controls_width(ui: &Ui, view: &PlotView) -> f32 {
    plot_box_width(ui, view) + 2.0 * side_width(ui) + 4.0 * ui.spacing().item_spacing.x
}

/// What a row takes beside its name.
fn row_overhead(ui: &Ui, view: &PlotView) -> f32 {
    let only = only_width(ui);
    let spacing = ui.spacing();
    SWATCH
        + spacing.icon_width
        + spacing.icon_spacing
        + 3.0 * spacing.item_spacing.x
        + only
        + controls_width(ui, view)
}

/// The contents of the popup that hangs on the button at `anchor`.
fn list(ui: &mut Ui, view: &mut PlotView, plot: &PlotData, anchor: Rect) {
    let entries = entries(view, plot);
    let window = ui.ctx().content_rect();
    let frame = Frame::popup(ui.style()).total_margin().sum();

    // Wide enough for every name, so that filtering does not change the width.
    let longest = entries
        .iter()
        .map(|e| text_width(ui, &label(e)))
        .fold(0.0, f32::max);
    let scroll_bar = ui.spacing().scroll.allocated_width();
    let widest = window.width() - frame.x - 2.0 * MARGIN;
    let width = (longest + row_overhead(ui, view) + scroll_bar)
        .max(MIN_WIDTH)
        .min(widest);
    ui.set_width(width);
    let top = ui.cursor().top();
    filter_field(ui, view);
    let groups = arrange(&entries, &view.filter);
    actions(ui, view, &groups);

    // The popup goes below the button, or above it when there is more room there.
    let room = (window.bottom() - anchor.bottom()).max(anchor.top() - window.top());
    let above_rows = ui.cursor().top() - top;
    let height = (room.min(MAX_HEIGHT) - frame.y - MARGIN - above_rows).max(0.0);
    if groups.is_empty() {
        ui.label("No signal matches");
        return;
    }
    // Indexed once for all rows (spec 026, Principle X).
    let index = view.placement_index();
    ScrollArea::vertical()
        .id_salt("signal_rows")
        .max_height(height)
        .min_scrolled_height(height)
        .auto_shrink([false, true])
        .show(ui, |ui| {
            for (group, found) in &groups {
                ui.strong(group.label());
                for entry in found {
                    ui.push_id(&entry.name, |ui| {
                        signal_row(ui, view, entry, index.as_ref())
                    });
                }
            }
        });
}

/// The field that narrows the list; it has the focus when the list opens.
fn filter_field(ui: &mut Ui, view: &mut PlotView) {
    // The field moves its cursor with the left and right arrows only, so that up and down lead
    // on through the list.
    let keys = EventFilter {
        horizontal_arrows: true,
        ..EventFilter::default()
    };
    let field = ui.add(
        TextEdit::singleline(&mut view.filter)
            .event_filter(keys)
            .hint_text("Filter")
            .desired_width(f32::INFINITY),
    );
    ui.ctx()
        .accesskit_node_builder(field.id, |node| node.set_label("Filter signals"));
    if view.list_needs_focus && !ui.is_sizing_pass() {
        field.request_focus();
        view.list_needs_focus = false;
    }
}

/// The buttons that change many signals at once.
fn actions(ui: &mut Ui, view: &mut PlotView, groups: &[(SignalGroup, Vec<&SignalEntry>)]) {
    ui.horizontal(|ui| {
        let show = ui.add_enabled(!groups.is_empty(), Button::new("Show listed"));
        if show.clicked() {
            // In the order of the list, which is the order in which they take their colors.
            let listed = groups.iter().flat_map(|(_, found)| found);
            view.selected.show_all(listed.map(|e| e.name.clone()));
            view.hand_edits += 1;
            view.reset = true;
        }
        let hide = ui.add_enabled(!view.selected.is_empty(), Button::new("Hide all"));
        if hide.clicked() {
            view.hand_edits += 1;
            view.selected.clear();
            view.reset = true;
        }
        let blocker = view.add_plot_blocker();
        let mut new = ui.add_enabled(blocker.is_none(), Button::new("New plot"));
        if let Some(why) = blocker {
            new = new.on_disabled_hover_text(why);
        }
        if new.clicked() {
            view.add_empty_plot();
        }
    });
}

/// The color square, the check box and the **Only** button of one signal.
fn signal_row(
    ui: &mut Ui,
    view: &mut PlotView,
    entry: &SignalEntry,
    index: Option<&PlacementIndex>,
) {
    ui.horizontal(|ui| {
        let (square, _) = ui.allocate_exact_size(vec2(SWATCH, SWATCH), Sense::hover());
        if let Some(slot) = view.selected.slot(&entry.name) {
            let color = palette::color(slot, ui.visuals().dark_mode);
            ui.painter().rect_filled(square, 2.0, color);
        }
        let only = only_width(ui);
        let mut on = view.selected.contains(&entry.name);
        let label = label(entry);
        let text = RichText::new(label.as_ref());
        let text = if entry.available { text } else { text.weak() };
        // Where the signal is, when it is displayed (spec 026).
        let placement = index.filter(|index| on && index.shows(&entry.name));
        let controls = if placement.is_some() {
            controls_width(ui, view)
        } else {
            0.0
        };
        // The check box leaves room for the controls and the button after it.
        let wide = (ui.available_width() - only - controls - ui.spacing().item_spacing.x).max(0.0);
        let room = wide - ui.spacing().icon_width - ui.spacing().icon_spacing;
        let cut = text_width(ui, &label) > room;
        let mut check = ui
            .scope(|ui| {
                ui.set_max_width(wide);
                ui.style_mut().wrap_mode = Some(TextWrapMode::Truncate);
                ui.add(egui::Checkbox::new(&mut on, text))
            })
            .inner;
        if cut {
            check = check.on_hover_text(label.as_ref());
        }
        if check.hovered() {
            view.list_hover = Some(entry.name.clone());
        }
        ui.add_space((ui.available_width() - only - controls).max(0.0));
        if let Some(index) = placement {
            // The controls of the rows that are not in view are left out: a long list would
            // otherwise lay out thousands of widgets every frame (Principle X).
            let probe = Rect::from_min_size(
                ui.cursor().min,
                vec2(controls, ui.spacing().interact_size.y),
            );
            let state = (!ui.is_sizing_pass() && ui.is_rect_visible(probe))
                .then(|| view.signal_placement_in(index, &entry.name))
                .flatten();
            match state {
                Some(state) => placement_controls(ui, view, &entry.name, &state),
                None => {
                    ui.allocate_space(probe.size());
                }
            }
        }
        let alone = ui.add(Button::new("Only").min_size(vec2(only, ui.spacing().interact_size.y)));
        ui.ctx().accesskit_node_builder(alone.id, |node| {
            node.set_label(format!("Only {}", entry.name));
        });
        for response in [&check, &alone] {
            if response.gained_focus() {
                response.scroll_to_me(None);
            }
        }
        if check.changed() {
            view.hand_edits += 1;
            if on {
                view.selected.show(entry.name.clone());
            } else {
                view.selected.hide(&entry.name);
            }
            view.reset = true;
        }
        if alone.clicked() {
            view.hand_edits += 1;
            view.selected.only(entry.name.clone());
            view.reset = true;
        }
    });
}

/// The plot selector and the axis toggle of a displayed signal (spec 026, contracts/ui.md).
fn placement_controls(ui: &mut Ui, view: &mut PlotView, name: &str, state: &SignalPlacement) {
    let mut send = None;
    let height = ui.spacing().interact_size.y;
    // Each control has a cell of the width that the row reserved for it, so that the controls
    // of all rows make columns.
    let cell = Layout::left_to_right(Align::Center).with_main_justify(true);
    // A submenu, not a combo box: the list is a menu, and a combo box in it closes the list.
    let menu = ui.allocate_ui_with_layout(vec2(plot_box_width(ui, view), height), cell, |ui| {
        ui.menu_button(view.slot_name(state.slot), |ui| {
            for (slot, verdict) in &state.plots {
                let item = ui.add_enabled(
                    verdict.is_ok(),
                    Button::selectable(*slot == state.slot, view.slot_name(*slot)),
                );
                let item = match verdict {
                    Err(unit) => item.on_disabled_hover_text(blocked_tip(*unit)),
                    Ok(()) => item,
                };
                if item.clicked() {
                    send = Some(*slot);
                    ui.close();
                }
            }
        })
    });
    let menu = menu.inner;
    ui.ctx().accesskit_node_builder(menu.response.id, |node| {
        node.set_label(format!("Plot of {name}"));
    });
    for (side, verdict) in &state.sides {
        let (letter, word) = match side {
            Side::Left => ("L", "Left"),
            Side::Right => ("R", "Right"),
        };
        let usable = state.side_editable && verdict.is_ok();
        let button = ui.add_enabled(
            usable,
            Button::selectable(*side == state.side, letter).min_size(vec2(side_width(ui), height)),
        );
        ui.ctx().accesskit_node_builder(button.id, |node| {
            node.set_label(format!("{word} axis for {name}"));
        });
        let button = match verdict {
            _ if !state.side_editable => {
                button.on_disabled_hover_text("Axes apply to the combined view")
            }
            Err(unit) => button.on_disabled_hover_text(blocked_tip(*unit)),
            Ok(()) => button.on_hover_text(format!("{word} axis")),
        };
        if button.clicked() {
            view.set_side(name, *side);
        }
    }
    if let Some(slot) = send {
        view.send_to_plot(name, slot);
    }
}

/// The tip of a choice that would put two units on an axis.
fn blocked_tip(unit: rigelspice_core::signal::unit::Unit) -> String {
    let unit = match unit.symbol() {
        "" => "another unit",
        symbol => symbol,
    };
    format!("{unit} is on this axis; stack the signal in another plot")
}
