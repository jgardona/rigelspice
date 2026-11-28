//! SC-006: the plot stays responsive with a million samples.
//!
//! The thresholds only hold for optimized builds, so the test is ignored in debug builds and runs
//! in the quality gate with: `cargo test --release --test plot_perf -- --include-ignored`.

mod common;

use std::f64::consts::TAU;
use std::time::{Duration, Instant};

use common::{Fixture, fixture, simulate};
use eframe::egui::{self, Modifiers, PointerButton, Pos2, pos2, vec2};
use rigelspice_core::sim::{AnalysisKind, PlotData, Quantity, ResultSet, Vector, VectorData};

/// A million samples of two noisy sines.
fn million() -> ResultSet {
    let n = 1_000_000;
    let t: Vec<f64> = (0..n).map(|i| f64::from(i) * 1e-8).collect();
    let signal = |name: &str, phase: f64| Vector {
        name: name.into(),
        quantity: Quantity::Voltage,
        data: VectorData::Real(
            t.iter()
                .map(|t| (TAU * 1e4 * t + phase).sin() + 0.1 * (TAU * 3.7e6 * t).sin())
                .collect(),
        ),
    };
    ResultSet {
        plots: vec![PlotData {
            name: "Transient Analysis".into(),
            analysis: AnalysisKind::Transient,
            vectors: vec![signal("v(a)", 0.0), signal("v(b)", 1.0)],
            scale: Vector {
                name: "time".into(),
                quantity: Quantity::Time,
                data: VectorData::Real(t),
            },
        }],
    }
}

/// Draws one frame, including turning its shapes into triangles, and returns how long it took.
fn frame_time(f: &mut Fixture) -> Duration {
    let start = Instant::now();
    f.harness.step();
    let shapes = f.harness.output().shapes.clone();
    let pixels_per_point = f.harness.output().pixels_per_point;
    let triangles = f.harness.ctx.tessellate(shapes, pixels_per_point);
    assert!(!triangles.is_empty());
    start.elapsed()
}

fn pointer(f: &mut Fixture, at: Pos2, pressed: Option<bool>) {
    match pressed {
        None => f.harness.event(egui::Event::PointerMoved(at)),
        Some(pressed) => f.harness.event(egui::Event::PointerButton {
            pos: at,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        }),
    }
}

/// Drags from `from` in twelve steps and returns the slowest frame.
fn slowest_drag(f: &mut Fixture, from: Pos2, step: egui::Vec2) -> Duration {
    pointer(f, from, None);
    frame_time(f);
    pointer(f, from, Some(true));
    let mut slowest = frame_time(f);
    for i in 1..=12 {
        pointer(f, from + step * i as f32, None);
        slowest = slowest.max(frame_time(f));
    }
    pointer(f, from + step * 12.0, Some(false));
    slowest.max(frame_time(f))
}

#[test]
#[cfg_attr(
    debug_assertions,
    ignore = "timing thresholds apply to optimized builds; run with cargo test --release --test plot_perf"
)]
fn panning_zooming_and_dragging_cursors_stay_under_100_ms() {
    let mut f = fixture();
    simulate(&mut f, million());
    let analysis = AnalysisKind::Transient;
    let view = &mut f.app_mut().plot;
    view.selected = vec!["v(a)".into(), "v(b)".into()];
    view.set_measured("v(a)", true, &analysis);
    view.set_measured("v(b)", true, &analysis);
    view.compare = [Some("v(a)".into()), Some("v(b)".into())];
    view.place_x(0, 2e-3);
    view.place_x(1, 6e-3);
    f.frames(6);
    let area = *f.app().plot.transform().expect("plot drawn").frame();
    let limit = Duration::from_millis(100);

    // Panning.
    let slowest = slowest_drag(&mut f, area.center() + vec2(40.0, 30.0), vec2(8.0, 0.0));
    assert!(slowest < limit, "panning: {slowest:?}");

    // Zooming, from the whole result down to a small part of it.
    let mut slowest = Duration::ZERO;
    for part in [1.0, 2.0, 5.0, 20.0, 100.0, 1.0] {
        f.app_mut().plot.zoom_x(0.0, 1e-2 / part);
        slowest = slowest.max(frame_time(&mut f)).max(frame_time(&mut f));
    }
    assert!(slowest < limit, "zooming: {slowest:?}");

    // Dragging a cursor, which changes the window of every measurement.
    f.frames(4);
    let transform = f.app().plot.transform().expect("plot drawn");
    let x = f.app().plot.x_cursors[0].as_ref().expect("placed").x;
    let from = pos2(transform.position_from_point_x(x), area.center().y);
    let slowest = slowest_drag(&mut f, from, vec2(6.0, 0.0));
    assert!(slowest < limit, "dragging a cursor: {slowest:?}");
    let moved = f.app().plot.x_cursors[0].as_ref().expect("placed").x;
    assert!(moved > x, "the cursor was dragged");
}
