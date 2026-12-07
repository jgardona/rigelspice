//! Feature 025: the panel with its polarized capacitor item, a dense circuit of polarized
//! capacitors, and pressing `C` stay fluid (constitution Principle X, 16.7 ms at the 95th
//! percentile).
//!
//! `cargo test --release --test polarized_capacitor_performance -- --include-ignored`.

mod common;

use common::{Fixture, assert_60_fps, fixture_with_size, frame_time};
use eframe::egui::{self, Key, Modifiers, MouseWheelSource, MouseWheelUnit, TouchPhase, vec2};
use rigelspice_core::geometry::{GridPoint, Orientation};
use rigelspice_core::schematic::ComponentKind;
use rigelspice_core::schematic::edit::place_component;

/// Scrolls over `at`, timing the frames.
fn scroll(f: &mut Fixture, at: egui::Pos2, times: &mut Vec<std::time::Duration>) {
    f.harness.event(egui::Event::PointerMoved(at));
    for i in 0..60 {
        let up = if i < 30 { -1.0 } else { 1.0 };
        f.harness.event(egui::Event::MouseWheel {
            unit: MouseWheelUnit::Point,
            delta: vec2(0.0, 60.0 * up),
            phase: TouchPhase::Move,
            source: MouseWheelSource::Wheel,
            modifiers: Modifiers::NONE,
        });
        times.push(frame_time(f));
    }
}

#[test]
#[cfg_attr(
    debug_assertions,
    ignore = "timing thresholds apply to optimized builds; run with cargo test --release --test polarized_capacitor_performance"
)]
fn the_polarized_capacitor_stays_fluid() {
    let mut f = fixture_with_size(1600.0, 1000.0);

    // The panel with its eleven passives.
    let mut times = Vec::new();
    scroll(&mut f, egui::pos2(1500.0, 500.0), &mut times);
    assert_60_fps("panel", times);

    // A circuit of 200 polarized capacitors, zoomed and panned.
    f.app_mut().doc.apply(|s| {
        for i in 0..200 {
            let at = GridPoint::new((i % 20) * 14, (i / 20) * 14);
            place_component(
                s,
                ComponentKind::PolarizedCapacitor,
                at,
                Orientation::default(),
            );
        }
    });
    f.app_mut().canvas.fit_request = true;
    f.frames(3);
    let mut times = Vec::new();
    scroll(&mut f, egui::pos2(600.0, 400.0), &mut times);
    assert_60_fps("canvas with 200 polarized capacitors", times);

    // Pressing `C` again and again, which cycles the attached capacitor.
    let mut times = Vec::new();
    for _ in 0..60 {
        f.harness.key_press_modifiers(Modifiers::NONE, Key::C);
        times.push(frame_time(&mut f));
    }
    assert_60_fps("the C key", times);
}
