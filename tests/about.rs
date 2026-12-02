//! Feature 017: the About dialog (contracts/ui-contract.md).

mod common;

use std::collections::BTreeSet;

use common::{
    Fixture, assert_inside, dialog_rect, drawn_texts, fixture, fixture_with_settings,
    fixture_with_size, settle, simulate, tran_results, window_rect,
};
use eframe::egui::{self, Key, Modifiers, vec2};
use egui_kittest::kittest::Queryable;
use rigelspice::app::RunState;
use rigelspice::identity::{CREDITS, Credit, CreditKind};
use rigelspice::settings::{Settings, ThemeChoice};
use rigelspice::ui::dialogs::Dialog;
use rigelspice::ui::menu::Command;

use rigelspice_core::geometry::GridPoint;
use rigelspice_core::sim::{RunOutput, RunStatus, SimError};

const TITLE: &str = "About RigelSpice";

fn open_from_menu(f: &mut Fixture) {
    f.harness.get_by_label("Help").click();
    f.frames(2);
    f.harness.get_by_label(TITLE).click();
    settle(f);
}

fn open(f: &mut Fixture) {
    f.app_mut()
        .execute(&egui::Context::default(), Command::About);
    settle(f);
}

fn is_open(f: &Fixture) -> bool {
    matches!(f.app().dialog, Some(Dialog::About))
}

/// The line that names a credit.
fn heading(credit: &Credit) -> String {
    format!("{} — {}", credit.name, credit.license)
}

#[test]
fn the_help_menu_lists_about_between_the_manual_and_the_version() {
    let mut f = fixture();
    f.harness.get_by_label("Help").click();
    f.frames(2);
    let version = format!("RigelSpice {}", env!("CARGO_PKG_VERSION"));
    let y = |label: &str| f.harness.get_by_label(label).rect().top();
    assert!(y("User Manual F1") < y(TITLE));
    assert!(y(TITLE) < y(&version));
}

#[test]
fn the_dialog_credits_the_author_and_states_version_and_license() {
    let mut f = fixture();
    open_from_menu(&mut f);
    assert!(is_open(&f));
    let version = format!("RigelSpice {}", env!("CARGO_PKG_VERSION"));
    for label in [
        TITLE,
        version.as_str(),
        "A schematic editor and frontend for the ngspice circuit simulator",
        "Author: Julio C. B. Gardona",
        "License: GPL-3.0-or-later",
    ] {
        assert!(f.harness.query_by_label(label).is_some(), "{label}");
    }
}

#[test]
fn the_icon_is_shown_beside_the_name_inside_the_dialog() {
    let mut f = fixture_with_size(640.0, 420.0);
    open(&mut f);
    let icon = f.harness.get_by_label("RigelSpice icon").rect();
    let version = format!("RigelSpice {}", env!("CARGO_PKG_VERSION"));
    let name = f.harness.get_by_label(&version).rect();
    assert_eq!(icon.size(), vec2(64.0, 64.0));
    assert!(icon.right() <= name.left(), "{icon:?} {name:?}");
    let dialog = dialog_rect(&f, Dialog::About.area_id());
    assert_inside(dialog, icon, "icon");
    assert_inside(dialog, name, "name");
}

#[test]
fn close_closes_the_dialog() {
    let mut f = fixture();
    open_from_menu(&mut f);
    f.harness.get_by_label("Close").click();
    f.frames(2);
    assert!(f.app().dialog.is_none());
}

#[test]
fn escape_closes_it_and_leaves_the_work_unchanged() {
    let mut f = fixture();
    simulate(&mut f, tran_results());
    f.app_mut()
        .execute(&egui::Context::default(), Command::SelectAll);
    f.key(Key::L, Modifiers::NONE);
    settle(&mut f);
    let tool = f.app().canvas.tool.clone();
    let selection = f.app().canvas.selection.clone();
    let schematic = f.app().doc.schematic.clone();
    let dirty = f.app().doc.is_dirty();
    let results = f.app().last_success.clone();
    assert!(!selection.is_empty());

    open(&mut f);
    f.key(Key::Escape, Modifiers::NONE);

    assert!(f.app().dialog.is_none());
    assert_eq!(f.app().canvas.tool, tool);
    assert_eq!(f.app().canvas.selection, selection);
    assert_eq!(f.app().doc.schematic, schematic);
    assert_eq!(f.app().doc.is_dirty(), dirty);
    assert_eq!(f.app().last_success, results);
}

#[test]
fn clicks_and_shortcuts_do_not_edit_the_circuit_behind_it() {
    let mut f = fixture();
    simulate(&mut f, tran_results());
    f.app_mut()
        .execute(&egui::Context::default(), Command::SelectAll);
    let schematic = f.app().doc.schematic.clone();
    let at = f.grid_to_screen(GridPoint::new(2, 2));
    open(&mut f);
    f.key(Key::Delete, Modifiers::NONE);
    f.click_at(at);
    settle(&mut f);
    assert_eq!(f.app().doc.schematic, schematic);
    assert!(is_open(&f));
}

#[test]
fn a_run_that_fails_meanwhile_does_not_replace_the_dialog() {
    let mut f = fixture();
    simulate(&mut f, tran_results());
    let mut statuses = vec![RunStatus::Running; 40];
    statuses.push(RunStatus::Failed(
        RunOutput::default().into(),
        SimError::Exit { code: Some(1) },
    ));
    f.sim.script(statuses);
    f.key(Key::F5, Modifiers::NONE);
    if f.harness.query_by_label("Run anyway").is_some() {
        f.harness.get_by_label("Run anyway").click();
    }
    f.frames(2);
    assert!(matches!(f.app().run_state, RunState::Running));
    open(&mut f);
    for _ in 0..60 {
        f.harness.step();
    }
    assert!(is_open(&f));
    assert!(matches!(f.app().run_state, RunState::Failed(_)));
}

#[test]
fn the_dialog_stays_inside_a_small_window_with_large_text_in_both_themes() {
    for theme in [ThemeChoice::Light, ThemeChoice::Dark] {
        let mut f = fixture_with_settings(Settings {
            theme,
            ..Settings::default()
        });
        f.harness.set_size(vec2(640.0, 420.0));
        f.harness.ctx.all_styles_mut(|style| {
            for font in style.text_styles.values_mut() {
                font.size *= 1.5;
            }
        });
        open(&mut f);
        settle(&mut f);
        let rect = dialog_rect(&f, Dialog::About.area_id());
        assert_inside(window_rect(&f), rect, "about dialog");
        let close = f.harness.get_by_label("Close").rect();
        assert_inside(window_rect(&f), close, "Close");
    }
}

#[test]
fn every_component_is_shown_in_order() {
    let mut f = fixture();
    open(&mut f);
    // The panel of the editor has the same title, so look for the one inside the dialog.
    let dialog = dialog_rect(&f, Dialog::About.area_id());
    let mut above = f
        .harness
        .query_all_by_label("Components")
        .map(|node| node.rect())
        .find(|rect| dialog.contains_rect(*rect))
        .expect("the heading of the list")
        .top();
    for credit in CREDITS {
        let name = f.harness.get_by_label(&heading(credit)).rect().top();
        let role = f.harness.get_by_label(credit.role).rect().top();
        assert!(above < name && name < role, "{}", credit.name);
        above = role;
    }
    for name in ["ngspice", "Noto Sans"] {
        assert!(CREDITS.iter().any(|c| c.name == name), "{name}");
    }
}

#[test]
fn the_last_component_can_be_scrolled_into_view() {
    let mut f = fixture_with_size(640.0, 420.0);
    open(&mut f);
    let over = dialog_rect(&f, Dialog::About.area_id()).center();
    f.harness.event(egui::Event::PointerMoved(over));
    f.harness.event(egui::Event::MouseWheel {
        unit: egui::MouseWheelUnit::Point,
        delta: vec2(0.0, -4000.0),
        modifiers: Modifiers::NONE,
        phase: egui::TouchPhase::Move,
        source: egui::MouseWheelSource::Wheel,
    });
    f.frames(40);
    let last = CREDITS.last().expect("credits");
    let role = f.harness.get_by_label(last.role).rect();
    let dialog = dialog_rect(&f, Dialog::About.area_id());
    let close = f.harness.get_by_label("Close").rect();
    assert_inside(dialog, role, "last role");
    assert!(role.bottom() <= close.top(), "{role:?} {close:?}");
    assert_inside(window_rect(&f), close, "Close");
}

#[test]
fn nothing_mentions_qucs() {
    let mut f = fixture();
    open(&mut f);
    let texts = drawn_texts(&f).into_iter().map(|(text, _)| text);
    let fields = CREDITS
        .iter()
        .flat_map(|c| [c.name, c.role, c.license].map(str::to_owned));
    for text in texts.chain(fields) {
        assert!(!text.to_lowercase().contains("qucs"), "{text}");
    }
}

#[test]
fn every_credit_is_complete_and_named_once() {
    let mut names = BTreeSet::new();
    for c in CREDITS {
        assert!(!c.name.is_empty() && !c.role.is_empty() && !c.license.is_empty());
        assert!(names.insert(c.name), "{} twice", c.name);
    }
}

/// The names of the direct dependencies of a manifest, without those for tests and builds.
fn dependencies(manifest: &str) -> Vec<String> {
    let mut names = Vec::new();
    let mut listing = false;
    for line in manifest.lines().map(str::trim) {
        if let Some(table) = line.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
            let runtime = table == "dependencies"
                || (table.starts_with("target.") && table.ends_with(".dependencies"));
            listing = runtime;
            // A dependency written as a table of its own.
            let own = table.strip_prefix("dependencies.").or_else(|| {
                table
                    .starts_with("target.")
                    .then(|| table.split_once(".dependencies.").map(|(_, name)| name))
                    .flatten()
            });
            names.extend(own.map(str::to_owned));
        } else if listing
            && !line.starts_with('#')
            && let Some((name, _)) = line.split_once('=')
        {
            names.push(name.trim().to_owned());
        }
    }
    names
}

#[test]
fn the_manifest_scan_knows_every_form() {
    let manifest = "[dependencies]\n# a = 1\nb = \"1\"\n[dependencies.c]\nversion = \"1\"\n\
                    [target.'cfg(unix)'.dependencies]\nd = { version = \"1\" }\n\
                    [target.'cfg(unix)'.dependencies.e]\n[dev-dependencies]\nf = \"1\"\n\
                    [build-dependencies.g]\n";
    assert_eq!(dependencies(manifest), ["b", "c", "d", "e"]);
}

#[test]
fn the_credited_libraries_are_the_direct_dependencies() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let direct: BTreeSet<String> = ["Cargo.toml", "crates/rigelspice-core/Cargo.toml"]
        .iter()
        .flat_map(|path| dependencies(&std::fs::read_to_string(root.join(path)).expect(path)))
        .filter(|name| name != "rigelspice-core")
        .collect();
    assert!(!direct.is_empty());
    let credited: BTreeSet<String> = CREDITS
        .iter()
        .filter(|c| c.kind == CreditKind::Library)
        .map(|c| c.name.to_owned())
        .collect();
    assert_eq!(credited, direct);
}
