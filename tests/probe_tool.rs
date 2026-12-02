//! The Probe tool, scenario by scenario (spec 015).
//!
//! Every test draws a resistor whose left node is labeled `Vin` and whose right node is
//! unlabeled, so that its generated name is `n001`; the results are scripted, as in the tests
//! of the signal list.

mod common;

use common::{Fixture, draw_labeled, drawn_texts, fixture, open_signals, simulate, transient};
use eframe::egui::{Key, Modifiers};
use rigelspice::ui::canvas::{ProbeMode, Tool};
use rigelspice_core::geometry::{GridPoint, Orientation};
use rigelspice_core::schematic::edit::place_component;
use rigelspice_core::schematic::{ComponentKind, NodeName};
use rigelspice_core::sim::{Quantity, ResultSet};

fn at(x: i32, y: i32) -> GridPoint {
    GridPoint::new(x, y)
}

/// The results of the drawing: both node voltages, one of them unlabeled, and a source current.
fn results() -> ResultSet {
    transient(&[
        ("v(n001)", Quantity::Voltage),
        ("v(vin)", Quantity::Voltage),
        ("i(v1)", Quantity::Current),
    ])
}

/// The application with a simulated drawing and the Probe tool chosen.
fn probing() -> Fixture {
    let mut f = fixture();
    draw_labeled(&mut f);
    simulate(&mut f, results());
    f.key(Key::P, Modifiers::NONE);
    assert!(
        matches!(f.app().canvas.tool.0, Tool::Probe(_)),
        "P chooses the tool"
    );
    f
}

fn click(f: &mut Fixture, p: GridPoint) {
    let pos = f.grid_to_screen(p);
    f.click_at(pos);
}

fn signals(f: &Fixture) -> Vec<String> {
    f.app().probes().signals().map(str::to_owned).collect()
}

fn texts(f: &Fixture) -> Vec<String> {
    drawn_texts(f).into_iter().map(|(t, _)| t).collect()
}

// --- User Story 1: click a net to plot its voltage ---------------------------------------------

#[test]
fn a_click_on_an_unlabeled_pin_plots_its_voltage_without_a_new_run() {
    let mut f = probing();
    assert_eq!(f.sim.runs(), 1);
    // Before: the unlabeled voltage is not offered anywhere.
    assert!(!f.app().plot.selected.contains("v(n001)"));
    click(&mut f, at(2, 0));
    assert_eq!(signals(&f), ["v(n001)"]);
    assert!(
        f.app().plot.selected.contains("v(n001)"),
        "its trace is displayed"
    );
    assert_eq!(f.sim.runs(), 1, "no new simulation");
    // The shown results now hold the vector, and the run's own results are untouched.
    let shown = f.app().shown_results().expect("results");
    assert!(shown.plots[0].vector("v(n001)").is_some());
    assert_eq!(f.app().status_text(), "Simulation succeeded");
}

#[test]
fn a_probed_signal_is_listed_under_probed() {
    let mut f = probing();
    click(&mut f, at(2, 0));
    open_signals(&mut f);
    let shown = texts(&f);
    assert!(shown.iter().any(|t| t == "Probed"), "{shown:?}");
    assert!(shown.iter().any(|t| t == "v(n001)"), "{shown:?}");
}

#[test]
fn a_second_click_removes_the_probe_and_its_trace() {
    let mut f = probing();
    click(&mut f, at(2, 0));
    click(&mut f, at(2, 0));
    assert!(f.app().probes().is_empty());
    assert!(!f.app().plot.selected.contains("v(n001)"));
    assert!(
        f.app().shown_results().expect("results").plots[0]
            .vector("v(n001)")
            .is_none(),
        "the unlabeled vector is left out again"
    );
}

#[test]
fn a_labeled_pin_is_probed_too() {
    let mut f = probing();
    click(&mut f, at(-2, 0));
    assert_eq!(signals(&f), ["v(vin)"]);
}

#[test]
fn other_traces_and_the_view_are_not_touched() {
    let mut f = probing();
    let before = f
        .app()
        .plot
        .selected
        .names()
        .map(str::to_owned)
        .collect::<Vec<_>>();
    click(&mut f, at(2, 0));
    let after: Vec<String> = f.app().plot.selected.names().map(str::to_owned).collect();
    assert!(after.starts_with(&before), "{before:?} then {after:?}");
    assert_eq!(after.len(), before.len() + 1);
}

// --- User Story 2: the current of an element ---------------------------------------------------

#[test]
fn a_click_on_a_source_body_plots_its_current() {
    let mut f = fixture();
    draw_labeled(&mut f);
    f.app_mut().doc.apply(|s| {
        place_component(
            s,
            ComponentKind::DcVoltageSource,
            at(14, 0),
            Orientation::default(),
        );
    });
    simulate(&mut f, results());
    f.key(Key::P, Modifiers::NONE);
    click(&mut f, at(14, 0));
    assert_eq!(f.app().status_text(), "Simulation succeeded");
    assert_eq!(signals(&f), ["i(v1)"]);
    assert!(f.app().plot.selected.contains("i(v1)"));
    // And again: removed.
    click(&mut f, at(14, 0));
    assert!(f.app().probes().is_empty());
}

#[test]
fn a_resistor_current_that_the_run_lacks_says_how_to_save_it() {
    let mut f = probing();
    // Right of the middle: the label `Vin` covers the left half of the symbol.
    let pos = f.grid_to_screen(at(0, 0)) + eframe::egui::vec2(11.0, 0.0);
    f.click_at(pos);
    assert!(f.app().probes().is_empty());
    let message = f.app().status_text();
    assert!(
        message.starts_with("The current of R1 is not in this result."),
        "{message}"
    );
    assert!(message.contains(".save @r1[i]"), "{message}");
    // The canvas tells it too, wrapped, because the status bar has one line.
    let note = f
        .app()
        .canvas
        .probe_note
        .as_ref()
        .expect("a note on the canvas");
    assert_eq!(note.text, message);
}

// --- User Story 3: the voltage between two nets ------------------------------------------------

#[test]
fn two_clicks_in_the_differential_mode_plot_the_difference() {
    let mut f = probing();
    f.app_mut().canvas.tool.0 = Tool::Probe(ProbeMode::Differential);
    f.frames(2);
    click(&mut f, at(-2, 0));
    assert!(
        f.app().probes().is_empty(),
        "nothing yet after the first click"
    );
    assert_eq!(
        f.app().probes().pending().map(|p| p.signal.as_str()),
        Some("v(vin)")
    );
    assert!(texts(&f).iter().any(|t| t.contains("click the second net")));
    click(&mut f, at(2, 0));
    assert_eq!(signals(&f), ["v(vin) - v(n001)"]);
    assert!(f.app().probes().pending().is_none());
    assert!(
        f.app()
            .plot
            .math
            .iter()
            .any(|m| m.name == "v(vin) - v(n001)")
    );
    assert!(f.app().plot.selected.contains("v(vin) - v(n001)"));
}

#[test]
fn escape_forgets_the_first_click_and_keeps_the_tool() {
    let mut f = probing();
    f.app_mut().canvas.tool.0 = Tool::Probe(ProbeMode::Differential);
    f.frames(2);
    click(&mut f, at(-2, 0));
    f.key(Key::Escape, Modifiers::NONE);
    assert!(f.app().probes().pending().is_none());
    assert!(
        matches!(f.app().canvas.tool.0, Tool::Probe(_)),
        "the tool stays"
    );
    // A second Escape leaves the tool.
    f.key(Key::Escape, Modifiers::NONE);
    assert_eq!(f.app().canvas.tool.0, Tool::Select);
}

#[test]
fn the_same_net_twice_keeps_waiting() {
    let mut f = probing();
    f.app_mut().canvas.tool.0 = Tool::Probe(ProbeMode::Differential);
    f.frames(2);
    click(&mut f, at(-2, 0));
    click(&mut f, at(-2, 0));
    assert!(f.app().probes().pending().is_some());
    assert!(
        f.app()
            .status_text()
            .starts_with("Both clicks are on the same net.")
    );
}

#[test]
fn shift_makes_one_click_the_start_of_a_difference() {
    let mut f = probing();
    let pos = f.grid_to_screen(at(-2, 0));
    f.harness
        .event(eframe::egui::Event::ModifiersChanged(Modifiers::SHIFT));
    f.click_at(pos);
    f.harness
        .event(eframe::egui::Event::ModifiersChanged(Modifiers::NONE));
    f.frames(1);
    assert!(
        f.app().probes().pending().is_some(),
        "Shift+click starts a difference"
    );
    // The second click needs no Shift, and the tool is still in the Single mode.
    click(&mut f, at(2, 0));
    assert_eq!(signals(&f), ["v(vin) - v(n001)"]);
    assert_eq!(f.app().canvas.tool.0, Tool::Probe(ProbeMode::Single));
}

#[test]
fn leaving_the_tool_forgets_the_first_click() {
    let mut f = probing();
    f.app_mut().canvas.tool.0 = Tool::Probe(ProbeMode::Differential);
    f.frames(2);
    click(&mut f, at(-2, 0));
    f.app_mut().canvas.tool.0 = Tool::Select;
    f.frames(2);
    assert!(f.app().probes().pending().is_none());
}

// --- User Story 4: why a probe cannot be shown -------------------------------------------------

#[test]
fn a_click_before_any_run_says_to_simulate_first() {
    let mut f = fixture();
    draw_labeled(&mut f);
    f.key(Key::P, Modifiers::NONE);
    click(&mut f, at(2, 0));
    assert_eq!(f.app().status_text(), "Run a simulation first, then probe.");
    assert!(f.app().probes().is_empty());
}

#[test]
fn an_edit_that_changes_the_netlist_blocks_probing() {
    let mut f = probing();
    f.app_mut().doc.apply(|s| {
        rigelspice_core::schematic::edit::add_label(s, at(2, 0), NodeName::new("Out").unwrap());
    });
    f.frames(2);
    click(&mut f, at(2, 0));
    assert_eq!(
        f.app().status_text(),
        "The circuit changed since the simulation. Simulate again to probe it."
    );
    assert!(f.app().probes().is_empty());
}

#[test]
fn an_edit_that_leaves_the_netlist_alone_does_not() {
    let mut f = probing();
    // A node label's own text block moved elsewhere does not change what is simulated.
    f.app_mut().doc.apply(|s| {
        for t in &mut s.text_blocks {
            t.position = at(t.position.x + 3, t.position.y);
        }
    });
    f.frames(2);
    click(&mut f, at(2, 0));
    assert_eq!(signals(&f), ["v(n001)"]);
}

#[test]
fn ground_cannot_be_probed() {
    let mut f = fixture();
    draw_labeled(&mut f);
    f.app_mut().doc.apply(|s| {
        place_component(s, ComponentKind::Ground, at(2, 2), Orientation::default());
        rigelspice_core::schematic::edit::add_wire(s, &[at(2, 0), at(2, 2)]).unwrap();
    });
    simulate(&mut f, results());
    f.key(Key::P, Modifiers::NONE);
    click(&mut f, at(2, 2));
    assert_eq!(
        f.app().status_text(),
        "Ground is always 0 V. Probe another net."
    );
    assert!(f.app().probes().is_empty());
}

// --- User Story 5: markers and traces point at each other -------------------------------------

#[test]
fn a_marker_has_the_color_of_its_trace_and_is_neutral_when_the_trace_is_hidden() {
    let mut f = probing();
    click(&mut f, at(2, 0));
    let marker = f.app().canvas.probe_markers[0].clone();
    let plot = &f.app().plot;
    let drawn = |dark| plot.trace_color("v(n001)", dark);
    assert!(drawn(true) == Some(marker.color) || drawn(false) == Some(marker.color));
    assert_eq!(marker.label.text(), "v(n001)");
    // Hide the trace: the marker stays and turns neutral.
    f.app_mut().plot.selected.hide("v(n001)");
    f.frames(2);
    let neutral = f.app().canvas.probe_markers[0].color;
    assert_ne!(neutral, marker.color);
    assert!(
        neutral == rigelspice::ui::canvas::probe::neutral(true)
            || neutral == rigelspice::ui::canvas::probe::neutral(false)
    );
}

#[test]
fn hovering_a_marker_emphasizes_its_trace_and_a_list_row_marks_its_net() {
    let mut f = probing();
    click(&mut f, at(2, 0));
    f.harness.event(eframe::egui::Event::PointerMoved(
        f.grid_to_screen(at(10, 10)),
    ));
    f.frames(2);
    assert_eq!(
        f.app().plot.emphasized,
        None,
        "nothing under the pointer elsewhere"
    );
    let over = f.grid_to_screen(at(2, 0));
    f.harness.event(eframe::egui::Event::PointerMoved(over));
    f.frames(2);
    assert_eq!(f.app().plot.emphasized.as_deref(), Some("v(n001)"));
    assert!(f.app().canvas.probe_markers[0].highlighted);
    // A row of the signal list that is not probed marks nothing on the drawing.
    f.harness.event(eframe::egui::Event::PointerMoved(
        f.grid_to_screen(at(10, 10)),
    ));
    f.frames(2);
    f.app_mut().plot.list_hover = Some("v(vin)".to_owned());
    f.frames(1);
    assert!(f.app().canvas.probe_markers.iter().all(|m| !m.highlighted));
    // A probed one does.
    f.app_mut().plot.list_hover = Some("v(n001)".to_owned());
    f.frames(1);
    assert!(f.app().canvas.probe_markers[0].highlighted);
}

// --- User Story 6: probes last for the session only --------------------------------------------

#[test]
fn probes_do_not_change_the_saved_file_or_the_dirty_flag() {
    let mut f = probing();
    let dir = common::TempDir::new("probe_save");
    let (plain, probed) = (dir.path().join("plain.cir"), dir.path().join("probed.cir"));
    f.dialogs.save.lock().unwrap().push_back(plain.clone());
    assert!(f.app_mut().save_as());
    click(&mut f, at(2, 0));
    assert_eq!(signals(&f), ["v(n001)"]);
    assert!(!f.app().doc.is_dirty(), "probing is not an edit");
    f.dialogs.save.lock().unwrap().push_back(probed.clone());
    assert!(f.app_mut().save_as());
    assert_eq!(
        std::fs::read(&plain).unwrap(),
        std::fs::read(&probed).unwrap(),
        "the file holds no trace of the probes"
    );
}

#[test]
fn a_new_run_keeps_the_probes_and_follows_the_new_results() {
    let mut f = probing();
    click(&mut f, at(2, 0));
    simulate(&mut f, results());
    assert_eq!(signals(&f), ["v(n001)"]);
    assert!(f.app().plot.selected.contains("v(n001)"), "displayed again");
    assert!(
        f.app().shown_results().unwrap().plots[0]
            .vector("v(n001)")
            .is_some()
    );
}

#[test]
fn deleting_the_probed_element_removes_the_probe() {
    let mut f = probing();
    click(&mut f, at(2, 0));
    f.app_mut().doc.apply(|s| s.components.clear());
    f.frames(2);
    assert!(f.app().probes().is_empty());
    assert!(!f.app().plot.selected.contains("v(n001)"));
}

#[test]
fn opening_a_circuit_starts_without_probes() {
    let mut f = probing();
    let dir = common::TempDir::new("probe_open");
    let path = dir.path().join("c.cir");
    f.dialogs.save.lock().unwrap().push_back(path.clone());
    assert!(f.app_mut().save_as());
    click(&mut f, at(2, 0));
    assert_eq!(signals(&f), ["v(n001)"]);
    f.app_mut().open_path(&path);
    f.frames(2);
    assert!(f.app().probes().is_empty());
}

// --- Operating points ----------------------------------------------------------------------------

/// An operating point of the drawing: `v(vin)` is 10 V and the unlabeled `v(n001)` is 5 V.
fn operating_point() -> ResultSet {
    use rigelspice_core::sim::{AnalysisKind, PlotData, Vector, VectorData};
    let vector = |name: &str, volts: f64| Vector {
        name: name.into(),
        quantity: Quantity::Voltage,
        data: VectorData::Real(vec![volts]),
    };
    ResultSet {
        plots: vec![PlotData {
            name: "Operating Point".into(),
            analysis: AnalysisKind::Op,
            scale: vector("v(vin)", 10.0),
            vectors: vec![vector("v(n001)", 4.0)],
        }],
    }
}

#[test]
fn an_operating_point_table_lists_the_probes_first_differences_included() {
    let mut f = fixture();
    draw_labeled(&mut f);
    simulate(&mut f, operating_point());
    f.key(Key::P, Modifiers::NONE);
    // The unlabeled voltage is not in the table until it is probed.
    assert!(!texts(&f).iter().any(|t| t == "v(n001)"));
    click(&mut f, at(2, 0));
    assert!(texts(&f).iter().any(|t| t == "v(n001)"), "{:?}", texts(&f));
    // A difference is a math signal: its value is calculated for the table.
    f.app_mut().canvas.tool.0 = Tool::Probe(ProbeMode::Differential);
    f.frames(2);
    click(&mut f, at(-2, 0));
    click(&mut f, at(2, 0));
    let shown = texts(&f);
    assert!(shown.iter().any(|t| t == "v(vin) - v(n001)"), "{shown:?}");
    // 10 V - 4 V: the first signal of the result is the scale of its plot, and the table
    // calculates the difference from it all the same.
    assert!(shown.iter().any(|t| t == "6 V"), "{shown:?}");
    // The difference marker tells only the value, in bold.
    assert!(bold_texts(&f).iter().any(|t| t == "6 V"), "{shown:?}");
}

#[test]
fn the_first_signal_of_an_operating_point_can_be_probed_and_markers_tell_the_value() {
    let mut f = fixture();
    draw_labeled(&mut f);
    simulate(&mut f, operating_point());
    f.key(Key::P, Modifiers::NONE);
    // `v(vin)` is the scale of this result: it must not vanish from the table once probed.
    click(&mut f, at(-2, 0));
    assert_eq!(signals(&f), ["v(vin)"]);
    let shown = texts(&f);
    assert!(shown.iter().any(|t| t == "v(vin)"), "{shown:?}");
    assert!(shown.iter().any(|t| t == "10 V"), "{shown:?}");
    // And the marker on the drawing says the value, as there is no trace to read it from.
    assert!(bold_texts(&f).iter().any(|t| t == "10 V"), "{shown:?}");
}

// --- Markers follow the zoom -----------------------------------------------------------------------

/// The height of the first bold text drawn with exactly this content.
fn text_height(f: &Fixture, wanted: &str) -> Option<f32> {
    fn walk(shape: &eframe::egui::Shape, wanted: &str, out: &mut Option<f32>) {
        match shape {
            eframe::egui::Shape::Vec(shapes) => shapes.iter().for_each(|s| walk(s, wanted, out)),
            eframe::egui::Shape::Text(t)
                if t.galley.text() == wanted && is_bold(t) && out.is_none() =>
            {
                *out = Some(t.galley.size().y);
            }
            _ => {}
        }
    }
    let mut out = None;
    for clipped in &f.harness.output().shapes {
        walk(&clipped.shape, wanted, &mut out);
    }
    out
}

fn is_bold(t: &eframe::egui::epaint::TextShape) -> bool {
    t.galley
        .job
        .sections
        .first()
        .is_some_and(|s| s.format.font_id.family == rigelspice::ui::theme::bold_family())
}

/// The texts drawn in bold: the value tags of the markers of an operating point.
fn bold_texts(f: &Fixture) -> Vec<String> {
    fn walk(shape: &eframe::egui::Shape, out: &mut Vec<String>) {
        match shape {
            eframe::egui::Shape::Vec(shapes) => shapes.iter().for_each(|s| walk(s, out)),
            eframe::egui::Shape::Text(t) if is_bold(t) => out.push(t.galley.text().to_owned()),
            _ => {}
        }
    }
    let mut out = Vec::new();
    for clipped in &f.harness.output().shapes {
        walk(&clipped.shape, &mut out);
    }
    out
}

#[test]
fn marker_labels_grow_and_shrink_with_the_zoom() {
    // An operating point: the marker's text, `10 V`, is drawn nowhere else.
    let mut f = fixture();
    draw_labeled(&mut f);
    simulate(&mut f, operating_point());
    f.key(Key::P, Modifiers::NONE);
    click(&mut f, at(-2, 0));
    f.frames(2);
    let label = "10 V";
    let small = text_height(&f, label).expect("the label is drawn");
    let canvas = f.app().canvas.canvas_rect.expect("canvas");
    let view = &mut f.app_mut().canvas.view;
    view.zoom_around(canvas, canvas.center(), 2.0);
    f.frames(2);
    let large = text_height(&f, label).expect("the label is still drawn");
    assert!(large > small * 1.5, "{small} then {large}");
}

// --- Removing a probe from either mode -------------------------------------------------------------

fn right_click(f: &mut Fixture, pos: eframe::egui::Pos2) {
    f.harness.event(eframe::egui::Event::PointerMoved(pos));
    f.frames(1);
    for pressed in [true, false] {
        f.harness.event(eframe::egui::Event::PointerButton {
            pos,
            button: eframe::egui::PointerButton::Secondary,
            pressed,
            modifiers: Modifiers::NONE,
        });
        f.frames(1);
    }
    f.frames(2);
}

/// A finished difference between the two nets, with the tool left in the Differential mode.
fn with_a_difference() -> Fixture {
    let mut f = probing();
    f.app_mut().canvas.tool.0 = Tool::Probe(ProbeMode::Differential);
    f.frames(2);
    click(&mut f, at(-2, 0));
    click(&mut f, at(2, 0));
    assert_eq!(signals(&f), ["v(vin) - v(n001)"]);
    f
}

#[test]
fn a_right_click_on_a_marker_removes_its_probe_without_leaving_the_differential_mode() {
    let mut f = with_a_difference();
    let pos = f.grid_to_screen(at(2, 0));
    right_click(&mut f, pos);
    assert!(f.app().probes().is_empty());
    assert!(!f.app().plot.selected.contains("v(vin) - v(n001)"));
    assert!(f.app().plot.math.is_empty(), "its math signal goes too");
    assert_eq!(f.app().canvas.tool.0, Tool::Probe(ProbeMode::Differential));
}

#[test]
fn a_right_click_on_the_line_of_a_difference_removes_it_too() {
    let mut f = with_a_difference();
    // Halfway between the two markers.
    let (a, b) = (f.grid_to_screen(at(-2, 0)), f.grid_to_screen(at(2, 0)));
    right_click(&mut f, a + (b - a) * 0.5);
    assert!(f.app().probes().is_empty());
}

#[test]
fn a_right_click_elsewhere_removes_nothing() {
    let mut f = with_a_difference();
    let pos = f.grid_to_screen(at(10, 10));
    right_click(&mut f, pos);
    assert_eq!(f.app().probes().probes().len(), 1);
}

#[test]
fn a_right_click_removes_a_probe_while_a_difference_waits() {
    let mut f = probing();
    click(&mut f, at(2, 0));
    f.app_mut().canvas.tool.0 = Tool::Probe(ProbeMode::Differential);
    f.frames(2);
    click(&mut f, at(-2, 0));
    assert!(f.app().probes().pending().is_some());
    let pos = f.grid_to_screen(at(2, 0));
    right_click(&mut f, pos);
    assert!(f.app().probes().is_empty(), "the single probe is gone");
    assert!(
        f.app().probes().pending().is_some(),
        "the first click still waits"
    );
}

// --- Spec 016: operating-point value labels ------------------------------------------------------

fn probed_operating_point(dark: bool) -> Fixture {
    let mut f = fixture();
    f.harness.ctx.set_visuals(if dark {
        eframe::egui::Visuals::dark()
    } else {
        eframe::egui::Visuals::light()
    });
    draw_labeled(&mut f);
    simulate(&mut f, operating_point());
    f.key(Key::P, Modifiers::NONE);
    click(&mut f, at(-2, 0));
    f.frames(2);
    f
}

#[test]
fn an_operating_point_marker_says_only_its_value_in_bold() {
    for dark in [false, true] {
        let f = probed_operating_point(dark);
        assert_eq!(bold_texts(&f), ["10 V"], "dark = {dark}");
        let all = texts(&f);
        assert!(
            !all.iter().any(|t| t.contains("v(vin) =")),
            "no name and no equals sign: {all:?}"
        );
        assert_eq!(f.app().canvas.probe_markers[0].label.text(), "10 V");
    }
}

#[test]
fn a_transient_marker_keeps_its_name_and_is_bold_too() {
    let mut f = probing();
    click(&mut f, at(2, 0));
    f.frames(2);
    assert_eq!(
        f.app().canvas.probe_markers[0].label,
        rigelspice::ui::canvas::LabelStyle::Named("v(n001)".into())
    );
    assert!(bold_texts(&f).iter().any(|t| t == "v(n001)"));
}

#[test]
fn a_differential_marker_is_bold_in_a_transient_run() {
    let mut f = probing();
    f.app_mut().canvas.tool.0 = Tool::Probe(ProbeMode::Differential);
    f.frames(2);
    click(&mut f, at(-2, 0));
    click(&mut f, at(2, 0));
    f.frames(2);
    let bold = bold_texts(&f);
    assert!(bold.iter().any(|t| t == "v(vin) - v(n001)"), "{bold:?}");
}
