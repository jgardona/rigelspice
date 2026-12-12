//! US4: plot pane, docking and cursors.

mod common;

use std::collections::HashMap;

use common::{drawn_texts, fixture, fixture_with_settings, simulate, toggle_signal, tran_results};
use egui_kittest::kittest::{NodeT, Queryable};
use rigelspice::settings::{DockSide, Settings};
use rigelspice_core::geometry::{GridPoint, Orientation};
use rigelspice_core::schematic::edit::{add_text_block, place_component};
use rigelspice_core::schematic::{ComponentKind, TextOrigin};
use rigelspice_core::sim::{AnalysisKind, PlotData, Quantity, ResultSet, Vector, VectorData};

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
        f.harness.query_by_label("Signals 1/3").is_some(),
        "signal list button shown"
    );
}

#[test]
fn dock_right_is_persisted() {
    let mut f = fixture();
    common::open_menu(&f, "Simulation");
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

/// The names of the displayed signals.
fn displayed(f: &common::Fixture) -> Vec<&str> {
    f.app().plot.selected.names().collect()
}

#[test]
fn selection_is_kept_across_runs() {
    let mut f = fixture();
    simulate(&mut f, tran_results());
    assert_eq!(displayed(&f), ["v(in)"]);
    toggle_signal(&mut f, "i(v1)");
    assert_eq!(displayed(&f), ["v(in)", "i(v1)"]);
    simulate(&mut f, tran_results());
    assert_eq!(displayed(&f), ["v(in)", "i(v1)"]);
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
    // The table is the Operating Point tab of the bottom panel (spec 029).
    let mut f = common::fixture_with_bottom_panel();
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
        f.harness.query_by_label("v(in) 2.000 V").is_some(),
        "first vector (scale) is listed"
    );
    assert!(f.harness.query_by_label("i(v1) -2.000 mA").is_some());
    assert!(
        f.harness.query_by_label("X1").is_none(),
        "no cursor buttons on a table"
    );
}

#[test]
fn sample_markers_are_switched_in_the_view_menu_and_stay_switched() {
    let mut f = fixture();
    simulate(&mut f, tran_results());
    assert!(f.app().plot.markers, "markers are on by default");
    f.harness.get_by_label("View").click();
    f.frames(2);
    let entry = f.harness.get_by_label("Sample markers");
    assert_eq!(
        entry.accesskit_node().toggled(),
        Some(eframe::egui::accesskit::Toggled::True),
        "shown as checked"
    );
    entry.click();
    f.frames(2);
    assert!(!f.app().plot.markers);
    simulate(&mut f, tran_results());
    assert!(!f.app().plot.markers, "kept across runs");
}

#[test]
fn the_plot_stops_redrawing_once_its_view_is_stable() {
    // The plot asks for another frame when its view changes; that must come to an end.
    let mut f = fixture();
    simulate(&mut f, tran_results());
    f.harness.try_run().expect("settles after a run");
    f.harness.get_by_label("X1").click();
    f.harness.try_run().expect("settles after placing a cursor");
    f.app_mut().plot.zoom_x(1e-3, 2e-3);
    f.harness.step();
    f.harness.try_run().expect("settles after zooming");
}

/// A DC sweep result as ngspice returns it, with `plots` sweeps.
fn dc_results(plots: usize) -> ResultSet {
    let vector = |name: &str, data: Vec<f64>| Vector {
        name: name.into(),
        quantity: Quantity::Voltage,
        data: VectorData::Real(data),
    };
    let plot = PlotData {
        name: "DC transfer characteristic".into(),
        analysis: AnalysisKind::DcSweep,
        scale: vector("v(v-sweep)", vec![5.0, 2.5, 0.0]),
        vectors: vec![vector("v(a)", vec![5.0, 2.5, 0.0])],
    };
    ResultSet {
        plots: vec![plot; plots],
    }
}

#[test]
fn the_sweep_axis_names_the_source_of_the_dc_line() {
    let mut f = fixture();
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
            ".dc v1 5 0 -0.05",
            TextOrigin::User,
        );
    });
    let drawn = |f: &common::Fixture, label: &str| drawn_texts(f).iter().any(|(t, _)| t == label);
    simulate(&mut f, dc_results(1));
    assert!(drawn(&f, "V1 sweep (V)"), "{:?}", drawn_texts(&f));
    assert!(!drawn(&f, "v(v-sweep) (V)"));
    // With results that do not match the lines, such as those of a control section, no source is
    // claimed.
    simulate(&mut f, dc_results(2));
    assert!(drawn(&f, "Voltage sweep (V)"));
}
