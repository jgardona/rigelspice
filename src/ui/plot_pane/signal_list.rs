//! The **Signals** button of the plot header and the list it opens, where the displayed signals
//! are chosen (spec 004, contracts/ui.md).

use std::borrow::Cow;

use eframe::egui::{
    self, Button, Color32, EventFilter, Frame, Key, Modifiers, Popup, PopupCloseBehavior, Rect,
    RichText, ScrollArea, Sense, TextEdit, TextStyle, TextWrapMode, Ui, vec2,
};
use rigelspice_core::signal::listing::{SignalEntry, SignalGroup, arrange};
use rigelspice_core::sim::PlotData;

use super::palette;
use super::view::PlotView;

/// The width of the list, unless longer names or a narrower window ask for another.
const MIN_WIDTH: f32 = 300.0;
/// The height of the list in a window that has room for it.
const MAX_HEIGHT: f32 = 480.0;
/// The side of the square that shows the color of a displayed signal.
const SWATCH: f32 = 12.0;
/// Room kept between the list and the edges of the window.
const MARGIN: f32 = 8.0;

/// The signals that the list offers: those of `plot` and the math signals. The signals that
/// probes name come under their own group, in the order of the probes (spec 015).
fn entries(view: &PlotView, plot: &PlotData) -> Vec<SignalEntry> {
    let probed = |name: &str| view.probed.iter().any(|p| p.eq_ignore_ascii_case(name));
    let group = |name: &str, other: SignalGroup| {
        if probed(name) {
            SignalGroup::Probed
        } else {
            other
        }
    };
    let results = plot.vectors.iter().map(|v| SignalEntry {
        name: v.name.clone(),
        group: group(&v.name, SignalGroup::from(&v.quantity)),
        available: true,
    });
    let math = view.math.iter().map(|m| SignalEntry {
        name: m.name.clone(),
        group: group(&m.name, SignalGroup::Math),
        available: m.available(plot),
    });
    let mut entries: Vec<SignalEntry> = results.chain(math).collect();
    // Stable: only the probed entries move, to the order of their probes.
    entries.sort_by_key(|e| {
        view.probed
            .iter()
            .position(|p| p.eq_ignore_ascii_case(&e.name))
            .unwrap_or(usize::MAX)
    });
    entries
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

/// What a row takes beside its name.
fn row_overhead(ui: &Ui) -> f32 {
    let only = only_width(ui);
    let spacing = ui.spacing();
    SWATCH + spacing.icon_width + spacing.icon_spacing + 3.0 * spacing.item_spacing.x + only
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
    let width = (longest + row_overhead(ui) + scroll_bar)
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
    ScrollArea::vertical()
        .id_salt("signal_rows")
        .max_height(height)
        .min_scrolled_height(height)
        .auto_shrink([false, true])
        .show(ui, |ui| {
            for (group, found) in &groups {
                ui.strong(group.label());
                for entry in found {
                    ui.push_id(&entry.name, |ui| signal_row(ui, view, entry));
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
            view.reset = true;
        }
        let hide = ui.add_enabled(!view.selected.is_empty(), Button::new("Hide all"));
        if hide.clicked() {
            view.selected.clear();
            view.reset = true;
        }
    });
}

/// The color square, the check box and the **Only** button of one signal.
fn signal_row(ui: &mut Ui, view: &mut PlotView, entry: &SignalEntry) {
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
        // The check box leaves room for the button after it.
        let wide = (ui.available_width() - only - ui.spacing().item_spacing.x).max(0.0);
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
        ui.add_space((ui.available_width() - only).max(0.0));
        let alone = ui.button("Only");
        ui.ctx().accesskit_node_builder(alone.id, |node| {
            node.set_label(format!("Only {}", entry.name));
        });
        for response in [&check, &alone] {
            if response.gained_focus() {
                response.scroll_to_me(None);
            }
        }
        if check.changed() {
            if on {
                view.selected.show(entry.name.clone());
            } else {
                view.selected.hide(&entry.name);
            }
            view.reset = true;
        }
        if alone.clicked() {
            view.selected.only(entry.name.clone());
            view.reset = true;
        }
    });
}
