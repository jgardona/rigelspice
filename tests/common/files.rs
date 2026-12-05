//! Helpers for the tests of the file components (feature 023).

#![allow(dead_code)] // reason: each test binary uses a different subset of these helpers.

use std::path::PathBuf;
use std::time::{Duration, Instant};

use eframe::egui;
use egui_kittest::kittest::Queryable;
use rigelspice_core::geometry::{GridPoint, Orientation};
use rigelspice_core::schematic::edit::place_component;
use rigelspice_core::schematic::{ComponentId, ComponentKind, ComponentParams};

use super::common::{Fixture, settle};

/// Where the component of a test is placed.
pub const AT: GridPoint = GridPoint::new(10, 10);

/// A test model of the core.
pub fn model(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("crates/rigelspice-core/tests/data/external")
        .join(name)
}

/// Places a component of `kind` at [`AT`].
pub fn place(f: &mut Fixture, kind: ComponentKind) -> ComponentId {
    let id = f
        .app_mut()
        .doc
        .apply(|s| place_component(s, kind, AT, Orientation::default()));
    f.frames(2);
    id
}

/// Opens the popup of the component at [`AT`].
pub fn open(f: &mut Fixture) {
    // Long enough after an earlier click that this is a double click of its own.
    f.frames(30);
    let pos = f.grid_to_screen(AT);
    f.double_click_at(pos);
    assert!(f.app().file_component_dialog.is_some(), "popup opened");
    wait_for_file(f);
}

/// Waits until the popup has read its file.
pub fn wait_for_file(f: &mut Fixture) {
    let start = Instant::now();
    while f
        .app()
        .file_component_dialog
        .as_ref()
        .is_some_and(|d| d.is_reading())
    {
        assert!(start.elapsed() < Duration::from_secs(30), "file not read");
        std::thread::sleep(Duration::from_millis(5));
        f.frames(1);
    }
    f.frames(1);
    settle(f);
}

pub fn click(f: &mut Fixture, label: &str) {
    f.harness.get_by_label(label).click();
    settle(f);
}

/// Types into the field with this label.
pub fn type_in(f: &mut Fixture, label: &str, text: &str) {
    f.harness.get_by_label(label).focus();
    f.frames(1);
    f.key(egui::Key::A, egui::Modifiers::COMMAND);
    if text.is_empty() {
        f.key(egui::Key::Backspace, egui::Modifiers::NONE);
    } else {
        f.harness.event(egui::Event::Text(text.to_owned()));
    }
    settle(f);
}

/// Chooses `file` with **Browse…**.
pub fn browse(f: &mut Fixture, file: &str) {
    f.dialogs.model.lock().unwrap().push_back(model(file));
    click(f, "Browse…");
    wait_for_file(f);
}

pub fn params(f: &Fixture, id: ComponentId) -> ComponentParams {
    f.app()
        .doc
        .schematic
        .component(id)
        .expect("placed")
        .params
        .clone()
}
