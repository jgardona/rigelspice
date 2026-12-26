//! Labels find a free place, and can be dragged (feature 037).

mod common;

use common::{Fixture, fixture};
use eframe::egui::{Key, Modifiers, Pos2, vec2};
use rigelspice_core::geometry::{GridPoint, Orientation};
use rigelspice_core::schematic::edit::{add_label, add_wire, place_component};
use rigelspice_core::schematic::label_layout::{Area, LabelOwner};
use rigelspice_core::schematic::{
    ComponentId, ComponentKind, LabelId, LabelOffset, NodeName, Schematic,
};

fn p(x: i32, y: i32) -> GridPoint {
    GridPoint::new(x, y)
}

fn upright() -> Orientation {
    Orientation::default().rotated()
}

struct Parts {
    meter: ComponentId,
    top: ComponentId,
    right: ComponentId,
}

/// The circuit of the report: an ammeter in the left branch, a resistor on top, one at the right
/// and a ground.
fn report_circuit(s: &mut Schematic) -> Parts {
    let meter = place_component(s, ComponentKind::Ammeter, p(0, 6), upright());
    let top = place_component(s, ComponentKind::Resistor, p(5, 0), Orientation::default());
    let right = place_component(s, ComponentKind::Resistor, p(10, 6), upright());
    place_component(s, ComponentKind::Ground, p(0, 12), Orientation::default());
    for wire in [
        vec![p(0, 4), p(0, 0), p(3, 0)],
        vec![p(7, 0), p(10, 0), p(10, 4)],
        vec![p(10, 8), p(10, 12), p(0, 12), p(0, 8)],
    ] {
        add_wire(s, &wire).expect("wire");
    }
    Parts { meter, top, right }
}

fn drawn(build: impl FnOnce(&mut Schematic)) -> Fixture {
    let mut f = fixture();
    f.app_mut().doc.apply(build);
    f.frames(3);
    f
}

fn area(f: &Fixture, owner: LabelOwner) -> Area {
    f.app().canvas.labels.area(owner).expect("placed")
}

fn of(f: &Fixture, id: ComponentId) -> Area {
    area(f, LabelOwner::Component(id))
}

/// Every label that covers a wire, a symbol, a box or another label.
fn covering(f: &Fixture) -> Vec<String> {
    let layout = &f.app().canvas.labels;
    let obstacles = layout.obstacles();
    let mut found = Vec::new();
    let inked: Vec<(LabelOwner, Area)> = layout
        .placements()
        .iter()
        .flat_map(|p| {
            let request = layout.request(p.owner).expect("requested");
            request.ink(p.area).map(|a| (p.owner, a))
        })
        .collect();
    for (owner, area) in &inked {
        for wire in &obstacles.wires {
            let (a, b) = (wire.a(), wire.b());
            let line = Area {
                min: (a.x.min(b.x) as f32 - 0.05, a.y.min(b.y) as f32 - 0.05),
                max: (a.x.max(b.x) as f32 + 0.05, a.y.max(b.y) as f32 + 0.05),
            };
            if area.overlap(&line) > 0.0 {
                found.push(format!("{owner:?} covers a wire"));
            }
        }
        for other in obstacles.symbols.iter().chain(&obstacles.boxes) {
            if area.overlap(other) > 0.0 {
                found.push(format!("{owner:?} covers {other:?}"));
            }
        }
        for (other, b) in &inked {
            if other != owner && area.overlap(b) > 0.0 {
                found.push(format!("{owner:?} covers {other:?}"));
            }
        }
    }
    found
}

#[test]
fn no_label_of_the_reported_circuit_covers_anything() {
    let mut s = Schematic::new("report");
    let parts = report_circuit(&mut s);
    let f = drawn(|doc| *doc = s);
    assert_eq!(covering(&f), Vec::<String>::new());
    // The name of the ammeter, above which the wire runs, stands close beside it.
    let name = of(&f, parts.meter);
    assert!(name.min.0 > 0.0 && name.min.0 < 3.0, "{name:?}");
    assert!((name.center().1 - 6.0).abs() < 0.1, "{name:?}");
}

#[test]
fn labels_that_were_clear_stay_where_they_were() {
    let mut s = Schematic::new("report");
    let parts = report_circuit(&mut s);
    let f = drawn(|doc| *doc = s);
    for id in [parts.top, parts.right] {
        let request = f
            .app()
            .canvas
            .labels
            .request(LabelOwner::Component(id))
            .expect("requested");
        assert_eq!(of(&f, id), request.candidates[0]);
    }
}

#[test]
fn a_long_value_stays_beside_its_source_under_a_resistor() {
    let mut source = None;
    let f = drawn(|s| {
        source = Some(place_component(
            s,
            ComponentKind::PulseVoltageSource,
            p(0, 4),
            Orientation::default(),
        ));
        place_component(s, ComponentKind::Resistor, p(6, 2), Orientation::default());
        add_wire(s, &[p(0, 2), p(4, 2)]).expect("wire");
    });
    let id = source.expect("placed");
    let request = f
        .app()
        .canvas
        .labels
        .request(LabelOwner::Component(id))
        .expect("requested");
    assert_eq!(of(&f, id), request.candidates[0]);
}

#[test]
fn a_wire_through_a_label_moves_it_until_the_wire_is_undone() {
    let mut s = Schematic::new("report");
    let parts = report_circuit(&mut s);
    let mut f = drawn(|doc| *doc = s);
    let before = of(&f, parts.right);
    let x = before.center().0.round() as i32;
    f.app_mut().doc.apply(|s| {
        add_wire(s, &[p(x, 2), p(x, 10)]).expect("wire");
    });
    f.frames(2);
    assert_ne!(of(&f, parts.right), before);
    assert_eq!(covering(&f), Vec::<String>::new());
    f.key(Key::Z, Modifiers::COMMAND);
    f.frames(2);
    assert_eq!(of(&f, parts.right), before);
}

#[test]
fn close_parts_keep_readable_labels_of_their_own() {
    let mut ids = Vec::new();
    let f = drawn(|s| {
        for x in [0, 3] {
            ids.push(place_component(
                s,
                ComponentKind::Resistor,
                p(x, 0),
                upright(),
            ));
        }
    });
    assert_eq!(covering(&f), Vec::<String>::new());
    for (own, other) in [(0, 1), (1, 0)] {
        let label = of(&f, ids[own]);
        let x = |i: usize| (i as f32 * 3.0 - label.center().0).abs();
        assert!(x(own) <= x(other), "{label:?}");
    }
}

#[test]
fn a_node_label_on_a_corner_keeps_its_anchor() {
    let f = drawn(|s| {
        add_wire(s, &[p(0, 0), p(6, 0), p(6, 6)]).expect("wire");
        add_wire(s, &[p(6, 0), p(6, -6)]).expect("wire");
        add_label(s, p(6, 0), NodeName::new("out").expect("name"));
    });
    assert_eq!(covering(&f), Vec::<String>::new());
    assert_eq!(f.app().doc.schematic.labels[0].anchor, p(6, 0));
}

#[test]
fn looking_at_the_drawing_moves_no_label() {
    let mut s = Schematic::new("report");
    report_circuit(&mut s);
    let mut f = drawn(|doc| *doc = s);
    let before = f.app().canvas.labels.placements().to_vec();
    f.app_mut().canvas.view.zoom = 31.0;
    f.app_mut().canvas.view.offset += vec2(40.0, -15.0);
    f.frames(2);
    f.key(Key::A, Modifiers::COMMAND);
    f.frames(2);
    assert_eq!(f.app().canvas.labels.placements(), before);
}

// --- Dragging --------------------------------------------------------------------------------

/// The screen position of a grid position.
fn screen(f: &Fixture, (x, y): (f32, f32)) -> Pos2 {
    let canvas = f.app().canvas.canvas_rect.expect("drawn");
    f.app().canvas.view.to_screen(canvas, vec2(x, y))
}

/// Drags from the grid position `from` by `by` grid units.
fn drag(f: &mut Fixture, from: (f32, f32), by: (f32, f32)) {
    let a = screen(f, from);
    let b = screen(f, (from.0 + by.0, from.1 + by.1));
    f.drag(a, b, Modifiers::NONE);
    f.frames(2);
}

fn offset(f: &Fixture, id: ComponentId) -> Option<LabelOffset> {
    f.app()
        .doc
        .schematic
        .component(id)
        .expect("there")
        .label_offset
}

fn near(a: (f32, f32), b: (f32, f32)) -> bool {
    (a.0 - b.0).abs() < 0.16 && (a.1 - b.1).abs() < 0.16
}

#[test]
fn dragging_a_component_label_moves_only_the_text_and_undo_and_redo_follow() {
    let mut s = Schematic::new("report");
    let parts = report_circuit(&mut s);
    let mut f = drawn(|doc| *doc = s);
    let original = f.app().doc.schematic.clone();
    let before = of(&f, parts.right).center();
    drag(&mut f, before, (4.0, 3.0));
    let after = of(&f, parts.right).center();
    assert!(near(after, (before.0 + 4.0, before.1 + 3.0)), "{after:?}");
    let moved = f.app().doc.schematic.clone();
    assert_eq!(moved.wires, original.wires);
    assert_eq!(
        moved.components[2].position,
        original.components[2].position
    );
    assert!(offset(&f, parts.right).is_some());

    f.key(Key::Z, Modifiers::COMMAND);
    f.frames(2);
    assert_eq!(offset(&f, parts.right), None, "automatic again");
    f.key(Key::Y, Modifiers::COMMAND);
    f.frames(2);
    assert!(f.app().doc.schematic.content_eq(&moved));
}

#[test]
fn a_drag_that_ends_where_it_began_records_no_step() {
    let mut s = Schematic::new("report");
    let parts = report_circuit(&mut s);
    let mut f = drawn(|doc| *doc = s);
    let original = f.app().doc.schematic.clone();
    let center = of(&f, parts.right).center();
    drag(&mut f, center, (0.0, 0.0));
    assert_eq!(f.app().doc.schematic, original);
    f.key(Key::Z, Modifiers::COMMAND);
    f.frames(2);
    assert!(
        f.app().doc.schematic.components.is_empty(),
        "one undo takes back the drawing itself"
    );
}

#[test]
fn a_hand_placed_label_follows_its_part_and_turns_with_it() {
    let mut s = Schematic::new("report");
    let parts = report_circuit(&mut s);
    let mut f = drawn(|doc| *doc = s);
    let start = of(&f, parts.right).center();
    drag(&mut f, start, (3.0, 0.0));
    let from_part = {
        let c = of(&f, parts.right).center();
        (c.0 - 10.0, c.1 - 6.0)
    };
    f.app_mut()
        .doc
        .apply(|s| s.components[2].position = p(16, 9));
    f.frames(2);
    let c = of(&f, parts.right).center();
    assert!(near(c, (16.0 + from_part.0, 9.0 + from_part.1)), "{c:?}");
    f.app_mut()
        .doc
        .apply(|s| s.components[2].orientation = s.components[2].orientation.rotated());
    f.frames(2);
    let c = of(&f, parts.right).center();
    assert!(near(c, (16.0 - from_part.1, 9.0 + from_part.0)), "{c:?}");
}

#[test]
fn a_wire_does_not_move_a_hand_placed_label() {
    let mut s = Schematic::new("report");
    let parts = report_circuit(&mut s);
    let mut f = drawn(|doc| *doc = s);
    let start = of(&f, parts.right).center();
    drag(&mut f, start, (4.0, 0.0));
    let before = of(&f, parts.right);
    let x = before.center().0.round() as i32;
    f.app_mut().doc.apply(|s| {
        add_wire(s, &[p(x, 2), p(x, 10)]).expect("wire");
    });
    f.frames(2);
    assert_eq!(of(&f, parts.right), before);
}

fn labeled_wire() -> Fixture {
    drawn(|s| {
        add_wire(s, &[p(0, 0), p(10, 0)]).expect("wire");
        add_label(s, p(5, 0), NodeName::new("out").expect("name"));
    })
}

fn node(f: &Fixture) -> (LabelId, GridPoint, Option<LabelOffset>) {
    let l = &f.app().doc.schematic.labels[0];
    (l.id, l.anchor, l.text_offset)
}

#[test]
fn dragging_a_node_name_keeps_the_anchor_and_dragging_the_dot_moves_it() {
    let mut f = labeled_wire();
    let (id, anchor, _) = node(&f);
    let name = area(&f, LabelOwner::Node(id)).center();
    drag(&mut f, name, (0.0, 3.0));
    let (_, after, text) = node(&f);
    assert_eq!(after, anchor);
    assert!(text.is_some());
    let moved = area(&f, LabelOwner::Node(id)).center();
    assert!(near(moved, (name.0, name.1 + 3.0)), "{moved:?}");

    f.key(Key::Z, Modifiers::COMMAND);
    f.frames(2);
    assert_eq!(node(&f).2, None);
    f.key(Key::Y, Modifiers::COMMAND);
    f.frames(2);
    assert_eq!(node(&f).2, text);

    drag(&mut f, (5.0, 0.0), (2.0, 0.0));
    let (_, after, kept) = node(&f);
    assert_eq!(after, p(7, 0));
    assert_eq!(kept, text);
}

#[test]
fn a_copy_keeps_the_hand_chosen_place() {
    let mut s = Schematic::new("report");
    let parts = report_circuit(&mut s);
    let mut f = drawn(|doc| *doc = s);
    let start = of(&f, parts.right).center();
    drag(&mut f, start, (3.0, 1.0));
    let chosen = offset(&f, parts.right);
    let schematic = &f.app().doc.schematic;
    let selection = rigelspice_core::schematic::edit::Selection {
        components: [parts.right].into(),
        ..Default::default()
    };
    let clip = rigelspice_core::schematic::edit::copy_items(schematic, &selection);
    let mut other = Schematic::new("other");
    rigelspice_core::schematic::edit::paste(&mut other, &clip, p(1, 1));
    assert_eq!(other.components[0].label_offset, chosen);
}
