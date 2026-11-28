//! US4: plot pane, docking and cursors.

mod common;

use std::collections::HashMap;
use std::sync::Arc;

use common::{fixture, fixture_with_settings};
use eframe::egui::{Key, Modifiers};
use egui_kittest::kittest::Queryable;
use rigelspice::settings::{DockSide, Settings};
use rigelspice_core::geometry::{GridPoint, Orientation};
use rigelspice_core::schematic::edit::{add_text_block, place_component};
use rigelspice_core::schematic::{ComponentKind, TextOrigin};
use rigelspice_core::sim::rawfile::read_raw;
use rigelspice_core::sim::{
    AnalysisKind, PlotData, Quantity, ResultSet, RunOutput, RunStatus, Vector, VectorData,
};

fn tran_results() -> ResultSet {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/crates/rigelspice-core/tests/data/raw/tran_binary.raw"
    );
    read_raw(&std::fs::read(path).unwrap()).unwrap()
}

fn success(results: ResultSet) -> RunStatus {
    RunStatus::Succeeded(Arc::new(RunOutput {
        results: Some(results),
        ..RunOutput::default()
    }))
}

/// Runs a simulation (warnings accepted) that returns `results`.
fn simulate(f: &mut common::Fixture, results: ResultSet) {
    if f.app().doc.schematic.components.is_empty() {
        f.app_mut().doc.apply(|s| {
            place_component(
                s,
                ComponentKind::Resistor,
                GridPoint::new(0, 0),
                Orientation::default(),
            );
            add_text_block(
                s,
                GridPoint::new(0, 8),
                ".tran 10u 5m uic",
                TextOrigin::User,
            );
        });
    }
    f.sim.script(vec![success(results)]);
    f.key(Key::F5, Modifiers::NONE);
    if f.harness.query_by_label("Run anyway").is_some() {
        f.harness.get_by_label("Run anyway").click();
    }
    f.frames(4);
}

#[derive(Default)]
struct MemoryStorage(HashMap<String, String>);

impl eframe::Storage for MemoryStorage {
    fn get_string(&self, key: &str) -> Option<String> {
        self.0.get(key).cloned()
    }
    fn set_string(&mut self, key: &str, value: String) {
        self.0.insert(key.to_owned(), value);
    }
    fn remove_string(&mut self, key: &str) {
        self.0.remove(key);
    }
    fn flush(&mut self) {}
}

#[test]
fn empty_state_before_any_run() {
    let mut f = fixture_with_settings(Settings {
        plot_visible: true,
        ..Settings::default()
    });
    f.frames(2);
    assert!(
        f.harness
            .query_by_label("Run a simulation to see results.")
            .is_some()
    );
}

#[test]
fn first_success_shows_the_pane_at_the_top() {
    let mut f = fixture();
    assert!(!f.app().settings.plot_visible);
    simulate(&mut f, tran_results());
    assert!(f.app().settings.plot_visible);
    assert_eq!(f.app().settings.dock_side, DockSide::Top);
    assert!(
        f.harness.query_by_label("v(out)").is_some(),
        "signal checklist shown"
    );
}

#[test]
fn dock_right_is_persisted() {
    let mut f = fixture();
    f.harness.get_by_label("Simulation").click();
    f.frames(2);
    f.harness.get_by_label("Plot Pane").click();
    f.frames(2);
    f.harness.get_by_label("Dock Right").click();
    f.frames(2);
    assert_eq!(f.app().settings.dock_side, DockSide::Right);
    assert!(f.app().settings.plot_visible);
    let mut storage = MemoryStorage::default();
    eframe::App::save(f.app_mut(), &mut storage);
    let restored = Settings::load(Some(&storage));
    assert_eq!(
        restored.dock_side,
        DockSide::Right,
        "restored after restart"
    );
}

#[test]
fn selection_is_kept_across_runs() {
    let mut f = fixture();
    simulate(&mut f, tran_results());
    assert_eq!(f.app().plot.selected, ["v(in)"]);
    f.harness.get_by_label("i(v1)").click();
    f.frames(2);
    assert_eq!(f.app().plot.selected, ["v(in)", "i(v1)"]);
    simulate(&mut f, tran_results());
    assert_eq!(f.app().plot.selected, ["v(in)", "i(v1)"]);
}

#[test]
fn x_cursors_show_delta_readouts() {
    let mut f = fixture();
    simulate(&mut f, tran_results());
    f.harness.get_by_label("X1").click();
    f.frames(2);
    f.harness.get_by_label("X2").click();
    f.frames(2);
    assert!(f.app().plot.x_cursors.iter().all(Option::is_some));
    assert!(f.harness.query_by_label("ΔX").is_some());
    assert!(f.harness.query_by_label("1/ΔX").is_some());
}

#[test]
fn operating_point_is_a_table() {
    let mut f = fixture();
    let op = ResultSet {
        plots: vec![PlotData {
            name: "Operating Point".into(),
            analysis: AnalysisKind::Op,
            scale: Vector {
                name: "v(in)".into(),
                quantity: Quantity::Voltage,
                data: VectorData::Real(vec![2.0]),
            },
            vectors: vec![Vector {
                name: "i(v1)".into(),
                quantity: Quantity::Current,
                data: VectorData::Real(vec![-0.002]),
            }],
        }],
    };
    // A transient run first, so the plot has drawn and cursor buttons existed.
    simulate(&mut f, tran_results());
    assert!(f.harness.query_by_label("X1").is_some());
    simulate(&mut f, op);
    assert!(
        f.harness.query_by_label("2 V").is_some(),
        "first vector (scale) is listed"
    );
    assert!(f.harness.query_by_label("-2 mA").is_some());
    assert!(
        f.harness.query_by_label("X1").is_none(),
        "no cursor buttons on a table"
    );
}
