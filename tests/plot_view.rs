//! US6 to US9: stacked plots, axis zoom, math signals, the spectrum and export.

mod common;

use common::{
    AC_VIEWS, Fixture, TempDir, ac_view_list, choose_ac_view, draw_labeled, drawn_texts, fixture,
    fixture_with_size, fixture_with_tall_pane, label_right_node, open_signals, signal_row,
    signals_button, simulate, toggle_signal, tran_results, transient,
};
use eframe::egui::accesskit::{Role, Toggled};
use eframe::egui::{self, Key, Modifiers, MouseWheelUnit, Pos2, Rect, TouchPhase, pos2, vec2};
use egui_kittest::kittest::{NodeT, Queryable};
use rigelspice::settings::ThemeChoice;
use rigelspice::ui::canvas::Tool;
use rigelspice::ui::dialogs::Dialog;
use rigelspice::ui::menu::Command;
use rigelspice::ui::plot_pane::{AcMode, Layout, Mode, PlotView, RightView};
use rigelspice_core::signal::unit::Unit;
use rigelspice_core::sim::{
    AnalysisKind, Complex64, PlotData, Quantity, ResultSet, Vector, VectorData,
};
use rigelspice_core::spectrum::WindowFunction;

/// The application showing the voltage `v(in)` and the current `i(v1)`.
fn voltage_and_current() -> Fixture {
    let mut f = fixture();
    simulate(&mut f, tran_results());
    toggle_signal(&mut f, "i(v1)");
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
    // The line crosses both plots, and only the top one names it (spec 027, research R7).
    let x1_color = egui::Color32::from_rgb(0xf2, 0xb8, 0x24);
    let ctx = f.harness.ctx.clone();
    f.app_mut().execute(&ctx, Command::Theme(ThemeChoice::Dark));
    f.frames(3);
    for pane in 0..2 {
        let area = frame(&f, pane);
        let named = drawn_texts(&f)
            .iter()
            .filter(|(t, p)| t == "X1" && area.contains(*p))
            .count();
        assert_eq!(named, usize::from(pane == 0), "X1 named in plot {pane}");
        assert!(
            long_vertical_lines(&f, area.height() - 1.0)
                .iter()
                .any(|([a, b], color)| *color == x1_color
                    && area.expand(1.0).contains(*a)
                    && area.expand(1.0).contains(*b)),
            "X1 line in plot {pane}"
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
        .filter(|(t, p)| t.starts_with("Y1") && (upper.contains(*p) || lower.contains(*p)))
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
    toggle_signal(&mut f, "i(v1)");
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
        toggle_signal(&mut f, "i(v1)");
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

#[test]
fn a_right_axis_in_one_plot_does_not_misalign_the_stacked_plots() {
    // Regression: a plot with a right axis lost its width to it and the plot below did not, so
    // the shared X cursors did not meet.
    let t: Vec<f64> = (0..=100).map(|i| f64::from(i) * 1e-4).collect();
    let signal = |name: &str, quantity: Quantity| Vector {
        name: name.into(),
        quantity,
        data: VectorData::Real(t.iter().map(|t| (6e3 * t).sin()).collect()),
    };
    let results = ResultSet {
        plots: vec![PlotData {
            name: "Transient Analysis".into(),
            analysis: AnalysisKind::Transient,
            scale: Vector {
                name: "time".into(),
                quantity: Quantity::Time,
                data: VectorData::Real(t.clone()),
            },
            vectors: vec![
                signal("v(a)", Quantity::Voltage),
                signal("i(v1)", Quantity::Current),
                signal("v(n)", Quantity::Voltage),
            ],
        }],
    };
    let mut f = fixture();
    simulate(&mut f, results);
    toggle_signal(&mut f, "i(v1)");
    toggle_signal(&mut f, "v(n)");
    // Amperes on the right axis of the main plot, and the noise in a plot of its own.
    let slot = f.app().plot.free_slot().expect("room");
    assert!(f.app_mut().plot.send_to_plot("v(n)", slot));
    f.frames(8);
    assert!(
        f.app().plot.right_axis_value(0.0).is_some(),
        "the main plot has a right axis"
    );
    assert_eq!(f.app().plot.panes().len(), 2);
    let (upper, lower) = (frame(&f, 0), frame(&f, 1));
    assert!(
        (upper.left() - lower.left()).abs() < 1.0 && (upper.right() - lower.right()).abs() < 1.0,
        "{upper:?} and {lower:?}"
    );
}

/// Ten samples of `v(a)`, `v(b)` and `i(v1)`; with `with_b` false, `v(b)` is missing.
fn circuit(scale: f64, with_b: bool) -> ResultSet {
    let t: Vec<f64> = (0..10).map(|i| f64::from(i) * 1e-3).collect();
    let signal = |name: &str, quantity: Quantity, factor: f64| Vector {
        name: name.into(),
        quantity,
        data: VectorData::Real((0..10).map(|i| factor * f64::from(i)).collect()),
    };
    let mut vectors = vec![
        signal("v(a)", Quantity::Voltage, 3.0 * scale),
        signal("i(v1)", Quantity::Current, 2.0 * scale),
    ];
    if with_b {
        vectors.push(signal("v(b)", Quantity::Voltage, scale));
    }
    ResultSet {
        plots: vec![PlotData {
            name: "Transient Analysis".into(),
            analysis: AnalysisKind::Transient,
            scale: Vector {
                name: "time".into(),
                quantity: Quantity::Time,
                data: VectorData::Real(t),
            },
            vectors,
        }],
    }
}

/// Opens **Math…**, fills the fields and confirms with the button `button`.
fn math(f: &mut Fixture, name: &str, expression: &str, button: &str) {
    if f.app().plot.math_dialog.is_none() {
        f.harness.get_by_label("Math…").click();
        f.frames(3);
    }
    let dialog = f.app_mut().plot.math_dialog.as_mut().expect("dialog open");
    dialog.name = name.into();
    dialog.expression = expression.into();
    f.frames(2);
    f.harness.get_by_label(button).click();
    f.frames(3);
}

fn close_math(f: &mut Fixture) {
    f.harness.get_by_label("Close").click();
    f.frames(4);
}

/// The value of the signal at X cursor 1, from the readout.
fn at_x1(f: &Fixture, signal: &str) -> Option<String> {
    let texts = drawn_texts(f);
    let key = format!("  {signal} @X1");
    let at = texts.iter().find(|(t, _)| *t == key)?.1;
    texts
        .iter()
        .filter(|(_, p)| (p.y - at.y).abs() < 3.0 && p.x > at.x)
        .min_by(|a, b| a.1.x.total_cmp(&b.1.x))
        .map(|(t, _)| t.clone())
}

#[test]
fn a_math_signal_is_added_plotted_read_and_measured() {
    let mut f = fixture();
    simulate(&mut f, circuit(1.0, true));
    math(&mut f, "", "v(a) - v(b)", "Add");
    // The name defaults to the expression, and the new signal is shown.
    assert_eq!(f.app().plot.math.len(), 1);
    assert_eq!(f.app().plot.math[0].name, "v(a) - v(b)");
    assert!(f.app().plot.selected.contains("v(a) - v(b)"));
    close_math(&mut f);
    f.app_mut().plot.place_x(0, 4e-3);
    f.app_mut()
        .plot
        .set_measured("v(a) - v(b)", true, &AnalysisKind::Transient);
    f.frames(4);
    // 3·4 − 4 = 8 volts at the fifth sample.
    assert_eq!(at_x1(&f, "v(a) - v(b)").as_deref(), Some("8 V"));
    assert!(
        drawn_texts(&f)
            .iter()
            .any(|(t, _)| t == "v(a) - v(b), visible range")
    );
}

#[test]
fn a_product_of_volts_and_amperes_is_in_watts() {
    let mut f = fixture();
    simulate(&mut f, circuit(1.0, true));
    math(&mut f, "power", "v(a) * i(v1)", "Add");
    close_math(&mut f);
    f.app_mut().plot.selected = ["power"].into_iter().collect();
    f.app_mut().plot.place_x(0, 2e-3);
    f.frames(4);
    assert_eq!(at_x1(&f, "power").as_deref(), Some("24 W"));
}

#[test]
fn a_bad_expression_or_name_adds_nothing_and_says_why() {
    let mut f = fixture();
    simulate(&mut f, circuit(1.0, true));
    for (name, expression, message) in [
        ("x", "v(a) +", "unexpected end"),
        ("x", "v(zz)", "unknown signal 'v(zz)'"),
        ("v(a)", "v(b)", "already in use"),
        ("V(B)", "v(a)", "already in use"),
        ("", "", "empty"),
    ] {
        math(&mut f, name, expression, "Add");
        assert!(f.app().plot.math.is_empty(), "{expression}");
        assert!(
            drawn_texts(&f).iter().any(|(t, _)| t.contains(message)),
            "{expression}: {message}"
        );
    }
    math(&mut f, "x", "v(a)", "Add");
    math(&mut f, "X", "v(b)", "Add");
    assert_eq!(
        f.app().plot.math.len(),
        1,
        "names are unique among math signals"
    );
}

#[test]
fn math_signals_are_edited_and_removed() {
    let mut f = fixture();
    simulate(&mut f, circuit(1.0, true));
    math(&mut f, "x", "v(a) - v(b)", "Add");
    f.harness.get_by_label("Edit x").click();
    f.frames(3);
    assert_eq!(
        f.app().plot.math_dialog.as_ref().unwrap().expression,
        "v(a) - v(b)"
    );
    math(&mut f, "y", "v(a) + v(b)", "Apply");
    assert_eq!(f.app().plot.math.len(), 1);
    assert_eq!(f.app().plot.math[0].name, "y");
    // The renamed signal stays shown under its new name.
    assert!(f.app().plot.selected.contains("y"));
    assert!(!f.app().plot.selected.contains("x"));
    f.harness.get_by_label("Remove y").click();
    f.frames(3);
    assert!(f.app().plot.math.is_empty());
    assert!(!f.app().plot.selected.contains("y"));
}

#[test]
fn math_signals_are_recalculated_and_kept_when_an_operand_is_missing() {
    let mut f = fixture();
    simulate(&mut f, circuit(1.0, true));
    math(&mut f, "d", "v(a) - v(b)", "Add");
    close_math(&mut f);
    f.app_mut().plot.place_x(0, 4e-3);
    f.frames(3);
    assert_eq!(at_x1(&f, "d").as_deref(), Some("8 V"));
    simulate(&mut f, circuit(10.0, true));
    assert_eq!(at_x1(&f, "d").as_deref(), Some("80 V"));
    simulate(&mut f, circuit(1.0, false));
    assert_eq!(f.app().plot.math.len(), 1);
    assert_eq!(at_x1(&f, "d"), None);
    open_signals(&mut f);
    assert!(drawn_texts(&f).iter().any(|(t, _)| t == "d (unavailable)"));
    f.key(Key::Escape, Modifiers::NONE);
    // It returns with its operand.
    simulate(&mut f, circuit(1.0, true));
    assert_eq!(at_x1(&f, "d").as_deref(), Some("8 V"));
}

#[test]
fn a_division_by_zero_leaves_a_gap_and_no_value() {
    let mut f = fixture_with_tall_pane();
    simulate(&mut f, circuit(1.0, true));
    // v(b) is zero at the first sample.
    math(&mut f, "q", "v(a) / v(b)", "Add");
    close_math(&mut f);
    f.app_mut().plot.selected = ["q"].into_iter().collect();
    f.app_mut().plot.place_x(0, 0.0);
    f.app_mut()
        .plot
        .set_measured("q", true, &AnalysisKind::Transient);
    f.frames(4);
    assert_eq!(at_x1(&f, "q").as_deref(), Some("no data"));
    assert!(
        drawn_texts(&f)
            .iter()
            .any(|(t, _)| t == "1 sample left out")
    );
}

/// 1 V at 1 kHz plus 0.1 V at 5 kHz over 10 ms, on `v(out)`.
fn two_tones(samples: u32) -> ResultSet {
    let t: Vec<f64> = (0..=samples)
        .map(|i| 10e-3 * f64::from(i) / f64::from(samples))
        .collect();
    let tau = std::f64::consts::TAU;
    let v = t
        .iter()
        .map(|t| (tau * 1000.0 * t).sin() + 0.1 * (tau * 5000.0 * t).sin())
        .collect();
    let signal = |name: &str, quantity: Quantity, data: Vec<f64>| Vector {
        name: name.into(),
        quantity,
        data: VectorData::Real(data),
    };
    ResultSet {
        plots: vec![PlotData {
            name: "Transient Analysis".into(),
            analysis: AnalysisKind::Transient,
            scale: signal("time", Quantity::Time, t),
            vectors: vec![signal("v(out)", Quantity::Voltage, v)],
        }],
    }
}

/// The value shown beside `label` in a readout.
fn beside(f: &Fixture, label: &str) -> Option<String> {
    let texts = drawn_texts(f);
    // The header ends with Export; buttons of the same name there are above the readout.
    let header = f.harness.get_by_label("Export").rect().bottom();
    // The readout is the right column: cursor labels of the same name are left of it.
    let at = texts
        .iter()
        .filter(|(t, at)| t == label && at.y > header)
        .max_by(|a, b| a.1.x.total_cmp(&b.1.x))?
        .1;
    texts
        .iter()
        .filter(|(_, p)| (p.y - at.y).abs() < 3.0 && p.x > at.x)
        .min_by(|a, b| a.1.x.total_cmp(&b.1.x))
        .map(|(t, _)| t.clone())
}

fn spectrum_of_two_tones() -> Fixture {
    let mut f = fixture();
    simulate(&mut f, two_tones(10_000));
    f.harness.get_by_label("Spectrum").click();
    f.frames(5);
    f
}

#[test]
fn the_spectrum_is_offered_for_transient_results_only() {
    let mut f = fixture();
    simulate(&mut f, two_tones(1000));
    assert!(f.harness.query_by_label("Spectrum").is_some());
    let mut ac = two_tones(1000);
    ac.plots[0].analysis = AnalysisKind::Ac;
    ac.plots[0].scale.quantity = Quantity::Frequency;
    simulate(&mut f, ac);
    assert!(f.harness.query_by_label("Spectrum").is_none());
}

#[test]
fn the_spectrum_states_its_resolution_and_offers_its_settings() {
    let mut f = spectrum_of_two_tones();
    assert_eq!(f.app().plot.mode, Mode::Spectrum);
    assert_eq!(f.app().plot.spectrum.window, WindowFunction::Hann);
    assert!(!f.app().plot.spectrum.log_frequency);
    // 10 ms: 100 Hz; 10 001 samples give 16 384 points, so up to 819.2 kHz.
    assert_eq!(beside(&f, "Resolution").as_deref(), Some("100 Hz"));
    assert_eq!(
        beside(&f, "Maximum frequency").as_deref(),
        Some("819.2 kHz")
    );
    assert!(drawn_texts(&f).iter().any(|(t, _)| t == "dB re 1 V"));
    f.harness.get_by_label("Window").click();
    f.frames(3);
    f.harness.get_by_label("None").click();
    f.frames(3);
    assert_eq!(f.app().plot.spectrum.window, WindowFunction::Rectangular);
    f.harness.get_by_label("Log frequency").click();
    f.frames(4);
    assert!(f.app().plot.spectrum.log_frequency);
}

#[test]
fn spectrum_cursors_read_frequency_and_amplitude() {
    let mut f = spectrum_of_two_tones();
    f.app_mut().plot.spectrum.x_cursors = [Some(1000.0), Some(5000.0)];
    f.frames(3);
    assert_eq!(beside(&f, "X1").as_deref(), Some("1 kHz"));
    assert_eq!(beside(&f, "X2").as_deref(), Some("5 kHz"));
    assert_eq!(beside(&f, "ΔX").as_deref(), Some("4 kHz"));
    for (key, expected) in [("  v(out) @X1", 0.0), ("  v(out) @X2", -20.0)] {
        let text = beside(&f, key).expect(key);
        let value: f64 = text
            .strip_suffix(" dB")
            .expect("in decibels")
            .parse()
            .unwrap();
        assert!((value - expected).abs() < 0.5, "{key}: {text}");
    }
    // The buttons place cursors too.
    f.harness.get_by_label("Clear cursors").click();
    f.frames(2);
    f.harness.get_by_label("X1").click();
    f.harness.get_by_label("Y1").click();
    f.frames(3);
    assert!(f.app().plot.spectrum.x_cursors[0].is_some());
    assert!(f.app().plot.spectrum.y_cursors[0].is_some());
}

#[test]
fn the_x_cursors_of_the_waveform_limit_the_analyzed_range() {
    let mut f = fixture();
    simulate(&mut f, two_tones(10_000));
    f.app_mut().plot.place_x(0, 2e-3);
    f.app_mut().plot.place_x(1, 7e-3);
    f.frames(2);
    f.harness.get_by_label("Spectrum").click();
    f.frames(5);
    // 5 ms.
    assert_eq!(beside(&f, "Resolution").as_deref(), Some("200 Hz"));
}

#[test]
fn the_waveform_is_unchanged_after_the_spectrum() {
    let mut f = fixture();
    simulate(&mut f, two_tones(10_000));
    f.app_mut().plot.zoom_x(2e-3, 4e-3);
    f.app_mut().plot.place_x(0, 2.5e-3);
    f.frames(4);
    let before = (
        bounds(&f, 0),
        f.app().plot.x_cursors.clone(),
        f.app().plot.selected.clone(),
    );
    f.harness.get_by_label("Spectrum").click();
    f.frames(4);
    f.app_mut().plot.spectrum.x_cursors = [Some(1000.0), None];
    f.frames(2);
    f.harness.get_by_label("Spectrum").click();
    f.frames(5);
    assert_eq!(f.app().plot.mode, Mode::Waveform);
    assert!(same(bounds(&f, 0).0, before.0.0), "{:?}", bounds(&f, 0));
    assert_eq!(f.app().plot.x_cursors, before.1);
    assert_eq!(f.app().plot.selected, before.2);
}

#[test]
fn too_few_samples_are_explained() {
    let mut f = fixture();
    simulate(&mut f, two_tones(10));
    f.harness.get_by_label("Spectrum").click();
    f.frames(4);
    assert!(
        drawn_texts(&f)
            .iter()
            .any(|(t, _)| t.contains("too few samples")),
        "{:?}",
        drawn_texts(&f)
    );
    f.harness.try_run().expect("settles");
}

/// Opens the **Export** menu and chooses `entry`.
fn export(f: &mut Fixture, entry: &str) {
    f.harness.get_by_label("Export").click();
    f.frames(2);
    f.harness.get_by_label(entry).click();
    f.frames(4);
}

#[test]
fn data_is_exported_with_every_sample_and_math_signals() {
    let mut f = fixture();
    simulate(&mut f, circuit(1.0, true));
    math(&mut f, "d", "v(a) - v(b)", "Add");
    close_math(&mut f);
    let dir = TempDir::new("export");
    let path = dir.path().join("data.csv");
    f.dialogs.export.lock().unwrap().push_back(path.clone());
    export(&mut f, "Data (whole result)…");
    let text = std::fs::read_to_string(&path).expect("written");
    let lines: Vec<&str> = text.lines().collect();
    // The displayed signals: v(a), the default, and d.
    assert_eq!(lines[0], "time (s),v(a) (V),d (V)");
    assert_eq!(lines.len(), 11);
    assert_eq!(lines[3], "0.002,6,4");
    assert!(f.app().status_text().contains("data.csv"));
    // The window between the cursors, without an extension given.
    f.app_mut().plot.place_x(0, 2e-3);
    f.app_mut().plot.place_x(1, 4e-3);
    f.frames(2);
    f.dialogs
        .export
        .lock()
        .unwrap()
        .push_back(dir.path().join("part"));
    export(&mut f, "Data (measurement window)…");
    let text = std::fs::read_to_string(dir.path().join("part.csv")).expect("written");
    assert_eq!(text.lines().count(), 4, "{text}");
}

#[test]
fn ac_data_is_exported_as_the_columns_shown() {
    let mut f = fixture();
    let ac = ResultSet {
        plots: vec![PlotData {
            name: "AC Analysis".into(),
            analysis: AnalysisKind::Ac,
            scale: Vector {
                name: "frequency".into(),
                quantity: Quantity::Frequency,
                data: VectorData::Complex(vec![
                    Complex64::new(10.0, 0.0),
                    Complex64::new(100.0, 0.0),
                ]),
            },
            vectors: vec![Vector {
                name: "v(out)".into(),
                quantity: Quantity::Voltage,
                data: VectorData::Complex(vec![
                    Complex64::new(1.0, 0.0),
                    Complex64::new(0.0, 10.0),
                ]),
            }],
        }],
    };
    simulate(&mut f, ac);
    choose_ac_view(&mut f, "dB + Phase");
    let dir = TempDir::new("export-ac");
    let path = dir.path().join("ac.csv");
    f.dialogs.export.lock().unwrap().push_back(path.clone());
    export(&mut f, "Data (whole result)…");
    let text = std::fs::read_to_string(&path).expect("written");
    assert_eq!(
        text,
        "frequency (Hz),v(out) magnitude (dB),v(out) phase (°)\n10,0,0\n100,20,90\n"
    );
}

// --- Spec 012: linear AC views ---------------------------------------------------------------

/// An AC result of `signals`, one complex value per frequency.
fn ac_results(frequencies: &[f64], signals: Vec<(&str, Quantity, Vec<Complex64>)>) -> ResultSet {
    ResultSet {
        plots: vec![PlotData {
            name: "AC Analysis".into(),
            analysis: AnalysisKind::Ac,
            scale: Vector {
                name: "frequency".into(),
                quantity: Quantity::Frequency,
                data: VectorData::Complex(
                    frequencies
                        .iter()
                        .map(|&f| Complex64::new(f, 0.0))
                        .collect(),
                ),
            },
            vectors: signals
                .into_iter()
                .map(|(name, quantity, data)| Vector {
                    name: name.into(),
                    quantity,
                    data: VectorData::Complex(data),
                })
                .collect(),
        }],
    }
}

/// `v(in)`, `v(out)`, which rises from 0 dB to 20 dB, and the current `i(v1)`.
fn amplifier() -> ResultSet {
    let c = Complex64::new;
    ac_results(
        &[10.0, 100.0],
        vec![
            ("v(in)", Quantity::Voltage, vec![c(1.0, 0.0), c(1.0, 0.0)]),
            ("v(out)", Quantity::Voltage, vec![c(1.0, 0.0), c(0.0, 10.0)]),
            ("i(v1)", Quantity::Current, vec![c(1e-3, 0.0), c(2e-3, 0.0)]),
        ],
    )
}

/// The application showing `names` of an AC result.
fn showing_ac(results: ResultSet, names: &[&str]) -> Fixture {
    let mut f = fixture();
    simulate(&mut f, results);
    f.app_mut().plot.selected = names.iter().copied().collect();
    f.frames(4);
    f
}

fn drawn(f: &Fixture, text: &str) -> bool {
    drawn_texts(f).iter().any(|(t, _)| t == text)
}

/// Exports the whole result and returns the file's text.
fn exported(f: &mut Fixture) -> String {
    let dir = TempDir::new("export-view");
    let path = dir.path().join("view.csv");
    f.dialogs.export.lock().unwrap().push_back(path.clone());
    export(f, "Data (whole result)…");
    std::fs::read_to_string(&path).expect("written")
}

#[test]
fn the_linear_view_draws_magnitudes_on_axes_of_their_units() {
    let mut f = showing_ac(amplifier(), &["v(out)", "i(v1)"]);
    choose_ac_view(&mut f, "Linear");
    for text in ["v(out) mag", "i(v1) mag (right)", "V", "A (right axis)"] {
        assert!(drawn(&f, text), "{text}: {:?}", drawn_texts(&f));
    }
    assert!(!drawn(&f, "v(out) dB"));
    let units: Vec<Unit> = f.app().plot.panes().iter().map(|p| p.unit).collect();
    assert_eq!(units, [Unit::Volt]);
}

#[test]
fn the_linear_view_exports_magnitudes() {
    let mut f = showing_ac(amplifier(), &["v(out)"]);
    choose_ac_view(&mut f, "Linear");
    assert_eq!(
        exported(&mut f),
        "frequency (Hz),v(out) magnitude (V)\n10,1\n100,10\n"
    );
}

#[test]
fn linear_and_phase_are_drawn_and_exported_together() {
    let mut f = showing_ac(amplifier(), &["v(out)"]);
    choose_ac_view(&mut f, "Linear + Phase");
    for text in ["v(out) mag", "v(out) phase (right)", "V", "° (right axis)"] {
        assert!(drawn(&f, text), "{text}: {:?}", drawn_texts(&f));
    }
    assert_eq!(
        exported(&mut f),
        "frequency (Hz),v(out) magnitude (V),v(out) phase (°)\n10,1,0\n100,10,90\n"
    );
}

#[test]
fn a_zero_magnitude_is_drawn_at_zero() {
    let zero = Complex64::new(0.0, 0.0);
    let results = ac_results(
        &[10.0, 100.0],
        vec![(
            "v(out)",
            Quantity::Voltage,
            vec![zero, Complex64::new(1.0, 0.0)],
        )],
    );
    let mut view = PlotView::default();
    view.selected.show("v(out)");
    view.set_ac_mode(AcMode::Linear);
    assert_eq!(view.traces(&results.plots[0])[0].ys, [0.0, 1.0]);
}

/// A first-order low-pass at 100 Hz, with the current into it.
fn filtered() -> ResultSet {
    let frequencies: Vec<f64> = (0..=100)
        .map(|i| 10f64.powf(1.0 + f64::from(i) / 25.0))
        .collect();
    let gain: Vec<Complex64> = frequencies
        .iter()
        .map(|f| {
            let r = f / 100.0;
            Complex64::new(1.0 / (1.0 + r * r), -r / (1.0 + r * r))
        })
        .collect();
    let current = gain
        .iter()
        .map(|g| Complex64::new(g.re * 1e-3, g.im * 1e-3))
        .collect();
    ac_results(
        &frequencies,
        vec![
            ("v(out)", Quantity::Voltage, gain),
            ("i(v1)", Quantity::Current, current),
        ],
    )
}

/// Checks that every plot's Y range holds its samples of the visible X range and is not much
/// wider than them, with the traces of the right axis mapped as drawn.
#[track_caller]
fn assert_y_fits(f: &mut Fixture) {
    let plot = filtered().plots.remove(0);
    let traces = f.app().plot.traces(&plot);
    let stacked = f.app().plot.layout == Layout::Stacked;
    for (pane, shown) in f.app().plot.panes().to_vec().into_iter().enumerate() {
        let (x, y) = bounds(f, pane);
        // The left axis, or in stacked layout the only one.
        let values: Vec<f64> = traces
            .iter()
            .filter(|t| t.unit == shown.unit)
            .flat_map(|t| t.xs.iter().zip(&t.ys))
            .filter(|(at, _)| (x[0]..=x[1]).contains(at))
            .map(|(_, v)| *v)
            .collect();
        let low = values.iter().copied().fold(f64::INFINITY, f64::min);
        let high = values.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        assert!(
            y[0] <= low && high <= y[1],
            "plot {pane}: {y:?} misses {low}..{high}"
        );
        if stacked {
            assert!(
                y[1] - y[0] <= 1.5 * (high - low),
                "plot {pane}: {y:?} for {low}..{high}"
            );
        }
    }
}

#[test]
fn a_view_change_keeps_the_x_range_and_fits_the_y_axes() {
    for layout in [Layout::Combined, Layout::Stacked] {
        let mut f = showing_ac(filtered(), &["v(out)", "i(v1)"]);
        f.app_mut().plot.set_layout(layout);
        f.frames(8);
        f.app_mut().plot.zoom_x(1.5, 3.0);
        f.app_mut().plot.place_x(0, 2.0);
        f.frames(6);
        // Into a small part of the left axis, and back again through every kind of change: to
        // units that had no plot yet, and to one whose plot was zoomed before.
        let x = bounds(&f, 0).0;
        let fitted = bounds(&f, 0).1;
        let at = left_axis(&f);
        scroll(&mut f, at, 300.0);
        assert!(!same(bounds(&f, 0).1, fitted), "the left axis was zoomed");
        for view in ["Linear", "Linear + Phase", "Phase", "dB"] {
            choose_ac_view(&mut f, view);
            f.frames(6);
            for pane in 0..f.app().plot.panes().len() {
                assert!(
                    same(bounds(&f, pane).0, x),
                    "{layout:?} {view}: X is {:?}, was {x:?}",
                    bounds(&f, pane).0
                );
            }
            assert_y_fits(&mut f);
            let cursor = f.app().plot.x_cursors[0].as_ref().expect("kept").x;
            assert!((cursor - 2.0).abs() < 1e-9, "{view}: {cursor}");
        }
    }
}

#[test]
fn a_view_change_resets_the_right_axis_zoom() {
    let mut f = showing_ac(filtered(), &["v(out)"]);
    choose_ac_view(&mut f, "dB + Phase");
    f.app_mut().plot.right_view = RightView::default().zoomed(2.0, 0.0);
    f.frames(4);
    assert_ne!(f.app().plot.right_view, RightView::default());
    choose_ac_view(&mut f, "Linear + Phase");
    assert_eq!(f.app().plot.right_view, RightView::default());
}

#[test]
fn a_y_cursor_goes_with_the_unit_of_its_plot() {
    let mut f = showing_ac(filtered(), &["v(out)"]);
    f.app_mut().plot.place_y(0, -10.0);
    f.frames(4);
    assert!(f.app().plot.y_cursors[0].is_some());
    choose_ac_view(&mut f, "Linear");
    assert!(f.app().plot.y_cursors.iter().all(Option::is_none));
}

// --- Spec 012: the AC view list --------------------------------------------------------------

fn view_list_value(f: &Fixture) -> Option<String> {
    ac_view_list(f).and_then(|list| list.value())
}

fn open_view_list(f: &mut Fixture) {
    ac_view_list(f).expect("an AC view list").click();
    f.frames(3);
}

/// Whether the list offers its entries: then it is open.
fn view_list_open(f: &Fixture) -> bool {
    f.harness.query_by_label("Linear + Phase").is_some()
}

#[test]
fn one_list_replaces_the_view_buttons() {
    let f = showing_ac(amplifier(), &["v(out)"]);
    assert_eq!(view_list_value(&f).as_deref(), Some("dB"));
    for label in ["Linear", "Phase", "dB + Phase", "Linear + Phase", "Both"] {
        assert!(f.harness.query_by_label(label).is_none(), "{label}");
    }
}

#[test]
fn the_open_list_offers_every_view_and_marks_the_one_on_show() {
    let mut f = showing_ac(amplifier(), &["v(out)"]);
    open_view_list(&mut f);
    let mut above = f32::NEG_INFINITY;
    for label in AC_VIEWS {
        let entry = f.harness.get_by_label(label);
        assert!(entry.rect().top() > above, "{label} is out of order");
        above = entry.rect().top();
        let marked = entry.accesskit_node().toggled() == Some(Toggled::True);
        assert_eq!(marked, label == "dB", "{label}");
    }
    f.harness.get_by_label("Linear").click();
    f.frames(4);
    assert!(!view_list_open(&f), "closed by the choice");
    assert_eq!(view_list_value(&f).as_deref(), Some("Linear"));
    assert!(drawn(&f, "v(out) mag"));
}

#[test]
fn escape_and_an_outside_click_close_the_list_and_keep_the_view() {
    let mut f = showing_ac(amplifier(), &["v(out)"]);
    open_view_list(&mut f);
    assert!(view_list_open(&f));
    f.key(Key::Escape, Modifiers::NONE);
    f.frames(3);
    assert!(!view_list_open(&f), "Escape");
    assert_eq!(view_list_value(&f).as_deref(), Some("dB"));
    open_view_list(&mut f);
    let outside = frame(&f, 0).center();
    f.drag(outside, outside, Modifiers::NONE);
    f.frames(3);
    assert!(!view_list_open(&f), "a click outside");
    assert_eq!(view_list_value(&f).as_deref(), Some("dB"));
}

#[test]
fn the_escape_that_closes_the_list_leaves_the_schematic_alone() {
    let mut f = showing_ac(amplifier(), &["v(out)"]);
    let over = frame(&f, 0).center();
    f.harness.event(egui::Event::PointerMoved(over));
    f.frames(2);
    f.harness.key_press(Key::W);
    f.frames(2);
    assert!(matches!(f.app().canvas.tool.0, Tool::Wire { .. }));
    open_view_list(&mut f);
    f.key(Key::Escape, Modifiers::NONE);
    f.frames(3);
    assert!(!view_list_open(&f));
    assert!(matches!(f.app().canvas.tool.0, Tool::Wire { .. }));
}

#[test]
fn only_ac_results_have_the_view_list() {
    let mut f = fixture();
    simulate(&mut f, tran_results());
    assert!(ac_view_list(&f).is_none());
}

#[test]
fn the_closed_list_keeps_its_width_and_saves_room() {
    let mut f = showing_ac(amplifier(), &["v(out)"]);
    let mut widths = Vec::new();
    for view in AC_VIEWS {
        choose_ac_view(&mut f, view);
        assert_eq!(view_list_value(&f).as_deref(), Some(view));
        widths.push(ac_view_list(&f).expect("a list").rect().width());
    }
    // The three buttons that the list replaces took 158.9 points at the default text size.
    for width in &widths {
        assert!((width - widths[0]).abs() < 0.5, "{widths:?}");
        assert!(*width < 158.0, "{widths:?}");
    }
}

#[test]
fn the_list_is_spaced_like_the_buttons_beside_it() {
    // Regression: a separator on each side set the list apart from the other buttons.
    let f = showing_ac(amplifier(), &["v(out)"]);
    let rect = |label: &str| f.harness.get_by_label(label).rect();
    let math = rect("Math…");
    let list = ac_view_list(&f).expect("an AC view list").rect();
    let reset = rect("Reset view");
    let usual = math.left() - signals_button(&f).rect().right();
    for (what, gap, y) in [
        ("before", list.left() - math.right(), math.center().y),
        ("after", reset.left() - list.right(), reset.center().y),
    ] {
        assert!((list.center().y - y).abs() < 0.5, "{what}: not in one row");
        assert!((gap - usual).abs() < 0.5, "{what}: {gap} for {usual}");
    }
}

#[test]
fn the_chosen_view_stays_after_a_new_run() {
    let mut f = showing_ac(amplifier(), &["v(out)"]);
    choose_ac_view(&mut f, "Linear + Phase");
    simulate(&mut f, amplifier());
    assert_eq!(view_list_value(&f).as_deref(), Some("Linear + Phase"));
    assert!(drawn(&f, "v(out) mag"));
}

#[test]
fn an_unwritable_place_is_reported_with_the_file_name() {
    let mut f = fixture();
    simulate(&mut f, circuit(1.0, true));
    let dir = TempDir::new("export-fail");
    for (entry, name) in [("Data (whole result)…", "x.csv"), ("Image…", "x.png")] {
        let path = dir.path().join("missing").join(name);
        f.dialogs.export.lock().unwrap().push_back(path);
        export(&mut f, entry);
        // An image waits for the picture of the screen.
        f.frames(10);
        match &f.app().dialog {
            Some(Dialog::Error { message, .. }) => {
                assert!(
                    message.contains(name) && message.len() > name.len() + 20,
                    "{message}"
                );
            }
            other => panic!("no error: {other:?}"),
        }
        f.app_mut().dialog = None;
        f.frames(2);
    }
}

/// Reads a PNG file: its width, height and RGBA bytes.
fn read_png(path: &std::path::Path) -> (u32, u32, Vec<u8>) {
    let file = std::fs::File::open(path).expect("written");
    let decoder = png::Decoder::new(std::io::BufReader::new(file));
    let mut reader = decoder.read_info().expect("a PNG");
    let mut pixels = vec![0; reader.output_buffer_size().expect("size")];
    let info = reader.next_frame(&mut pixels).expect("pixels");
    (info.width, info.height, pixels)
}

#[test]
fn the_image_is_the_plot_area_of_the_screen() {
    let mut f = stacked();
    f.app_mut().plot.place_x(0, 2e-3);
    f.frames(4);
    let dir = TempDir::new("export-image");
    let path = dir.path().join("plot.png");
    f.dialogs.export.lock().unwrap().push_back(path.clone());
    export(&mut f, "Image…");
    // The picture of the screen is taken once the menu is gone, and arrives a frame later.
    f.frames(10);
    assert!(f.app().status_text().contains("plot.png"));
    let area = f.app().plot.plot_area().expect("plot drawn");
    // Both plots, with their axes.
    assert!(
        area.contains_rect(frame(&f, 0)) && area.contains_rect(frame(&f, 1)),
        "{area:?}"
    );
    assert!(
        area.left() < frame(&f, 0).left() - 20.0,
        "with the left axis"
    );
    let (width, height, pixels) = read_png(&path);
    let (left, top) = (area.left().round() as u32, area.top().round() as u32);
    assert_eq!(width, area.right().round() as u32 - left);
    assert_eq!(height, area.bottom().round() as u32 - top);
    // It is what the screen shows there.
    f.harness.event(egui::Event::PointerMoved(pos2(5.0, 800.0)));
    f.frames(4);
    let screen = f.harness.render().expect("offscreen rendering");
    let same = (0..height)
        .flat_map(|y| (0..width).map(move |x| (x, y)))
        .filter(|&(x, y)| {
            let at = 4 * (y * width + x) as usize;
            screen.get_pixel(left + x, top + y).0 == pixels[at..at + 4]
        })
        .count();
    assert!(
        same as f64 >= 0.995 * f64::from(width * height),
        "{same} of {} pixels match the screen",
        width * height
    );
}

#[test]
fn a_failed_export_does_not_keep_the_message_of_an_earlier_success() {
    // Regression: the status bar still said "Exported …" beside the error.
    let mut f = fixture();
    simulate(&mut f, circuit(1.0, true));
    let dir = TempDir::new("export-then-fail");
    for path in [
        dir.path().join("good.csv"),
        dir.path().join("missing/bad.csv"),
    ] {
        f.dialogs.export.lock().unwrap().push_back(path);
        export(&mut f, "Data (whole result)…");
    }
    assert!(matches!(f.app().dialog, Some(Dialog::Error { .. })));
    assert!(
        !f.app().status_text().contains("good.csv"),
        "{}",
        f.app().status_text()
    );
}

#[test]
fn a_cancelled_dialog_exports_nothing() {
    let mut f = fixture();
    simulate(&mut f, circuit(1.0, true));
    export(&mut f, "Data (whole result)…");
    export(&mut f, "Image…");
    assert!(f.app().dialog.is_none());
    assert_eq!(f.app().status_text(), "Simulation succeeded");
}

/// The application with the **Math…** dialog open over a result with `v(a)`, `i(v1)` and `v(b)`.
fn math_dialog_open(mut f: Fixture) -> Fixture {
    simulate(&mut f, circuit(1.0, true));
    f.harness.get_by_label("Math…").click();
    f.frames(8);
    f
}

#[test]
fn the_math_dialog_is_wide_enough_to_write_in() {
    // Regression: the fields were squeezed to a few characters.
    let mut f = math_dialog_open(fixture());
    for label in ["Name", "Expression"] {
        let field = f
            .harness
            .get_by_role_and_label(Role::TextInput, label)
            .rect();
        assert!(field.width() >= 380.0, "{label}: {field:?}");
    }
    // And it stays that wide with a signal listed and with an error shown.
    math(&mut f, "difference", "v(a) - v(b)", "Add");
    math(&mut f, "x", "v(zz)", "Add");
    let field = f
        .harness
        .get_by_role_and_label(Role::TextInput, "Expression")
        .rect();
    assert!(field.width() >= 380.0, "{field:?}");
}

#[test]
fn the_math_dialog_fits_the_smallest_window() {
    let f = math_dialog_open(fixture_with_size(640.0, 420.0));
    let screen = Rect::from_min_size(pos2(0.0, 0.0), vec2(640.0, 420.0));
    for label in ["Add", "Close"] {
        let button = f.harness.get_by_label(label).rect();
        assert!(screen.contains_rect(button), "{label}: {button:?}");
    }
}

#[test]
fn the_math_dialog_says_how_to_use_it() {
    let f = math_dialog_open(fixture());
    let texts: Vec<String> = drawn_texts(&f).into_iter().map(|(t, _)| t).collect();
    for part in [
        "Make a new signal",
        "abs(",
        "v(a) - v(b)",
        "v(a) * i(v1)",
        "Insert a signal",
    ] {
        assert!(texts.iter().any(|t| t.contains(part)), "{part}: {texts:?}");
    }
}

#[test]
fn signals_are_inserted_into_the_expression_with_a_click() {
    let mut f = math_dialog_open(fixture());
    let expression = |f: &Fixture| {
        f.app()
            .plot
            .math_dialog
            .as_ref()
            .unwrap()
            .expression
            .clone()
    };
    f.harness.get_by_label("+ v(a)").click();
    f.frames(3);
    assert_eq!(expression(&f), "v(a)");
    f.app_mut().plot.math_dialog.as_mut().unwrap().expression = "v(a) -".into();
    f.frames(2);
    f.harness.get_by_label("+ v(b)").click();
    f.frames(3);
    assert_eq!(expression(&f), "v(a) - v(b)");
    // No space after an opening parenthesis.
    f.app_mut().plot.math_dialog.as_mut().unwrap().expression = "abs(".into();
    f.frames(2);
    f.harness.get_by_label("+ i(v1)").click();
    f.frames(3);
    assert_eq!(expression(&f), "abs(i(v1)");
}

// --- Spec 011: math over listed signals only -------------------------------------------------

/// The application with a result of the drawing with one labeled node: an unlabeled voltage, the
/// labeled one, a current and a signal of a script.
fn labeled_circuit() -> Fixture {
    let mut f = fixture();
    draw_labeled(&mut f);
    simulate(
        &mut f,
        transient(&[
            ("v(n001)", Quantity::Voltage),
            ("v(vin)", Quantity::Voltage),
            ("i(v1)", Quantity::Current),
            ("i(e.x1.e1)", Quantity::Current),
            ("first_drop", Quantity::Other("notype".into())),
        ]),
    );
    f
}

fn open_math(f: &mut Fixture) {
    f.harness.get_by_label("Math…").click();
    f.frames(8);
}

fn shows(f: &Fixture, part: &str) -> bool {
    drawn_texts(f).iter().any(|(t, _)| t.contains(part))
}

#[test]
fn the_math_dialog_offers_listed_signals_only() {
    let mut f = labeled_circuit();
    open_math(&mut f);
    for label in ["+ v(vin)", "+ i(v1)", "+ first_drop"] {
        assert!(f.harness.query_by_label(label).is_some(), "{label}");
    }
    for label in ["+ v(n001)", "+ i(e.x1.e1)"] {
        assert!(f.harness.query_by_label(label).is_none(), "{label}");
    }
    // Neither the buttons nor the examples name it.
    assert!(!shows(&f, "n001"), "{:?}", drawn_texts(&f));
    assert!(shows(&f, "v(vin) * i(v1)"));
}

#[test]
fn an_expression_with_a_hidden_voltage_is_refused_with_the_reason() {
    let mut f = labeled_circuit();
    for (expression, message) in [
        (
            "v(vin) - v(n001)",
            "cannot use 'v(n001)' at position 10: the node needs a label",
        ),
        (
            "\"V(N001)\"",
            "cannot use 'V(N001)' at position 1: the node needs a label",
        ),
        (
            "i(e.x1.e1)",
            "cannot use 'i(e.x1.e1)' at position 1: it is inside a subcircuit or device; \
             copy it in a script to use it",
        ),
    ] {
        math(&mut f, "x", expression, "Add");
        assert!(f.app().plot.math.is_empty(), "{expression}");
        assert!(shows(&f, message), "{:?}", drawn_texts(&f));
    }
    math(&mut f, "d", "v(vin) * 2", "Add");
    f.harness.get_by_label("Edit d").click();
    f.frames(3);
    math(&mut f, "d", "v(n001)", "Apply");
    assert!(shows(&f, "the node needs a label"));
    assert_eq!(f.app().plot.math[0].expression, "v(vin) * 2");
}

#[test]
fn currents_and_script_signals_are_used_in_math() {
    let mut f = labeled_circuit();
    math(&mut f, "x", "v(vin) * i(v1) + first_drop", "Add");
    assert_eq!(f.app().plot.math.len(), 1);
    assert!(f.app().plot.selected.contains("x"));
}

#[test]
fn a_math_signal_is_unavailable_while_its_node_has_no_label() {
    let named = || transient(&[("v(vin)", Quantity::Voltage), ("v(mid)", Quantity::Voltage)]);
    let mut f = fixture();
    draw_labeled(&mut f);
    label_right_node(&mut f, "mid");
    simulate(&mut f, named());
    math(&mut f, "d", "v(mid) * 2", "Add");
    close_math(&mut f);
    f.app_mut().doc.apply(|s| {
        s.labels.pop();
    });
    let unnamed = transient(&[
        ("v(vin)", Quantity::Voltage),
        ("v(n001)", Quantity::Voltage),
    ]);
    simulate(&mut f, unnamed);
    open_signals(&mut f);
    signal_row(&f, "d (unavailable)");
    f.key(Key::Escape, Modifiers::NONE);
    f.frames(3);
    label_right_node(&mut f, "mid");
    simulate(&mut f, named());
    open_signals(&mut f);
    signal_row(&f, "d");
}

#[test]
fn the_math_dialog_opens_without_a_listed_voltage() {
    let mut f = fixture();
    draw_labeled(&mut f);
    simulate(
        &mut f,
        transient(&[("v(n001)", Quantity::Voltage), ("i(v1)", Quantity::Current)]),
    );
    open_math(&mut f);
    assert!(f.harness.query_by_label("+ i(v1)").is_some());
    assert!(!shows(&f, "n001"));
}

fn toggled(f: &Fixture, name: &str) -> bool {
    f.harness
        .get_by_role_and_label(Role::Button, name)
        .accesskit_node()
        .toggled()
        == Some(Toggled::True)
}

fn press(f: &mut Fixture, name: &str) {
    f.harness.get_by_role_and_label(Role::Button, name).click();
    f.frames(3);
}

/// Which of X1, X2, Y1 and Y2 the spectrum has.
fn spectrum_cursors(f: &Fixture) -> [bool; 4] {
    let state = &f.app().plot.spectrum;
    let [x1, x2] = state.x_cursors.map(|c| c.is_some());
    let [y1, y2] = state.y_cursors.map(|c| c.is_some());
    [x1, x2, y1, y2]
}

#[test]
fn spectrum_buttons_add_and_remove_only_their_cursor() {
    let mut f = spectrum_of_two_tones();
    let names = ["X1", "X2", "Y1", "Y2"];
    for name in names {
        press(&mut f, name);
        assert!(toggled(&f, name), "{name}");
    }
    assert_eq!(spectrum_cursors(&f), [true; 4]);
    for (index, name) in names.into_iter().enumerate() {
        press(&mut f, name);
        let mut expected = [true; 4];
        expected[index] = false;
        assert_eq!(spectrum_cursors(&f), expected, "{name}");
        assert!(!toggled(&f, name), "{name}");
        press(&mut f, name);
        assert_eq!(spectrum_cursors(&f), [true; 4], "{name}");
    }
    assert!(f.app().plot.x_cursors.iter().all(Option::is_none));
    assert!(f.app().plot.y_cursors.iter().all(Option::is_none));
}

#[test]
fn each_view_shows_the_state_of_its_own_cursors() {
    let mut f = fixture();
    simulate(&mut f, two_tones(10_000));
    press(&mut f, "X1");
    press(&mut f, "Spectrum");
    f.frames(2);
    assert!(!toggled(&f, "X1"));
    press(&mut f, "Y2");
    press(&mut f, "Spectrum");
    f.frames(2);
    assert!(toggled(&f, "X1"));
    assert!(!toggled(&f, "Y2"));
}

/// The long vertical lines drawn in the last frame: their ends and their color.
fn long_vertical_lines(f: &Fixture, min_length: f32) -> Vec<([Pos2; 2], egui::Color32)> {
    fn walk(shape: &egui::Shape, min_length: f32, out: &mut Vec<([Pos2; 2], egui::Color32)>) {
        match shape {
            egui::Shape::Vec(shapes) => shapes.iter().for_each(|s| walk(s, min_length, out)),
            egui::Shape::LineSegment {
                points: [a, b],
                stroke,
            } if a.x == b.x && (a.y - b.y).abs() >= min_length => {
                out.push(([*a, *b], stroke.color));
            }
            _ => {}
        }
    }
    let mut out = Vec::new();
    for clipped in &f.harness.output().shapes {
        walk(&clipped.shape, min_length, &mut out);
    }
    out
}

/// The colors of the long vertical lines drawn in the last frame.
fn long_vertical_line_colors(f: &Fixture, min_length: f32) -> Vec<egui::Color32> {
    long_vertical_lines(f, min_length)
        .into_iter()
        .map(|(_, color)| color)
        .collect()
}

/// Spec 027, US1 scenario 6: the spectrum's cursors have the colors of the oscilloscope's.
#[test]
fn spectrum_cursors_have_the_colors_of_the_oscilloscope() {
    let mut f = spectrum_of_two_tones();
    let ctx = f.harness.ctx.clone();
    f.app_mut().execute(&ctx, Command::Theme(ThemeChoice::Dark));
    f.app_mut().plot.spectrum.x_cursors = [Some(1000.0), Some(5000.0)];
    f.frames(4);
    let colors = long_vertical_line_colors(&f, 100.0);
    for expected in [
        egui::Color32::from_rgb(0xf2, 0xb8, 0x24),
        egui::Color32::from_rgb(0xcd, 0xd4, 0xd9),
    ] {
        assert!(colors.contains(&expected), "{expected:?} in {colors:?}");
    }
}

/// Spec 027, US3 on the spectrum: the tab of a cursor out of view brings it back, centered.
#[test]
fn a_spectrum_cursor_out_of_view_is_brought_back_by_its_tab() {
    let mut f = spectrum_of_two_tones();
    f.app_mut().plot.spectrum.x_cursors = [Some(50_000.0), None];
    f.frames(3);
    f.app_mut().plot.spectrum.zoom_x(100_000.0, 300_000.0);
    f.frames(4);
    f.harness.get_by_label("Bring X1 into view").click();
    f.frames(4);
    let bounds = *f.app().plot.spectrum.transform().expect("drawn").bounds();
    let (lo, hi) = (bounds.min()[0], bounds.max()[0]);
    assert!(((lo + hi) / 2.0 - 50_000.0).abs() < 1000.0, "{lo}..{hi}");
    assert!((hi - lo - 200_000.0).abs() < 1000.0, "{lo}..{hi}");
}

/// Spec 027: the spectrum's values under the pointer are in a box beside it, with each
/// spectrum's level there.
#[test]
fn the_spectrum_reads_the_pointer_in_a_box_beside_it() {
    let mut f = spectrum_of_two_tones();
    let area = *f.app().plot.spectrum.transform().expect("drawn").frame();
    let at = area.center() - vec2(100.0, 60.0);
    f.harness.event(egui::Event::PointerMoved(at));
    f.frames(3);
    let (text, pos) = drawn_texts(&f)
        .into_iter()
        .find(|(t, _)| t.starts_with("x "))
        .expect("a pointer box");
    let lines: Vec<&str> = text.lines().collect();
    assert!(
        lines[0].ends_with("Hz") && lines[1].ends_with("dB"),
        "{text}"
    );
    assert!(
        lines[2..]
            .iter()
            .any(|l| l.starts_with("v(out)") && l.ends_with("dB")),
        "{text}"
    );
    let offset = pos - at;
    assert!(
        (10.0..30.0).contains(&offset.x) && (10.0..30.0).contains(&offset.y),
        "{offset:?}"
    );
}
