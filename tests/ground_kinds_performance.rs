//! Cycling the attached ground and moving it over a large circuit stays fluid (feature 038,
//! SC-004; constitution Principle X).
//!
//! A frame time covers handling the input, laying out the interface and turning it into the
//! triangles to draw. The threshold only holds for optimized builds, so the test is ignored in
//! debug builds:
//! `cargo test --release --test ground_kinds_performance -- --include-ignored`.

mod common;

use std::time::{Duration, Instant};

use common::{Fixture, fixture_with_size};
use eframe::egui::{self, Key, Modifiers};
use rigelspice_core::geometry::{GridPoint, Orientation};
use rigelspice_core::schematic::ComponentKind;
use rigelspice_core::schematic::edit::place_component;

/// One frame at 60 Hz.
const FRAME: Duration = Duration::from_micros(16_700);

/// Runs one frame and returns its time.
fn frame(f: &mut Fixture) -> Duration {
    let start = Instant::now();
    f.harness.step();
    let shapes = f.harness.output().shapes.clone();
    let _ = f.harness.ctx.tessellate(shapes, 1.0);
    start.elapsed()
}

/// Several hundred parts, a third of them grounds of every kind.
fn large_circuit() -> Fixture {
    use ComponentKind::*;
    let mut f = fixture_with_size(1600.0, 1000.0);
    f.app_mut().doc.apply(|s| {
        let kinds = [
            Resistor,
            Ground,
            Capacitor,
            ChassisGround,
            Diode,
            DigitalGround,
        ];
        for i in 0..600 {
            let at = GridPoint::new((i % 30) * 6, (i / 30) * 5);
            let kind = kinds[i as usize % kinds.len()];
            place_component(s, kind, at, Orientation::default());
        }
    });
    f.frames(2);
    f
}

#[test]
#[cfg_attr(
    debug_assertions,
    ignore = "timing thresholds apply to optimized builds; run with cargo test --release --test ground_kinds_performance"
)]
fn cycling_the_ground_over_a_large_circuit_stays_fluid() {
    let mut f = large_circuit();
    let mut times = Vec::new();
    for i in 0..120 {
        let at = GridPoint::new(4 + i % 40, 4 + i % 20);
        let pos = f.grid_to_screen(at);
        f.harness.event(egui::Event::PointerMoved(pos));
        if i % 4 == 0 {
            f.harness.key_press_modifiers(Modifiers::NONE, Key::G);
        }
        times.push(frame(&mut f));
    }
    times.sort();
    let slow = times[times.len() * 95 / 100];
    println!(
        "95th percentile {slow:?}, slowest {:?}",
        times[times.len() - 1]
    );
    assert!(slow < FRAME, "95th percentile {slow:?}");
}
