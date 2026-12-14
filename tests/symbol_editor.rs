//! The Symbol Editor (feature 034, User Story 1 and contracts/user-interface.md).

mod common;

use common::*;
use eframe::egui::{self, Key, Modifiers, Pos2, vec2};
use egui_kittest::kittest::Queryable;
use rigelspice::ui::symbol_editor::tools::SymbolTool;
use rigelspice::ui::view_tabs::ViewTab;
use rigelspice_core::symbol::{Align, Item, Pin, Point, Symbol, format};

const CTRL: Modifiers = Modifiers::COMMAND;

fn editor() -> Fixture {
    let mut f = fixture();
    f.key(Key::Num2, CTRL);
    f.frames(2);
    assert_eq!(f.app().view_tab, ViewTab::SymbolEditor);
    f
}

fn symbol(f: &Fixture) -> &Symbol {
    &f.app().symbols.doc.symbol
}

/// The screen position of a point in symbol units.
fn at(f: &Fixture, x: i32, y: i32) -> Pos2 {
    let state = &f.app().symbols.state;
    let rect = state.canvas_rect.expect("canvas drawn");
    state.view.to_screen(rect, vec2(x as f32, y as f32) / 100.0)
}

fn tool(f: &mut Fixture, tool: SymbolTool) {
    f.harness.get_by_label(tool.name()).click();
    f.frames(2);
    assert_eq!(f.app().symbols.state.tool(), tool);
}

fn click(f: &mut Fixture, x: i32, y: i32) {
    let p = at(f, x, y);
    f.click_at(p);
}

fn type_text(f: &mut Fixture, text: &str) {
    f.harness.event(egui::Event::Text(text.to_owned()));
    f.frames(2);
}

fn add_pin(f: &mut Fixture, name: &str, x: i32, y: i32) {
    tool(f, SymbolTool::Pin);
    click(f, x, y);
    assert!(f.app().symbols.state.dialog.is_some(), "no Pin dialog");
    type_text(f, name);
    f.key(Key::Enter, Modifiers::NONE);
    assert!(f.app().symbols.state.dialog.is_none());
}

fn rectangle(f: &mut Fixture) {
    tool(f, SymbolTool::Rectangle);
    click(f, -200, -100);
    click(f, 200, 100);
}

#[test]
fn the_tabs_switch_and_keep_both_views() {
    let mut f = fixture();
    assert_eq!(f.app().view_tab, ViewTab::Schematics, "it starts there");
    f.harness.get_by_label("Components");
    let zoom = f.app().canvas.view.zoom;
    f.harness.get_by_label("Symbol Editor").click();
    f.frames(3);
    assert_eq!(f.app().view_tab, ViewTab::SymbolEditor);
    f.harness.get_by_label("Symbol tools");
    assert!(f.harness.query_by_label("Components").is_none());
    assert_eq!(f.app().window_title(), "RigelSpice — untitled.rsym");
    rectangle(&mut f);
    assert_eq!(f.app().window_title(), "RigelSpice — untitled.rsym*");
    f.key(Key::Num1, CTRL);
    assert_eq!(f.app().view_tab, ViewTab::Schematics);
    assert_eq!(f.app().canvas.view.zoom, zoom);
    assert!(!f.app().doc.is_dirty());
    f.key(Key::Num2, CTRL);
    assert_eq!(symbol(&f).items.len(), 1);
}

#[test]
fn every_tool_draws_its_item() {
    let mut f = editor();
    for t in SymbolTool::ALL {
        f.harness.get_by_label(t.name());
    }
    let two = [
        SymbolTool::Line,
        SymbolTool::Rectangle,
        SymbolTool::FilledRectangle,
        SymbolTool::Ellipse,
        SymbolTool::FilledEllipse,
        SymbolTool::Coil,
        SymbolTool::Zigzag,
    ];
    for t in two {
        tool(&mut f, t);
        click(&mut f, -100, -100);
        click(&mut f, 100, 100);
    }
    for t in [SymbolTool::Triangle, SymbolTool::FilledTriangle] {
        tool(&mut f, t);
        click(&mut f, -100, 0);
        click(&mut f, 100, 0);
        click(&mut f, 0, 100);
    }
    tool(&mut f, SymbolTool::Arc);
    click(&mut f, -200, -200);
    click(&mut f, 200, 200);
    click(&mut f, 200, 0);
    click(&mut f, 0, -200);
    assert_eq!(symbol(&f).items.len(), 10);
    assert!(matches!(
        symbol(&f).items[9],
        Item::Arc {
            start: 0,
            span: 1440,
            ..
        }
    ));
    tool(&mut f, SymbolTool::Text);
    click(&mut f, 0, 300);
    type_text(&mut f, "gain");
    f.key(Key::Enter, Modifiers::NONE);
    assert!(matches!(
        &symbol(&f).items[10],
        Item::Text { text, at, .. } if text == "gain" && *at == Point::new(0, 300)
    ));
    // Escape leaves the tool.
    f.key(Key::Escape, Modifiers::NONE);
    assert_eq!(f.app().symbols.state.tool(), SymbolTool::Select);
}

#[test]
fn pins_snap_to_the_grid_and_are_edited_in_their_dialog() {
    let mut f = editor();
    add_pin(&mut f, "in", -230, 30);
    add_pin(&mut f, "out", 200, 0);
    assert_eq!(symbol(&f).pins[0].at, Point::new(-200, 0));
    assert_eq!(symbol(&f).pins[0].name, "in");
    // Double click opens the dialog again; Escape leaves the pin as it is.
    tool(&mut f, SymbolTool::Select);
    let p = at(&f, 200, 0);
    // Long enough after the click that placed the pin not to count with it.
    f.frames(60);
    f.double_click_at(p);
    assert!(f.app().symbols.state.dialog.is_some());
    type_text(&mut f, "x");
    f.key(Key::Escape, Modifiers::NONE);
    assert_eq!(symbol(&f).pins[1].name, "out");
}

#[test]
fn select_move_turn_copy_delete_and_undo() {
    let mut f = editor();
    rectangle(&mut f);
    add_pin(&mut f, "a", 300, 0);
    tool(&mut f, SymbolTool::Select);
    let drawn = symbol(&f).clone();
    f.key(Key::A, CTRL);
    assert!(!f.app().symbols.state.selection.is_empty());
    // With a pin selected the step is the grid.
    f.key(Key::ArrowRight, Modifiers::NONE);
    assert_eq!(symbol(&f).pins[0].at, Point::new(400, 0));
    f.key(Key::Z, CTRL);
    assert_eq!(*symbol(&f), drawn);
    f.key(Key::Y, CTRL);
    assert_eq!(symbol(&f).pins[0].at, Point::new(400, 0));
    f.key(Key::Z, CTRL);
    f.key(Key::A, CTRL);
    f.key(Key::R, CTRL);
    assert_ne!(*symbol(&f), drawn);
    f.key(Key::Z, CTRL);
    f.key(Key::A, CTRL);
    f.key(Key::M, CTRL);
    assert_ne!(*symbol(&f), drawn);
    f.key(Key::Z, CTRL);
    f.key(Key::A, CTRL);
    f.key(Key::C, CTRL);
    f.key(Key::V, CTRL);
    assert_eq!((symbol(&f).items.len(), symbol(&f).pins.len()), (2, 2));
    f.key(Key::Delete, Modifiers::NONE);
    assert_eq!(*symbol(&f), drawn);
    // The circuit is untouched throughout.
    assert!(!f.app().doc.is_dirty());
}

#[test]
fn dragging_moves_and_resizes() {
    let mut f = editor();
    rectangle(&mut f);
    tool(&mut f, SymbolTool::Select);
    // The left edge, away from the corners.
    let (a, b) = (at(&f, -200, 0), at(&f, -100, 50));
    f.drag(a, b, Modifiers::NONE);
    assert!(matches!(
        symbol(&f).items[0],
        Item::Rect {
            a: Point { x: -100, y: -50 },
            b: Point { x: 300, y: 150 },
            ..
        }
    ));
    let (a, b) = (at(&f, 300, 150), at(&f, 400, 200));
    f.drag(a, b, Modifiers::NONE);
    assert!(matches!(
        symbol(&f).items[0],
        Item::Rect {
            a: Point { x: -100, y: -50 },
            b: Point { x: 400, y: 200 },
            ..
        }
    ));
    // An area takes what is inside it.
    f.key(Key::Escape, Modifiers::NONE);
    assert!(f.app().symbols.state.selection.is_empty());
    let (a, b) = (at(&f, -200, -150), at(&f, 500, 300));
    f.drag(a, b, Modifiers::NONE);
    assert_eq!(f.app().symbols.state.selection.items.len(), 1);
}

#[test]
fn a_saved_symbol_is_opened_again_unchanged() {
    let dir = TempDir::new("symbol");
    let path = dir.path().join("amp.rsym");
    let mut f = editor();
    rectangle(&mut f);
    add_pin(&mut f, "in", -300, 0);
    f.dialogs
        .symbol_save
        .lock()
        .unwrap()
        .push_back(path.clone());
    f.key(Key::S, CTRL);
    assert_eq!(symbol(&f).name, "amp", "the file names a new symbol");
    assert_eq!(f.app().window_title(), "RigelSpice — amp.rsym");
    let saved = format::load(&path).unwrap();
    assert_eq!(saved, *symbol(&f));
    f.key(Key::N, CTRL);
    assert!(symbol(&f).items.is_empty());
    f.dialogs.open.lock().unwrap().push_back(path.clone());
    f.dialogs.symbol.lock().unwrap().push_back(path);
    f.key(Key::O, CTRL);
    assert_eq!(*symbol(&f), saved);
    assert_eq!(
        f.dialogs.open.lock().unwrap().len(),
        1,
        "the circuit chooser was not asked"
    );
}

#[test]
fn save_refuses_pins_at_one_point_and_names_them() {
    let mut f = editor();
    add_pin(&mut f, "in", 0, 0);
    add_pin(&mut f, "out", 0, 0);
    f.key(Key::S, CTRL);
    f.harness
        .get_by_label_contains("pins in and out are at the same point");
    assert!(f.app().symbols.doc.is_dirty());
}

#[test]
fn an_unreadable_file_keeps_the_open_symbol() {
    let dir = TempDir::new("symbol");
    let path = dir.path().join("broken.rsym");
    std::fs::write(&path, "not a symbol").unwrap();
    let mut f = editor();
    rectangle(&mut f);
    f.dialogs.symbol.lock().unwrap().push_back(path);
    f.key(Key::O, CTRL);
    f.harness.get_by_label("Discard").click();
    f.frames(3);
    f.harness.get_by_label_contains("broken.rsym");
    assert_eq!(symbol(&f).items.len(), 1);
}

#[test]
fn unsaved_symbols_are_asked_about() {
    let mut f = editor();
    rectangle(&mut f);
    f.key(Key::N, CTRL);
    f.harness
        .get_by_label_contains("The symbol has unsaved changes");
    f.harness.get_by_label("Cancel").click();
    f.frames(3);
    assert_eq!(symbol(&f).items.len(), 1);
    // Exit asks for each unsaved document, showing the one it asks about.
    f.app_mut().doc.apply(|s| s.title = "changed".into());
    f.key(Key::Q, CTRL);
    assert_eq!(f.app().view_tab, ViewTab::Schematics);
    f.harness
        .get_by_label_contains("The circuit has unsaved changes");
    f.harness.get_by_label("Discard").click();
    f.frames(3);
    assert_eq!(f.app().view_tab, ViewTab::SymbolEditor);
    f.harness
        .get_by_label_contains("The symbol has unsaved changes");
    assert!(!f.app().exit_confirmed);
    f.harness.get_by_label("Discard").click();
    f.frames(3);
    assert!(f.app().exit_confirmed);
}

#[test]
fn circuit_keys_do_nothing_in_the_editor() {
    let mut f = editor();
    for key in [Key::W, Key::N, Key::L, Key::R, Key::C] {
        f.key(key, Modifiers::NONE);
    }
    f.key(Key::Num1, CTRL);
    assert_eq!(f.app().canvas.tool.0, rigelspice::ui::canvas::Tool::Select);
    assert!(!f.app().doc.is_dirty());
}

#[test]
fn symbol_properties_are_edited() {
    let mut f = editor();
    f.harness.get_by_label("Symbol properties…").click();
    f.frames(3);
    f.key(Key::A, CTRL);
    type_text(&mut f, "opamp");
    f.key(Key::Enter, Modifiers::NONE);
    assert_eq!(symbol(&f).name, "opamp");
    f.key(Key::Z, CTRL);
    assert_eq!(symbol(&f).name, "untitled");
}

#[test]
fn both_themes_draw_the_symbol() {
    use rigelspice::settings::ThemeChoice;
    use rigelspice::ui::menu::Command;
    let mut f = editor();
    rectangle(&mut f);
    add_pin(&mut f, "a", 300, 0);
    for theme in [ThemeChoice::Light, ThemeChoice::Dark] {
        let ctx = f.harness.ctx.clone();
        f.app_mut().execute(&ctx, Command::Theme(theme));
        f.frames(3);
        assert!(drawn_texts(&f).iter().any(|(t, _)| t == "a"), "{theme:?}");
    }
}

#[test]
fn a_shown_pin_name_is_drawn_beside_its_point() {
    let mut f = editor();
    f.app_mut().symbols.doc.apply(|s| {
        s.pins.push(Pin {
            name: "vcc".into(),
            at: Point::new(0, 0),
            label: Point::new(20, 0),
            align: Align::Left,
            show: true,
        });
    });
    f.frames(2);
    let dot = at(&f, 0, 0);
    let (_, pos) = drawn_texts(&f)
        .into_iter()
        .find(|(t, _)| t == "vcc")
        .expect("the name");
    assert!(pos.x > dot.x);
}

#[test]
fn fit_view_shows_all_of_a_large_symbol() {
    let mut f = editor();
    f.app_mut().symbols.doc.apply(|s| {
        s.items.push(Item::Line {
            a: Point::new(-6000, -4000),
            b: Point::new(6000, 4000),
        });
    });
    f.key(Key::F, Modifiers::NONE);
    let rect = f.app().symbols.state.canvas_rect.expect("canvas drawn");
    for (x, y) in [(-6000, -4000), (6000, 4000)] {
        assert!(rect.contains(at(&f, x, y)), "{x} {y}");
    }
}

#[test]
fn a_running_simulation_goes_on_while_the_other_tab_is_shown() {
    let mut f = fixture();
    draw_labeled(&mut f);
    f.key(Key::F5, Modifiers::NONE);
    if f.harness.query_by_label("Run anyway").is_some() {
        f.harness.get_by_label("Run anyway").click();
        f.frames(3);
    }
    assert!(f.app().is_running());
    f.key(Key::Num2, CTRL);
    assert!(f.app().is_running());
    f.key(Key::F5, Modifiers::SHIFT);
    f.frames(3);
    assert!(!f.app().is_running(), "the Simulation menu still acts");
    assert_eq!(f.app().view_tab, ViewTab::SymbolEditor);
}

#[test]
fn the_tab_bar_is_gray_in_the_light_theme() {
    use rigelspice::settings::ThemeChoice;
    use rigelspice::ui::menu::Command;
    let mut f = fixture();
    let ctx = f.harness.ctx.clone();
    f.app_mut()
        .execute(&ctx, Command::Theme(ThemeChoice::Light));
    f.frames(3);
    let tab = f.harness.get_by_label("Symbol Editor").rect();
    // Far to the right of the tabs, at their height, and in the gap under them.
    let canvas = f.app().canvas.canvas_rect.expect("canvas drawn");
    for y in [tab.center().y, canvas.top() - 1.0] {
        let at = egui::pos2(canvas.right() - 20.0, y);
        let behind =
            f.harness
                .output()
                .shapes
                .iter()
                .rev()
                .find_map(|clipped| match &clipped.shape {
                    egui::Shape::Rect(r) if r.rect.contains(at) => Some(r.fill),
                    _ => None,
                });
        assert_eq!(behind, Some(egui::Color32::from_gray(222)), "at {at:?}");
    }
}

#[test]
fn the_symbol_tools_panel_is_no_wider_than_its_tools() {
    let f = editor();
    // The test harness puts the application inside a margin of its own.
    let right = f.harness.ctx.content_rect().right() - 8.0;
    let last = f.harness.get_by_label(SymbolTool::ALL[3].name()).rect();
    let gap = right - last.right();
    assert!((0.0..=8.0).contains(&gap), "{gap} points left unused");
}
