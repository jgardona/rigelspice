//! Feature 023, US1: the popup of the SPICE library device (contracts/user-interface.md).

mod common;
#[path = "common/files.rs"]
mod files;

use common::{Fixture, fixture};
use eframe::egui::accesskit::Role;
use egui_kittest::kittest::{NodeT, Queryable};
use files::{browse, click, model, open, params, place, type_in, wait_for_file};
use rigelspice::ui::file_component_dialog::FileState;
use rigelspice_core::geometry::GridPoint;
use rigelspice_core::schematic::edit::add_wire;
use rigelspice_core::schematic::{ComponentId, ComponentKind, ComponentParams};

fn library_device() -> (Fixture, ComponentId) {
    let mut f = fixture();
    let id = place(&mut f, ComponentKind::SpiceLibrary);
    open(&mut f);
    (f, id)
}

fn ok_enabled(f: &Fixture) -> bool {
    !f.harness.get_by_label("OK").accesskit_node().is_disabled()
}

fn state(f: &Fixture) -> Option<FileState> {
    f.app().file_component_dialog.as_ref().unwrap().file_state
}

fn part_of(f: &Fixture, id: ComponentId) -> Option<String> {
    params(f, id)
        .external_definition()
        .map(|d| d.part().to_owned())
}

#[test]
fn choosing_a_part_of_a_file_is_one_undo_step_and_keeps_wires() {
    let (mut f, id) = library_device();
    assert!(!ok_enabled(&f), "no part yet");
    browse(&mut f, "two_parts.lib");
    f.harness.get_by_label("divider");
    type_in(&mut f, "Search parts", "SER");
    assert!(f.harness.query_by_label("divider").is_none());
    type_in(&mut f, "Search parts", "");
    click(&mut f, "divider");
    f.harness.get_by_label("in, out, gnd");
    type_in(&mut f, "k", "2");
    assert!(ok_enabled(&f));
    f.app_mut()
        .doc
        .apply(|s| add_wire(s, &[GridPoint::new(2, 30), GridPoint::new(8, 30)]).unwrap());
    click(&mut f, "OK");
    assert!(f.app().file_component_dialog.is_none());
    assert_eq!(part_of(&f, id).as_deref(), Some("divider"));
    let ComponentParams::SpiceLibrary(device) = params(&f, id) else {
        panic!("kind");
    };
    assert_eq!(device.params(), [("k".to_owned(), "2".to_owned())]);
    assert_eq!(params(&f, id).terminals().len(), 3);
    assert_eq!(f.app().doc.schematic.wires.len(), 1);
    f.app_mut().doc.undo();
    assert_eq!(part_of(&f, id), None);
    assert_eq!(f.app().doc.schematic.wires.len(), 1);
}

/// Feature 036 (contracts/user-interface.md): the picker opens in the bundled library, then in the
/// folder of the chosen file.
#[test]
fn the_picker_opens_in_the_model_library_then_beside_the_chosen_file() {
    let (mut f, _) = library_device();
    let library = rigelspice::platform::model_folder::model_folder();
    assert_eq!(
        library,
        Some(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("models")),
        "the source tree's models folder is found"
    );
    browse(&mut f, "two_parts.lib");
    browse(&mut f, "two_parts.lib");
    let starts = f.dialogs.model_start.lock().unwrap().clone();
    assert_eq!(
        starts,
        [library, model("two_parts.lib").parent().map(Into::into)]
    );
}

#[test]
fn cancel_changes_nothing() {
    let (mut f, id) = library_device();
    browse(&mut f, "two_parts.lib");
    click(&mut f, "series");
    click(&mut f, "Cancel");
    assert_eq!(part_of(&f, id), None);
}

#[test]
fn errors_name_the_component_and_the_file() {
    let (mut f, _) = library_device();
    for (file, reason) in [("nothing.lib", "cannot read"), ("block.cir", "no .subckt")] {
        browse(&mut f, file);
        let message = f.harness.get_by_label_contains(reason);
        let text = message.accesskit_node().value().unwrap_or_default();
        assert!(text.contains("X1") && text.contains(file), "{text}");
        assert!(!ok_enabled(&f));
    }
}

#[test]
fn left_out_commands_are_reported_and_the_model_is_shown() {
    let (mut f, _) = library_device();
    browse(&mut f, "unsafe.lib");
    f.harness.get_by_label("3 line(s) are left out");
    click(&mut f, "bad");
    click(&mut f, "Show model");
    let code = f.harness.get_by_label("SPICE code");
    let text = code.accesskit_node().value().unwrap_or_default();
    assert!(
        text.contains(".subckt bad") && !text.contains("shell"),
        "{text}"
    );
    click(&mut f, "Close");
    assert!(f.app().file_component_dialog.is_some());
}

#[test]
fn the_popup_says_how_the_file_compares_with_the_saved_copy() {
    let folder = std::env::temp_dir().join(format!("rigelspice-023-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let file = folder.join("part.lib");
    std::fs::copy(model("two_parts.lib"), &file).unwrap();
    let (mut f, id) = library_device();
    f.dialogs.model.lock().unwrap().push_back(file.clone());
    click(&mut f, "Browse…");
    wait_for_file(&mut f);
    click(&mut f, "series");
    click(&mut f, "OK");

    open(&mut f);
    assert_eq!(state(&f), Some(FileState::Same));
    click(&mut f, "Cancel");

    let changed = std::fs::read_to_string(&file)
        .unwrap()
        .replace("500", "600");
    std::fs::write(&file, changed).unwrap();
    open(&mut f);
    assert_eq!(state(&f), Some(FileState::Differs));
    click(&mut f, "Cancel");

    std::fs::remove_dir_all(&folder).unwrap();
    open(&mut f);
    assert_eq!(state(&f), Some(FileState::Missing));
    assert!(ok_enabled(&f), "the copy stays usable");
    click(&mut f, "OK");
    assert_eq!(part_of(&f, id).as_deref(), Some("series"));
}

/// Every field starts at one edge and ends at one edge.
#[test]
fn the_fields_of_the_popup_are_aligned() {
    let (mut f, _) = library_device();
    browse(&mut f, "two_parts.lib");
    click(&mut f, "divider");
    let field = |label: &str| {
        f.harness
            .get_by_role_and_label(Role::TextInput, label)
            .rect()
    };
    let first = field("Designator");
    let browse_button = f.harness.get_by_label("Browse…").rect();
    let part = f.harness.get_by_label("series").rect();
    let lefts = [field("Model file"), field("Search parts"), field("k"), part];
    for other in lefts {
        assert!(
            (other.left() - first.left()).abs() < 0.5,
            "{other:?} {first:?}"
        );
    }
    for other in [browse_button, field("Search parts"), field("k"), part] {
        assert!(
            (other.right() - first.right()).abs() < 0.5,
            "{other:?} {first:?}"
        );
    }

    // The buttons of the rows keep to the edges of the same column.
    let button = |label: &str| f.harness.get_by_label(label).rect();
    let show = button("Show model");
    assert!(
        (show.left() - first.left()).abs() < 1.0,
        "{show:?} {first:?}"
    );
    for right in [show, button("Gallery…")] {
        assert!(
            (right.right() - first.right()).abs() < 1.0,
            "{right:?} {first:?}"
        );
    }
    // OK and Cancel stand at the left, as in every dialog, below the labels.
    let label = f
        .harness
        .get_by_role_and_label(Role::Label, "Designator")
        .rect()
        .left();
    assert!(button("OK").left() <= label + 1.0, "{:?}", button("OK"));
}
