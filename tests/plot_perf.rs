//! The plot stays responsive with a million samples (spec 003, SC-006), and the signal list with
//! a thousand signals (spec 004, SC-003).
//!
//! The thresholds only hold for optimized builds, so the test is ignored in debug builds and runs
//! in the quality gate with: `cargo test --release --test plot_perf -- --include-ignored`.

mod common;

use std::f64::consts::TAU;
use std::time::{Duration, Instant};

use common::{Fixture, fixture, signal_row, signals_button, simulate};
use eframe::egui::{self, Modifiers, MouseWheelUnit, PointerButton, Pos2, TouchPhase, pos2, vec2};
use egui_kittest::kittest::Queryable;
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
    view.selected = ["v(a)", "v(b)"].into_iter().collect();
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

/// `count` voltages of three samples.
fn nodes(count: usize) -> ResultSet {
    let vector = |name: String, quantity, data| Vector {
        name,
        quantity,
        data: VectorData::Real(data),
    };
    ResultSet {
        plots: vec![PlotData {
            name: "Transient Analysis".into(),
            analysis: AnalysisKind::Transient,
            scale: vector("time".into(), Quantity::Time, vec![0.0, 1e-3, 2e-3]),
            vectors: (1..=count)
                .map(|i| {
                    let name = format!("v(n{i})");
                    vector(name, Quantity::Voltage, vec![0.0, 1.0, 0.0])
                })
                .collect(),
        }],
    }
}

/// The slowest of `n` frames.
fn slowest_frames(f: &mut Fixture, n: usize) -> Duration {
    (0..n).map(|_| frame_time(f)).max().unwrap_or_default()
}

#[test]
#[cfg_attr(
    debug_assertions,
    ignore = "timing thresholds apply to optimized builds; run with cargo test --release --test plot_perf"
)]
fn the_signal_list_stays_under_100_ms_with_1000_signals() {
    // Spec 004, SC-003.
    let mut f = fixture();
    simulate(&mut f, nodes(1_000));
    f.frames(4);
    let limit = Duration::from_millis(100);

    // Opening.
    signals_button(&f).click();
    let slowest = slowest_frames(&mut f, 6);
    assert!(f.app().plot.signal_list_open);
    assert!(slowest < limit, "opening: {slowest:?}");

    // Scrolling.
    let over = signal_row(&f, "v(n3)").rect().center();
    pointer(&mut f, over, None);
    let mut slowest = frame_time(&mut f);
    for _ in 0..12 {
        f.harness.event(egui::Event::MouseWheel {
            unit: MouseWheelUnit::Point,
            delta: vec2(0.0, -400.0),
            modifiers: Modifiers::NONE,
            phase: TouchPhase::Move,
            source: egui::MouseWheelSource::Unknown,
        });
        slowest = slowest.max(frame_time(&mut f));
    }
    assert!(
        signal_row(&f, "v(n3)").rect().bottom() < over.y - 100.0,
        "the list scrolled"
    );
    assert!(slowest < limit, "scrolling: {slowest:?}");

    // Filtering, one character at a time, and back to the whole list.
    signals_button(&f).get_by_label("Filter signals").focus();
    f.frames(2);
    let mut slowest = Duration::ZERO;
    for text in ["n", "9", "9"] {
        f.harness.event(egui::Event::Text(text.to_owned()));
        slowest = slowest.max(slowest_frames(&mut f, 3));
    }
    assert_eq!(f.app().plot.filter, "n99");
    for _ in 0..3 {
        f.harness.key_press(egui::Key::Backspace);
        slowest = slowest.max(slowest_frames(&mut f, 3));
    }
    assert_eq!(f.app().plot.filter, "");
    assert!(slowest < limit, "filtering: {slowest:?}");
}
