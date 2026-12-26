//! Placing labels keeps the editor fluid on a large drawing (feature 037, SC-003).
//!
//! The time threshold only holds for optimized builds, so the test is ignored in debug builds:
//! `cargo test --release --test label_performance -- --include-ignored`.

mod common;

use std::time::Duration;

use common::{Fixture, assert_60_fps, fixture_with_size, frame_time};
use eframe::egui::{self, Event, Modifiers, PointerButton, Pos2, vec2};
use rigelspice::ui::canvas::{PlaceKind, Tool};
use rigelspice_core::geometry::{GridPoint, Orientation};
use rigelspice_core::schematic::edit::{add_label, add_wire, place_component};
use rigelspice_core::schematic::label_layout::LabelOwner;
use rigelspice_core::schematic::{ComponentKind, NodeName};

const PARTS: i32 = 200;
const COLUMNS: i32 = 20;

fn at(i: i32) -> GridPoint {
    GridPoint::new((i % COLUMNS) * 8, (i / COLUMNS) * 6)
}

/// Resistors in rows, each wired to the next, every tenth node labeled.
fn circuit() -> Fixture {
    let mut f = fixture_with_size(1600.0, 1000.0);
    f.app_mut().doc.apply(|s| {
        for i in 0..PARTS {
            place_component(s, ComponentKind::Resistor, at(i), Orientation::default());
            let p = at(i);
            let pin = |x: i32, y: i32| GridPoint::new(p.x + x, p.y + y);
            add_wire(s, &[pin(2, 0), pin(4, 0), pin(4, 2), pin(6, 2), pin(6, 0)]).expect("wire");
            if i % 10 == 0 {
                add_label(s, pin(4, 0), NodeName::new(&format!("n{i}")).expect("name"));
            }
        }
    });
    f.app_mut().canvas.fit_request = true;
    f.frames(4);
    f
}

fn screen(f: &Fixture, x: f32, y: f32) -> Pos2 {
    let canvas = f.app().canvas.canvas_rect.expect("drawn");
    f.app().canvas.view.to_screen(canvas, vec2(x, y))
}

fn button(f: &mut Fixture, pos: Pos2, pressed: bool) {
    f.harness.event(Event::PointerButton {
        pos,
        button: PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    });
}

/// Drags from `from` over many frames, one grid step at a time, timing each.
fn drag(f: &mut Fixture, from: (f32, f32), times: &mut Vec<Duration>) {
    let start = screen(f, from.0, from.1);
    f.harness.hover_at(start);
    f.frames(1);
    button(f, start, true);
    f.frames(1);
    for step in 1..40 {
        let to = screen(f, from.0 + step as f32 * 0.5, from.1 + step as f32 * 0.25);
        f.harness.hover_at(to);
        times.push(frame_time(f));
    }
    let end = screen(f, from.0 + 20.0, from.1 + 10.0);
    button(f, end, false);
    times.push(frame_time(f));
}

#[test]
#[cfg_attr(debug_assertions, ignore = "the time limit holds for optimized builds")]
fn editing_a_large_drawing_keeps_the_frame_time() {
    let mut f = circuit();
    let mut times = Vec::new();

    let part = at(45);
    drag(&mut f, (part.x as f32, part.y as f32), &mut times);

    let id = f.app().doc.schematic.components[105].id;
    let center = f
        .app()
        .canvas
        .labels
        .area(LabelOwner::Component(id))
        .expect("placed")
        .center();
    drag(&mut f, center, &mut times);
    assert!(f.app().doc.schematic.components[105].label_offset.is_some());

    f.app_mut()
        .canvas
        .start_placing(PlaceKind::Component(ComponentKind::Resistor));
    for step in 0..40 {
        let pos = screen(&f, step as f32 * 3.0, 62.0 + step as f32 % 4.0);
        f.harness.hover_at(pos);
        times.push(frame_time(&mut f));
        if step % 4 == 0 {
            f.click_at(pos);
            times.push(frame_time(&mut f));
        }
    }
    f.app_mut().canvas.tool.0 = Tool::Select;

    for step in 0..40 {
        f.app_mut().canvas.view.offset += vec2(4.0, 2.0);
        times.push(frame_time(&mut f));
        let factor = if step % 2 == 0 { 1.05 } else { 0.97 };
        f.harness.event(egui::Event::Zoom(factor));
        f.app_mut().canvas.view.zoom *= factor;
        times.push(frame_time(&mut f));
    }
    assert_60_fps("editing with labels", times);
}
