//! US6: editing the drawing; US5: text block keyboard focus and typing.

mod common;

use common::{TempDir, fixture};
use eframe::egui::{self, Key, Modifiers, Rect, vec2};
use egui_kittest::kittest::Queryable;
use rigelspice::ui::canvas::symbols::text_block_size;
use rigelspice::ui::canvas::text_block::TextEditState;
use rigelspice_core::document::io::{load, save};
use rigelspice_core::geometry::{GridPoint, Orientation, Rotation};
use rigelspice_core::schematic::edit::{add_text_block, add_wire, place_component};
use rigelspice_core::schematic::{ComponentKind, TextBlockId, TextOrigin};

fn p(x: i32, y: i32) -> GridPoint {
    GridPoint::new(x, y)
}

/// Three resistors in a row, the first two wired.
fn three(f: &mut common::Fixture) {
    f.app_mut().doc.apply(|s| {
        place_component(
            s,
            ComponentKind::Resistor,
            p(10, 10),
            Orientation::default(),
        );
        place_component(
            s,
            ComponentKind::Resistor,
            p(20, 10),
            Orientation::default(),
        );
        place_component(
            s,
            ComponentKind::Resistor,
            p(30, 10),
            Orientation::default(),
        );
        add_wire(s, &[p(12, 10), p(18, 10)]).unwrap();
    });
    f.frames(2);
}

fn count(f: &common::Fixture) -> usize {
    f.app().doc.schematic.components.len()
}

#[test]
fn every_edit_command_and_its_undo() {
    let mut f = fixture();
    three(&mut f);
    f.key(Key::A, Modifiers::COMMAND);
    assert_eq!(f.app().canvas.selection.components.len(), 3);
    assert_eq!(f.app().canvas.selection.wires.len(), 1);
    f.key(Key::C, Modifiers::COMMAND);
    f.key(Key::V, Modifiers::COMMAND);
    assert_eq!(count(&f), 6);
    assert!(
        f.app()
            .doc
            .schematic
            .component_by_designator("R6")
            .is_some()
    );
    f.key(Key::Z, Modifiers::COMMAND);
    assert_eq!(count(&f), 3);
    f.key(Key::Y, Modifiers::COMMAND);
    assert_eq!(count(&f), 6);
    f.key(Key::Z, Modifiers::COMMAND);
    f.key(Key::Z, Modifiers::COMMAND | Modifiers::SHIFT);
    assert_eq!(count(&f), 6, "Ctrl+Shift+Z redoes");
    // Undo cleared the selection of the removed items; select again and delete.
    f.key(Key::A, Modifiers::COMMAND);
    f.key(Key::Delete, Modifiers::NONE);
    assert_eq!(count(&f), 0, "selection deleted");
    f.key(Key::Z, Modifiers::COMMAND);
    assert_eq!(count(&f), 6);
    f.key(Key::A, Modifiers::COMMAND);
    f.key(Key::X, Modifiers::COMMAND);
    assert_eq!(count(&f), 0, "cut removes everything");
    f.key(Key::V, Modifiers::COMMAND);
    assert_eq!(count(&f), 6, "and paste brings it back");
}

#[test]
fn rotate_and_mirror_selection_from_menu_and_keys() {
    let mut f = fixture();
    three(&mut f);
    let pos = f.grid_to_screen(p(30, 10));
    f.click_at(pos);
    assert_eq!(f.app().canvas.selection.components.len(), 1);
    f.key(Key::R, Modifiers::COMMAND);
    let r3 = f.app().doc.schematic.component_by_designator("R3").unwrap();
    assert_eq!(r3.orientation.rotation, Rotation::R90);
    f.harness.get_by_label("Edit").click();
    f.frames(2);
    f.harness.get_by_label("Mirror Ctrl+M").click();
    f.frames(2);
    let r3 = f.app().doc.schematic.component_by_designator("R3").unwrap();
    assert!(r3.orientation.mirrored);
    f.key(Key::Z, Modifiers::COMMAND);
    f.key(Key::Z, Modifiers::COMMAND);
    let r3 = f.app().doc.schematic.component_by_designator("R3").unwrap();
    assert_eq!(r3.orientation, Orientation::default());
}

#[test]
fn rubber_band_and_shift_add() {
    let mut f = fixture();
    three(&mut f);
    let a = f.grid_to_screen(p(7, 7));
    let b = f.grid_to_screen(p(13, 13));
    f.drag(a, b, Modifiers::NONE);
    assert_eq!(f.app().canvas.selection.components.len(), 1);
    let a = f.grid_to_screen(p(27, 7));
    let b = f.grid_to_screen(p(33, 13));
    f.drag(a, b, Modifiers::SHIFT);
    assert_eq!(f.app().canvas.selection.components.len(), 2);
}

#[test]
fn drag_move_is_one_undo_step_and_wires_follow() {
    let mut f = fixture();
    three(&mut f);
    let a = f.grid_to_screen(p(10, 10)) + vec2(1.0, 1.0);
    let b = f.grid_to_screen(p(10, 16)) + vec2(1.0, 1.0);
    f.drag(a, b, Modifiers::NONE);
    let r1 = f.app().doc.schematic.component_by_designator("R1").unwrap();
    assert_eq!(r1.position, p(10, 16));
    let wire = &f.app().doc.schematic.wires[0];
    assert!(
        wire.points().contains(&p(12, 16)),
        "wire end follows the terminal"
    );
    f.key(Key::Z, Modifiers::COMMAND);
    let r1 = f.app().doc.schematic.component_by_designator("R1").unwrap();
    assert_eq!(
        r1.position,
        p(10, 10),
        "one undo restores the original position"
    );
}

#[test]
fn f_fits_the_view() {
    let mut f = fixture();
    three(&mut f);
    f.app_mut().canvas.view.offset = vec2(-5000.0, -5000.0);
    f.frames(1);
    f.key(Key::F, Modifiers::NONE);
    f.frames(2);
    let rect = f.app().canvas.canvas_rect.unwrap();
    let center = f.grid_to_screen(p(20, 10));
    assert!(rect.contains(center), "content visible after fit");
}

#[test]
fn editing_text_keeps_schematic_shortcuts_away() {
    let mut f = fixture();
    three(&mut f);
    f.harness.get_by_label("Text Block").click();
    f.frames(2);
    let pos = f.grid_to_screen(p(10, 20));
    f.click_at(pos);
    assert!(
        f.app().canvas.text_edit.is_some(),
        "new text block is being edited"
    );
    f.frames(2);
    f.key(Key::A, Modifiers::COMMAND);
    f.key(Key::Delete, Modifiers::NONE);
    assert_eq!(
        count(&f),
        3,
        "Ctrl+A / Delete acted on the text, not the schematic"
    );
    f.harness.key_press(Key::Escape);
    f.frames(3);
    assert!(f.app().canvas.text_edit.is_none());
    assert_eq!(f.app().doc.schematic.text_blocks.len(), 1);
}

#[test]
fn edit_menu_entries_exist() {
    let mut f = fixture();
    f.harness.get_by_label("Edit").click();
    f.frames(2);
    for label in [
        "Undo Ctrl+Z",
        "Redo Ctrl+Y",
        "Cut Ctrl+X",
        "Copy Ctrl+C",
        "Paste Ctrl+V",
        "Delete Del",
        "Select All Ctrl+A",
        "Rotate Ctrl+R",
        "Mirror Ctrl+M",
    ] {
        assert!(f.harness.query_by_label(label).is_some(), "{label}");
    }
}

// ---------------------------------------------------------------- bug textbox-tab-exits-edit

/// A text block holding `text` at (10, 20).
fn block(f: &mut common::Fixture, text: &str) -> TextBlockId {
    let id = f
        .app_mut()
        .doc
        .apply(|s| add_text_block(s, p(10, 20), text, TextOrigin::User));
    f.frames(2);
    id
}

fn block_text(f: &common::Fixture) -> &str {
    &f.app().doc.schematic.text_blocks[0].text
}

/// Edits the block, with the cursor before its first character.
fn edit(f: &mut common::Fixture, id: TextBlockId) {
    let text = block_text(f).to_owned();
    f.app_mut().canvas.text_edit = Some(TextEditState::new(id, &text));
    f.frames(2);
    // Selecting everything and moving left leaves the cursor at the start.
    f.key(Key::A, Modifiers::COMMAND);
    f.key(Key::ArrowLeft, Modifiers::NONE);
}

/// The text in the open editor.
#[track_caller]
fn typed(f: &common::Fixture) -> &str {
    &f.app()
        .canvas
        .text_edit
        .as_ref()
        .expect("still editing")
        .buffer
}

// Regression (bug textbox-tab-exits-edit).
#[test]
fn tab_indents_inside_the_text_block_editor() {
    let mut f = fixture();
    let id = block(&mut f, ".control\nop\n.endc");
    edit(&mut f, id);
    f.key(Key::ArrowDown, Modifiers::NONE);
    f.key(Key::Tab, Modifiers::NONE);
    assert_eq!(typed(&f), ".control\n\top\n.endc");
    // The cursor stays behind the tab, and the editor keeps the keyboard.
    f.harness.event(egui::Event::Text("x".to_owned()));
    f.frames(2);
    assert_eq!(typed(&f), ".control\n\txop\n.endc");
    f.key(Key::Tab, Modifiers::SHIFT);
    assert_eq!(typed(&f), ".control\nxop\n.endc", "Shift+Tab unindents");
    f.key(Key::Tab, Modifiers::NONE);
    f.key(Key::Escape, Modifiers::NONE);
    f.frames(2);
    assert!(f.app().canvas.text_edit.is_none(), "Esc finishes");
    assert_eq!(block_text(&f), ".control\nx\top\n.endc");
    f.key(Key::Z, Modifiers::COMMAND);
    assert_eq!(block_text(&f), ".control\nop\n.endc", "one undo step");
}

#[test]
fn a_tab_is_as_wide_as_four_characters() {
    let mut f = fixture();
    block(&mut f, "\t\tlet ir1 = @r1[i]\nop");
    let tabs = f.app().doc.schematic.text_blocks[0].clone();
    let mut spaces = tabs.clone();
    spaces.text = tabs.text.replace('\t', "    ");
    assert_eq!(text_block_size(&tabs), text_block_size(&spaces));
}

/// The area and the number of rows of the text drawn as `text`.
fn drawn(f: &common::Fixture, text: &str) -> (Rect, usize) {
    fn walk(shape: &egui::Shape, text: &str, found: &mut Option<(Rect, usize)>) {
        match shape {
            egui::Shape::Vec(shapes) => shapes.iter().for_each(|s| walk(s, text, found)),
            egui::Shape::Text(t) if t.galley.text() == text => {
                *found = Some((shape.visual_bounding_rect(), t.galley.rows.len()));
            }
            _ => {}
        }
    }
    let mut found = None;
    for clipped in &f.harness.output().shapes {
        walk(&clipped.shape, text, &mut found);
    }
    found.unwrap_or_else(|| panic!("`{text}` is not drawn"))
}

#[test]
fn an_indented_line_stays_inside_its_block_and_editor() {
    let mut f = fixture();
    let line = "\t\t\t\tlet total = ir1 + ir2";
    let id = block(&mut f, &format!("{line}\nop"));
    let t = f.app().doc.schematic.text_blocks[0].clone();
    let size = text_block_size(&t);
    let right = f.grid_to_screen(t.position).x + size.x * f.app().canvas.view.zoom;
    let (area, _) = drawn(&f, line);
    assert!(area.right() <= right, "{area:?} past {right}");

    // The editor does not wrap the line.
    edit(&mut f, id);
    let (_, rows) = drawn(&f, &t.text);
    assert_eq!(rows, 2);
}

#[test]
fn tabs_are_saved_and_loaded_unchanged() {
    let mut f = fixture();
    let text = ".control\n\top\n\t\tprint all\t; values\n.endc";
    block(&mut f, text);
    let dir = TempDir::new("tabs");
    let path = dir.path().join("tabs.cir");
    save(&mut f.app_mut().doc, &path).expect("save");
    let loaded = load(&path).expect("load");
    assert!(loaded.warnings.is_empty(), "{:?}", loaded.warnings);
    assert_eq!(loaded.document.schematic.text_blocks[0].text, text);
}
