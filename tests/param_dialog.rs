//! US2: edit component parameters in the popup.

mod common;

use common::fixture;
use eframe::egui::{Key, Modifiers};
use egui_kittest::kittest::Queryable;
use rigelspice_core::geometry::{GridPoint, Orientation};
use rigelspice_core::schematic::ComponentKind;
use rigelspice_core::schematic::edit::place_component;

fn r_value(f: &common::Fixture, designator: &str) -> String {
    f.app()
        .doc
        .schematic
        .component_by_designator(designator)
        .unwrap()
        .params
        .get("r")
        .unwrap()
        .to_string()
}

fn open_r1(f: &mut common::Fixture) {
    let pos = f.grid_to_screen(GridPoint::new(10, 10));
    f.double_click_at(pos);
    assert!(f.app().param_dialog.is_some(), "popup opened");
}

#[test]
fn popup_lists_parameters_and_ok_applies_with_undo() {
    let mut f = fixture();
    f.app_mut().doc.apply(|s| {
        place_component(
            s,
            ComponentKind::Resistor,
            GridPoint::new(10, 10),
            Orientation::default(),
        )
    });
    f.frames(2);
    open_r1(&mut f);
    assert!(f.harness.query_by_label("R1 — Resistor").is_some());
    for label in ["Designator", "Resistance", "TC1", "TC2"] {
        assert!(f.harness.query_by_label(label).is_some(), "{label}");
    }
    f.app_mut().param_dialog.as_mut().unwrap().values[0] = "4.7k".into();
    f.frames(1);
    f.harness.get_by_label("OK").click();
    f.frames(2);
    assert!(f.app().param_dialog.is_none());
    assert_eq!(r_value(&f, "R1"), "4.7k");
    f.key(Key::Z, Modifiers::COMMAND);
    assert_eq!(r_value(&f, "R1"), "1k");
}

#[test]
fn cancel_discards_changes() {
    let mut f = fixture();
    f.app_mut().doc.apply(|s| {
        place_component(
            s,
            ComponentKind::Resistor,
            GridPoint::new(10, 10),
            Orientation::default(),
        )
    });
    f.frames(2);
    open_r1(&mut f);
    f.app_mut().param_dialog.as_mut().unwrap().values[0] = "99k".into();
    f.frames(1);
    f.harness.get_by_label("Cancel").click();
    f.frames(2);
    assert!(f.app().param_dialog.is_none());
    assert_eq!(r_value(&f, "R1"), "1k");
}

#[test]
fn duplicate_designator_keeps_ok_disabled() {
    let mut f = fixture();
    f.app_mut().doc.apply(|s| {
        place_component(
            s,
            ComponentKind::Resistor,
            GridPoint::new(10, 10),
            Orientation::default(),
        );
        place_component(
            s,
            ComponentKind::Resistor,
            GridPoint::new(30, 10),
            Orientation::default(),
        );
    });
    f.frames(2);
    open_r1(&mut f);
    f.app_mut().param_dialog.as_mut().unwrap().designator = "r2".into();
    f.frames(2);
    assert!(f.harness.query_by_label_contains("already used").is_some());
    f.harness.get_by_label("OK").click();
    f.frames(2);
    assert!(
        f.app().param_dialog.is_some(),
        "OK is disabled while invalid"
    );
    assert!(
        f.app()
            .doc
            .schematic
            .component_by_designator("R1")
            .is_some()
    );
}

#[test]
fn current_switch_lists_voltage_sources() {
    let mut f = fixture();
    f.app_mut().doc.apply(|s| {
        place_component(
            s,
            ComponentKind::CurrentSwitch,
            GridPoint::new(10, 10),
            Orientation::default(),
        );
        place_component(
            s,
            ComponentKind::DcVoltageSource,
            GridPoint::new(30, 10),
            Orientation::default(),
        );
        place_component(
            s,
            ComponentKind::AcVoltageSource,
            GridPoint::new(40, 10),
            Orientation::default(),
        );
    });
    f.frames(2);
    let pos = f.grid_to_screen(GridPoint::new(10, 10));
    f.double_click_at(pos);
    assert!(
        f.harness
            .query_by_label("W1 — Current-Controlled Switch")
            .is_some()
    );
    f.harness.get_by_label("Pick source").click();
    f.frames(2);
    assert!(f.harness.query_by_label("V1").is_some());
    assert!(f.harness.query_by_label("V2").is_some());
    f.harness.get_by_label("V2").click();
    f.frames(2);
    let control = f.app().param_dialog.as_ref().unwrap().values[0].clone();
    assert_eq!(control, "V2");
}
