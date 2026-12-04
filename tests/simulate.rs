//! US1: draw a circuit and simulate it (with a scripted simulator).

mod common;

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::Ordering;

use common::fixture;
use eframe::egui::{Key, Modifiers};
use egui_kittest::kittest::Queryable;
use rigelspice::app::RunState;
use rigelspice::ui::dialogs::Dialog;
use rigelspice_core::connectivity::Connectivity;
use rigelspice_core::geometry::{GridPoint, Orientation};
use rigelspice_core::schematic::edit::{add_label, add_text_block, place_component};
use rigelspice_core::schematic::{ComponentKind, NodeName, TextOrigin};
use rigelspice_core::sim::{LogLine, ResultSet, RunOutput, RunStatus, SimError, Stream};

/// A complete RC circuit so that pre-run checks pass.
fn complete_circuit(f: &mut common::Fixture) {
    let doc = &mut f.app_mut().doc;
    doc.apply(|s| {
        let v = place_component(
            s,
            ComponentKind::DcVoltageSource,
            GridPoint::new(0, 0),
            Orientation::default(),
        );
        let r = place_component(
            s,
            ComponentKind::Resistor,
            GridPoint::new(10, -2),
            Orientation::default(),
        );
        let c = place_component(
            s,
            ComponentKind::Capacitor,
            GridPoint::new(20, -2),
            Orientation::default(),
        );
        let vt = s.component(v).unwrap().terminal_points();
        let rt = s.component(r).unwrap().terminal_points();
        let ct = s.component(c).unwrap().terminal_points();
        add_label(s, vt[0], NodeName::new("in").unwrap());
        add_label(s, rt[0], NodeName::new("in").unwrap());
        add_label(s, rt[1], NodeName::new("out").unwrap());
        add_label(s, ct[0], NodeName::new("out").unwrap());
        place_component(s, ComponentKind::Ground, vt[1], Orientation::default());
        place_component(s, ComponentKind::Ground, ct[1], Orientation::default());
        add_text_block(s, GridPoint::new(0, 10), ".tran 10u 1m", TextOrigin::User);
    });
}

fn succeeded() -> RunStatus {
    RunStatus::Succeeded(Arc::new(RunOutput {
        results: Some(ResultSet::default()),
        ..RunOutput::default()
    }))
}

#[test]
fn placing_from_the_component_bar_creates_r1_at_the_click_point() {
    let mut f = fixture();
    f.harness.get_by_label("Resistor").click();
    f.frames(2);
    let target = GridPoint::new(12, 9);
    let pos = f.grid_to_screen(target);
    f.click_at(pos);
    let s = &f.app().doc.schematic;
    let r1 = s.component_by_designator("R1").expect("R1 placed");
    assert_eq!(r1.position, target);
    assert_eq!(r1.kind(), ComponentKind::Resistor);
}

#[test]
fn drawing_a_wire_connects_two_terminals() {
    let mut f = fixture();
    let (r1, r2) = f.app_mut().doc.apply(|s| {
        (
            place_component(
                s,
                ComponentKind::Resistor,
                GridPoint::new(10, 10),
                Orientation::default(),
            ),
            place_component(
                s,
                ComponentKind::Resistor,
                GridPoint::new(20, 14),
                Orientation::default(),
            ),
        )
    });
    f.frames(2);
    // Drag from R1.n (12,10) to R2.p (18,14) in select mode starts a wire at the terminal.
    let a = f.grid_to_screen(GridPoint::new(12, 10));
    let b = f.grid_to_screen(GridPoint::new(18, 14));
    f.drag(a, b, Modifiers::NONE);
    let s = &f.app().doc.schematic;
    assert_eq!(s.wires.len(), 1, "one wire drawn");
    let conn = Connectivity::build(s, &Default::default());
    assert_eq!(conn.terminal_name(r1, 1), conn.terminal_name(r2, 0));
}

#[test]
fn f5_success_shows_status() {
    let mut f = fixture();
    complete_circuit(&mut f);
    f.sim.script(vec![RunStatus::Running, succeeded()]);
    f.key(Key::F5, Modifiers::NONE);
    f.frames(4);
    assert_eq!(f.app().run_state, RunState::Succeeded);
    assert_eq!(f.app().status_text(), "Simulation succeeded");
    let shown = f.harness.query_all_by_label("Simulation succeeded").count();
    assert_eq!(shown, 2, "the status bar and the panel that the run opened");
    let req = f.sim.requests.lock().unwrap()[0].clone();
    assert!(req.netlist.contains("R1 in out 1k"));
    assert!(req.netlist.contains(".tran 10u 1m"));
}

#[test]
fn failure_opens_the_panel_with_the_log() {
    let mut f = fixture();
    complete_circuit(&mut f);
    f.sim.script(vec![RunStatus::Failed(
        Arc::new(RunOutput {
            log: vec![LogLine {
                stream: Stream::Stdout,
                text: "Error: unknown subckt".into(),
            }],
            ..RunOutput::default()
        }),
        SimError::Exit { code: Some(1) },
    )]);
    f.key(Key::F5, Modifiers::NONE);
    f.frames(3);
    assert_eq!(f.app().dialog, None);
    assert!(f.app().settings.bottom_open);
    assert!(f.harness.query_by_label("Error: unknown subckt").is_some());
    assert!(matches!(f.app().run_state, RunState::Failed(_)));
}

#[test]
fn second_run_is_refused_and_stop_cancels() {
    let mut f = fixture();
    complete_circuit(&mut f);
    f.sim.script(vec![RunStatus::Running]);
    f.key(Key::F5, Modifiers::NONE);
    assert!(f.app().is_running());
    f.key(Key::F5, Modifiers::NONE);
    assert_eq!(f.sim.runs(), 1, "second Run refused");
    assert!(f.app().status_text().contains("already running"));
    f.key(Key::F5, Modifiers::SHIFT);
    f.frames(3);
    assert!(f.sim.cancelled.load(Ordering::SeqCst));
    assert_eq!(f.app().run_state, RunState::Stopped);
}

#[test]
fn conflicting_labels_block_the_run_with_an_error() {
    let mut f = fixture();
    complete_circuit(&mut f);
    f.app_mut().doc.apply(|s| {
        let r = s.component_by_designator("R1").unwrap().terminal_points();
        add_label(s, r[1], NodeName::new("other").unwrap());
    });
    f.key(Key::F5, Modifiers::NONE);
    match &f.app().dialog {
        Some(Dialog::Error { message, .. }) => {
            assert!(
                message.contains("other") && message.contains("out"),
                "{message}"
            );
        }
        other => panic!("expected an error dialog, got {other:?}"),
    }
    assert_eq!(f.sim.runs(), 0, "simulator not started");
}

#[test]
fn settings_path_is_sent_with_the_next_run() {
    let mut f = fixture();
    complete_circuit(&mut f);
    f.dialogs
        .executable
        .lock()
        .unwrap()
        .push_back(PathBuf::from("/opt/ngspice/bin/ngspice"));
    f.app_mut().dialog = None;
    common::open_menu(&f, "Simulation");
    f.frames(2);
    f.harness.get_by_label("Settings…").click();
    f.frames(2);
    f.harness.get_by_label("Browse…").click();
    f.frames(2);
    f.harness.get_by_label("OK").click();
    f.frames(2);
    assert_eq!(
        f.app().settings.ngspice_path,
        Some(PathBuf::from("/opt/ngspice/bin/ngspice"))
    );
    f.sim.script(vec![succeeded()]);
    f.key(Key::F5, Modifiers::NONE);
    let req = f.sim.requests.lock().unwrap()[0].clone();
    assert_eq!(
        req.ngspice_path,
        Some(PathBuf::from("/opt/ngspice/bin/ngspice"))
    );
}

#[test]
fn pre_run_warnings_can_be_overridden() {
    let mut f = fixture();
    f.app_mut().doc.apply(|s| {
        place_component(
            s,
            ComponentKind::Resistor,
            GridPoint::new(0, 0),
            Orientation::default(),
        )
    });
    f.key(Key::F5, Modifiers::NONE);
    assert!(matches!(f.app().dialog, Some(Dialog::Warnings(_))));
    assert!(f.harness.query_by_label_contains("no ground").is_some());
    f.sim.script(vec![succeeded()]);
    f.harness.get_by_label("Run anyway").click();
    f.frames(3);
    assert_eq!(f.sim.runs(), 1);
}
