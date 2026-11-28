//! The controls of each X cursor in the readout area: attaching it to a signal, snapping it to
//! samples and jumping between features (spec 003, FR-012 and FR-013). They are folded away
//! until asked for, so that they do not push the values out of sight.

use eframe::egui::{self, Ui};
use rigelspice_core::measure::{Feature, XOrder};

use super::cursors::Snap;
use super::view::PlotView;

/// Width in points that the controls of an attached cursor ask for.
const WIDTH: f32 = 240.0;

/// The traces of the last frame that a cursor can attach to.
fn signals(view: &PlotView) -> Vec<String> {
    view.trace_cache.as_ref().map_or_else(Vec::new, |c| {
        c.traces
            .iter()
            .filter(|t| t.order != XOrder::Unordered)
            .map(|t| t.name.clone())
            .collect()
    })
}

/// Lines of the readout area that the controls take.
pub(super) fn lines(view: &PlotView) -> usize {
    if signals(view).is_empty() || view.x_cursors.iter().flatten().next().is_none() {
        return 0;
    }
    let unfolded: usize = view
        .x_cursors
        .iter()
        .flatten()
        .map(|c| if c.attach.is_some() { 4 } else { 1 })
        .sum();
    1 + if view.snap_controls_open { unfolded } else { 0 }
}

/// Width in points that the controls need beyond what any readout column has.
pub(super) fn width(view: &PlotView) -> f32 {
    let attached = view.x_cursors.iter().flatten().any(|c| c.attach.is_some());
    if attached && view.snap_controls_open {
        WIDTH
    } else {
        0.0
    }
}

fn feature_name(feature: Feature) -> &'static str {
    match feature {
        Feature::Peak => "Peak",
        Feature::Valley => "Valley",
        Feature::ZeroCrossing => "Zero",
    }
}

/// Shows the section with the controls of every placed X cursor; nothing without a cursor, or
/// for results that offer no signal to attach to.
pub(super) fn show(ui: &mut Ui, view: &mut PlotView) {
    let signals = signals(view);
    if signals.is_empty() || view.x_cursors.iter().flatten().next().is_none() {
        return;
    }
    let section = egui::CollapsingHeader::new("Snap cursors").show(ui, |ui| {
        cursors(ui, view, &signals);
    });
    view.snap_controls_open = !section.fully_closed();
}

fn cursors(ui: &mut Ui, view: &mut PlotView, signals: &[String]) {
    for i in 0..view.x_cursors.len() {
        let Some(cursor) = view.x_cursors[i].clone() else {
            continue;
        };
        let n = i + 1;
        let attached = cursor.attach.as_ref().map(|a| a.signal.clone());
        let mut chosen = attached.clone();
        egui::ComboBox::from_label(format!("Attach X{n}"))
            .selected_text(chosen.as_deref().unwrap_or("none"))
            .show_ui(ui, |ui| {
                ui.selectable_value(&mut chosen, None, "none");
                for signal in signals {
                    ui.selectable_value(&mut chosen, Some(signal.clone()), signal);
                }
            });
        if chosen != attached {
            view.attach(i, chosen.as_deref());
        }
        let Some(attach) = cursor.attach else {
            continue;
        };
        let mut samples = attach.snap == Snap::Samples;
        if ui
            .checkbox(&mut samples, format!("Snap to samples X{n}"))
            .changed()
        {
            view.set_snap(i, if samples { Snap::Samples } else { Snap::Free });
        }
        let mut feature = view.features[i];
        egui::ComboBox::from_label(format!("Feature X{n}"))
            .selected_text(feature_name(feature))
            .show_ui(ui, |ui| {
                for f in [Feature::Peak, Feature::Valley, Feature::ZeroCrossing] {
                    ui.selectable_value(&mut feature, f, feature_name(f));
                }
            });
        view.set_feature(i, feature);
        ui.horizontal(|ui| {
            if ui.button(format!("Previous X{n}")).clicked() {
                view.jump(i, false);
            }
            if ui.button(format!("Next X{n}")).clicked() {
                view.jump(i, true);
            }
        });
    }
}
