//! The plot stays responsive with a million samples (spec 003, SC-006), the signal list and the
//! **Math…** dialog keep 60 frames per second with a thousand signals (spec 011, SC-004), and so
//! do the AC view list and a linear AC plot with many samples (spec 012, SC-005).
//!
//! The thresholds only hold for optimized builds, so the test is ignored in debug builds and runs
//! in the quality gate with: `cargo test --release --test plot_perf -- --include-ignored`.

mod common;

use std::f64::consts::TAU;
use std::time::Duration;

use common::{
    AC_VIEWS, Fixture, ac_view_list, assert_60_fps, dialog_rect, fixture, frame_time, signal_row,
    signals_button, simulate,
};
use eframe::egui::accesskit::Role;
use eframe::egui::{self, Modifiers, MouseWheelUnit, PointerButton, Pos2, TouchPhase, pos2, vec2};
use egui_kittest::kittest::Queryable;
use rigelspice::ui::plot_pane::AcMode;
use rigelspice_core::sim::{
    AnalysisKind, Complex64, PlotData, Quantity, ResultSet, Vector, VectorData,
};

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

#[test]
#[cfg_attr(
    debug_assertions,
    ignore = "timing thresholds apply to optimized builds; run with cargo test --release --test plot_perf"
)]
fn toggling_cursors_keeps_60_fps() {
    let mut f = fixture();
    simulate(&mut f, million());
    f.app_mut().plot.selected = ["v(a)", "v(b)"].into_iter().collect();
    f.frames(6);

    // Each button adds and removes its cursor twice. The pointer events are sent one at a time:
    // `click` would queue all three, and one step would then time three frames as one.
    let mut times = Vec::new();
    for round in 0..4 {
        for name in ["X1", "X2", "Y1", "Y2"] {
            let button = f.harness.get_by_role_and_label(Role::Button, name);
            let at = button.rect().center();
            for pressed in [None, Some(true), Some(false)] {
                pointer(&mut f, at, pressed);
                times.push(frame_time(&mut f));
            }
            times.extend(frame_times(&mut f, 2));
        }
        // Even rounds add the cursors and odd rounds remove them.
        let view = &f.app().plot;
        let placed =
            view.x_cursors.iter().flatten().count() + view.y_cursors.iter().flatten().count();
        assert_eq!(placed, if round % 2 == 0 { 4 } else { 0 });
    }
    assert!(f.app().plot.x_cursors.iter().all(Option::is_none));
    assert_60_fps("toggling cursors", times);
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

/// The times of `n` frames.
fn frame_times(f: &mut Fixture, n: usize) -> Vec<Duration> {
    (0..n).map(|_| frame_time(f)).collect()
}

/// Scrolls down under the pointer, one step per frame, and returns the frame times.
fn scroll(f: &mut Fixture, over: Pos2) -> Vec<Duration> {
    pointer(f, over, None);
    let mut times = vec![frame_time(f)];
    for _ in 0..24 {
        f.harness.event(egui::Event::MouseWheel {
            unit: MouseWheelUnit::Point,
            delta: vec2(0.0, -200.0),
            modifiers: Modifiers::NONE,
            phase: TouchPhase::Move,
            source: egui::MouseWheelSource::Unknown,
        });
        times.push(frame_time(f));
    }
    times
}

#[test]
#[cfg_attr(
    debug_assertions,
    ignore = "timing thresholds apply to optimized builds; run with cargo test --release --test plot_perf"
)]
fn the_signal_list_keeps_60_fps_with_1000_signals() {
    let mut f = fixture();
    simulate(&mut f, nodes(1_000));
    f.frames(4);
    assert!(f.harness.query_by_label("Signals 1/1000").is_some());

    signals_button(&f).click();
    let opening = frame_times(&mut f, 24);
    assert!(f.app().plot.signal_list_open);
    assert_60_fps("opening", opening);

    let over = signal_row(&f, "v(n3)").rect().center();
    let scrolling = scroll(&mut f, over);
    assert!(
        signal_row(&f, "v(n3)").rect().bottom() < over.y - 100.0,
        "the list scrolled"
    );
    assert_60_fps("scrolling", scrolling);

    // Filtering, one character at a time, and back to the whole list.
    signals_button(&f).get_by_label("Filter signals").focus();
    f.frames(2);
    let mut filtering = Vec::new();
    for text in ["n", "9", "9"] {
        f.harness.event(egui::Event::Text(text.to_owned()));
        filtering.extend(frame_times(&mut f, 4));
    }
    assert_eq!(f.app().plot.filter, "n99");
    for _ in 0..3 {
        f.harness.key_press(egui::Key::Backspace);
        filtering.extend(frame_times(&mut f, 4));
    }
    assert_eq!(f.app().plot.filter, "");
    assert_60_fps("filtering", filtering);
}

#[test]
#[cfg_attr(
    debug_assertions,
    ignore = "timing thresholds apply to optimized builds; run with cargo test --release --test plot_perf"
)]
fn the_math_dialog_keeps_60_fps_with_1000_signals() {
    let mut f = fixture();
    simulate(&mut f, nodes(1_000));
    f.frames(4);

    f.harness.get_by_label("Math…").click();
    let opening = frame_times(&mut f, 24);
    assert!(f.app().plot.math_dialog.is_some());
    assert_60_fps("opening", opening);

    f.harness
        .get_by_role_and_label(Role::TextInput, "Expression")
        .focus();
    f.frames(2);
    let mut typing = Vec::new();
    for _ in 0..24 {
        f.harness.event(egui::Event::Text("v".to_owned()));
        typing.push(frame_time(&mut f));
    }
    let dialog = f.app().plot.math_dialog.as_ref().expect("open");
    assert_eq!(dialog.expression, "v".repeat(24));
    assert_60_fps("typing", typing);

    let first = f.harness.get_by_label("+ v(n1)").rect();
    let over = dialog_rect(&f, egui::Id::unique("math_dialog")).center();
    let scrolling = scroll(&mut f, over);
    let moved = f.harness.get_by_label("+ v(n1)").rect();
    assert!(moved.top() < first.top() - 100.0, "the dialog scrolled");
    assert_60_fps("scrolling", scrolling);
}

/// `signals` first-order low-passes of `samples` frequencies each, from 10 Hz to 10 MHz.
fn low_passes(signals: usize, samples: usize) -> ResultSet {
    let frequencies: Vec<f64> = (0..samples)
        .map(|i| 10f64.powf(1.0 + 6.0 * i as f64 / (samples - 1) as f64))
        .collect();
    let vector = |name: String, quantity, data| Vector {
        name,
        quantity,
        data: VectorData::Complex(data),
    };
    let response = |cutoff: f64| {
        frequencies
            .iter()
            .map(|f| {
                let r = f / cutoff;
                Complex64::new(1.0 / (1.0 + r * r), -r / (1.0 + r * r))
            })
            .collect()
    };
    ResultSet {
        plots: vec![PlotData {
            name: "AC Analysis".into(),
            analysis: AnalysisKind::Ac,
            scale: vector(
                "frequency".into(),
                Quantity::Frequency,
                frequencies
                    .iter()
                    .map(|&f| Complex64::new(f, 0.0))
                    .collect(),
            ),
            vectors: (1..=signals)
                .map(|i| {
                    let cutoff = 1e3 * i as f64;
                    vector(format!("v(n{i})"), Quantity::Voltage, response(cutoff))
                })
                .collect(),
        }],
    }
}

/// The application showing all of `signals` low-passes.
fn showing_low_passes(signals: usize, samples: usize) -> Fixture {
    let mut f = fixture();
    simulate(&mut f, low_passes(signals, samples));
    f.app_mut().plot.selected = (1..=signals).map(|i| format!("v(n{i})")).collect();
    f.frames(6);
    f
}

#[test]
#[cfg_attr(
    debug_assertions,
    ignore = "timing thresholds apply to optimized builds; run with cargo test --release --test plot_perf"
)]
fn the_ac_view_list_keeps_60_fps() {
    let mut f = showing_low_passes(8, 20_000);
    let mut times = Vec::new();
    // Every view in turn, ending where it began: each choice changes what is drawn.
    for view in AC_VIEWS.into_iter().cycle().skip(1).take(AC_VIEWS.len()) {
        ac_view_list(&f).expect("an AC view list").click();
        times.extend(frame_times(&mut f, 4));
        for entry in AC_VIEWS {
            let over = f.harness.query_all_by_label(entry).last().expect("open");
            let at = over.rect().center();
            pointer(&mut f, at, None);
            times.push(frame_time(&mut f));
        }
        f.harness
            .query_all_by_label(view)
            .last()
            .expect("open")
            .click();
        times.extend(frame_times(&mut f, 6));
        let shown = ac_view_list(&f).and_then(|list| list.value());
        assert_eq!(shown.as_deref(), Some(view));
    }
    assert_60_fps("the AC view list", times);
}

/// Drags from `from` in 24 steps and returns the frame times.
fn drag_times(f: &mut Fixture, from: Pos2, step: egui::Vec2) -> Vec<Duration> {
    pointer(f, from, None);
    let mut times = vec![frame_time(f)];
    pointer(f, from, Some(true));
    times.push(frame_time(f));
    for i in 1..=24 {
        pointer(f, from + step * i as f32, None);
        times.push(frame_time(f));
    }
    pointer(f, from + step * 24.0, Some(false));
    times.push(frame_time(f));
    times
}

#[test]
#[cfg_attr(
    debug_assertions,
    ignore = "timing thresholds apply to optimized builds; run with cargo test --release --test plot_perf"
)]
fn a_linear_ac_plot_keeps_60_fps() {
    let mut f = showing_low_passes(4, 100_000);
    f.app_mut().plot.set_ac_mode(AcMode::LinearPhase);
    f.frames(6);
    let area = *f.app().plot.transform().expect("plot drawn").frame();

    let before = f.app().plot.transform().expect("plot drawn").bounds().min()[0];
    let panning = drag_times(&mut f, area.center() + vec2(40.0, 30.0), vec2(6.0, 0.0));
    let after = f.app().plot.transform().expect("plot drawn").bounds().min()[0];
    assert!(after < before, "the plot was panned");
    assert_60_fps("panning", panning);

    f.app_mut().plot.place_x(0, 3.0);
    f.frames(6);
    let transform = f.app().plot.transform().expect("plot drawn");
    let from = pos2(transform.position_from_point_x(3.0), area.center().y);
    let dragging = drag_times(&mut f, from, vec2(6.0, 0.0));
    let moved = f.app().plot.x_cursors[0].as_ref().expect("placed").x;
    assert!(moved > 3.0, "the cursor was dragged");
    assert_60_fps("dragging a cursor", dragging);
}
