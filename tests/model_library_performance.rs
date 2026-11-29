//! The part list and the model window stay fluid with the most demanding content of the library
//! (feature 010, SC-007; constitution Principle X).
//!
//! A frame time covers handling the input, laying out the interface and turning it into the
//! triangles to draw. The threshold only holds for optimized builds, so the test is ignored in
//! debug builds:
//! `cargo test --release --test model_library_performance -- --include-ignored`.

mod common;

use std::time::{Duration, Instant};

use common::{Fixture, fixture_with_size, settle, wait_for_library};
use eframe::egui::accesskit::Role;
use eframe::egui::{self, MouseWheelSource, MouseWheelUnit, TouchPhase, vec2};
use egui_kittest::kittest::Queryable;
use rigelspice_core::geometry::{GridPoint, Orientation};
use rigelspice_core::library::ModelLibrary;
use rigelspice_core::schematic::edit::place_component;
use rigelspice_core::schematic::{ComponentKind, PartSymbol};

/// One frame at 60 Hz.
const FRAME: Duration = Duration::from_micros(16_700);
const AT: GridPoint = GridPoint::new(10, 10);

/// Runs one frame and returns its time.
fn frame(f: &mut Fixture) -> Duration {
    let start = Instant::now();
    f.harness.step();
    let shapes = f.harness.output().shapes.clone();
    let _ = f.harness.ctx.tessellate(shapes, 1.0);
    start.elapsed()
}

fn frames(f: &mut Fixture, n: usize, times: &mut Vec<Duration>) {
    for _ in 0..n {
        times.push(frame(f));
    }
}

/// Fails when the 95th percentile of `times` is longer than a frame.
fn assert_fluid(what: &str, mut times: Vec<Duration>) {
    times.sort();
    let (median, slow) = (times[times.len() / 2], times[times.len() * 95 / 100]);
    let worst = times[times.len() - 1];
    println!(
        "{what}: median {median:?}, 95th percentile {slow:?}, slowest {worst:?} of {}",
        times.len()
    );
    assert!(slow < FRAME, "{what}: 95th percentile {slow:?}");
}

fn placed(kind: ComponentKind) -> Fixture {
    let mut f = fixture_with_size(1600.0, 1000.0);
    wait_for_library(&mut f);
    f.app_mut()
        .doc
        .apply(|s| place_component(s, kind, AT, Orientation::default()));
    f.frames(2);
    f
}

/// Opens the popup of the component, timing its frames.
fn open(f: &mut Fixture, times: &mut Vec<Duration>) {
    f.frames(30);
    let pos = f.grid_to_screen(AT);
    f.double_click_at(pos);
    assert!(f.app().param_dialog.is_some());
    frames(f, 4, times);
}

fn click(f: &mut Fixture, label: &str, times: &mut Vec<Duration>) {
    f.harness.get_by_label(label).click();
    frames(f, 4, times);
}

#[test]
#[cfg_attr(
    debug_assertions,
    ignore = "timing thresholds apply to optimized builds; run with cargo test --release --test model_library_performance"
)]
fn the_longest_part_list_stays_fluid() {
    let library = ModelLibrary::bundled().expect("the built-in library loads");
    let longest = library
        .groups()
        .iter()
        .flat_map(|g| &g.parts)
        .filter(|e| e.part.symbol() == PartSymbol::Nmos)
        .count();
    assert!(longest > 1000, "{longest}");
    let mut f = placed(ComponentKind::Nmos);

    let mut opening = Vec::new();
    for _ in 0..10 {
        open(&mut f, &mut opening);
        click(&mut f, "External", &mut opening);
        click(&mut f, "Cancel", &mut Vec::new());
        assert!(f.app().param_dialog.is_none());
    }
    assert_fluid("opening the popup", opening);

    open(&mut f, &mut Vec::new());
    click(&mut f, "External", &mut Vec::new());
    // Every group open: the list holds every N-channel part.
    let groups: Vec<String> = library
        .rows(PartSymbol::Nmos, "", &Default::default())
        .iter()
        .filter_map(|row| match row {
            rigelspice_core::library::Row::Group { name, .. } => Some((*name).to_owned()),
            rigelspice_core::library::Row::Part(_) => None,
        })
        .collect();
    let mut opening = Vec::new();
    let dialog = f.app_mut().param_dialog.as_mut().expect("a popup");
    dialog.picker.open.extend(groups.iter().cloned());
    frames(&mut f, 20, &mut opening);
    for _ in 0..20 {
        click(&mut f, &format!("Group {}", groups[0]), &mut opening);
    }
    assert_fluid("opening and closing a group", opening);

    let first = f
        .harness
        .get_by_label(&format!("Group {}", groups[0]))
        .rect();
    f.harness
        .event(egui::Event::PointerMoved(first.center() + vec2(0.0, 40.0)));
    f.frames(2);
    let mut scrolling = Vec::new();
    for step in 0..300 {
        let down = if step < 150 { -120.0 } else { 120.0 };
        f.harness.event(egui::Event::MouseWheel {
            unit: MouseWheelUnit::Point,
            delta: vec2(0.0, down),
            phase: TouchPhase::Move,
            source: MouseWheelSource::Wheel,
            modifiers: egui::Modifiers::NONE,
        });
        scrolling.push(frame(&mut f));
        if step == 149 {
            let first = format!("Group {}", groups[0]);
            let there = f.harness.query_by_label(&first).is_some();
            assert!(!there, "the list scrolled");
        }
    }
    assert_fluid("scrolling the list", scrolling);

    f.harness
        .get_by_role_and_label(Role::TextInput, "Search parts")
        .focus();
    f.frames(2);
    let mut typing = Vec::new();
    for _ in 0..10 {
        for letter in ["I", "R", "F", "7"] {
            f.harness
                .get_by_role_and_label(Role::TextInput, "Search parts")
                .type_text(letter);
            frames(&mut f, 2, &mut typing);
        }
        click(&mut f, "Clear", &mut typing);
        f.harness
            .get_by_role_and_label(Role::TextInput, "Search parts")
            .focus();
        frames(&mut f, 2, &mut typing);
    }
    assert_fluid("typing in the search field", typing);
}

#[test]
#[cfg_attr(
    debug_assertions,
    ignore = "timing thresholds apply to optimized builds; run with cargo test --release --test model_library_performance"
)]
fn the_longest_model_code_stays_fluid() {
    let library = ModelLibrary::bundled().expect("the built-in library loads");
    let longest = library
        .groups()
        .iter()
        .flat_map(|g| &g.parts)
        .max_by_key(|e| e.part.definition().iter().map(String::len).sum::<usize>())
        .expect("parts")
        .part
        .clone();
    let kind = ComponentKind::ALL
        .into_iter()
        .find(|k| k.part_symbol() == Some(longest.symbol()))
        .expect("a kind");
    let mut f = placed(kind);
    f.app_mut().doc.apply(|s| {
        let id = s.components[0].id;
        s.component_mut(id)
            .expect("placed")
            .params
            .set_library_part(longest.clone())
            .expect("a part of the kind");
    });
    f.frames(2);
    open(&mut f, &mut Vec::new());
    settle(&mut f);
    let mut times = Vec::new();
    for _ in 0..10 {
        f.harness.get_by_label("Show model").focus();
        f.frames(4);
        click(&mut f, "Show model", &mut times);
        frames(&mut f, 10, &mut times);
        let pos = f.harness.ctx.content_rect().center();
        f.harness.event(egui::Event::PointerMoved(pos));
        for step in 0..20 {
            let down = if step < 10 { -120.0 } else { 120.0 };
            f.harness.event(egui::Event::MouseWheel {
                unit: MouseWheelUnit::Point,
                delta: vec2(down, down),
                phase: TouchPhase::Move,
                source: MouseWheelSource::Wheel,
                modifiers: egui::Modifiers::NONE,
            });
            times.push(frame(&mut f));
        }
        click(&mut f, "Close", &mut times);
    }
    println!("longest: {} {}", longest.library(), longest.name());
    assert_fluid("showing the longest model code", times);
}
