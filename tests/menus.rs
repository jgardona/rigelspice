//! US3: File menu — New, Open, Save, Save As, Exit and the unsaved-changes flow.

mod common;

use std::sync::atomic::Ordering;

use common::{TempDir, fixture};
use eframe::egui::{Key, Modifiers};
use egui_kittest::kittest::Queryable;
use rigelspice::ui::dialogs::{Dialog, PendingAction};
use rigelspice_core::geometry::{GridPoint, Orientation};
use rigelspice_core::schematic::ComponentKind;
use rigelspice_core::schematic::edit::place_component;

fn dirty(f: &mut common::Fixture) {
    f.app_mut().doc.apply(|s| {
        place_component(
            s,
            ComponentKind::Resistor,
            GridPoint::new(5, 5),
            Orientation::default(),
        )
    });
    f.frames(1);
}

fn menu(f: &mut common::Fixture, menu: &str, item: &str) {
    f.harness.get_by_label(menu).click();
    f.frames(2);
    f.harness.get_by_label(item).click();
    f.frames(2);
}

#[test]
fn save_on_new_document_asks_for_a_path_then_saves_silently() {
    let dir = TempDir::new("save");
    let mut f = fixture();
    dirty(&mut f);
    let path = dir.path().join("first.cir");
    f.dialogs.save.lock().unwrap().push_back(path.clone());
    menu(&mut f, "File", "Save Ctrl+S");
    assert_eq!(f.dialogs.save_asked.load(Ordering::SeqCst), 1);
    assert!(path.exists());
    assert!(!f.app().doc.is_dirty());
    assert_eq!(f.app().window_title(), "RigelSpice — first.cir");
    dirty(&mut f);
    assert_eq!(f.app().window_title(), "RigelSpice — first.cir*");
    f.key(Key::S, Modifiers::COMMAND);
    assert_eq!(
        f.dialogs.save_asked.load(Ordering::SeqCst),
        1,
        "no dialog the second time"
    );
    assert!(!f.app().doc.is_dirty());
}

#[test]
fn save_as_changes_the_title() {
    let dir = TempDir::new("saveas");
    let mut f = fixture();
    dirty(&mut f);
    f.dialogs
        .save
        .lock()
        .unwrap()
        .push_back(dir.path().join("one.cir"));
    f.key(Key::S, Modifiers::COMMAND);
    f.dialogs
        .save
        .lock()
        .unwrap()
        .push_back(dir.path().join("two"));
    menu(&mut f, "File", "Save As… Ctrl+Shift+S");
    assert_eq!(
        f.app().window_title(),
        "RigelSpice — two.cir",
        "extension added"
    );
    assert!(dir.path().join("two.cir").exists());
}

#[test]
fn unsaved_changes_dialog_on_new_open_and_exit() {
    for (item, action) in [
        ("New Ctrl+N", PendingAction::New),
        ("Open… Ctrl+O", PendingAction::Open),
        ("Exit Ctrl+Q", PendingAction::Exit),
    ] {
        let mut f = fixture();
        dirty(&mut f);
        menu(&mut f, "File", item);
        assert_eq!(f.app().dialog, Some(Dialog::Unsaved(action)), "{item}");
        f.harness.get_by_label("Cancel").click();
        f.frames(2);
        assert!(f.app().dialog.is_none());
        assert_eq!(f.app().doc.schematic.components.len(), 1, "document kept");
        assert!(!f.app().exit_confirmed);
    }
}

#[test]
fn discard_starts_a_new_document_and_exit_is_confirmed() {
    let mut f = fixture();
    dirty(&mut f);
    f.key(Key::N, Modifiers::COMMAND);
    f.harness.get_by_label("Discard").click();
    f.frames(2);
    assert!(f.app().doc.schematic.components.is_empty());
    dirty(&mut f);
    f.key(Key::Q, Modifiers::COMMAND);
    f.harness.get_by_label("Discard").click();
    f.frames(2);
    assert!(f.app().exit_confirmed);
}

#[test]
fn invalid_file_shows_an_error_and_keeps_the_document() {
    let dir = TempDir::new("invalid");
    let path = dir.path().join("future.cir");
    std::fs::write(
        &path,
        "t\n*@rigel {\"format\":\"rigelspice\",\"version\":42}\n.end\n",
    )
    .unwrap();
    let mut f = fixture();
    dirty(&mut f);
    f.app_mut().doc.mark_saved(&dir.path().join("current.cir"));
    f.dialogs.open.lock().unwrap().push_back(path);
    f.key(Key::O, Modifiers::COMMAND);
    match &f.app().dialog {
        Some(Dialog::Error { message, .. }) => {
            assert!(
                message.contains("future.cir") && message.contains("42"),
                "{message}"
            );
        }
        other => panic!("{other:?}"),
    }
    assert_eq!(f.app().doc.schematic.components.len(), 1);
}

#[test]
fn opening_a_foreign_netlist_shows_the_import_report() {
    let dir = TempDir::new("foreign");
    let path = dir.path().join("rc.cir");
    // X1 stands for an unsupported element; feature 002 made diodes supported.
    std::fs::write(&path, "rc\nV1 in 0 1\nR1 in out 1k\nC1 out 0 1u\nX1 out 0 clamp\n.model dmod D\n.tran 1u 1m\n.end\n").unwrap();
    let mut f = fixture();
    f.dialogs.open.lock().unwrap().push_back(path);
    f.key(Key::O, Modifiers::COMMAND);
    assert!(matches!(f.app().dialog, Some(Dialog::ImportReport { .. })));
    assert!(
        f.harness
            .query_by_label("3 placed as symbols, 3 kept as text.")
            .is_some()
    );
    assert_eq!(
        f.app()
            .doc
            .schematic
            .components
            .iter()
            .filter(|c| c.designator.is_some())
            .count(),
        3
    );
}
