//! The panel items and popups of the transformers, mutual inductors, JFETs and lines of
//! feature 024.

mod common;

use common::{Fixture, fixture};
use eframe::egui::{Key, Modifiers};
use egui_kittest::kittest::Queryable;
use rigelspice::ui::component_bar::{PanelGroup, PanelItem};
use rigelspice_core::geometry::{GridPoint, Orientation};
use rigelspice_core::schematic::edit::place_component;
use rigelspice_core::schematic::{ComponentKind, ComponentParams};

const NEW_KINDS: [ComponentKind; 8] = [
    ComponentKind::Transformer,
    ComponentKind::SymmetricTransformer,
    ComponentKind::MutualInductors,
    ComponentKind::MutualInductors3,
    ComponentKind::Njfet,
    ComponentKind::Pjfet,
    ComponentKind::TransmissionLine,
    ComponentKind::TransmissionLine4,
];

fn open(f: &mut Fixture, kind: ComponentKind) {
    f.app_mut()
        .doc
        .apply(|s| place_component(s, kind, GridPoint::new(10, 10), Orientation::default()));
    f.frames(2);
    let at = f.grid_to_screen(GridPoint::new(10, 10));
    f.double_click_at(at);
    assert!(f.app().param_dialog.is_some(), "{kind:?}: popup opened");
}

fn value(f: &Fixture, key: &str) -> String {
    f.app().doc.schematic.components[0]
        .params
        .get(key)
        .unwrap()
        .to_string()
}

#[test]
fn the_panel_offers_every_new_part() {
    let names: Vec<&str> = PanelGroup::ALL
        .into_iter()
        .flat_map(PanelGroup::items)
        .map(PanelItem::name)
        .collect();
    for kind in NEW_KINDS {
        assert!(names.contains(&kind.display_name()), "{kind:?}");
    }
}

#[test]
fn each_popup_shows_the_names_of_its_parameters() {
    for kind in NEW_KINDS {
        let mut f = fixture();
        open(&mut f, kind);
        for m in ComponentParams::defaults(kind).meta() {
            assert!(
                f.harness.query_by_label(m.label).is_some(),
                "{kind:?} {}",
                m.label
            );
        }
    }
}

#[test]
fn a_changed_ratio_is_one_undo_step() {
    let mut f = fixture();
    open(&mut f, ComponentKind::Transformer);
    f.app_mut().param_dialog.as_mut().unwrap().values[0] = "2".into();
    f.frames(1);
    f.harness.get_by_label("OK").click();
    f.frames(2);
    assert_eq!(value(&f, "ratio"), "2");
    f.key(Key::Z, Modifiers::COMMAND);
    assert_eq!(value(&f, "ratio"), "1");
}

#[test]
fn a_jfet_can_name_an_external_model() {
    let mut f = fixture();
    open(&mut f, ComponentKind::Njfet);
    assert!(f.harness.query_by_label("External").is_some());
    assert!(f.harness.query_by_label("VTO").is_some());
}

#[test]
fn a_loss_on_a_line_is_noted_in_the_popup() {
    let mut f = fixture();
    open(&mut f, ComponentKind::TransmissionLine);
    let note = "The simulator treats the line as lossless; the loss is kept but not used.";
    assert!(f.harness.query_by_label(note).is_none());
    let at = ComponentParams::defaults(ComponentKind::TransmissionLine)
        .meta()
        .iter()
        .position(|m| m.key == "alpha")
        .unwrap();
    f.app_mut().param_dialog.as_mut().unwrap().values[at] = "1".into();
    f.frames(2);
    assert!(f.harness.query_by_label(note).is_some());
}

#[test]
fn the_new_parts_are_placed_rotated_and_undone_like_other_parts() {
    for kind in NEW_KINDS {
        let mut f = fixture();
        f.app_mut()
            .doc
            .apply(|s| place_component(s, kind, GridPoint::new(10, 10), Orientation::default()));
        f.frames(2);
        f.key(Key::A, Modifiers::COMMAND);
        f.key(Key::R, Modifiers::COMMAND);
        assert_ne!(
            f.app().doc.schematic.components[0].orientation,
            Orientation::default(),
            "{kind:?}"
        );
        f.key(Key::Z, Modifiers::COMMAND);
        assert_eq!(
            f.app().doc.schematic.components[0].orientation,
            Orientation::default(),
            "{kind:?}"
        );
    }
}
