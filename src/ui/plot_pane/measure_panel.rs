//! The Measure menu and the measurement blocks of the readout area.

use eframe::egui::{self, TextStyle, Ui};
use rigelspice_core::measure::Kind;
use rigelspice_core::signal::unit::Unit;
use rigelspice_core::sim::{AnalysisKind, PlotData};

use super::measurements::Measurements;
use super::view::PlotView;

/// The header menu: which signals are measured, which measurements each shows, and which two
/// signals are compared.
pub(super) fn menu(ui: &mut Ui, view: &mut PlotView, plot: &PlotData) {
    // The traces of the last frame: the signals that are on screen.
    let traces: Vec<(String, Unit)> = view.trace_cache.as_ref().map_or_else(Vec::new, |c| {
        c.traces.iter().map(|t| (t.name.clone(), t.unit)).collect()
    });
    ui.menu_button("Measure", |ui| {
        for (name, _) in &traces {
            let mut on = view.is_measured(name);
            if ui.checkbox(&mut on, format!("Measure {name}")).changed() {
                view.set_measured(name, on, &plot.analysis);
            }
        }
        let measured: Vec<(String, Unit)> = traces
            .iter()
            .filter(|(name, _)| view.is_measured(name))
            .cloned()
            .collect();
        if !measured.is_empty() {
            ui.separator();
            ui.menu_button("Choose measurements", |ui| match measured.as_slice() {
                [(only, unit)] => kinds(ui, view, plot, only, *unit),
                several => {
                    for (signal, unit) in several {
                        ui.menu_button(signal, |ui| kinds(ui, view, plot, signal, *unit));
                    }
                }
            });
        }
        if plot.analysis == AnalysisKind::Transient && traces.len() >= 2 {
            ui.separator();
            ui.menu_button("Compare", |ui| {
                for (side, letter) in ["A", "B"].into_iter().enumerate() {
                    ui.menu_button(format!("Compare {letter}"), |ui| {
                        let none = view.compare[side].is_none();
                        if ui.radio(none, format!("{letter}: none")).clicked() {
                            view.compare[side] = None;
                        }
                        for (name, _) in &traces {
                            let chosen = view.compare[side].as_ref() == Some(name);
                            if ui.radio(chosen, format!("{letter}: {name}")).clicked() {
                                view.compare[side] = Some(name.clone());
                            }
                        }
                    });
                }
            });
        }
    });
}

/// A check box for every measurement of one signal that applies to it.
fn kinds(ui: &mut Ui, view: &mut PlotView, plot: &PlotData, signal: &str, unit: Unit) {
    for kind in Kind::ALL {
        // A comparison of two signals is chosen under Compare.
        if kind.is_pair() || !kind.applies_to(&plot.analysis, unit) {
            continue;
        }
        let mut on = view
            .measured
            .iter()
            .any(|m| m.signal == signal && m.kinds.contains(&kind));
        if ui.checkbox(&mut on, kind.label()).changed() {
            view.choose_measurement(signal, kind, on);
        }
    }
}

/// The measurement blocks, each with its signal and window and a button to copy it.
pub(super) fn show(ui: &mut Ui, blocks: &[Measurements]) {
    if blocks.is_empty() {
        return;
    }
    ui.strong("Measurements");
    for (i, block) in blocks.iter().enumerate() {
        ui.monospace(&block.heading);
        egui::Grid::new(("measure_grid", i))
            .min_row_height(ui.text_style_height(&TextStyle::Monospace))
            .num_columns(2)
            .striped(true)
            .show(ui, |ui| {
                for (name, value) in &block.rows {
                    ui.monospace(name);
                    ui.monospace(value);
                    ui.end_row();
                }
            });
        match block.skipped {
            0 => {}
            1 => {
                ui.label("1 sample left out");
            }
            n => {
                ui.label(format!("{n} samples left out"));
            }
        }
        if ui.button("Copy").clicked() {
            ui.ctx().copy_text(block.text());
        }
    }
}
