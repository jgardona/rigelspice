//! The probe of a net or a part: a click shows its signal and makes the wires glow (spec 028,
//! user stories 1 and 2). The simulator is scripted.

mod common;

use common::{Fixture, fixture, simulate, transient};
use eframe::egui::{Key, Modifiers};
use egui_kittest::kittest::Queryable;
use rigelspice_core::geometry::{GridPoint, Orientation};
use rigelspice_core::schematic::edit::{add_label, add_text_block, add_wire, place_component};
use rigelspice_core::schematic::{ComponentId, ComponentKind, NodeName, TextOrigin};
use rigelspice_core::sim::Quantity;

/// The middle of the wire that leaves the labeled pin of the resistor.
const WIRE: GridPoint = GridPoint::new(-6, 0);
/// Inside the resistor and clear of the node label, which reaches over its left pin.
const RESISTOR: GridPoint = GridPoint::new(1, 0);
/// The middle of the wire of the right pin, whose net has no label and so is named `n001`.
const NO_LABEL: GridPoint = GridPoint::new(6, 0);
const EMPTY: GridPoint = GridPoint::new(10, 8);

/// A resistor whose left pin is labeled `Vin` and has a wire, an analysis in a text block, and a
/// ground with a wire of its own. Returns the resistor and the middle of the wire of the ground.
fn drawing(f: &mut Fixture) -> (ComponentId, GridPoint) {
    let ids = f.app_mut().doc.apply(|s| {
        let r = place_component(
            s,
            ComponentKind::Resistor,
            GridPoint::new(0, 0),
            Orientation::default(),
        );
        add_label(s, GridPoint::new(-2, 0), NodeName::new("Vin").unwrap());
        add_wire(s, &[GridPoint::new(-2, 0), GridPoint::new(-10, 0)]).unwrap();
        add_wire(s, &[GridPoint::new(2, 0), GridPoint::new(10, 0)]).unwrap();
        add_text_block(s, GridPoint::new(0, 12), ".tran 1u 1m", TextOrigin::User);
        let ground = place_component(
            s,
            ComponentKind::Ground,
            GridPoint::new(20, 6),
            Orientation::default(),
        );
        let pin = s.component(ground).unwrap().terminal_points()[0];
        add_wire(s, &[pin, GridPoint::new(pin.x + 8, pin.y)]).unwrap();
        (r, GridPoint::new(pin.x + 4, pin.y))
    });
    f.frames(3);
    ids
}

/// Runs the scripted simulation and clears the signals that a first run displays by itself.
fn run(f: &mut Fixture, names: &[(&str, Quantity)]) {
    simulate(f, transient(names));
    f.app_mut().plot.selected.clear();
    f.frames(2);
}

fn all() -> [(&'static str, Quantity); 2] {
    [("v(vin)", Quantity::Voltage), ("i(r1)", Quantity::Current)]
}

fn click(f: &mut Fixture, at: GridPoint) {
    let pos = f.grid_to_screen(at);
    f.click_at(pos);
}

fn shown(f: &Fixture, signal: &str) -> bool {
    f.app().plot.selected.contains(signal)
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

#[test]
fn a_click_on_a_wire_shows_the_voltage_of_its_net_and_makes_the_net_glow() {
    let mut f = fixture();
    drawing(&mut f);
    run(&mut f, &all());
    assert!(!shown(&f, "v(vin)"));
    click(&mut f, WIRE);
    assert!(shown(&f, "v(vin)"));
    assert_eq!(net_glows(&f), 1);
    let glow = &f.app().canvas.meters.net_glows[0];
    assert!(!glow.wires.is_empty(), "the wires of the net");
    assert_eq!(
        Some(glow.color),
        f.app()
            .plot
            .trace_color("v(vin)", true)
            .or(f.app().plot.trace_color("v(vin)", false)),
        "the color of its trace"
    );
}

#[test]
fn a_click_elsewhere_and_escape_take_the_probe_and_its_trace_away() {
    let mut f = fixture();
    drawing(&mut f);
    run(&mut f, &all());
    click(&mut f, WIRE);
    click(&mut f, EMPTY);
    assert!(!shown(&f, "v(vin)"));
    assert_eq!(net_glows(&f), 0);
    click(&mut f, WIRE);
    assert!(shown(&f, "v(vin)"));
    f.key(Key::Escape, Modifiers::NONE);
    assert!(!shown(&f, "v(vin)"));
    assert_eq!(net_glows(&f), 0);
}

#[test]
fn a_second_click_on_the_same_net_ends_the_probe() {
    let mut f = fixture();
    drawing(&mut f);
    run(&mut f, &all());
    click(&mut f, WIRE);
    click(&mut f, WIRE);
    assert!(!shown(&f, "v(vin)"));
    assert_eq!(net_glows(&f), 0);
}

#[test]
fn a_trace_that_was_already_displayed_stays_when_the_probe_ends() {
    let mut f = fixture();
    drawing(&mut f);
    run(&mut f, &all());
    f.app_mut().plot.selected.show("v(vin)");
    click(&mut f, WIRE);
    assert_eq!(net_glows(&f), 1);
    click(&mut f, EMPTY);
    assert!(shown(&f, "v(vin)"), "it was the designer's");
    assert_eq!(net_glows(&f), 0);
}

#[test]
fn a_trace_the_designer_chose_while_probing_stays_too() {
    let mut f = fixture();
    drawing(&mut f);
    run(&mut f, &all());
    click(&mut f, WIRE);
    // As if the signal list had been used: the list counts its edits.
    f.app_mut().plot.hand_edits += 1;
    click(&mut f, EMPTY);
    assert!(shown(&f, "v(vin)"));
}

#[test]
fn unchecking_the_trace_in_the_list_ends_the_probe() {
    let mut f = fixture();
    drawing(&mut f);
    run(&mut f, &all());
    click(&mut f, WIRE);
    f.app_mut().plot.selected.hide("v(vin)");
    f.frames(2);
    assert_eq!(net_glows(&f), 0);
}

#[test]
fn a_click_on_a_part_shows_its_current() {
    let mut f = fixture();
    let (r, _) = drawing(&mut f);
    run(&mut f, &all());
    click(&mut f, RESISTOR);
    assert!(shown(&f, "i(r1)"));
    assert_eq!(part_glows(&f), [r]);
    assert_eq!(net_glows(&f), 0);
}

#[test]
fn a_part_whose_current_ngspice_does_not_give_says_so() {
    let mut f = fixture();
    drawing(&mut f);
    run(&mut f, &[("v(vin)", Quantity::Voltage)]);
    click(&mut f, RESISTOR);
    assert!(!shown(&f, "i(r1)"));
    assert!(part_glows(&f).is_empty());
    let text = f.app().status_text();
    assert!(text.contains("R1") && text.contains("ammeter"), "{text}");
}

#[test]
fn ground_is_not_probed() {
    let mut f = fixture();
    let (_, ground_wire) = drawing(&mut f);
    run(&mut f, &all());
    click(&mut f, ground_wire);
    assert_eq!(net_glows(&f), 0);
    assert_eq!(f.app().status_text(), "Ground is 0 V.");
}

#[test]
fn nothing_is_probed_before_a_run_and_the_status_says_to_run() {
    let mut f = fixture();
    drawing(&mut f);
    click(&mut f, WIRE);
    assert_eq!(net_glows(&f), 0);
    assert!(f.app().status_text().contains("Run the simulation"));
}

#[test]
fn results_of_another_drawing_are_not_probed() {
    let mut f = fixture();
    drawing(&mut f);
    run(&mut f, &all());
    f.app_mut().doc.apply(|s| {
        place_component(
            s,
            ComponentKind::Resistor,
            GridPoint::new(40, 0),
            Orientation::default(),
        );
    });
    f.frames(2);
    click(&mut f, WIRE);
    assert!(!shown(&f, "v(vin)"));
    assert!(f.app().status_text().contains("not of this drawing"));
}

#[test]
fn a_double_click_does_not_start_a_probe() {
    let mut f = fixture();
    drawing(&mut f);
    run(&mut f, &all());
    let pos = f.grid_to_screen(WIRE);
    f.double_click_at(pos);
    assert!(!shown(&f, "v(vin)"));
    assert_eq!(net_glows(&f), 0);
}

#[test]
fn a_new_run_ends_the_probe_and_takes_its_trace_away() {
    let mut f = fixture();
    drawing(&mut f);
    run(&mut f, &all());
    click(&mut f, WIRE);
    assert!(shown(&f, "v(vin)"));
    run(&mut f, &all());
    assert!(!shown(&f, "v(vin)"));
    assert_eq!(net_glows(&f), 0);
}

#[test]
fn another_circuit_forgets_the_probe() {
    let mut f = fixture();
    drawing(&mut f);
    run(&mut f, &all());
    click(&mut f, WIRE);
    f.app_mut().execute(
        &eframe::egui::Context::default(),
        rigelspice::ui::menu::Command::New,
    );
    f.frames(2);
    f.harness.get_by_label("Discard").click();
    f.frames(3);
    assert!(f.app().doc.schematic.components.is_empty());
    assert!(!shown(&f, "v(vin)"));
    assert_eq!(net_glows(&f), 0);
}

#[test]
fn probing_changes_nothing_in_the_drawing() {
    let mut f = fixture();
    drawing(&mut f);
    run(&mut f, &all());
    let before = f.app().doc.schematic.clone();
    click(&mut f, WIRE);
    click(&mut f, RESISTOR);
    click(&mut f, EMPTY);
    assert_eq!(f.app().doc.schematic, before);
}

fn with_unlabeled() -> [(&'static str, Quantity); 3] {
    [
        ("v(vin)", Quantity::Voltage),
        ("i(r1)", Quantity::Current),
        ("v(n001)", Quantity::Voltage),
    ]
}

fn has_vector(f: &Fixture, name: &str) -> bool {
    f.app().shown_results().is_some_and(|r| {
        r.plots[0]
            .vectors
            .iter()
            .any(|v| v.name.eq_ignore_ascii_case(name))
    })
}

#[test]
fn the_voltage_of_a_net_with_no_label_is_shown_while_it_is_probed() {
    let mut f = fixture();
    drawing(&mut f);
    run(&mut f, &with_unlabeled());
    assert!(!has_vector(&f, "v(n001)"), "not offered anywhere");
    click(&mut f, NO_LABEL);
    assert!(shown(&f, "v(n001)"));
    assert!(has_vector(&f, "v(n001)"), "brought back for the probe");
    assert_eq!(net_glows(&f), 1);
}

#[test]
fn it_is_hidden_again_when_the_probe_ends() {
    let mut f = fixture();
    drawing(&mut f);
    run(&mut f, &with_unlabeled());
    click(&mut f, NO_LABEL);
    click(&mut f, EMPTY);
    assert!(!shown(&f, "v(n001)"));
    assert!(!has_vector(&f, "v(n001)"));
    assert_eq!(net_glows(&f), 0);
    // And it can be probed again.
    click(&mut f, NO_LABEL);
    assert!(shown(&f, "v(n001)"));
}

#[test]
fn switching_to_a_labeled_net_hides_the_other_one_again() {
    let mut f = fixture();
    drawing(&mut f);
    run(&mut f, &with_unlabeled());
    click(&mut f, NO_LABEL);
    click(&mut f, WIRE);
    assert!(shown(&f, "v(vin)") && !shown(&f, "v(n001)"));
    assert!(!has_vector(&f, "v(n001)"));
}

#[test]
fn a_new_run_forgets_what_was_brought_back() {
    let mut f = fixture();
    drawing(&mut f);
    run(&mut f, &with_unlabeled());
    click(&mut f, NO_LABEL);
    run(&mut f, &with_unlabeled());
    assert!(!has_vector(&f, "v(n001)"));
    assert!(!shown(&f, "v(n001)"));
    assert_eq!(net_glows(&f), 0);
}

#[test]
fn a_net_with_no_label_that_the_results_lack_says_so() {
    let mut f = fixture();
    drawing(&mut f);
    run(&mut f, &all());
    click(&mut f, NO_LABEL);
    assert_eq!(net_glows(&f), 0);
    assert!(f.app().status_text().contains("n001"));
}

// ---------------------------------------------------------------- the plot shows its place (phase 3)

fn pointed(f: &mut Fixture, signal: &str) {
    f.app_mut().plot.legend_hover = Some(signal.to_owned());
    f.frames(1);
}

#[test]
fn pointing_at_a_voltage_makes_its_net_glow_in_the_color_of_its_trace() {
    let mut f = fixture();
    drawing(&mut f);
    run(&mut f, &all());
    f.app_mut().plot.selected.show("v(vin)");
    f.frames(2);
    assert_eq!(net_glows(&f), 0);
    pointed(&mut f, "v(vin)");
    assert_eq!(net_glows(&f), 1);
    let glow = &f.app().canvas.meters.net_glows[0];
    assert!(!glow.wires.is_empty(), "the wires of the net");
    assert_eq!(
        Some(glow.color),
        f.app()
            .plot
            .trace_color("v(vin)", true)
            .or(f.app().plot.trace_color("v(vin)", false))
    );
    // As soon as the pointer leaves, the glow goes.
    f.frames(1);
    assert_eq!(net_glows(&f), 0);
}

#[test]
fn pointing_at_a_current_makes_its_part_stand_out() {
    let mut f = fixture();
    let (r, _) = drawing(&mut f);
    run(&mut f, &all());
    f.app_mut().plot.selected.show("i(r1)");
    f.frames(2);
    pointed(&mut f, "i(r1)");
    assert_eq!(part_glows(&f), [r]);
    assert_eq!(net_glows(&f), 0);
}

#[test]
fn a_signal_with_no_place_on_the_drawing_makes_nothing_glow() {
    let mut f = fixture();
    drawing(&mut f);
    run(&mut f, &all());
    for signal in ["v(vin)-i(r1)", "time", "v(nowhere)"] {
        pointed(&mut f, signal);
        assert!(part_glows(&f).is_empty(), "{signal}");
        assert!(
            f.app()
                .canvas
                .meters
                .net_glows
                .iter()
                .all(|g| g.wires.is_empty()),
            "{signal}"
        );
    }
}

#[test]
fn pointing_after_the_drawing_changed_shows_nothing_stale() {
    let mut f = fixture();
    drawing(&mut f);
    run(&mut f, &all());
    f.app_mut().plot.selected.show("v(vin)");
    f.app_mut().doc.apply(|s| {
        place_component(
            s,
            ComponentKind::Resistor,
            GridPoint::new(40, 0),
            Orientation::default(),
        );
    });
    f.frames(2);
    pointed(&mut f, "v(vin)");
    // The results are of another drawing: the place is shown, but not in the color of a trace.
    let glows = &f.app().canvas.meters.net_glows;
    assert_eq!(glows.len(), 1);
    assert_ne!(
        Some(glows[0].color),
        f.app().plot.trace_color("v(vin)", true)
    );
}

#[test]
fn pointing_at_the_trace_itself_makes_its_net_glow() {
    let mut f = fixture();
    drawing(&mut f);
    run(&mut f, &[("v(vin)", Quantity::Voltage)]);
    f.app_mut().plot.selected.show("v(vin)");
    f.frames(4);
    // The sample at 1 ms has the value 1, the peak of the trace.
    let transform = f.app().plot.panes()[0].transform;
    let on = |x: f64, y: f64| transform.position_from_point(&egui_plot::PlotPoint::new(x, y));
    f.harness.hover_at(on(1e-3, 1.0));
    f.frames(3);
    assert_eq!(net_glows(&f), 1, "the pointer is on the trace");
    // Far from the trace, nothing.
    f.harness.hover_at(on(1e-3, -0.9));
    f.frames(3);
    assert_eq!(net_glows(&f), 0);
}

// --- Node labels (spec 035) ------------------------------------------------------------------

/// Inside the name of the node label `Vin`, on the left pin of the resistor: up and to the left
/// of the pin, since up and to the right lies the resistor (feature 037).
const LABEL: GridPoint = GridPoint::new(-3, -1);
const LABEL_ANCHOR: GridPoint = GridPoint::new(-2, 0);

fn label_glowing(f: &Fixture) -> Option<eframe::egui::Color32> {
    f.app().canvas.meters.label_color(LABEL_ANCHOR)
}

#[test]
fn a_click_on_a_label_probes_the_net_as_a_click_on_its_wire_does() {
    let mut f = fixture();
    drawing(&mut f);
    run(&mut f, &all());
    click(&mut f, WIRE);
    let by_wire = f.app().canvas.meters.net_glows.clone();
    click(&mut f, EMPTY);
    assert_eq!(net_glows(&f), 0);
    click(&mut f, LABEL);
    assert!(shown(&f, "v(vin)"));
    assert_eq!(f.app().canvas.meters.net_glows, by_wire);
}

#[test]
fn a_label_is_released_like_a_wire() {
    let mut f = fixture();
    drawing(&mut f);
    run(&mut f, &all());
    click(&mut f, LABEL);
    click(&mut f, LABEL);
    assert!(!shown(&f, "v(vin)"));
    assert_eq!(net_glows(&f), 0);
    click(&mut f, LABEL);
    click(&mut f, EMPTY);
    assert!(!shown(&f, "v(vin)"));
    click(&mut f, LABEL);
    f.key(Key::Escape, Modifiers::NONE);
    assert!(!shown(&f, "v(vin)"));
    assert_eq!(net_glows(&f), 0);
}

#[test]
fn a_click_on_a_label_before_a_run_says_to_run_like_a_wire_does() {
    let mut f = fixture();
    drawing(&mut f);
    click(&mut f, WIRE);
    let by_wire = f.app().status_text();
    click(&mut f, EMPTY);
    click(&mut f, LABEL);
    assert_eq!(f.app().status_text(), by_wire);
    assert_eq!(net_glows(&f), 0);
}

#[test]
fn the_label_of_a_probed_net_takes_the_glow_color_and_only_it() {
    let mut f = fixture();
    drawing(&mut f);
    run(&mut f, &all());
    assert_eq!(label_glowing(&f), None);
    click(&mut f, WIRE);
    let glow = f.app().canvas.meters.net_glows[0].clone();
    assert_eq!(glow.anchors, [LABEL_ANCHOR]);
    assert_eq!(label_glowing(&f), Some(glow.color));
    click(&mut f, EMPTY);
    assert_eq!(label_glowing(&f), None);
    // The net with no label has no anchor to highlight.
    simulate(&mut f, transient(&with_unlabeled()));
    f.app_mut().plot.selected.clear();
    f.frames(2);
    click(&mut f, NO_LABEL);
    assert_eq!(net_glows(&f), 1);
    assert!(f.app().canvas.meters.net_glows[0].anchors.is_empty());
    assert_eq!(label_glowing(&f), None);
}
