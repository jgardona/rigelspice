//! The meters on the drawing: their values, the selected one, and the link with the signal list
//! and the plot (spec 018). The simulator is scripted.

mod common;

use common::{Fixture, fixture, open_signals, signal_row, simulate};
use eframe::egui::{Key, Modifiers, vec2};
use egui_kittest::kittest::Queryable;
use rigelspice::ui::menu::Command;
use rigelspice::ui::param_dialog::ParamDialog;
use rigelspice_core::geometry::{GridPoint, Orientation};
use rigelspice_core::schematic::edit::{add_text_block, add_wire, place_component};
use rigelspice_core::schematic::{ComponentId, ComponentKind, TextOrigin};
use rigelspice_core::sim::{AnalysisKind, PlotData, Quantity, ResultSet, Vector, VectorData};
use rigelspice_core::sim::{RunStatus, SimError};

const VM: GridPoint = GridPoint::new(6, 6);
const AM: GridPoint = GridPoint::new(18, 6);

/// A voltmeter and an ammeter, each with a wire on both pins.
fn drawing(f: &mut Fixture, analysis: &str) -> (ComponentId, ComponentId) {
    let ids = f.app_mut().doc.apply(|s| {
        let o = Orientation::default();
        let vm = place_component(s, ComponentKind::Voltmeter, VM, o);
        let am = place_component(s, ComponentKind::Ammeter, AM, o);
        for at in [VM, AM] {
            for x in [-2, 2] {
                let pin = GridPoint::new(at.x + x, at.y);
                add_wire(s, &[pin, GridPoint::new(pin.x, 14)]).unwrap();
            }
        }
        add_wire(s, &[GridPoint::new(4, 14), GridPoint::new(16, 14)]).unwrap();
        add_wire(s, &[GridPoint::new(8, 14), GridPoint::new(20, 14)]).unwrap();
        add_text_block(s, GridPoint::new(0, 18), analysis, TextOrigin::User);
        (vm, am)
    });
    f.frames(3);
    ids
}

/// Results as ngspice names them, with `values` samples in each vector.
fn results(analysis: AnalysisKind, samples: usize) -> ResultSet {
    let vector = |name: &str, quantity, level: f64| Vector {
        name: name.into(),
        quantity,
        data: VectorData::Real(vec![level; samples]),
    };
    let scale = if analysis == AnalysisKind::Op {
        vector("v(other)", Quantity::Voltage, 1.0)
    } else {
        Vector {
            name: "time".into(),
            quantity: Quantity::Time,
            data: VectorData::Real((0..samples).map(|i| i as f64).collect()),
        }
    };
    ResultSet {
        plots: vec![PlotData {
            name: "p".into(),
            analysis,
            scale,
            vectors: vec![
                vector("v(vm1)", Quantity::Voltage, 5.0),
                vector("i(vam1)", Quantity::Current, 0.005),
                vector("v(extra)", Quantity::Voltage, 2.0),
            ],
        }],
    }
}

fn click(f: &mut Fixture, at: GridPoint) {
    let pos = f.grid_to_screen(at);
    f.click_at(pos);
}

fn shown(f: &Fixture, signal: &str) -> bool {
    f.app().plot.selected.contains(signal)
}

fn glowing(f: &Fixture) -> Vec<ComponentId> {
    f.app()
        .canvas
        .meters
        .glows
        .iter()
        .map(|g| g.meter)
        .collect()
}

fn values(f: &Fixture) -> Vec<&str> {
    f.app()
        .canvas
        .meters
        .values
        .iter()
        .map(|(_, v)| v.as_str())
        .collect()
}

#[test]
fn an_operating_point_fills_the_value_boxes() {
    let mut f = fixture();
    drawing(&mut f, ".op");
    assert!(values(&f).is_empty(), "no run yet");
    simulate(&mut f, results(AnalysisKind::Op, 1));
    assert_eq!(values(&f), ["5 V", "5 mA"]);
    // Moving a text block leaves the netlist as it was.
    f.app_mut().doc.apply(|s| s.text_blocks[0].position.y += 1);
    f.frames(2);
    assert_eq!(values(&f), ["5 V", "5 mA"]);
    // An edit that changes the netlist empties them.
    f.app_mut().doc.apply(|s| {
        place_component(
            s,
            ComponentKind::Resistor,
            GridPoint::new(30, 6),
            Orientation::default(),
        );
    });
    f.frames(2);
    assert!(values(&f).is_empty());
}

#[test]
fn a_meter_with_an_unconnected_pin_has_no_value() {
    let mut f = fixture();
    f.app_mut().doc.apply(|s| {
        place_component(s, ComponentKind::Voltmeter, VM, Orientation::default());
        add_text_block(s, GridPoint::new(0, 18), ".op", TextOrigin::User);
    });
    simulate(&mut f, results(AnalysisKind::Op, 1));
    assert!(values(&f).is_empty());
}

#[test]
fn other_analyses_leave_the_boxes_empty_and_the_meter_signals_unchecked() {
    let mut f = fixture();
    drawing(&mut f, ".tran 1 3");
    simulate(&mut f, results(AnalysisKind::Transient, 3));
    assert!(values(&f).is_empty());
    assert!(!shown(&f, "v(vm1)") && !shown(&f, "i(am1)"));
    assert!(shown(&f, "v(extra)"), "another signal is shown by default");
    open_signals(&mut f);
    signal_row(&f, "v(vm1)");
    signal_row(&f, "i(am1)");
}

#[test]
fn clicks_select_check_and_uncheck() {
    let mut f = fixture();
    let (vm, am) = drawing(&mut f, ".tran 1 3");
    simulate(&mut f, results(AnalysisKind::Transient, 3));

    click(&mut f, VM);
    assert_eq!(f.app().active_meter(), Some(vm));
    assert!(shown(&f, "v(vm1)"));
    assert_eq!(glowing(&f), [vm]);
    assert_eq!(f.app().plot.emphasized, ["v(vm1)"]);
    assert!(!f.app().canvas.meters.glows[0].wires.is_empty());

    // Another meter takes over; the first stays checked.
    click(&mut f, AM);
    assert_eq!(f.app().active_meter(), Some(am));
    assert!(shown(&f, "v(vm1)") && shown(&f, "i(am1)"));
    assert_eq!(glowing(&f), [am]);

    // A checked meter that is not selected is selected and stays checked.
    click(&mut f, VM);
    assert_eq!(f.app().active_meter(), Some(vm));
    assert!(shown(&f, "v(vm1)"));

    // The second click deselects and unchecks.
    click(&mut f, VM);
    assert_eq!(f.app().active_meter(), None);
    assert!(!shown(&f, "v(vm1)") && shown(&f, "i(am1)"));
    assert!(glowing(&f).is_empty());
}

#[test]
fn clicking_elsewhere_and_escape_keep_the_check() {
    let mut f = fixture();
    drawing(&mut f, ".tran 1 3");
    simulate(&mut f, results(AnalysisKind::Transient, 3));
    click(&mut f, VM);
    click(&mut f, GridPoint::new(30, 2));
    assert_eq!(f.app().active_meter(), None);
    assert!(shown(&f, "v(vm1)"));
    click(&mut f, VM);
    f.key(Key::Escape, Modifiers::NONE);
    assert_eq!(f.app().active_meter(), None);
    assert!(shown(&f, "v(vm1)"));
}

#[test]
fn dragging_and_select_all_change_nothing() {
    let mut f = fixture();
    drawing(&mut f, ".tran 1 3");
    simulate(&mut f, results(AnalysisKind::Transient, 3));
    let from = f.grid_to_screen(VM);
    f.drag(from, from + vec2(0.0, -36.0), Modifiers::NONE);
    f.key(Key::A, Modifiers::COMMAND);
    assert_eq!(f.app().active_meter(), None);
    assert!(!shown(&f, "v(vm1)"));
}

#[test]
fn unchecking_in_the_list_deselects_and_checking_does_not_select() {
    let mut f = fixture();
    let (vm, _) = drawing(&mut f, ".tran 1 3");
    simulate(&mut f, results(AnalysisKind::Transient, 3));
    click(&mut f, VM);
    assert_eq!(f.app().active_meter(), Some(vm));
    f.app_mut().plot.selected.hide("v(vm1)");
    f.frames(2);
    assert_eq!(f.app().active_meter(), None);
    f.app_mut().plot.selected.show("i(am1)");
    f.frames(2);
    assert_eq!(f.app().active_meter(), None);
}

#[test]
fn checks_survive_a_run_and_work_before_the_first() {
    let mut f = fixture();
    drawing(&mut f, ".tran 1 3");
    click(&mut f, VM);
    assert!(shown(&f, "v(vm1)"));
    simulate(&mut f, results(AnalysisKind::Transient, 3));
    assert!(shown(&f, "v(vm1)"));
    simulate(&mut f, results(AnalysisKind::Transient, 3));
    assert!(shown(&f, "v(vm1)") && !shown(&f, "i(am1)"));
}

#[test]
fn deleting_the_selected_meter_removes_its_check() {
    let mut f = fixture();
    drawing(&mut f, ".tran 1 3");
    simulate(&mut f, results(AnalysisKind::Transient, 3));
    click(&mut f, VM);
    f.key(Key::Delete, Modifiers::NONE);
    assert_eq!(f.app().active_meter(), None);
    assert!(!shown(&f, "v(vm1)"));
}

#[test]
fn pointing_at_a_row_or_a_legend_entry_makes_the_wires_glow() {
    let mut f = fixture();
    let (vm, _) = drawing(&mut f, ".tran 1 3");
    simulate(&mut f, results(AnalysisKind::Transient, 3));
    f.app_mut().plot.selected.show("v(vm1)");
    f.frames(3);
    // The legend entry of the plot.
    let entry = f.harness.get_by_label("v(vm1)").rect().center();
    f.harness.hover_at(entry);
    f.frames(4);
    assert_eq!(glowing(&f), [vm]);
    assert_eq!(f.app().active_meter(), None);
    assert!(shown(&f, "v(vm1)"));
}

#[test]
fn a_failed_run_empties_the_value_boxes() {
    let mut f = fixture();
    drawing(&mut f, ".op");
    simulate(&mut f, results(AnalysisKind::Op, 1));
    assert!(!values(&f).is_empty());
    f.sim.script(vec![RunStatus::Failed(
        Default::default(),
        SimError::NotFound {
            searched: Vec::new(),
        },
    )]);
    f.key(Key::F5, Modifiers::NONE);
    if f.harness.query_by_label("Run anyway").is_some() {
        f.harness.get_by_label("Run anyway").click();
    }
    f.frames(4);
    assert!(values(&f).is_empty());
}

#[test]
fn a_double_click_selects_the_meter_and_opens_its_label() {
    let mut f = fixture();
    let (vm, _) = drawing(&mut f, ".tran 1 3");
    let pos = f.grid_to_screen(VM);
    f.double_click_at(pos);
    assert_eq!(f.app().active_meter(), Some(vm));
    assert!(shown(&f, "v(vm1)"));
    assert!(f.app().param_dialog.is_some());
}

#[test]
fn a_new_label_names_the_signal_and_keeps_the_check() {
    let mut f = fixture();
    let (vm, am) = drawing(&mut f, ".tran 1 3");
    let pos = f.grid_to_screen(VM);
    f.double_click_at(pos);
    let apply = |f: &mut Fixture, label: &str| {
        let app = f.app_mut();
        let mut dialog = app.param_dialog.take().expect("the dialog");
        dialog.designator = label.to_owned();
        dialog.apply(&mut app.doc)
    };
    assert!(apply(&mut f, "Vout"));
    f.frames(3);
    assert!(shown(&f, "v(vout)") && !shown(&f, "v(vm1)"));
    assert_eq!(f.app().active_meter(), Some(vm));
    // A name in use, and one that no signal can carry, are refused.
    let c = f.app().doc.schematic.component(am).expect("ammeter").id;
    for bad in ["vout", "my out", "1x", "gnd"] {
        f.app_mut().param_dialog = ParamDialog::open(&f.app().doc.schematic, c);
        assert!(!apply(&mut f, bad), "{bad}");
    }
}

#[test]
fn another_circuit_forgets_the_selected_meter_and_the_checks() {
    let mut f = fixture();
    drawing(&mut f, ".tran 1 3");
    click(&mut f, VM);
    f.app_mut()
        .execute(&eframe::egui::Context::default(), Command::New);
    f.frames(2);
    f.harness.get_by_label("Discard").click();
    f.frames(3);
    assert!(f.app().doc.schematic.components.is_empty());
    assert_eq!(f.app().active_meter(), None);
    assert!(!shown(&f, "v(vm1)"));
}

/// The X and Y ranges on screen.
fn ranges(f: &Fixture) -> ([f64; 2], [f64; 2]) {
    let bounds = f.app().plot.panes()[0].transform.bounds();
    let (min, max) = (bounds.min(), bounds.max());
    ([min[0], max[0]], [min[1], max[1]])
}

#[test]
fn selecting_a_displayed_meter_again_keeps_the_zoom() {
    // Regression: every click on a meter fitted the plot again.
    let mut f = fixture();
    drawing(&mut f, ".tran 1 10");
    simulate(&mut f, results(AnalysisKind::Transient, 11));
    f.frames(3);
    click(&mut f, VM);
    f.frames(3);
    let fitted = ranges(&f).0;
    f.app_mut().plot.zoom_x(2.0, 4.0);
    f.frames(3);
    let zoomed = ranges(&f);
    assert_ne!(zoomed.0, fitted);

    // Elsewhere deselects; the meter then selects its displayed trace again.
    click(&mut f, GridPoint::new(12, 2));
    f.frames(30);
    assert_eq!(f.app().active_meter(), None);
    click(&mut f, VM);
    f.frames(3);
    assert!(f.app().active_meter().is_some());
    assert_eq!(ranges(&f), zoomed);
}

#[test]
fn hiding_a_meter_keeps_the_zoom_unless_the_left_unit_changes() {
    let mut f = fixture();
    drawing(&mut f, ".tran 1 10");
    simulate(&mut f, results(AnalysisKind::Transient, 11));
    f.app_mut().plot.selected.hide("v(extra)");
    click(&mut f, AM);
    click(&mut f, VM);
    f.frames(3);
    f.app_mut().plot.zoom_x(2.0, 4.0);
    f.frames(3);

    // Hiding the current leaves the voltage on the left: nothing moves.
    click(&mut f, AM);
    f.frames(30);
    let zoomed = ranges(&f);
    click(&mut f, AM);
    f.frames(3);
    assert!(!shown(&f, "i(am1)"));
    assert_eq!(ranges(&f), zoomed);

    // Show it again, zoom, and hide the only voltage: amperes take the left axis.
    f.frames(30);
    click(&mut f, AM);
    f.frames(30);
    f.app_mut().plot.zoom_x(2.0, 4.0);
    f.frames(3);
    click(&mut f, VM);
    f.frames(30);
    click(&mut f, VM);
    f.frames(3);
    assert!(!shown(&f, "v(vm1)"));
    let (x, y) = ranges(&f);
    assert!(
        (x[0] - 2.0).abs() < 1e-6 && (x[1] - 4.0).abs() < 1e-6,
        "{x:?}"
    );
    assert!(y[0] < 0.005 && 0.005 < y[1], "{y:?}");
}
