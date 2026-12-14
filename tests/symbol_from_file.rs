//! Feature 034, US2: drawing a library device with a symbol from a file.

mod common;
#[path = "common/files.rs"]
mod files;

use std::path::PathBuf;

use common::{Fixture, TempDir, fixture, settle};
use eframe::egui::{Key, Modifiers};
use egui_kittest::kittest::Queryable;
use files::{browse, click, open, params, place};
use rigelspice_core::schematic::{ComponentId, ComponentKind, ComponentParams, LibraryDevice};
use rigelspice_core::symbol::format::save;
use rigelspice_core::symbol::{Item, Pin, Point, Symbol};

fn chosen_part() -> (Fixture, ComponentId) {
    let mut f = fixture();
    let id = place(&mut f, ComponentKind::SpiceLibrary);
    open(&mut f);
    browse(&mut f, "two_parts.lib");
    click(&mut f, "divider");
    (f, id)
}

fn symbol_file(dir: &TempDir, name: &str, pins: &[&str]) -> PathBuf {
    let mut s = Symbol::new(name);
    s.pins = pins
        .iter()
        .enumerate()
        .map(|(i, &pin)| Pin {
            name: pin.to_owned(),
            at: Point::new(400 * i as i32 - 400, 300),
            show: true,
            ..Pin::default()
        })
        .collect();
    s.items = vec![Item::Rect {
        a: Point::new(-600, -300),
        b: Point::new(600, 200),
        filled: false,
    }];
    let path = dir.path().join(format!("{name}.rsym"));
    save(&s, &path).expect("saved");
    path
}

fn from_file(f: &mut Fixture, path: PathBuf) {
    f.dialogs.symbol.lock().unwrap().push_back(path);
    click(f, "From file…");
}

fn device(f: &Fixture, id: ComponentId) -> LibraryDevice {
    match params(f, id) {
        ComponentParams::SpiceLibrary(d) => d,
        other => panic!("{other:?}"),
    }
}

#[test]
fn a_file_symbol_is_assigned_by_name_kept_and_undone_in_one_step() {
    let dir = TempDir::new("symbol");
    let (mut f, id) = chosen_part();
    click(&mut f, "Gallery…");
    f.harness.get_by_label("Close");
    from_file(
        &mut f,
        symbol_file(&dir, "regulator", &["GND", "IN", "OUT"]),
    );
    // The gallery closed; the device dialog shows the symbol and its table.
    assert!(f.harness.query_by_label("Close").is_none());
    f.harness.get_by_label("Terminal 1 (GND)");
    click(&mut f, "OK");
    let drawn = device(&f, id);
    assert_eq!(
        drawn.file_symbol().expect("a file symbol").name,
        "regulator"
    );
    assert_eq!(drawn.assignment(), [2, 0, 1]);

    // Confirming the dialog again keeps the symbol, without its file.
    std::fs::remove_dir_all(dir.path()).expect("removed");
    open(&mut f);
    click(&mut f, "OK");
    assert_eq!(device(&f, id), drawn);
    f.app_mut().doc.undo();
    assert!(device(&f, id).file_symbol().is_none());
}

#[test]
fn a_file_with_another_pin_count_or_no_symbol_keeps_the_gallery_open() {
    let dir = TempDir::new("symbol");
    let (mut f, id) = chosen_part();
    click(&mut f, "Gallery…");
    from_file(&mut f, symbol_file(&dir, "two", &["a", "b"]));
    f.harness.get_by_label("two has 2 pins and the part has 3.");
    let text = dir.path().join("text.rsym");
    std::fs::write(&text, "hello").expect("written");
    from_file(&mut f, text);
    assert!(f.harness.query_by_label_contains("text.rsym").is_some());
    f.harness.get_by_label("Close");
    f.key(Key::Escape, Modifiers::NONE);
    settle(&mut f);
    click(&mut f, "OK");
    let drawn = device(&f, id);
    assert!(drawn.file_symbol().is_none() && drawn.symbol().is_none());
}
