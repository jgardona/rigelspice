//! US6: stacked plots and zooming one axis alone.

mod common;

use common::{Fixture, drawn_texts, fixture, simulate, tran_results};
use eframe::egui::{self, Key, Modifiers, MouseWheelUnit, Pos2, Rect, TouchPhase, pos2, vec2};
use egui_kittest::kittest::Queryable;
use rigelspice::ui::plot_pane::{Layout, RightView};
use rigelspice_core::signal::unit::Unit;
use rigelspice_core::sim::{AnalysisKind, PlotData, Quantity, ResultSet, Vector, VectorData};

/// The application showing the voltage `v(in)` and the current `i(v1)`.
fn voltage_and_current() -> Fixture {
    let mut f = fixture();
    simulate(&mut f, tran_results());
    f.harness.get_by_label("i(v1)").click();
    f.frames(4);
    f
}

/// The same, with a plot for each unit.
fn stacked() -> Fixture {
    let mut f = voltage_and_current();
    f.harness.get_by_label("View").click();
    f.frames(2);
    f.harness.get_by_label("Stacked plots").click();
    f.frames(2);
    f.harness.key_press(Key::Escape);
    f.frames(5);
    f
}

fn frame(f: &Fixture, pane: usize) -> Rect {
    *f.app().plot.panes()[pane].transform.frame()
}

/// Visible bounds of a plot: X range and Y range.
fn bounds(f: &Fixture, pane: usize) -> ([f64; 2], [f64; 2]) {
    let b = *f.app().plot.panes()[pane].transform.bounds();
    ([b.min()[0], b.max()[0]], [b.min()[1], b.max()[1]])
}

fn same(a: [f64; 2], b: [f64; 2]) -> bool {
    let tolerance = 1e-6 * (b[1] - b[0]).abs();
    (a[0] - b[0]).abs() <= tolerance && (a[1] - b[1]).abs() <= tolerance
}

fn drag(f: &mut Fixture, from: Pos2, by: egui::Vec2) {
    f.drag(from, from + by, Modifiers::NONE);
    f.frames(4);
}

fn scroll(f: &mut Fixture, at: Pos2, up: f32) {
    f.harness.event(egui::Event::PointerMoved(at));
    f.frames(1);
    f.harness.event(egui::Event::MouseWheel {
        unit: MouseWheelUnit::Point,
        delta: vec2(0.0, up),
        phase: TouchPhase::Move,
        source: egui::MouseWheelSource::Unknown,
        modifiers: Modifiers::NONE,
    });
    f.frames(40);
}

/// Just left of, right of and below the plot area: where the axes are.
fn left_axis(f: &Fixture) -> Pos2 {
    pos2(frame(f, 0).left() - 15.0, frame(f, 0).center().y)
}

fn right_axis(f: &Fixture) -> Pos2 {
    pos2(frame(f, 0).right() + 15.0, frame(f, 0).center().y)
}

fn x_axis(f: &Fixture) -> Pos2 {
    pos2(frame(f, 0).center().x, frame(f, 0).bottom() + 10.0)
}

#[test]
fn stacked_plots_give_each_unit_its_own_plot() {
    let f = voltage_and_current();
    assert_eq!(f.app().plot.panes().len(), 1);
    let f = stacked();
    assert_eq!(f.app().plot.layout, Layout::Stacked);
    let units: Vec<Unit> = f.app().plot.panes().iter().map(|p| p.unit).collect();
    assert_eq!(units, [Unit::Volt, Unit::Ampere]);
    assert!(frame(&f, 0).bottom() <= frame(&f, 1).top(), "volts on top");
    // One shared X axis: equally wide, in the same place and showing the same range.
    assert!((frame(&f, 0).left() - frame(&f, 1).left()).abs() < 1.0);
    assert!((frame(&f, 0).right() - frame(&f, 1).right()).abs() < 1.0);
    assert!(same(bounds(&f, 0).0, bounds(&f, 1).0));
}

#[test]
fn zooming_or_panning_x_in_one_plot_moves_all() {
    for pane in [0, 1] {
        let mut f = stacked();
        let before = bounds(&f, 0).0;
        let from = frame(&f, pane).center();
        drag(&mut f, from, vec2(120.0, 0.0));
        let after = bounds(&f, pane).0;
        assert!(!same(after, before), "panned");
        assert!(same(bounds(&f, 1 - pane).0, after), "pane {pane}");
        f.app_mut().plot.zoom_x(1e-3, 2e-3);
        f.frames(4);
        for p in 0..2 {
            assert!(same(bounds(&f, p).0, [1e-3, 2e-3]), "{:?}", bounds(&f, p));
        }
    }
}

#[test]
fn x_cursors_cross_every_plot_and_y_cursors_stay_in_theirs() {
    let mut f = stacked();
    f.harness.get_by_label("X1").click();
    f.frames(3);
    for pane in 0..2 {
        let area = frame(&f, pane);
        assert!(
            drawn_texts(&f)
                .iter()
                .any(|(t, p)| t == "X1" && area.contains(*p)),
            "X1 in plot {pane}"
        );
    }
    // Shift+1 over the lower plot places Y1 there.
    f.harness
        .event(egui::Event::PointerMoved(frame(&f, 1).center()));
    f.frames(2);
    f.key(Key::Num1, Modifiers::SHIFT);
    let cursor = f.app().plot.y_cursors[0].expect("placed");
    assert_eq!(cursor.pane, Unit::Ampere);
    let (upper, lower) = (frame(&f, 0), frame(&f, 1));
    let labels: Vec<Pos2> = drawn_texts(&f)
        .into_iter()
        .filter(|(t, p)| t == "Y1" && (upper.contains(*p) || lower.contains(*p)))
        .map(|(_, p)| p)
        .collect();
    assert!(
        labels.len() == 1 && lower.contains(labels[0]),
        "{labels:?} in {lower:?}"
    );
    // Dragging keeps it in its plot.
    let at = pos2(
        lower.center().x + 80.0,
        f.app().plot.panes()[1]
            .transform
            .position_from_point_y(cursor.y),
    );
    drag(&mut f, at, vec2(0.0, 20.0));
    let moved = f.app().plot.y_cursors[0].expect("kept");
    assert!(
        moved.pane == Unit::Ampere && moved.y < cursor.y,
        "{moved:?}"
    );
    // It goes with its plot.
    f.harness
        .get_all_by_label("i(v1)")
        .min_by(|a, b| a.rect().top().total_cmp(&b.rect().top()))
        .expect("signal check box")
        .click();
    f.frames(4);
    assert_eq!(f.app().plot.y_cursors, [None, None]);
}

#[test]
fn dragging_or_scrolling_the_x_axis_zooms_x_only() {
    let mut f = voltage_and_current();
    let (x, y) = bounds(&f, 0);
    let at = x_axis(&f);
    drag(&mut f, at, vec2(100.0, 0.0));
    let (zoomed_x, same_y) = bounds(&f, 0);
    assert!(!same(zoomed_x, x), "dragged");
    assert!(same(same_y, y), "{same_y:?} != {y:?}");
    let at = x_axis(&f);
    scroll(&mut f, at, 60.0);
    let (again_x, same_y) = bounds(&f, 0);
    assert!(
        again_x[1] - again_x[0] < zoomed_x[1] - zoomed_x[0],
        "scrolled in"
    );
    assert!(same(same_y, y));
}

#[test]
fn zooming_the_left_axis_leaves_x_and_the_right_axis_alone() {
    for by_scroll in [false, true] {
        let mut f = voltage_and_current();
        let (x, y) = bounds(&f, 0);
        // What the right axis reads at a place on the screen.
        let probe = frame(&f, 0).center().y + 40.0;
        let reading = |f: &Fixture| {
            let transform = f.app().plot.panes()[0].transform;
            let coordinate = transform.value_from_position(pos2(0.0, probe)).y;
            let view = &f.app().plot;
            view.right_axis_value(coordinate).expect("right axis")
        };
        let before = reading(&f);
        let at = left_axis(&f);
        if by_scroll {
            scroll(&mut f, at, 60.0);
        } else {
            drag(&mut f, at, vec2(0.0, -60.0));
        }
        let (same_x, zoomed_y) = bounds(&f, 0);
        assert!(zoomed_y[1] - zoomed_y[0] < y[1] - y[0], "zoomed in");
        assert!(same(same_x, x));
        let after = reading(&f);
        assert!(
            (after - before).abs() <= 1e-6 * before.abs().max(1e-9),
            "right axis moved: {before} to {after}"
        );
    }
}

#[test]
fn zooming_the_right_axis_leaves_the_left_axis_and_cursors_alone() {
    let mut f = voltage_and_current();
    f.harness.get_by_label("Y1").click();
    f.frames(3);
    let (x, y) = bounds(&f, 0);
    let cursor = f.app().plot.y_cursors[0].expect("placed");
    let before = f.app().plot.right_axis_value(cursor.y).unwrap();
    let at = right_axis(&f);
    drag(&mut f, at, vec2(0.0, -60.0));
    assert_eq!(bounds(&f, 0).0, x);
    assert!(same(bounds(&f, 0).1, y), "left axis unchanged");
    assert_eq!(f.app().plot.y_cursors[0], Some(cursor));
    assert_ne!(f.app().plot.right_view, RightView::default());
    let after = f.app().plot.right_axis_value(cursor.y).unwrap();
    assert!((after - before).abs() > 1e-9, "{before} to {after}");
    // Reset view restores everything.
    f.harness.get_by_label("Reset view").click();
    f.frames(5);
    assert_eq!(f.app().plot.right_view, RightView::default());
    assert!((f.app().plot.right_axis_value(cursor.y).unwrap() - before).abs() < 1e-9);
}

#[test]
fn reset_view_shows_all_data_in_every_plot() {
    let mut f = stacked();
    let full: Vec<_> = (0..2).map(|p| bounds(&f, p)).collect();
    f.app_mut().plot.zoom_x(1e-3, 2e-3);
    f.frames(3);
    let at = left_axis(&f);
    drag(&mut f, at, vec2(0.0, -60.0));
    f.harness.get_by_label("Reset view").click();
    f.frames(6);
    for (pane, (x, y)) in full.into_iter().enumerate() {
        assert!(same(bounds(&f, pane).0, x), "pane {pane} x");
        assert!(same(bounds(&f, pane).1, y), "pane {pane} y");
    }
}

#[test]
fn the_layout_survives_a_new_run() {
    let mut f = stacked();
    simulate(&mut f, tran_results());
    assert_eq!(f.app().plot.layout, Layout::Stacked);
    assert_eq!(f.app().plot.panes().len(), 2);
    f.harness.try_run().expect("settles");
}

#[test]
fn stacked_plot_areas_line_up_whatever_their_axis_labels() {
    // Regression: long labels such as -0.0003 made one plot area narrower than another, so
    // that the shared X cursors did not meet.
    let t: Vec<f64> = (0..=1000).map(|i| f64::from(i) * 1e-5).collect();
    for (volts, amperes) in [(1.0, 3.7e-4), (1.0, 2.5e-9), (123_456.0, 1.0)] {
        let signal = |name: &str, quantity: Quantity, amplitude: f64| Vector {
            name: name.into(),
            quantity,
            data: VectorData::Real(t.iter().map(|t| amplitude * (6e3 * t).sin()).collect()),
        };
        let results = ResultSet {
            plots: vec![PlotData {
                name: "Transient Analysis".into(),
                analysis: AnalysisKind::Transient,
                scale: signal("time", Quantity::Time, 1.0),
                vectors: vec![
                    signal("v(a)", Quantity::Voltage, volts),
                    signal("i(v1)", Quantity::Current, amperes),
                ],
            }],
        };
        let mut f = fixture();
        let mut results = results;
        results.plots[0].scale.data = VectorData::Real(t.clone());
        simulate(&mut f, results);
        f.harness.get_by_label("i(v1)").click();
        f.app_mut().plot.set_layout(Layout::Stacked);
        f.frames(8);
        let (upper, lower) = (frame(&f, 0), frame(&f, 1));
        assert!(
            (upper.left() - lower.left()).abs() < 1.0
                && (upper.right() - lower.right()).abs() < 1.0,
            "{volts} V, {amperes} A: {upper:?} and {lower:?}"
        );
    }
}
