//! Which plot the Y cursor buttons act on, and the names of the stacked plots: each carries a
//! label that the user clicks to select the plot and clicks again to rename it.

use eframe::egui::{
    Align2, Color32, FontId, Id, Key, Rect, Sense, StrokeKind, TextEdit, TextStyle, Ui, vec2,
};
use egui_plot::PlotTransform;

use rigelspice_core::signal::unit::Unit;

use super::axes::{PlotKey, PlotSlot};
use super::traces::{Trace, TraceCache};
use super::view::{Layout, PlotView};

/// Room in points between the label and the corner of the plot.
const MARGIN: f32 = 6.0;
/// The most characters of a plot name.
const MAX_NAME: usize = 16;
/// The width of the field that renames a plot.
const FIELD_WIDTH: f32 = 110.0;

/// A plot being renamed.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Renaming {
    pub key: PlotKey,
    pub text: String,
    /// Set until the field has taken the focus.
    pub needs_focus: bool,
}

impl PlotView {
    /// The name of a plot: the user's, else "Main" or "Plot N"; the plots of the units that the
    /// stacked layout makes of the main one carry their unit as well.
    pub fn plot_name(&self, key: PlotKey) -> String {
        if let Some(name) = self.plot_names.get(&self.name_key(key)) {
            return name.clone();
        }
        if key.slot == PlotSlot::MAIN && self.layout == Layout::Stacked {
            format!("Main {}", key.unit.symbol())
        } else {
            key.slot.label()
        }
    }

    /// What a name is kept under: a plot has one name whatever unit its left axis has, except
    /// the plots of the units that the stacked layout makes of the main one.
    fn name_key(&self, key: PlotKey) -> PlotKey {
        if key.slot == PlotSlot::MAIN && self.layout == Layout::Stacked {
            key
        } else {
            PlotKey {
                slot: key.slot,
                unit: Unit::default(),
            }
        }
    }

    /// Gives a plot a name of at most [`MAX_NAME`] characters; an empty one brings back the
    /// default.
    pub fn set_plot_name(&mut self, key: PlotKey, name: &str) {
        let name: String = name.trim().chars().take(MAX_NAME).collect();
        let key = self.name_key(key);
        if name.is_empty() {
            self.plot_names.remove(&key);
        } else {
            self.plot_names.insert(key, name);
        }
    }

    /// The name of a plot slot, as the signal list offers it: that of the plot the user named,
    /// else "Main" or "Plot N".
    pub(super) fn slot_name(&self, slot: PlotSlot) -> String {
        let key = PlotKey {
            slot,
            unit: Unit::default(),
        };
        match self.plot_names.get(&self.name_key(key)) {
            Some(name) => name.clone(),
            None => slot.label(),
        }
    }

    /// The names of every slot that the signal list may offer.
    pub(super) fn slot_names(&self) -> Vec<String> {
        (1..=8u8)
            .filter_map(|n| PlotSlot::stacked(n).or((n == 1).then_some(PlotSlot::MAIN)))
            .map(|slot| self.slot_name(slot))
            .collect()
    }

    /// Selects a plot: the Y cursor buttons show and act on it.
    pub fn select_plot_of(&mut self, key: PlotKey) {
        self.selected_plot = Some(key);
    }

    /// The plot that the Y cursor buttons act on, when it exists: the selected one.
    pub(super) fn selected_key(&self, keys: &[PlotKey]) -> Option<PlotKey> {
        self.selected_plot
            .filter(|k| keys.contains(k))
            .or_else(|| keys.first().copied())
    }

    /// Keeps the selection on a plot that exists: the top one at first, and again when the
    /// selected plot is gone. Without traces there is no plot, so the choice waits for the next
    /// result.
    pub(super) fn reconcile_selected_plot(&mut self, traces: &[Trace], cache: &TraceCache) {
        if traces.is_empty() {
            return;
        }
        let keys = self.plot_keys(traces, &cache.plots);
        self.selected_plot = self.selected_key(&keys);
        if self
            .renaming
            .as_ref()
            .is_some_and(|r| !keys.contains(&r.key))
        {
            self.renaming = None;
        }
    }

    /// The mapping of the selected plot as last drawn, else of the top plot.
    pub(super) fn selected_transform(&self) -> Option<PlotTransform> {
        self.selected_plot
            .and_then(|k| {
                self.panes
                    .iter()
                    .find(|p| p.slot == k.slot && p.unit == k.unit)
            })
            .map(|p| p.transform)
            .or(self.last_transform)
    }
}

/// Paints the label of a stacked plot in its top right corner, before the unit, and the frame
/// of the selected one. A click selects the plot; a click on the label of the selected plot
/// edits the name.
pub(super) fn show(ui: &mut Ui, view: &mut PlotView, key: PlotKey, transform: &PlotTransform) {
    let frame = *transform.frame();
    let visuals = ui.visuals().clone();
    let selected = view.selected_plot == Some(key);
    if selected {
        ui.painter()
            .rect_stroke(frame, 0.0, visuals.selection.stroke, StrokeKind::Inside);
    }
    let id = Id::unique(("plot_name", key.slot.number(), key.unit));
    if let Some(renaming) = view.renaming.as_mut().filter(|r| r.key == key) {
        let rect = Rect::from_min_size(
            frame.right_top() + vec2(-FIELD_WIDTH - MARGIN, MARGIN),
            vec2(FIELD_WIDTH, 18.0),
        );
        let field = ui.put(
            rect,
            TextEdit::singleline(&mut renaming.text)
                .id(id.with("edit"))
                .char_limit(MAX_NAME)
                .desired_width(FIELD_WIDTH),
        );
        if renaming.needs_focus {
            field.request_focus();
            renaming.needs_focus = false;
        }
        let cancelled = ui.input(|i| i.key_pressed(Key::Escape));
        if cancelled {
            view.renaming = None;
        } else if field.lost_focus() {
            let text = renaming.text.clone();
            view.renaming = None;
            view.set_plot_name(key, &text);
        }
        return;
    }
    let font: FontId = TextStyle::Small.resolve(ui.style());
    let text = format!("{} · {}", view.plot_name(key), key.unit.symbol());
    let color = if selected {
        visuals.strong_text_color()
    } else {
        visuals.weak_text_color()
    };
    let galley = ui.painter().layout_no_wrap(text, font, color);
    let rect = Align2::RIGHT_TOP
        .align_size_within_rect(galley.size() + vec2(8.0, 4.0), frame.shrink(MARGIN));
    let response = ui
        .interact(rect, id, Sense::click())
        .on_hover_text("Click to select the plot; click again to rename it");
    let fill = if response.hovered() {
        visuals.widgets.hovered.weak_bg_fill
    } else {
        Color32::TRANSPARENT
    };
    ui.painter().rect_filled(rect, 3.0, fill);
    ui.painter()
        .galley(rect.min + vec2(4.0, 2.0), galley, color);
    if response.clicked() {
        if selected {
            view.renaming = Some(Renaming {
                key,
                text: view.plot_name(key),
                needs_focus: true,
            });
        } else {
            view.selected_plot = Some(key);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::fixtures::*;
    use super::*;
    use std::sync::Arc;

    fn stacked_view() -> (PlotView, Arc<TraceCache>) {
        let plot = plot_of(&["v(out)", "i(v1)", "v(in)"]);
        let mut view = view_of(&plot);
        let slot = view.free_slot().expect("room");
        assert!(view.send_to_plot("v(in)", slot));
        let cache = view.cached_traces(&plot);
        (view, cache)
    }

    fn keys(view: &PlotView, cache: &TraceCache) -> Vec<PlotKey> {
        view.plot_keys(&cache.traces, &cache.plots)
    }

    #[test]
    fn the_top_plot_is_selected_at_first_and_the_selection_is_kept() {
        let (mut view, cache) = stacked_view();
        let keys = keys(&view, &cache);
        view.reconcile_selected_plot(&cache.traces, &cache);
        assert_eq!(view.selected_plot, Some(keys[0]));
        view.selected_plot = Some(keys[1]);
        view.reconcile_selected_plot(&cache.traces, &cache);
        assert_eq!(view.selected_plot, Some(keys[1]));
    }

    #[test]
    fn a_selected_plot_that_is_gone_gives_way_to_the_top_one() {
        let (mut view, cache) = stacked_view();
        let keys = keys(&view, &cache);
        view.selected_plot = Some(PlotKey {
            slot: PlotSlot::stacked(5).unwrap(),
            unit: Unit::Volt,
        });
        view.reconcile_selected_plot(&cache.traces, &cache);
        assert_eq!(view.selected_plot, Some(keys[0]));
    }

    #[test]
    fn y_cursors_go_to_the_selected_plot() {
        let (mut view, cache) = stacked_view();
        let keys = keys(&view, &cache);
        assert!(keys.len() > 1);
        view.selected_plot = Some(keys[1]);
        view.place_y(0, 0.5);
        assert_eq!(view.y_cursors[0].map(|c| c.key()), Some(keys[1]));
        // Another plot selected: the same cursor moves there.
        view.selected_plot = Some(keys[0]);
        view.place_y(0, 0.25);
        assert_eq!(view.y_cursors[0].map(|c| c.key()), Some(keys[0]));
    }

    #[test]
    fn plots_have_default_names_that_the_user_can_change_and_clear() {
        let (mut view, cache) = stacked_view();
        let keys = keys(&view, &cache);
        assert_eq!(view.plot_name(keys[0]), "Main");
        assert_eq!(view.plot_name(keys[1]), keys[1].slot.label());
        view.set_plot_name(keys[1], "  Output  ");
        assert_eq!(view.plot_name(keys[1]), "Output");
        view.set_plot_name(keys[1], "   ");
        assert_eq!(view.plot_name(keys[1]), keys[1].slot.label());
    }

    #[test]
    fn a_name_reaches_the_signal_list_and_survives_a_change_of_unit() {
        let (mut view, cache) = stacked_view();
        let keys = keys(&view, &cache);
        view.set_plot_name(keys[1], "Current Plot");
        assert_eq!(view.slot_name(keys[1].slot), "Current Plot");
        assert_eq!(view.slot_name(PlotSlot::MAIN), "Main");
        // The same plot with another unit on its left axis keeps its name.
        let other = PlotKey {
            unit: Unit::Ampere,
            ..keys[1]
        };
        assert_eq!(view.plot_name(other), "Current Plot");
        view.set_plot_name(keys[1], &"x".repeat(40));
        assert_eq!(view.plot_name(keys[1]).chars().count(), MAX_NAME);
    }

    #[test]
    fn plots_of_the_stacked_layout_are_told_apart_by_unit() {
        let (mut view, cache) = stacked_view();
        view.set_layout(Layout::Stacked);
        drop(cache);
        let cache2 = view.cached_traces(&plot_of(&["v(out)", "i(v1)", "v(in)"]));
        let names: Vec<_> = keys(&view, &cache2)
            .into_iter()
            .map(|k| view.plot_name(k))
            .collect();
        assert!(names.contains(&"Main V".to_owned()), "{names:?}");
        assert!(names.contains(&"Main A".to_owned()), "{names:?}");
    }
}
