//! Feature 024: the panel with its 43 components, a dense circuit of the new parts and pressing
//! part keys stay fluid (constitution Principle X).
//!
//! `cargo test --release --test missing_parts_performance -- --include-ignored`.

mod common;

use common::{FRAME, Fixture, assert_60_fps, fixture_with_size, frame_time};
use eframe::egui::{self, Key, Modifiers, MouseWheelSource, MouseWheelUnit, TouchPhase, vec2};
use rigelspice_core::geometry::{GridPoint, Orientation};
use rigelspice_core::schematic::ComponentKind;
use rigelspice_core::schematic::edit::place_component;

const NEW: [ComponentKind; 8] = [
    ComponentKind::Transformer,
    ComponentKind::SymmetricTransformer,
    ComponentKind::MutualInductors,
    ComponentKind::MutualInductors3,
    ComponentKind::Njfet,
    ComponentKind::Pjfet,
    ComponentKind::TransmissionLine,
    ComponentKind::TransmissionLine4,
];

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
    ignore = "timing thresholds apply to optimized builds; run with cargo test --release --test missing_parts_performance"
)]
fn the_new_parts_stay_fluid() {
    assert!(FRAME.as_micros() > 0);
    let mut f = fixture_with_size(1600.0, 1000.0);

    // The panel with all its components.
    let mut times = Vec::new();
    scroll(&mut f, egui::pos2(1500.0, 500.0), &mut times);
    assert_60_fps("panel", times);

    // A circuit of 160 new parts, zoomed and panned.
    f.app_mut().doc.apply(|s| {
        for i in 0..160 {
            let at = GridPoint::new((i % 16) * 14, (i / 16) * 14);
            place_component(s, NEW[i as usize % NEW.len()], at, Orientation::default());
        }
    });
    f.app_mut().canvas.fit_request = true;
    f.frames(3);
    let mut times = Vec::new();
    scroll(&mut f, egui::pos2(600.0, 400.0), &mut times);
    assert_60_fps("canvas with 160 new parts", times);

    // Pressing part keys, which end a tool and attach the next kind.
    let mut times = Vec::new();
    for i in 0..60 {
        let key = [Key::D, Key::Q, Key::T, Key::J][i % 4];
        f.harness.key_press_modifiers(Modifiers::NONE, key);
        times.push(frame_time(&mut f));
    }
    assert_60_fps("part keys", times);
}
