//! One-key placement of the common parts (feature 024, `contracts/keyboard-shortcuts.md`).

mod common;

use common::{Fixture, fixture};
use eframe::egui::{Key, Modifiers};
use rigelspice::ui::canvas::PlaceKind;
use rigelspice::ui::canvas::interaction::Tool;
use rigelspice::ui::canvas::text_block::TextEditState;
use rigelspice_core::geometry::{GridPoint, Orientation};
use rigelspice_core::schematic::edit::{add_text_block, add_wire, place_component};
use rigelspice_core::schematic::{ComponentKind, TextOrigin};

fn p(x: i32, y: i32) -> GridPoint {
    GridPoint::new(x, y)
}

/// The kind of the part attached to the pointer, if any.
fn attached(f: &Fixture) -> Option<ComponentKind> {
    match &f.app().canvas.tool.0 {
        Tool::Place {
            kind: PlaceKind::Component(kind),
            ..
        } => Some(*kind),
        _ => None,
    }
}

fn count(f: &Fixture, kind: ComponentKind) -> usize {
    f.app()
        .doc
        .schematic
        .components
        .iter()
        .filter(|c| c.kind() == kind)
        .count()
}

fn press(f: &mut Fixture, key: Key) {
    f.key(key, Modifiers::NONE);
}

#[test]
fn a_key_attaches_a_part_and_each_click_places_one() {
    let mut f = fixture();
    press(&mut f, Key::R);
    assert_eq!(attached(&f), Some(ComponentKind::Resistor));
    for x in [20, 30] {
        let at = f.grid_to_screen(p(x, 20));
        f.click_at(at);
    }
    assert_eq!(count(&f, ComponentKind::Resistor), 2);
    assert_eq!(
        attached(&f),
        Some(ComponentKind::Resistor),
        "still attached"
    );
    press(&mut f, Key::Escape);
    assert_eq!(f.app().canvas.tool.0, Tool::Select);
}

#[test]
fn every_key_attaches_the_first_kind_of_its_family() {
    let mut f = fixture();
    for (key, kind) in [
        (Key::R, ComponentKind::Resistor),
        (Key::C, ComponentKind::Capacitor),
        (Key::L, ComponentKind::Inductor),
        (Key::G, ComponentKind::Ground),
        (Key::D, ComponentKind::Diode),
        (Key::Q, ComponentKind::Npn),
        (Key::M, ComponentKind::Nmos),
        (Key::J, ComponentKind::Njfet),
        (Key::T, ComponentKind::Transformer),
        (Key::B, ComponentKind::BehavioralVoltageSource),
        (Key::E, ComponentKind::Vcvs),
        (Key::S, ComponentKind::VoltageSwitch),
        (Key::O, ComponentKind::OpAmp),
        (Key::P, ComponentKind::Voltmeter),
        (Key::X, ComponentKind::SpiceLibrary),
        (Key::V, ComponentKind::DcVoltageSource),
        (Key::I, ComponentKind::DcCurrentSource),
    ] {
        press(&mut f, Key::Escape);
        press(&mut f, key);
        assert_eq!(attached(&f), Some(kind), "{key:?}");
    }
}

#[test]
fn pressing_the_key_again_cycles_and_wraps() {
    let mut f = fixture();
    let mut seen = Vec::new();
    for _ in 0..5 {
        press(&mut f, Key::D);
        seen.push(attached(&f).unwrap());
    }
    assert_eq!(
        seen,
        [
            ComponentKind::Diode,
            ComponentKind::ZenerDiode,
            ComponentKind::SchottkyDiode,
            ComponentKind::Led,
            ComponentKind::Diode
        ]
    );
    press(&mut f, Key::Q);
    press(&mut f, Key::Q);
    assert_eq!(attached(&f), Some(ComponentKind::Pnp));
}

#[test]
fn the_second_c_attaches_the_polarized_capacitor_and_the_third_the_plain_one() {
    let mut f = fixture();
    let mut seen = Vec::new();
    for _ in 0..3 {
        press(&mut f, Key::C);
        seen.push(attached(&f).unwrap());
    }
    assert_eq!(
        seen,
        [
            ComponentKind::Capacitor,
            ComponentKind::PolarizedCapacitor,
            ComponentKind::Capacitor
        ]
    );
    // A click places the variant on show and keeps it attached; Esc returns to Select.
    press(&mut f, Key::C);
    let at = f.grid_to_screen(p(10, 10));
    f.click_at(at);
    assert_eq!(count(&f, ComponentKind::PolarizedCapacitor), 1);
    assert_eq!(attached(&f), Some(ComponentKind::PolarizedCapacitor));
    press(&mut f, Key::Escape);
    assert_eq!(f.app().canvas.tool.0, Tool::Select);
}

#[test]
fn another_tool_then_c_starts_again_with_the_plain_capacitor() {
    let mut f = fixture();
    press(&mut f, Key::C);
    press(&mut f, Key::C);
    press(&mut f, Key::R);
    press(&mut f, Key::C);
    assert_eq!(attached(&f), Some(ComponentKind::Capacitor));
}

#[test]
fn cycling_adds_nothing_to_the_history() {
    let mut f = fixture();
    for _ in 0..3 {
        press(&mut f, Key::D);
    }
    assert!(!f.app().doc.can_undo());
}

#[test]
fn nothing_is_attached_while_text_is_typed() {
    let mut f = fixture();
    let id = f
        .app_mut()
        .doc
        .apply(|s| add_text_block(s, p(10, 10), ".op", TextOrigin::User));
    f.frames(2);
    f.app_mut().canvas.text_edit = Some(TextEditState::new(id, ".op"));
    f.frames(2);
    press(&mut f, Key::R);
    assert_eq!(attached(&f), None);
}

#[test]
fn a_modified_key_is_not_a_part_key() {
    let mut f = fixture();
    for modifiers in [Modifiers::COMMAND, Modifiers::ALT, Modifiers::SHIFT] {
        f.key(Key::C, modifiers);
        assert_eq!(attached(&f), None, "{modifiers:?}");
    }
}

#[test]
fn a_part_key_ends_the_wire_in_progress_and_keeps_it() {
    let mut f = fixture();
    press(&mut f, Key::W);
    for at in [p(10, 10), p(20, 10)] {
        let at = f.grid_to_screen(at);
        f.click_at(at);
    }
    press(&mut f, Key::C);
    assert_eq!(attached(&f), Some(ComponentKind::Capacitor));
    assert_eq!(f.app().doc.schematic.wires.len(), 1, "the wire was kept");
}

#[test]
fn the_old_keys_moved() {
    let mut f = fixture();
    f.app_mut().doc.apply(|s| {
        place_component(
            s,
            ComponentKind::Resistor,
            p(10, 10),
            Orientation::default(),
        );
        add_wire(s, &[p(12, 10), p(18, 10)]).unwrap();
    });
    f.frames(2);
    f.key(Key::A, Modifiers::COMMAND);
    let before = f.app().doc.schematic.components[0].orientation;
    // `R` no longer rotates: it attaches a resistor. `Ctrl+R` rotates the selection.
    f.key(Key::R, Modifiers::COMMAND);
    assert_ne!(f.app().doc.schematic.components[0].orientation, before);
    f.key(Key::M, Modifiers::COMMAND);
    assert!(f.app().doc.schematic.components[0].orientation.mirrored);
    press(&mut f, Key::N);
    assert_eq!(f.app().canvas.tool.0, Tool::Label);
}

#[test]
fn control_r_turns_the_part_that_is_attached() {
    let mut f = fixture();
    press(&mut f, Key::R);
    f.key(Key::R, Modifiers::COMMAND);
    let Tool::Place { orientation, .. } = &f.app().canvas.tool.0 else {
        panic!("a part is attached");
    };
    assert_ne!(*orientation, Orientation::default());
}

#[test]
fn the_tooltips_name_the_keys() {
    use rigelspice::ui::component_bar::{PanelGroup, PanelItem};
    let tooltip = |name: &str| {
        PanelGroup::ALL
            .into_iter()
            .flat_map(PanelGroup::items)
            .find(|item: &PanelItem| item.name() == name)
            .unwrap()
            .tooltip()
    };
    assert_eq!(tooltip("Resistor"), "Resistor (R)");
    assert_eq!(tooltip("NPN Transistor"), "NPN Transistor (Q)");
    assert_eq!(
        tooltip("PNP Transistor"),
        "PNP Transistor (Q, press 2 times)"
    );
    assert_eq!(tooltip("Node Label"), "Node Label (N)");
    assert_eq!(tooltip("Voltmeter"), "Voltmeter (P)");
    assert_eq!(tooltip("Ammeter"), "Ammeter (P, press 2 times)");
    assert_eq!(tooltip("Text Block"), "Text Block");
}

/// Feature 038: `G` cycles through the ground kinds, and a click places the kind shown.
#[test]
fn g_cycles_through_the_ground_kinds() {
    use ComponentKind::{ChassisGround, DigitalGround, Ground};
    let mut f = fixture();
    press(&mut f, Key::R);
    let mut seen = Vec::new();
    for _ in 0..4 {
        press(&mut f, Key::G);
        seen.push(attached(&f).unwrap());
    }
    assert_eq!(seen, [Ground, ChassisGround, DigitalGround, Ground]);
    assert!(
        common::drawn_texts(&f)
            .iter()
            .any(|(t, _)| t.contains("G again for the next"))
    );
    press(&mut f, Key::G);
    for x in [20, 30] {
        let at = f.grid_to_screen(p(x, 20));
        f.click_at(at);
    }
    assert_eq!(count(&f, ChassisGround), 2);
    assert_eq!(attached(&f), Some(ChassisGround), "still attached");
}
