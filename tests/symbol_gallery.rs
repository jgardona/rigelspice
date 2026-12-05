//! Feature 023, US4: choosing a gallery symbol and assigning pins.

mod common;
#[path = "common/files.rs"]
mod files;

use common::{Fixture, fixture, settle};
use eframe::egui::{Key, Modifiers};
use egui_kittest::kittest::{NodeT, Queryable};
use files::{browse, click, open, params, place};
use rigelspice_core::gallery::SYMBOLS;
use rigelspice_core::schematic::{ComponentId, ComponentKind, ComponentParams};

fn chosen_part() -> (Fixture, ComponentId) {
    let mut f = fixture();
    let id = place(&mut f, ComponentKind::SpiceLibrary);
    open(&mut f);
    browse(&mut f, "two_parts.lib");
    click(&mut f, "divider");
    (f, id)
}

fn symbol_of(f: &Fixture, id: ComponentId) -> Option<(&'static str, Vec<usize>)> {
    let ComponentParams::SpiceLibrary(device) = params(f, id) else {
        panic!("kind");
    };
    device
        .symbol()
        .map(|s| (s.id, device.assignment().to_vec()))
}

#[test]
fn only_fitting_symbols_and_the_box_are_offered() {
    let (mut f, _) = chosen_part();
    // Some titles are also names of panel items, so the gallery adds to what is there.
    let count = |f: &Fixture, title: &str| f.harness.query_all_by_label(title).count();
    let before: Vec<usize> = SYMBOLS.iter().map(|s| count(&f, s.title)).collect();
    click(&mut f, "Gallery…");
    for (symbol, before) in SYMBOLS.iter().zip(before) {
        let offered = usize::from(symbol.terminals.len() == 3);
        assert_eq!(count(&f, symbol.title), before + offered, "{}", symbol.id);
    }
    f.key(Key::Escape, Modifiers::NONE);
    settle(&mut f);
    assert!(
        f.app().file_component_dialog.is_some(),
        "only the gallery closed"
    );
}

#[test]
fn a_symbol_is_chosen_by_keyboard_assigned_and_undone_in_one_step() {
    let (mut f, id) = chosen_part();
    click(&mut f, "Gallery…");
    f.key(Key::ArrowRight, Modifiers::NONE);
    f.key(Key::Enter, Modifiers::NONE);
    settle(&mut f);
    f.harness.get_by_label("Terminal 1");
    click(&mut f, "OK");
    let (_, assignment) = symbol_of(&f, id).expect("a symbol");
    assert_eq!(assignment, [0, 1, 2]);
    f.app_mut().doc.undo();
    assert_eq!(symbol_of(&f, id), None);
    assert!(params(&f, id).external_definition().is_none());
}

#[test]
fn a_doubled_pin_is_named_and_not_accepted() {
    let (mut f, id) = chosen_part();
    click(&mut f, "Gallery…");
    click(&mut f, "Triac");
    f.app_mut()
        .file_component_dialog
        .as_mut()
        .expect("open")
        .assignment[1] = Some(0);
    settle(&mut f);
    f.harness.get_by_label_contains("pin 'in' must be assigned");
    assert!(f.harness.get_by_label("OK").accesskit_node().is_disabled());
    assert_eq!(symbol_of(&f, id), None);
}
