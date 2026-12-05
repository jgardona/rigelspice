//! Feature 023, SC-005: the panel, the popup with a very large file, large boxes on the canvas
//! and the gallery stay fluid (constitution Principle X).
//!
//! `cargo test --release --test file_components_performance -- --include-ignored`.

mod common;
#[path = "common/files.rs"]
mod files;

use std::fmt::Write as _;
use std::time::{Duration, Instant};

use common::{Fixture, fixture_with_size};
use eframe::egui::{self, MouseWheelSource, MouseWheelUnit, TouchPhase, vec2};
use files::{click, open, place, type_in, wait_for_file};
use rigelspice_core::geometry::{GridPoint, Orientation};
use rigelspice_core::schematic::edit::place_component;
use rigelspice_core::schematic::{ComponentKind, ComponentParams, GenericDevice};

/// One frame at 60 Hz.
const FRAME: Duration = Duration::from_micros(16_700);

fn frame(f: &mut Fixture) -> Duration {
    let start = Instant::now();
    f.harness.step();
    let shapes = f.harness.output().shapes.clone();
    let _ = f.harness.ctx.tessellate(shapes, 1.0);
    start.elapsed()
}

/// Scrolls and moves the pointer at `at`, timing the frames.
fn scroll(f: &mut Fixture, at: egui::Pos2, times: &mut Vec<Duration>) {
    f.harness.event(egui::Event::PointerMoved(at));
    for i in 0..60 {
        let up = if i < 30 { -1.0 } else { 1.0 };
        f.harness.event(egui::Event::MouseWheel {
            unit: MouseWheelUnit::Point,
            delta: vec2(0.0, 60.0 * up),
            phase: TouchPhase::Move,
            source: MouseWheelSource::Wheel,
            modifiers: egui::Modifiers::NONE,
        });
        times.push(frame(f));
    }
}

fn assert_fluid(what: &str, mut times: Vec<Duration>) {
    times.sort();
    let slow = times[times.len() * 95 / 100];
    println!("{what}: 95th percentile {slow:?} of {}", times.len());
    assert!(slow < FRAME, "{what}: 95th percentile {slow:?}");
}

#[test]
#[cfg_attr(
    debug_assertions,
    ignore = "timing thresholds apply to optimized builds; run with cargo test --release --test file_components_performance"
)]
fn the_file_components_stay_fluid() {
    let mut text = String::new();
    for i in 0..3000 {
        let _ = writeln!(text, ".subckt part{i} a b c\nR1 a b 1\nR2 b c 1\n.ends");
    }
    let file = std::env::temp_dir().join(format!("rigelspice-023-big-{}.lib", std::process::id()));
    std::fs::write(&file, text).unwrap();

    let mut f = fixture_with_size(1600.0, 1000.0);
    let mut times = Vec::new();
    scroll(&mut f, egui::pos2(1500.0, 500.0), &mut times);
    assert_fluid("panel", times);

    place(&mut f, ComponentKind::SpiceLibrary);
    open(&mut f);
    f.dialogs.model.lock().unwrap().push_back(file.clone());
    click(&mut f, "Browse…");
    wait_for_file(&mut f);
    let mut times = Vec::new();
    scroll(&mut f, egui::pos2(800.0, 500.0), &mut times);
    type_in(&mut f, "Search parts", "part29");
    times.extend((0..30).map(|_| frame(&mut f)));
    assert_fluid("popup with 3000 parts", times);

    click(&mut f, "part29");
    click(&mut f, "Gallery…");
    let times = (0..60)
        .map(|i| {
            f.harness.event(egui::Event::PointerMoved(egui::pos2(
                600.0 + i as f32 * 5.0,
                480.0,
            )));
            frame(&mut f)
        })
        .collect();
    assert_fluid("gallery", times);
    std::fs::remove_file(&file).unwrap();

    let mut f = fixture_with_size(1600.0, 1000.0);
    f.app_mut().doc.apply(|s| {
        for i in 0..40 {
            let at = GridPoint::new((i % 8) * 12, (i / 8) * 44);
            let id = place_component(s, ComponentKind::SpiceGeneric, at, Orientation::default());
            let device = GenericDevice::new(40, 'X', "m", "").unwrap();
            s.component_mut(id).unwrap().params = ComponentParams::SpiceGeneric(device);
        }
    });
    f.app_mut().canvas.fit_request = true;
    f.frames(3);
    let mut times = Vec::new();
    scroll(&mut f, egui::pos2(600.0, 400.0), &mut times);
    assert_fluid("canvas with 40-pin boxes", times);
}
