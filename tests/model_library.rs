//! Choosing library parts in the parameter popup (feature 010, contracts/ui.md).

mod common;

use std::sync::Arc;

use common::{
    Fixture, assert_inside, dialog_rect, fixture, fixture_with_size, settle, wait_for_library,
    window_rect,
};
use eframe::egui::accesskit::{Role, Toggled};
use eframe::egui::{self, Key, Modifiers, OutputCommand};
use egui_kittest::kittest::{NodeT, Queryable};
use rigelspice::app::library::LibraryHandle;
use rigelspice::settings::ThemeChoice;
use rigelspice_core::geometry::{GridPoint, Orientation};
use rigelspice_core::library::ModelLibrary;
use rigelspice_core::schematic::TextOrigin;
use rigelspice_core::schematic::edit::{add_text_block, place_component};
use rigelspice_core::schematic::{
    ComponentId, ComponentKind, ComponentParams, LibraryPart, PartFields,
};

const AT: GridPoint = GridPoint::new(10, 10);
const NO_CHOICE: &str = "choose a part from the list or type a model name";

/// A fixture with the library read and one component of `kind` at [`AT`].
fn placed(mut f: Fixture, kind: ComponentKind) -> (Fixture, ComponentId) {
    wait_for_library(&mut f);
    let id = f
        .app_mut()
        .doc
        .apply(|s| place_component(s, kind, AT, Orientation::default()));
    f.frames(2);
    (f, id)
}

fn diode() -> (Fixture, ComponentId) {
    placed(fixture(), ComponentKind::Diode)
}

fn open(f: &mut Fixture) {
    // Long enough after an earlier click that this is a double click of its own.
    f.frames(30);
    let pos = f.grid_to_screen(AT);
    f.double_click_at(pos);
    assert!(f.app().param_dialog.is_some(), "popup opened");
    settle(f);
}

fn click(f: &mut Fixture, label: &str) {
    f.harness.get_by_label(label).click();
    settle(f);
}

/// Clicks a row of the list, which may first have to be scrolled to.
fn click_row(f: &mut Fixture, name: &str) {
    f.harness.get_by_label(name).scroll_to_me();
    settle(f);
    click(f, name);
}

/// Whether anything is shown under `label`; a field and the label before it count once.
fn shown(f: &Fixture, label: &str) -> bool {
    f.harness.query_all_by_label(label).next().is_some()
}

fn type_into(f: &mut Fixture, field: &str, text: &str) {
    f.harness
        .get_by_role_and_label(Role::TextInput, field)
        .focus();
    f.frames(2);
    f.harness
        .get_by_role_and_label(Role::TextInput, field)
        .type_text(text);
    settle(f);
}

fn ok_disabled(f: &Fixture) -> bool {
    f.harness.get_by_label("OK").accesskit_node().is_disabled()
}

fn selected(f: &Fixture, row: &str) -> bool {
    f.harness.get_by_label(row).accesskit_node().toggled() == Some(Toggled::True)
}

fn library() -> ModelLibrary {
    ModelLibrary::bundled().expect("the built-in library loads")
}

fn params(f: &Fixture, id: ComponentId) -> ComponentParams {
    f.app().doc.schematic.component(id).unwrap().params.clone()
}

fn used(f: &Fixture, id: ComponentId) -> Option<(String, String)> {
    params(f, id)
        .library_part()
        .map(|p| (p.library().to_owned(), p.name().to_owned()))
}

fn chosen(f: &Fixture) -> Option<String> {
    let dialog = f.app().param_dialog.as_ref().expect("a popup");
    dialog.part.as_ref().map(|p| p.name().to_owned())
}

/// Opens the popup, chooses "External", searches `name` and clicks its row.
fn choose(f: &mut Fixture, name: &str) {
    open(f);
    click(f, "External");
    type_into(f, "Search parts", name);
    click(f, name);
}

#[test]
fn the_list_appears_under_external_and_holds_only_matching_parts() {
    let (mut f, _) = diode();
    open(&mut f);
    assert!(!shown(&f, "Search parts"));
    assert!(!shown(&f, "Group Diodes"));
    click(&mut f, "External");
    for label in [
        "Search parts",
        "Clear",
        "Group Diodes",
        "Group GeDiodes",
        "Model name",
    ] {
        assert!(shown(&f, label), "{label}");
    }
    // Libraries without general-purpose diodes are not listed.
    for label in ["Group NMOSFETs", "Group Z-Diodes", "Group LEDs"] {
        assert!(!shown(&f, label), "{label}");
    }
    assert!(!shown(&f, "1N4148"), "groups start closed");
    click(&mut f, "Group Diodes");
    assert!(shown(&f, "1N4148"));
    click(&mut f, "Group Diodes");
    assert!(!shown(&f, "1N4148"));
}

#[test]
fn a_search_filters_by_name_and_clearing_restores_the_groups() {
    let (mut f, _) = diode();
    open(&mut f);
    click(&mut f, "External");
    assert!(
        f.harness
            .get_by_label("Clear")
            .accesskit_node()
            .is_disabled()
    );
    click(&mut f, "Group GeDiodes");
    type_into(&mut f, "Search parts", "1n4148");
    assert!(shown(&f, "Group Diodes"));
    assert!(shown(&f, "1N4148"));
    assert!(!shown(&f, "Group GeDiodes"));
    type_into(&mut f, "Search parts", "zzzz");
    assert!(shown(&f, "No part matches"));
    click(&mut f, "Clear");
    assert!(!shown(&f, "No part matches"));
    assert!(shown(&f, "Group Diodes"));
    assert!(!shown(&f, "1N4148"), "the group is closed as before");
    assert!(shown(&f, "OA1154Q"), "the opened group is open again");
}

#[test]
fn choosing_a_part_fills_the_model_name_and_applies_as_one_step() {
    let (mut f, id) = diode();
    let before = params(&f, id);
    choose(&mut f, "1N4148");
    assert!(selected(&f, "1N4148"));
    assert_eq!(chosen(&f).as_deref(), Some("1N4148"));
    assert_eq!(
        f.app().param_dialog.as_ref().unwrap().model_name,
        "Diodes_1N4148"
    );
    assert!(shown(&f, "1N4148 · Diodes"));
    assert!(shown(&f, "universal silicon switching diode"));
    assert!(!shown(&f, NO_CHOICE));
    click(&mut f, "OK");
    assert!(f.app().param_dialog.is_none());
    assert_eq!(used(&f, id), Some(("Diodes".into(), "1N4148".into())));
    assert_eq!(params(&f, id).main_value(), "1N4148");
    // One undo step restores everything.
    f.key(Key::Z, Modifiers::COMMAND);
    assert_eq!(params(&f, id), before);
}

#[test]
fn cancel_changes_nothing() {
    let (mut f, id) = diode();
    let before = params(&f, id);
    choose(&mut f, "1N4148");
    click(&mut f, "Cancel");
    assert_eq!(params(&f, id), before);
    // No step was added: the last one is still the placing of the diode.
    assert!(f.app_mut().doc.undo());
    assert!(f.app().doc.schematic.component(id).is_none());
}

#[test]
fn the_keyboard_moves_through_the_list_and_chooses() {
    let (mut f, _) = diode();
    open(&mut f);
    click(&mut f, "External");
    // Clicking a group gives the list the keyboard.
    click(&mut f, "Group Diodes");
    f.key(Key::ArrowDown, Modifiers::NONE);
    f.key(Key::Enter, Modifiers::NONE);
    settle(&mut f);
    assert_eq!(chosen(&f).as_deref(), Some("1N4148"));
    f.key(Key::ArrowUp, Modifiers::NONE);
    f.key(Key::Enter, Modifiers::NONE);
    settle(&mut f);
    assert!(!shown(&f, "1N4148"), "Enter closed the group");
    assert!(f.app().param_dialog.is_some());
}

#[test]
fn typing_a_model_name_drops_the_part() {
    let (mut f, id) = diode();
    choose(&mut f, "1N4148");
    let field = f.app_mut().param_dialog.as_mut().unwrap();
    field.model_name.clear();
    settle(&mut f);
    assert_eq!(chosen(&f).as_deref(), Some("1N4148"), "no typing yet");
    type_into(&mut f, "Model name", "own");
    assert_eq!(chosen(&f), None);
    assert!(!shown(&f, "1N4148 · Diodes"));
    click(&mut f, "OK");
    assert_eq!(used(&f, id), None);
    assert_eq!(params(&f, id).external_model().unwrap().as_str(), "own");
}

#[test]
fn an_empty_external_choice_is_explained_and_not_accepted() {
    let (mut f, _) = diode();
    open(&mut f);
    click(&mut f, "External");
    assert!(shown(&f, NO_CHOICE));
    assert!(ok_disabled(&f));
    assert!(
        f.harness
            .query_by_label_contains("must not be empty")
            .is_none()
    );
}

#[test]
fn the_used_part_is_selected_and_in_view_when_the_popup_opens() {
    let (mut f, id) = diode();
    let last = library()
        .group("Diodes")
        .unwrap()
        .parts
        .iter()
        .rev()
        .find(|e| e.part.symbol() == ComponentKind::Diode.part_symbol().unwrap())
        .unwrap()
        .part
        .clone();
    f.app_mut().doc.apply(|s| {
        s.component_mut(id)
            .unwrap()
            .params
            .set_library_part(Arc::clone(&last))
            .unwrap();
    });
    open(&mut f);
    assert!(selected(&f, last.name()));
    let row = f.harness.get_by_label(last.name()).rect();
    let dialog = dialog_rect(&f, egui::Id::unique("param_dialog"));
    assert_inside(dialog, row, "the selected row");
}

#[test]
fn built_in_returns_to_the_model_fields() {
    let (mut f, id) = diode();
    choose(&mut f, "1N4148");
    click(&mut f, "OK");
    open(&mut f);
    assert!(!shown(&f, "IS"));
    click(&mut f, "Built-in");
    assert!(shown(&f, "IS"));
    click(&mut f, "OK");
    assert_eq!(
        params(&f, id),
        ComponentParams::defaults(ComponentKind::Diode)
    );
    f.key(Key::Z, Modifiers::COMMAND);
    assert_eq!(used(&f, id), Some(("Diodes".into(), "1N4148".into())));
}

#[test]
fn the_popup_says_when_the_library_is_not_read_yet() {
    let mut f = fixture();
    f.app_mut().library = LibraryHandle::never();
    let id = f
        .app_mut()
        .doc
        .apply(|s| place_component(s, ComponentKind::Diode, AT, Orientation::default()));
    f.frames(2);
    open(&mut f);
    click(&mut f, "External");
    assert!(shown(&f, "Loading library…"));
    assert!(!shown(&f, "Group Diodes"));
    // A typed name can still be applied.
    type_into(&mut f, "Model name", "own");
    click(&mut f, "OK");
    assert_eq!(params(&f, id).external_model().unwrap().as_str(), "own");
}

/// The part `1N4148` with other content, or under a name the library does not have.
fn other_part(name: &str) -> Arc<LibraryPart> {
    let part = library().entry("Diodes", "1N4148").unwrap().part.clone();
    let mut definition = part.definition().to_vec();
    definition.insert(0, "* another".to_owned());
    Arc::new(
        LibraryPart::new(PartFields {
            library: "Diodes".into(),
            name: name.into(),
            symbol: part.symbol(),
            form: part.form(),
            model: part.model().as_str().into(),
            nodes: part.nodes().iter().map(|n| n.as_str().into()).collect(),
            instance: String::new(),
            definition,
        })
        .unwrap(),
    )
}

#[test]
fn a_part_that_differs_or_is_missing_is_reported_and_kept() {
    for (name, note) in [
        (
            "1N4148",
            "The library's part differs from the one saved with this circuit.",
        ),
        (
            "GONE",
            "This part is not in the library; the circuit keeps its own copy.",
        ),
    ] {
        let (mut f, id) = diode();
        let saved = other_part(name);
        f.app_mut().doc.apply(|s| {
            s.component_mut(id)
                .unwrap()
                .params
                .set_library_part(Arc::clone(&saved))
                .unwrap();
        });
        open(&mut f);
        assert!(shown(&f, note), "{name}");
        click(&mut f, "OK");
        assert_eq!(params(&f, id).library_part(), Some(&saved), "{name}");
    }
}

#[test]
fn the_popup_fits_a_small_window_in_both_themes() {
    for theme in [ThemeChoice::Dark, ThemeChoice::Light] {
        let (mut f, _) = placed(fixture_with_size(640.0, 420.0), ComponentKind::Diode);
        f.app_mut().settings.theme = theme;
        f.app_mut().canvas.fit_request = true;
        f.frames(3);
        choose(&mut f, "1N4148");
        let window = window_rect(&f);
        let dialog = dialog_rect(&f, egui::Id::unique("param_dialog"));
        assert_inside(window, dialog, "the popup");
        for button in ["OK", "Cancel"] {
            assert_inside(dialog, f.harness.get_by_label(button).rect(), button);
        }
    }
}

const SHOW: &str = "Show model";
const WINDOW: &str = "model_window";

/// The text of the code box called `name` in the model window.
fn code(f: &Fixture, name: &str) -> Option<String> {
    f.harness
        .query_by_role_and_label(Role::MultilineTextInput, name)
        .map(|n| n.accesskit_node().value().expect("a text"))
}

/// Chooses `name` and opens the window with its model code.
fn show_model(f: &mut Fixture, name: &str) {
    choose(f, name);
    // In a small window the button is below the fold; the popup scrolls to what gets the focus.
    f.harness.get_by_label(SHOW).focus();
    settle(f);
    click(f, SHOW);
    assert!(shown(f, "Close"), "the model window");
}

#[test]
fn the_model_can_be_shown_only_for_a_chosen_part() {
    let (mut f, _) = diode();
    open(&mut f);
    assert!(!shown(&f, SHOW));
    click(&mut f, "External");
    assert!(f.harness.get_by_label(SHOW).accesskit_node().is_disabled());
    type_into(&mut f, "Search parts", "1N4148");
    click(&mut f, "1N4148");
    assert!(!f.harness.get_by_label(SHOW).accesskit_node().is_disabled());
}

#[test]
fn the_window_shows_the_description_and_the_spice_code_only() {
    let (mut f, _) = diode();
    show_model(&mut f, "1N4148");
    assert!(shown(&f, "Diodes / 1N4148"));
    assert!(shown(&f, "universal silicon switching diode"));
    assert!(shown(&f, "SPICE"));
    assert!(!shown(&f, "Qucs"), "the code of Qucs-S is not shown");
    assert!(
        f.harness
            .query_by_label_contains("before March 2007")
            .is_some(),
        "the correction note"
    );
    let spice = code(&f, "SPICE code").unwrap();
    assert!(spice.starts_with(".MODEL Diodes_1N4148 D ("), "{spice}");
}

#[test]
fn the_code_carries_the_name_the_netlist_will_use() {
    let (mut f, _) = diode();
    f.app_mut().doc.apply(|s| {
        add_text_block(
            s,
            GridPoint::new(30, 10),
            ".model Diodes_1N4148 D",
            TextOrigin::User,
        );
    });
    show_model(&mut f, "1N4148");
    let spice = code(&f, "SPICE code").unwrap();
    assert!(spice.contains(".MODEL Diodes_1N4148_2 D ("), "{spice}");
}

#[test]
fn a_part_missing_from_the_library_shows_its_saved_code() {
    let (mut f, id) = diode();
    let saved = other_part("GONE");
    f.app_mut().doc.apply(|s| {
        s.component_mut(id)
            .unwrap()
            .params
            .set_library_part(Arc::clone(&saved))
            .unwrap();
    });
    open(&mut f);
    click(&mut f, SHOW);
    assert!(shown(&f, "Diodes / GONE"));
    assert!(code(&f, "SPICE code").unwrap().starts_with("* another"));
}

#[test]
fn the_code_can_be_copied_but_not_changed() {
    let (mut f, _) = diode();
    show_model(&mut f, "1N4148");
    let before = code(&f, "SPICE code").unwrap();
    let field = |f: &Fixture| {
        f.harness
            .get_by_role_and_label(Role::MultilineTextInput, "SPICE code")
            .focus();
    };
    field(&f);
    f.frames(2);
    f.harness
        .get_by_role_and_label(Role::MultilineTextInput, "SPICE code")
        .type_text("typed");
    f.frames(2);
    assert_eq!(code(&f, "SPICE code").as_deref(), Some(before.as_str()));
    field(&f);
    f.frames(2);
    f.key(Key::A, Modifiers::COMMAND);
    f.harness.event(egui::Event::Copy);
    let mut copied = None;
    for _ in 0..4 {
        f.harness.step();
        for command in &f.harness.output().platform_output.commands {
            if let OutputCommand::CopyText(text) = command {
                copied = Some(text.clone());
            }
        }
    }
    assert_eq!(copied.as_deref(), Some(before.as_str()));
}

#[test]
fn long_lines_are_wrapped_within_the_window() {
    for size in [(1280.0, 820.0), (640.0, 420.0)] {
        let (mut f, _) = placed(fixture_with_size(size.0, size.1), ComponentKind::Diode);
        show_model(&mut f, "1N4148");
        let spice = code(&f, "SPICE code").unwrap();
        // One long line, which no window is wide enough for.
        assert_eq!(spice.lines().count(), 1, "{spice}");
        let field = f
            .harness
            .get_by_role_and_label(Role::MultilineTextInput, "SPICE code")
            .rect();
        let dialog = dialog_rect(&f, egui::Id::unique(WINDOW));
        assert!(
            field.left() >= dialog.left() && field.right() <= dialog.right(),
            "{field:?} in {dialog:?}"
        );
        assert!(field.height() > 40.0, "shown on several rows: {field:?}");
    }
}

#[test]
fn close_and_escape_leave_the_popup_as_it_was() {
    for escape in [false, true] {
        let (mut f, id) = diode();
        let before = params(&f, id);
        choose(&mut f, "1N4148");
        f.app_mut().param_dialog.as_mut().unwrap().designator = "D9".into();
        f.frames(2);
        let dialog = f.app().param_dialog.clone().unwrap();
        click(&mut f, SHOW);
        if escape {
            f.key(Key::Escape, Modifiers::NONE);
            settle(&mut f);
        } else {
            click(&mut f, "Close");
        }
        assert!(!shown(&f, "Close"), "escape: {escape}");
        let after = f.app().param_dialog.as_ref().expect("the popup stays");
        assert_eq!(after.designator, dialog.designator);
        assert_eq!(after.part, dialog.part);
        assert_eq!(params(&f, id), before);
        // A second Escape closes the popup.
        f.key(Key::Escape, Modifiers::NONE);
        assert!(f.app().param_dialog.is_none());
    }
}

#[test]
fn the_model_window_fits_a_small_window_in_both_themes() {
    for theme in [ThemeChoice::Dark, ThemeChoice::Light] {
        let (mut f, _) = placed(fixture_with_size(640.0, 420.0), ComponentKind::Diode);
        f.app_mut().settings.theme = theme;
        f.app_mut().canvas.fit_request = true;
        f.frames(3);
        show_model(&mut f, "1N4148");
        let window = window_rect(&f);
        let dialog = dialog_rect(&f, egui::Id::unique(WINDOW));
        assert_inside(window, dialog, "the model window");
        assert_inside(dialog, f.harness.get_by_label("Close").rect(), "Close");
    }
}

#[test]
fn every_symbol_lists_only_its_own_parts() {
    // A library with parts of the kind, and one with none.
    for (kind, has, lacks) in [
        (ComponentKind::ZenerDiode, "Z-Diodes", "Diodes"),
        (ComponentKind::SchottkyDiode, "DiodesSchottky", "GeDiodes"),
        (ComponentKind::Led, "LEDs", "Diodes"),
        (ComponentKind::Npn, "BJT_Darlington", "NMOSFETs"),
        (ComponentKind::Pnp, "BJT_Extended", "PMOSFETs"),
        (ComponentKind::Nmos, "NMOSFETs", "PMOSFETs"),
        (ComponentKind::Pmos, "PMOSFETs", "NMOSFETs"),
        (ComponentKind::OpAmp, "SpiceOpamp", "Diodes"),
    ] {
        let (mut f, _) = placed(fixture_with_size(1280.0, 900.0), kind);
        open(&mut f);
        click(&mut f, "External");
        assert!(shown(&f, &format!("Group {has}")), "{kind:?}: {has}");
        assert!(!shown(&f, &format!("Group {lacks}")), "{kind:?}: {lacks}");
        let library = library();
        let symbol = kind.part_symbol().unwrap();
        for row in library.rows(symbol, "", &Default::default()) {
            if let rigelspice_core::library::Row::Group { name, .. } = row {
                let group = library.group(name).unwrap();
                assert!(group.parts.iter().any(|e| e.part.symbol() == symbol));
            }
        }
    }
}

#[test]
fn a_mos_part_hides_geometry_and_bulk_but_a_typed_name_keeps_them() {
    let (mut f, id) = placed(fixture_with_size(1280.0, 900.0), ComponentKind::Nmos);
    open(&mut f);
    click(&mut f, "External");
    type_into(&mut f, "Model name", "own");
    for label in ["Width", "Length", "Expose bulk terminal"] {
        assert!(shown(&f, label), "{label}");
    }
    type_into(&mut f, "Search parts", "IRF740");
    click_row(&mut f, "IRF740");
    for label in ["Width", "Length", "Expose bulk terminal", "VTO"] {
        assert!(!shown(&f, label), "{label}");
    }
    click(&mut f, "OK");
    assert_eq!(used(&f, id), Some(("VDMOS_IR".into(), "IRF740".into())));
    assert_eq!(params(&f, id).terminals().len(), 3);
}

#[test]
fn an_op_amp_chooses_between_the_ideal_model_and_a_part() {
    let (mut f, id) = placed(fixture_with_size(1280.0, 900.0), ComponentKind::OpAmp);
    open(&mut f);
    for label in ["Open-loop gain", "Input resistance", "Output resistance"] {
        assert!(shown(&f, label), "{label}");
    }
    click(&mut f, "External");
    assert!(!shown(&f, "Open-loop gain"));
    assert!(!shown(&f, "Model name"));
    assert!(shown(&f, NO_CHOICE));
    assert!(ok_disabled(&f));
    type_into(&mut f, "Search parts", "LM324");
    click(&mut f, "LM324");
    assert!(!shown(&f, NO_CHOICE));
    assert!(shown(&f, SHOW));
    click(&mut f, "OK");
    assert_eq!(params(&f, id).terminals().len(), 5);
    assert_eq!(params(&f, id).main_value(), "LM324");
    assert!(
        common::drawn_texts(&f)
            .iter()
            .any(|(text, _)| text.contains("LM324")),
        "the label shows the part"
    );
    f.key(Key::Z, Modifiers::COMMAND);
    assert_eq!(params(&f, id).terminals().len(), 3);
    open(&mut f);
    assert!(shown(&f, "Open-loop gain"));
}
