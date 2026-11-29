//! Feature 006, US1: the Help menu and the online manual (contracts/ui.md).

mod common;

use common::{Fixture, assert_inside, dialog_rect, fixture, settle, window_rect};
use eframe::egui::{self, Key, Modifiers, OutputCommand};
use egui_kittest::kittest::Queryable;
use rigelspice::ui::dialogs::Dialog;
use rigelspice_core::geometry::GridPoint;

const ADDRESS: &str = "https://github.com/jgardona/rigelspice/blob/master/docs/manual/README.md";

fn opened(f: &Fixture) -> Vec<String> {
    f.browser.opened.lock().unwrap().clone()
}

fn open_help(f: &mut Fixture) {
    f.harness.get_by_label("Help").click();
    f.frames(2);
}

fn choose_user_manual(f: &mut Fixture) {
    open_help(f);
    f.harness.get_by_label("User Manual F1").click();
    f.frames(2);
}

/// A fixture whose browser fails, with the failure dialog open.
fn failed() -> Fixture {
    let mut f = fixture();
    *f.browser.failure.lock().unwrap() = Some("no browser here".to_owned());
    f.key(Key::F1, Modifiers::NONE);
    settle(&mut f);
    f
}

/// The texts copied to the clipboard during the next frames.
fn copied(f: &mut Fixture) -> Vec<String> {
    let mut out = Vec::new();
    for _ in 0..4 {
        f.harness.step();
        for command in &f.harness.output().platform_output.commands {
            if let OutputCommand::CopyText(text) = command {
                out.push(text.clone());
            }
        }
    }
    out
}

#[test]
fn the_help_menu_opens_the_online_manual() {
    let mut f = fixture();
    choose_user_manual(&mut f);
    assert_eq!(opened(&f), [ADDRESS]);
    assert_eq!(
        f.app().status_text(),
        format!("Opening the user manual: {ADDRESS}")
    );
    assert!(f.app().dialog.is_none());
}

#[test]
fn f1_opens_the_online_manual() {
    let mut f = fixture();
    f.key(Key::F1, Modifiers::NONE);
    assert_eq!(opened(&f), [ADDRESS]);
}

#[test]
fn f1_works_while_a_text_is_typed() {
    let mut f = fixture();
    let at = f.grid_to_screen(GridPoint::new(10, 10));
    f.key(Key::L, Modifiers::NONE);
    f.click_at(at);
    settle(&mut f);
    assert!(f.app().canvas.label_prompt.is_some());
    f.key(Key::F1, Modifiers::NONE);
    assert_eq!(opened(&f), [ADDRESS]);
}

#[test]
fn f1_does_nothing_while_a_dialog_is_open() {
    let mut f = fixture();
    f.app_mut().dialog = Some(Dialog::Netlist(String::new()));
    settle(&mut f);
    f.key(Key::F1, Modifiers::NONE);
    assert!(opened(&f).is_empty());
}

#[test]
fn the_help_menu_shows_the_installed_version() {
    let mut f = fixture();
    open_help(&mut f);
    let version = format!("RigelSpice {}", env!("CARGO_PKG_VERSION"));
    assert!(f.harness.query_by_label(&version).is_some(), "{version}");
}

#[test]
fn a_failure_shows_the_reason_and_the_address() {
    let f = failed();
    let Some(dialog @ Dialog::ManualAddress { url, reason }) = &f.app().dialog else {
        panic!("no address dialog: {:?}", f.app().dialog);
    };
    assert_eq!(url, ADDRESS);
    assert_eq!(reason, "no browser here");
    let rect = dialog_rect(&f, dialog.area_id());
    assert_inside(window_rect(&f), rect, "address dialog");
    assert!(rect.width() >= 420.0, "{} wide", rect.width());
    assert!(
        f.harness
            .query_by_label("Cannot open the user manual")
            .is_some()
    );
    assert!(
        f.harness
            .query_by_label_contains("no browser here")
            .is_some()
    );
    assert!(!f.app().status_text().contains("Opening"));
}

#[test]
fn copy_address_copies_it_and_keeps_the_dialog() {
    let mut f = failed();
    f.harness.get_by_label("Copy address").click();
    assert_eq!(copied(&mut f), [ADDRESS]);
    assert!(matches!(f.app().dialog, Some(Dialog::ManualAddress { .. })));
}

#[test]
fn ok_and_escape_close_the_dialog() {
    let mut f = failed();
    f.harness.get_by_label("OK").click();
    f.frames(2);
    assert!(f.app().dialog.is_none());

    let mut f = failed();
    f.key(egui::Key::Escape, Modifiers::NONE);
    assert!(f.app().dialog.is_none());
}
