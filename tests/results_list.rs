//! The list of results in the Results tab and the plot pane without a results selector
//! (spec 030). The simulator is scripted.

mod common;

use common::{Fixture, fixture_with_settings, simulate, transient, window_rect};
use eframe::egui::{
    Key, Modifiers,
    accesskit::{Role, Toggled},
};
use egui_kittest::kittest::Queryable;
use rigelspice::settings::Settings;
use rigelspice::ui::bottom_panel::{BottomTab, MIN_HEIGHT};
use rigelspice_core::sim::{
    AnalysisKind, PlotData, Quantity, ResultSet, RunStatus, Vector, VectorData,
};

fn op_plot() -> PlotData {
    PlotData {
        name: "Operating Point".into(),
        analysis: AnalysisKind::Op,
        scale: Vector {
            name: "v(vin)".into(),
            quantity: Quantity::Voltage,
            data: VectorData::Real(vec![0.25]),
        },
        vectors: vec![Vector {
            name: "i(r1)".into(),
            quantity: Quantity::Current,
            data: VectorData::Real(vec![-250e-6]),
        }],
    }
}

/// A transient and an operating point, as the run of `.tran` and `.op` gives them.
fn tran_and_op() -> ResultSet {
    let mut results = transient(&[("v(vin)", Quantity::Voltage)]);
    results.plots.push(op_plot());
    results
}

/// `n` transients with names of their own.
fn many(n: usize) -> ResultSet {
    let mut results = transient(&[("v(vin)", Quantity::Voltage)]);
    let first = results.plots[0].clone();
    results.plots = (0..n)
        .map(|i| PlotData {
            name: format!("Transient {i}"),
            ..first.clone()
        })
        .collect();
    results
}

fn fixture(bottom_height: f32) -> Fixture {
    fixture_with_settings(Settings {
        bottom_height,
        ..Settings::default()
    })
}

fn run(f: &mut Fixture, results: ResultSet) {
    simulate(f, results);
    f.frames(3);
}

/// Shows the Results tab, where the list is.
fn open_results_tab(f: &mut Fixture) {
    f.app_mut().bottom.tab = BottomTab::Results;
    f.frames(3);
}

/// The entry of the list with this name: the highest widget so labeled, since the tab strip is
/// the lowest.
fn entry<'a>(f: &'a Fixture, name: &'a str) -> egui_kittest::Node<'a> {
    f.harness
        .query_all_by_label(name)
        .min_by(|a, b| a.rect().top().total_cmp(&b.rect().top()))
        .unwrap_or_else(|| panic!("no entry {name}"))
}

/// The names of the entries of the list that are marked as the one shown.
fn marked(f: &Fixture) -> Vec<String> {
    use egui_kittest::kittest::NodeT;
    ["Transient Analysis", "Operating Point"]
        .into_iter()
        .filter(|name| {
            f.harness
                .query_all_by_label(name)
                .any(|n| n.accesskit_node().toggled() == Some(Toggled::True))
        })
        .map(str::to_owned)
        .collect()
}

fn click_entry(f: &mut Fixture, name: &str) {
    entry(f, name).click();
    f.frames(3);
}

fn selectors(f: &Fixture) -> usize {
    f.harness.query_all_by_role(Role::ComboBox).count()
}

fn canvas_top(f: &Fixture) -> f32 {
    f.app().canvas.canvas_rect.expect("canvas drawn").top()
}

// ---- User Story 1: the list ----

#[test]
fn the_list_has_each_result_and_a_click_shows_it() {
    let mut f = fixture(300.0);
    run(&mut f, tran_and_op());
    open_results_tab(&mut f);
    assert_eq!(f.app().plot.plot_index, 0);
    assert_eq!(marked(&f), ["Transient Analysis"]);
    click_entry(&mut f, "Operating Point");
    assert_eq!(f.app().plot.plot_index, 1);
    click_entry(&mut f, "Transient Analysis");
    assert_eq!(f.app().plot.plot_index, 0);
}

#[test]
fn a_click_on_the_operating_point_keeps_the_tab_and_on_a_plot_shows_the_pane() {
    let mut f = fixture(300.0);
    run(&mut f, tran_and_op());
    open_results_tab(&mut f);
    click_entry(&mut f, "Operating Point");
    assert_eq!(f.app().bottom.tab, BottomTab::Results);
    f.app_mut().settings.plot_visible = false;
    click_entry(&mut f, "Transient Analysis");
    assert!(f.app().settings.plot_visible, "a hidden pane comes back");
}

#[test]
fn a_single_result_is_listed() {
    let mut f = fixture(300.0);
    run(&mut f, transient(&[("v(vin)", Quantity::Voltage)]));
    open_results_tab(&mut f);
    assert!(f.harness.query_by_label("Transient Analysis").is_some());
}

#[test]
fn without_results_the_tab_says_so_and_the_buttons_stay() {
    let mut f = fixture(300.0);
    open_results_tab(&mut f);
    assert!(
        f.harness
            .query_by_label("Run a simulation to see its results here.")
            .is_some()
    );
    f.app_mut().bottom.tab = BottomTab::Simulation;
    f.frames(3);
    assert!(
        f.harness
            .query_by_role_and_label(Role::Button, "Simulate")
            .is_some()
    );
}

#[test]
fn the_simulation_tab_has_no_list_and_the_results_tab_is_beside_it() {
    let mut f = fixture(300.0);
    run(&mut f, tran_and_op());
    f.app_mut().bottom.tab = BottomTab::Simulation;
    f.frames(3);
    assert!(f.harness.query_by_label("Transient Analysis").is_none());
    let x = |label: &str| {
        f.harness
            .query_all_by_label(label)
            .map(|n| n.rect().left())
            .fold(f32::MAX, f32::min)
    };
    assert!(x("Simulation") < x("Results"));
    assert!(x("Results") < x("Compiler"));
}

#[test]
fn a_new_run_keeps_the_choice_when_it_still_exists_and_else_falls_back() {
    let mut f = fixture(300.0);
    run(&mut f, tran_and_op());
    open_results_tab(&mut f);
    click_entry(&mut f, "Operating Point");
    run(&mut f, tran_and_op());
    assert_eq!(f.app().plot.plot_index, 1, "kept");
    run(&mut f, transient(&[("v(vin)", Quantity::Voltage)]));
    assert_eq!(f.app().plot.plot_index, 0, "the first one");
}

#[test]
fn a_retracted_panel_is_not_opened_by_a_run_and_keeps_the_choice() {
    let mut f = fixture(300.0);
    run(&mut f, tran_and_op());
    f.app_mut().plot.select_plot(1);
    // The run opens the panel when it starts; the designer retracts it while it runs.
    f.sim
        .script(vec![RunStatus::Running, common::success(tran_and_op())]);
    f.key(Key::F5, Modifiers::NONE);
    if f.harness.query_by_label("Run anyway").is_some() {
        f.harness.get_by_label("Run anyway").click();
    }
    f.frames(1);
    f.app_mut().settings.bottom_open = false;
    f.frames(6);
    assert!(!f.app().settings.bottom_open);
    assert_eq!(f.app().plot.plot_index, 1);
}

// ---- User Story 2: the pane keeps the oscilloscope ----

#[test]
fn the_plot_pane_has_no_results_selector() {
    let mut f = fixture(300.0);
    run(&mut f, tran_and_op());
    f.app_mut().settings.plot_visible = true;
    f.app_mut().plot.select_plot(0);
    f.frames(3);
    assert_eq!(selectors(&f), 0);
    assert!(f.harness.query_by_label("Math…").is_some());
}

#[test]
fn the_pane_is_gone_while_an_operating_point_is_shown_and_comes_back_at_its_size() {
    let mut f = fixture(300.0);
    run(&mut f, tran_and_op());
    f.app_mut().settings.plot_visible = true;
    f.app_mut().plot.select_plot(0);
    f.frames(4);
    let with_pane = canvas_top(&f);
    let size = f.app().settings.plot_size;
    f.app_mut().plot.select_plot(1);
    f.frames(4);
    assert!(
        canvas_top(&f) + 100.0 < with_pane,
        "{} against {with_pane}",
        canvas_top(&f)
    );
    f.app_mut().plot.select_plot(0);
    f.frames(4);
    assert!(
        (canvas_top(&f) - with_pane).abs() < 2.0,
        "the size comes back"
    );
    assert_eq!(f.app().settings.plot_size, size, "and was never changed");
}

// ---- User Story 3: one place ----

#[test]
fn the_list_of_ten_results_is_in_view_in_the_lowest_panel() {
    let mut f = fixture(MIN_HEIGHT);
    run(&mut f, many(10));
    open_results_tab(&mut f);
    let window = window_rect(&f);
    let first = f.harness.get_by_label("Transient 0");
    assert!(window.contains_rect(first.rect()), "{:?}", first.rect());
}

#[test]
fn a_run_with_an_operating_point_opens_the_results_tab_with_its_table() {
    let mut f = fixture(300.0);
    run(&mut f, tran_and_op());
    assert_eq!(f.app().bottom.tab, BottomTab::Results);
    // The list and the table are both on screen.
    assert!(f.harness.query_all_by_label("Transient Analysis").count() > 0);
    assert!(f.harness.query_all_by_label_contains("v(").count() > 0);
    // Choosing the plot keeps the table.
    click_entry(&mut f, "Transient Analysis");
    assert!(f.harness.query_all_by_label_contains("v(").count() > 0);
}

#[test]
fn the_table_is_at_the_right_of_the_list_and_both_stay_in_a_narrow_panel() {
    let mut f = fixture(300.0);
    run(&mut f, tran_and_op());
    let list = f.harness.get_by_label("Transient Analysis").rect();
    let row = f
        .harness
        .query_all_by_label_contains("v(")
        .next()
        .expect("a table row")
        .rect();
    assert!(list.right() <= row.left(), "{list:?} then {row:?}");
    // The arrow that retracts the panel is still in view.
    assert!(f.harness.query_by_label("Retract panel").is_some());
}
