//! The operating-point table in the bottom panel and the retracted plot pane (spec 029). The
//! simulator is scripted.

mod common;

use common::{Fixture, fixture_with_settings, simulate, transient};
use eframe::egui::{Key, Modifiers};
use egui_kittest::kittest::{NodeT, Queryable};
use rigelspice::settings::DockSide;
use rigelspice::settings::Settings;
use rigelspice::ui::bottom_panel::BottomTab;
use rigelspice::ui::op_table::model::Column;
use rigelspice_core::geometry::{GridPoint, Orientation};
use rigelspice_core::schematic::edit::{add_label, add_text_block, add_wire, place_component};
use rigelspice_core::schematic::{ComponentId, ComponentKind, NodeName, TextOrigin};
use rigelspice_core::sim::{
    AnalysisKind, PlotData, Quantity, ResultSet, RunStatus, Vector, VectorData,
};

/// A resistor whose left pin is labeled `Vin`, with a wire, and an analysis in a text block.
fn drawing(f: &mut Fixture) -> ComponentId {
    let r = f.app_mut().doc.apply(|s| {
        let r = place_component(
            s,
            ComponentKind::Resistor,
            GridPoint::new(0, 0),
            Orientation::default(),
        );
        add_label(s, GridPoint::new(-2, 0), NodeName::new("Vin").unwrap());
        add_wire(s, &[GridPoint::new(-2, 0), GridPoint::new(-10, 0)]).unwrap();
        add_wire(s, &[GridPoint::new(2, 0), GridPoint::new(10, 0)]).unwrap();
        add_text_block(s, GridPoint::new(0, 12), ".op", TextOrigin::User);
        r
    });
    f.frames(3);
    r
}

/// The application with the bottom panel open and tall enough for the rows of these tests.
fn fixture_with_bottom_panel() -> Fixture {
    fixture_with_settings(Settings {
        bottom_height: 300.0,
        ..Settings::default()
    })
}

fn vector(name: &str, quantity: Quantity, value: f64) -> Vector {
    Vector {
        name: name.into(),
        quantity,
        data: VectorData::Real(vec![value]),
    }
}

/// An operating point of `v(vin)` = 250 mV, `i(r1)` = -250 µA and a node with no label.
fn op_plot() -> PlotData {
    PlotData {
        name: "Operating Point".into(),
        analysis: AnalysisKind::Op,
        scale: vector("v(vin)", Quantity::Voltage, 0.25),
        vectors: vec![
            vector("i(r1)", Quantity::Current, -250e-6),
            vector("v(n001)", Quantity::Voltage, 0.1),
        ],
    }
}

fn op_only() -> ResultSet {
    ResultSet {
        plots: vec![op_plot()],
    }
}

/// A transient and an operating point, as the run of `.tran` and `.op` gives them.
fn tran_and_op() -> ResultSet {
    let mut results = transient(&[("v(vin)", Quantity::Voltage), ("i(r1)", Quantity::Current)]);
    results.plots.push(op_plot());
    results
}

fn run(f: &mut Fixture, results: ResultSet) {
    simulate(f, results);
    f.frames(3);
}

fn ready() -> Fixture {
    let mut f = fixture_with_bottom_panel();
    drawing(&mut f);
    run(&mut f, op_only());
    f
}

/// A row of the table, by the text that it reads.
fn row<'a>(f: &'a Fixture, text: &'a str) -> egui_kittest::Node<'a> {
    f.harness.get_by_label(text)
}

fn has(f: &Fixture, text: &str) -> bool {
    f.harness.query_by_label(text).is_some()
}

/// The tab of the strip: the lowest widget with that label .
fn tab<'a>(f: &'a Fixture, label: &'a str) -> egui_kittest::Node<'a> {
    f.harness
        .query_all_by_label(label)
        .max_by(|a, b| a.rect().top().total_cmp(&b.rect().top()))
        .unwrap_or_else(|| panic!("no tab {label}"))
}

fn tab_enabled(f: &Fixture, label: &str) -> bool {
    !tab(f, label).accesskit_node().is_disabled()
}

fn has_tab(f: &Fixture, label: &str) -> bool {
    f.harness.query_all_by_label(label).count() > 0
}

fn click_tab(f: &mut Fixture, label: &str) {
    tab(f, label).click();
    f.frames(3);
}

fn canvas_top(f: &Fixture) -> f32 {
    f.app().canvas.canvas_rect.expect("canvas drawn").top()
}

/// How many drop-down lists the window shows: the plot pane has no results selector.
fn selectors(f: &Fixture) -> usize {
    f.harness
        .query_all_by_role(eframe::egui::accesskit::Role::ComboBox)
        .count()
}

fn net_glows(f: &Fixture) -> usize {
    f.app().canvas.meters.net_glows.len()
}

fn part_glows(f: &Fixture) -> Vec<ComponentId> {
    f.app()
        .canvas
        .meters
        .glows
        .iter()
        .map(|g| g.meter)
        .collect()
}

fn status(f: &Fixture) -> String {
    f.app().status_message.clone().unwrap_or_default()
}

// ---- User Story 1: the tab ----

#[test]
fn an_operating_point_shows_in_the_results_tab_and_there_are_three_tabs() {
    let f = ready();
    assert_eq!(f.app().bottom.tab, BottomTab::Results);
    for label in ["Simulation", "Results", "Compiler"] {
        assert!(tab_enabled(&f, label), "{label} is enabled");
    }
    let x = |label: &str| tab(&f, label).rect().left();
    assert!(x("Simulation") < x("Results"));
    assert!(x("Results") < x("Compiler"));
    // The strip has no Operating Point tab: the only label of that name is the list entry.
    assert_eq!(
        f.harness.query_all_by_label("Operating Point").count(),
        1,
        "the list entry, and no tab"
    );
    assert!(has(&f, "v(vin) 250.0 mV"), "the first vector is a row");
    assert!(has(&f, "i(r1) -250.0 µA"));
    assert!(
        !has(&f, "v(n001) 100.0 mV"),
        "a node with no label is not a row"
    );
}

#[test]
fn the_table_has_no_title_of_its_own() {
    let f = ready();
    // Only the list entry has that name: no title line repeats it above the rows.
    let named = f.harness.query_all_by_label("Operating Point").count();
    assert_eq!(named, 1, "the list entry, and no title line");
    assert!(!has_tab(&f, "Operating point"));
}

#[test]
fn without_an_operating_point_the_side_says_so_and_shows_no_rows() {
    let mut f = ready();
    run(&mut f, transient(&[("v(vin)", Quantity::Voltage)]));
    f.app_mut().bottom.tab = BottomTab::Results;
    f.frames(3);
    assert!(has(
        &f,
        "This run has no operating point. Add .op to see one."
    ));
    assert!(!has(&f, "v(vin) 250.0 mV"), "no value of the earlier run");
}

#[test]
fn a_retracted_panel_stays_retracted_and_the_status_says_so() {
    let mut f = fixture_with_bottom_panel();
    drawing(&mut f);
    // The run opens the panel when it starts; the designer retracts it while it runs.
    f.sim
        .script(vec![RunStatus::Running, common::success(op_only())]);
    f.key(Key::F5, Modifiers::NONE);
    if f.harness.query_by_label("Run anyway").is_some() {
        f.harness.get_by_label("Run anyway").click();
    }
    f.frames(1);
    f.app_mut().settings.bottom_open = false;
    f.frames(6);
    assert!(f.app().last_success.is_some(), "the run finished");
    assert!(!f.app().settings.bottom_open);
    assert_eq!(status(&f), "Operating point ready");
}

// ---- User Story 2: no pane while an operating point is shown (spec 030 replaces the
// selector-only pane of spec 029) ----

#[test]
fn the_pane_is_gone_while_an_operating_point_is_shown() {
    let mut f = fixture_with_bottom_panel();
    drawing(&mut f);
    run(&mut f, tran_and_op());
    f.app_mut().settings.plot_visible = true;
    f.app_mut().plot.select_plot(0);
    f.frames(3);
    let tall = canvas_top(&f);
    let size = f.app().settings.plot_size;
    f.app_mut().plot.select_plot(1);
    f.frames(3);
    let short = canvas_top(&f);
    assert!(short + 100.0 < tall, "{short} against {tall}");
    f.app_mut().plot.select_plot(0);
    f.frames(3);
    assert!((canvas_top(&f) - tall).abs() < 2.0, "the size comes back");
    assert_eq!(f.app().settings.plot_size, size, "and was never changed");
}

#[test]
fn an_operating_point_alone_leaves_no_pane_and_no_selector() {
    let f = ready();
    assert!(canvas_top(&f) < 130.0, "{}", canvas_top(&f));
    assert_eq!(selectors(&f), 0, "the selector is in the Simulation tab");
}

#[test]
fn on_a_side_dock_the_pane_is_gone_too() {
    let mut f = fixture_with_bottom_panel();
    drawing(&mut f);
    f.app_mut().settings.dock_side = DockSide::Left;
    f.app_mut().settings.plot_visible = true;
    run(&mut f, tran_and_op());
    f.app_mut().plot.select_plot(0);
    f.frames(3);
    let wide = f.app().canvas.canvas_rect.unwrap().left();
    f.app_mut().plot.select_plot(1);
    f.frames(3);
    let narrow = f.app().canvas.canvas_rect.unwrap().left();
    assert!(narrow + 100.0 < wide, "{narrow} against {wide}");
}

// ---- User Story 3: sections, columns, digits ----

#[test]
fn sections_have_titles_with_counts_and_collapse() {
    let mut f = ready();
    assert!(has(&f, "Node voltages (1)"));
    assert!(has(&f, "Branch currents (1)"));
    row(&f, "Node voltages (1)").click();
    f.frames(3);
    assert!(!has(&f, "v(vin) 250.0 mV"), "collapsed");
    assert!(has(&f, "Node voltages (1)"), "the title stays");
    row(&f, "Node voltages (1)").click();
    f.frames(3);
    assert!(has(&f, "v(vin) 250.0 mV"), "open again");
}

#[test]
fn the_digits_change_every_value() {
    let mut f = ready();
    f.app_mut().op_table.digits = 6;
    f.frames(3);
    assert!(has(&f, "v(vin) 250.000 mV"));
    assert!(has(&f, "i(r1) -250.000 µA"));
}

// ---- User Story 4: a click on a row ----

#[test]
fn a_click_on_a_row_shows_the_exact_value_and_makes_the_net_glow() {
    let mut f = ready();
    assert!(has(&f, "Click a row to read its exact value"));
    row(&f, "v(vin) 250.0 mV").click();
    f.frames(3);
    assert!(has(&f, "v(vin) = 250 mV"));
    assert_eq!(net_glows(&f), 1);
    assert!(!f.app().canvas.meters.net_glows[0].wires.is_empty());
    // A signal of the trace list is not added: an operating point has no traces.
    assert!(!f.app().plot.selected.contains("v(vin)"));
}

#[test]
fn a_click_on_a_current_makes_the_part_glow() {
    let mut f = ready();
    let r = f.app().doc.schematic.components[0].id;
    row(&f, "i(r1) -250.0 µA").click();
    f.frames(3);
    assert_eq!(part_glows(&f), [r]);
    assert!(has(&f, "i(r1) = -250 µA"));
}

#[test]
fn another_row_moves_the_glow_and_escape_releases_it() {
    let mut f = ready();
    row(&f, "v(vin) 250.0 mV").click();
    f.frames(3);
    row(&f, "i(r1) -250.0 µA").click();
    f.frames(3);
    assert_eq!(net_glows(&f), 0);
    assert_eq!(part_glows(&f).len(), 1);
    f.key(Key::Escape, Modifiers::NONE);
    f.frames(3);
    assert_eq!(part_glows(&f).len(), 0);
    assert!(f.app().op_table.selected.is_none());
    assert!(has(&f, "Click a row to read its exact value"));
}

#[test]
fn leaving_the_tab_hides_the_glow_and_coming_back_shows_it() {
    let mut f = ready();
    row(&f, "v(vin) 250.0 mV").click();
    f.frames(3);
    click_tab(&mut f, "Simulation");
    assert_eq!(net_glows(&f), 0);
    assert!(f.app().op_table.selected.is_some(), "the selection stays");
    click_tab(&mut f, "Results");
    assert_eq!(net_glows(&f), 1);
}

#[test]
fn a_row_with_no_place_on_the_drawing_says_so() {
    let mut f = fixture_with_bottom_panel();
    drawing(&mut f);
    let mut results = op_only();
    results.plots[0]
        .vectors
        .push(vector("i(v9)", Quantity::Current, 1e-3));
    run(&mut f, results);
    row(&f, "i(v9) 1.000 mA").click();
    f.frames(3);
    assert!(has(&f, "i(v9) = 1 mA"));
    assert_eq!(status(&f), "Nothing to show on the drawing for i(v9)");
    assert_eq!(part_glows(&f).len(), 0);
}

#[test]
fn a_drawing_that_changed_shows_the_readout_but_no_glow() {
    let mut f = ready();
    f.app_mut().doc.apply(|s| {
        place_component(
            s,
            ComponentKind::Resistor,
            GridPoint::new(0, 20),
            Orientation::default(),
        );
    });
    f.frames(3);
    row(&f, "v(vin) 250.0 mV").click();
    f.frames(3);
    assert!(has(&f, "v(vin) = 250 mV"));
    assert_eq!(status(&f), "The drawing changed since this run");
    assert_eq!(net_glows(&f), 0);
}

#[test]
fn a_new_run_keeps_a_row_that_remains_and_releases_one_that_is_gone() {
    let mut f = ready();
    row(&f, "v(vin) 250.0 mV").click();
    f.frames(3);
    let mut again = op_only();
    again.plots[0].scale = vector("v(vin)", Quantity::Voltage, 0.5);
    run(&mut f, again);
    assert!(has(&f, "v(vin) = 500 mV"), "the new value");
    let mut without = op_only();
    without.plots[0].scale = vector("v(other)", Quantity::Voltage, 0.5);
    run(&mut f, without);
    assert!(f.app().op_table.selected.is_none());
}

#[test]
fn the_exact_value_has_more_digits_than_the_grid() {
    let mut f = fixture_with_bottom_panel();
    drawing(&mut f);
    let mut results = op_only();
    results.plots[0].scale = vector("v(vin)", Quantity::Voltage, 0.123456789);
    run(&mut f, results);
    row(&f, "v(vin) 123.5 mV").click();
    f.frames(3);
    assert!(has(&f, "v(vin) = 123.456789 mV"));
}

// ---- User Story 5: filter and order ----

#[test]
fn the_filter_hides_rows_and_sections_and_clearing_brings_them_back() {
    let mut f = ready();
    f.app_mut().op_table.filter = "vin".into();
    f.frames(3);
    assert!(has(&f, "v(vin) 250.0 mV"));
    assert!(!has(&f, "i(r1) -250.0 µA"));
    assert!(!has(&f, "Branch currents (1)"));
    f.app_mut().op_table.filter = "zzz".into();
    f.frames(3);
    assert!(has(&f, "No row matches"));
    f.harness.get_by_label("Clear filter").click();
    f.frames(3);
    assert!(has(&f, "i(r1) -250.0 µA"));
}

#[test]
fn clicks_on_a_head_cycle_the_order() {
    let mut f = ready();
    f.harness.get_by_label("Value").click();
    f.frames(2);
    assert_eq!(f.app().op_table.order.map(|(c, _)| c), Some(Column::Value));
    f.harness.get_by_label("Value").click();
    f.frames(2);
    assert!(matches!(
        f.app().op_table.order,
        Some((
            Column::Value,
            rigelspice::ui::op_table::model::Direction::Descending
        ))
    ));
    f.harness.get_by_label("Value").click();
    f.frames(2);
    assert_eq!(f.app().op_table.order, None);
}

#[test]
fn filter_order_and_collapsed_sections_survive_a_new_run() {
    let mut f = ready();
    f.app_mut().op_table.filter = "vin".into();
    f.app_mut().op_table.order = Some((
        Column::Name,
        rigelspice::ui::op_table::model::Direction::Descending,
    ));
    row(&f, "Node voltages (1)").click();
    f.frames(2);
    run(&mut f, op_only());
    assert_eq!(f.app().op_table.filter, "vin");
    assert!(f.app().op_table.order.is_some());
    assert_eq!(f.app().op_table.collapsed.len(), 1);
}

// ---- User Story 6: the reference ----

#[test]
fn a_reference_adds_columns_and_marks_what_changed() {
    let mut f = ready();
    f.harness.get_by_label("Set as reference").click();
    f.frames(3);
    assert!(has(&f, "Clear reference"));
    assert!(has(&f, "Difference"));
    assert!(has(&f, "v(vin) 250.0 mV"), "nothing differs yet");
    let mut changed = op_only();
    changed.plots[0].scale = vector("v(vin)", Quantity::Voltage, 0.5);
    changed.plots[0]
        .vectors
        .push(vector("i(new)", Quantity::Current, 1e-3));
    changed.plots[0].vectors.remove(0);
    run(&mut f, changed);
    assert!(has(&f, "v(vin) 500.0 mV, changed by +250.0 mV (+100.0%)"));
    assert!(has(&f, "i(new) 1.000 mA, new"));
    assert!(has(&f, "i(r1) -250.0 µA, missing"));
    assert!(!has(&f, "circuit differs"), "the drawing is the same");
}

#[test]
fn a_reference_of_another_circuit_says_so_and_opening_a_file_drops_it() {
    let mut f = ready();
    f.harness.get_by_label("Set as reference").click();
    f.frames(3);
    f.app_mut().doc.apply(|s| {
        place_component(
            s,
            ComponentKind::Resistor,
            GridPoint::new(0, 20),
            Orientation::default(),
        );
    });
    run(&mut f, op_only());
    assert!(has(&f, "circuit differs"));
    f.app_mut().op_table.forget_circuit();
    f.frames(2);
    assert!(f.app().op_table.reference.is_none());
}

#[test]
fn clearing_the_reference_removes_its_columns() {
    let mut f = ready();
    f.harness.get_by_label("Set as reference").click();
    f.frames(3);
    f.harness.get_by_label("Clear reference").click();
    f.frames(3);
    assert!(f.app().op_table.reference.is_none());
    assert!(has(&f, "Set as reference"));
}
