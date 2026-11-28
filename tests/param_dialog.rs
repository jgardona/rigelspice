//! US2: edit component parameters in the popup.

mod common;

use common::fixture;
use eframe::egui::{Key, Modifiers};
use egui_kittest::kittest::{NodeT, Queryable};
use rigelspice_core::geometry::{GridPoint, Orientation};
use rigelspice_core::schematic::edit::{add_wire, place_component};
use rigelspice_core::schematic::{ComponentKind, Designator};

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

// ---------------------------------------------------------------- Feature 002, US2 (T036)

fn open_at_10_10(f: &mut common::Fixture, kind: ComponentKind) {
    f.app_mut()
        .doc
        .apply(|s| place_component(s, kind, GridPoint::new(10, 10), Orientation::default()));
    f.frames(2);
    let pos = f.grid_to_screen(GridPoint::new(10, 10));
    f.double_click_at(pos);
    assert!(f.app().param_dialog.is_some(), "popup opened");
}

/// Clicks the widget `label` once the popup has stopped moving: it centers itself again a
/// frame after its rows change.
fn click(f: &mut common::Fixture, label: &str) {
    f.frames(4);
    f.harness.get_by_label(label).click();
    f.frames(4);
}

#[test]
fn external_model_replaces_the_model_rows_and_needs_a_name() {
    let mut f = fixture();
    open_at_10_10(&mut f, ComponentKind::Diode);
    assert!(f.harness.query_by_label("IS").is_some());
    assert!(f.harness.query_by_label("Model name").is_none());
    click(&mut f, "External");
    assert!(f.harness.query_by_label("IS").is_none());
    assert!(f.harness.query_by_label("Model name").is_some());
    assert!(
        f.harness.get_by_label("OK").accesskit_node().is_disabled(),
        "an empty name is rejected"
    );
    f.app_mut().param_dialog.as_mut().unwrap().model_name = "1N4148".into();
    f.frames(2);
    click(&mut f, "OK");
    assert!(f.app().param_dialog.is_none());
    let d1 = f.app().doc.schematic.component_by_designator("D1").unwrap();
    assert_eq!(d1.params.external_model().unwrap().as_str(), "1N4148");
}

#[test]
fn toggling_back_keeps_the_typed_model_values() {
    let mut f = fixture();
    open_at_10_10(&mut f, ComponentKind::Diode);
    f.app_mut().param_dialog.as_mut().unwrap().values[0] = "3f".into();
    f.frames(1);
    click(&mut f, "External");
    click(&mut f, "Built-in");
    click(&mut f, "OK");
    let d1 = f.app().doc.schematic.component_by_designator("D1").unwrap();
    assert_eq!(d1.params.get("is").unwrap().as_str(), "3f");
}

#[test]
fn hiding_the_bulk_keeps_its_wire_and_undoes_in_one_step() {
    let mut f = fixture();
    let id = f.app_mut().doc.apply(|s| {
        let id = place_component(
            s,
            ComponentKind::Nmos,
            GridPoint::new(10, 10),
            Orientation::default(),
        );
        s.component_mut(id).unwrap().params.set_bulk_exposed(true);
        add_wire(s, &[GridPoint::new(12, 10), GridPoint::new(18, 10)]).unwrap();
        id
    });
    f.frames(2);
    let pos = f.grid_to_screen(GridPoint::new(10, 10));
    f.double_click_at(pos);
    click(&mut f, "Expose bulk terminal");
    click(&mut f, "OK");
    let s = &f.app().doc.schematic;
    assert_eq!(s.component(id).unwrap().terminal_points().len(), 3);
    assert_eq!(s.wires.len(), 1, "the wire stays as a dangling end");
    f.key(Key::Z, Modifiers::COMMAND);
    let s = &f.app().doc.schematic;
    assert_eq!(s.component(id).unwrap().terminal_points().len(), 4);
}

// ---------------------------------------------------------------- Feature 002, US3 (T053)

fn points(f: &common::Fixture) -> Vec<(String, String)> {
    let v1 = f.app().doc.schematic.component_by_designator("V1").unwrap();
    v1.params
        .points()
        .unwrap()
        .iter()
        .map(|p| (p.time.to_string(), p.value.to_string()))
        .collect()
}

fn ok_disabled(f: &common::Fixture) -> bool {
    f.harness.get_by_label("OK").accesskit_node().is_disabled()
}

#[test]
fn piecewise_linear_points_are_added_and_removed() {
    let mut f = fixture();
    open_at_10_10(&mut f, ComponentKind::PwlVoltageSource);
    f.frames(4);
    assert!(
        f.harness
            .get_by_label("Remove point 1")
            .accesskit_node()
            .is_disabled(),
        "two points are the minimum"
    );
    click(&mut f, "Add point");
    assert!(ok_disabled(&f), "the new point is empty");
    f.app_mut().param_dialog.as_mut().unwrap().points[2] = ("2m".into(), "1".into());
    click(&mut f, "Remove point 1");
    click(&mut f, "OK");
    assert!(f.app().param_dialog.is_none());
    assert_eq!(
        points(&f),
        [("1m".into(), "5".into()), ("2m".into(), "1".into())]
    );
}

#[test]
fn times_must_increase_unless_they_are_names() {
    let mut f = fixture();
    open_at_10_10(&mut f, ComponentKind::PwlVoltageSource);
    f.app_mut().param_dialog.as_mut().unwrap().points[1].0 = "0".into();
    f.frames(2);
    assert!(f.harness.query_by_label_contains("increase").is_some());
    assert!(ok_disabled(&f));
    f.app_mut().param_dialog.as_mut().unwrap().points[1].0 = "{rise}".into();
    f.frames(2);
    assert!(!ok_disabled(&f));
}

// ---------------------------------------------------------------- Feature 002, US4 (T070)

#[test]
fn bad_expressions_keep_ok_disabled() {
    let mut f = fixture();
    open_at_10_10(&mut f, ComponentKind::BehavioralVoltageSource);
    for bad in ["", "v(a);1", "v(a) $ note", "v(a", "{x)"] {
        f.app_mut().param_dialog.as_mut().unwrap().values[0] = bad.into();
        f.frames(2);
        assert!(ok_disabled(&f), "{bad:?}");
    }
    f.app_mut().param_dialog.as_mut().unwrap().values[0] = "v(a) > 0 ? 1 : {x}".into();
    f.frames(2);
    click(&mut f, "OK");
    let b1 = f.app().doc.schematic.component_by_designator("B1").unwrap();
    assert_eq!(
        b1.params.get("expr").unwrap().as_str(),
        "v(a) > 0 ? 1 : {x}"
    );
}

#[test]
fn the_popup_keeps_a_preserved_sense_name() {
    let mut f = fixture();
    let id = f.app_mut().doc.apply(|s| {
        let id = place_component(
            s,
            ComponentKind::Cccs,
            GridPoint::new(10, 10),
            Orientation::default(),
        );
        let sense = Designator::new("Vsense", 'V').unwrap();
        s.component_mut(id).unwrap().params.set_sense(Some(sense));
        id
    });
    f.frames(2);
    let pos = f.grid_to_screen(GridPoint::new(10, 10));
    f.double_click_at(pos);
    f.app_mut().param_dialog.as_mut().unwrap().values[0] = "5".into();
    f.frames(1);
    click(&mut f, "OK");
    let c = f.app().doc.schematic.component(id).unwrap();
    assert_eq!(c.params.get("gain").unwrap().as_str(), "5");
    assert_eq!(c.params.sense_name().unwrap().as_str(), "Vsense");
}
