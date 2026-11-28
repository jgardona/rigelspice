//! US2 and US4: cursor labels, the pointer readout, and snapping cursors to a signal.

mod common;

use common::{Fixture, drawn_texts, fixture, simulate, tran_results};
use eframe::egui::accesskit::Role;
use eframe::egui::{self, Modifiers, Pos2, Rect, pos2, vec2};
use egui_kittest::kittest::Queryable;
use rigelspice::ui::plot_pane::Snap;
use rigelspice_core::measure::Feature;
use rigelspice_core::sim::{AnalysisKind, PlotData, Quantity, ResultSet, Vector, VectorData};

/// The application showing a voltage and a current.
fn voltage_and_current() -> Fixture {
    let mut f = fixture();
    simulate(&mut f, tran_results());
    f.harness.get_by_label("i(v1)").click();
    f.frames(4);
    f
}

fn frame(f: &Fixture) -> Rect {
    *f.app().plot.transform().expect("plot drawn").frame()
}

/// Texts drawn inside the plot area that equal `text`.
fn in_plot(f: &Fixture, text: &str) -> Vec<Pos2> {
    let area = frame(f);
    drawn_texts(f)
        .into_iter()
        .filter(|(t, pos)| t == text && area.contains(*pos))
        .map(|(_, pos)| pos)
        .collect()
}

#[test]
fn cursors_are_labelled_on_the_plot_and_stay_out_of_the_legend() {
    let mut f = voltage_and_current();
    for name in ["X1", "X2", "Y1", "Y2"] {
        assert!(
            in_plot(&f, name).is_empty(),
            "no {name} before it is placed"
        );
        f.harness.get_by_label(name).click();
        f.frames(3);
    }
    let area = frame(&f);
    for name in ["X1", "X2"] {
        // Exactly one: a legend entry would be a second.
        let found = in_plot(&f, name);
        assert_eq!(found.len(), 1, "{name}: {found:?}");
        assert!(found[0].y - area.top() < 40.0, "{name} at the top edge");
    }
    for name in ["Y1", "Y2"] {
        let found = in_plot(&f, name);
        assert_eq!(found.len(), 1, "{name}: {found:?}");
        assert!(found[0].x - area.left() < 40.0, "{name} at the left edge");
    }
}

/// The pointer readout, if one is drawn.
fn pointer_readout(f: &Fixture) -> Option<String> {
    drawn_texts(f)
        .into_iter()
        .map(|(text, _)| text)
        .find(|text| text.starts_with("x "))
}

#[test]
fn the_pointer_readout_gives_both_axes_and_follows_the_pointer() {
    let mut f = voltage_and_current();
    assert_eq!(pointer_readout(&f), None);
    let center = frame(&f).center();
    f.harness.event(egui::Event::PointerMoved(center));
    f.frames(3);
    let first = pointer_readout(&f).expect("readout under the pointer");
    let lines: Vec<&str> = first.lines().collect();
    assert_eq!(lines.len(), 3, "{first}");
    assert!(
        lines[0].starts_with("x ") && lines[0].ends_with('s'),
        "{first}"
    );
    assert!(
        lines[1].starts_with("y ") && lines[1].ends_with('V'),
        "{first}"
    );
    assert!(
        lines[2].starts_with("y right ") && lines[2].ends_with('A'),
        "{first}"
    );
    let moved = pos2(center.x, center.y) + vec2(60.0, 20.0);
    f.harness.event(egui::Event::PointerMoved(moved));
    f.frames(3);
    assert_ne!(pointer_readout(&f), Some(first));
}

fn vector(name: &str, data: Vec<f64>) -> Vector {
    Vector {
        name: name.into(),
        quantity: Quantity::Voltage,
        data: VectorData::Real(data),
    }
}

/// Five periods of a 1 kHz sine, one sample every 50 µs, and a second signal.
fn sine() -> ResultSet {
    let t: Vec<f64> = (0..=100).map(|i| f64::from(i) * 50e-6).collect();
    let v: Vec<f64> = t
        .iter()
        .map(|t| (std::f64::consts::TAU * 1000.0 * t).sin())
        .collect();
    ResultSet {
        plots: vec![PlotData {
            name: "Transient Analysis".into(),
            analysis: AnalysisKind::Transient,
            scale: Vector {
                quantity: Quantity::Time,
                ..vector("time", t.clone())
            },
            vectors: vec![vector("v(out)", v), vector("v(ramp)", t)],
        }],
    }
}

/// The sine with both X cursors placed and attached to `v(out)`.
fn attached() -> Fixture {
    let mut f = fixture();
    simulate(&mut f, sine());
    f.app_mut().plot.place_x(0, 1.01e-3);
    f.app_mut().plot.place_x(1, 1.02e-3);
    for i in 0..2 {
        f.app_mut().plot.attach(i, Some("v(out)"));
    }
    f.frames(3);
    // The controls are folded away until asked for.
    assert!(f.harness.query_by_label("Next X1").is_none());
    f.harness.get_by_label("Snap cursors").click();
    f.frames(30);
    f
}

fn x_of(f: &Fixture, cursor: usize) -> f64 {
    f.app().plot.x_cursors[cursor].as_ref().expect("placed").x
}

/// Drags X cursor 1 to the time `to`.
fn drag_x1(f: &mut Fixture, to: f64) {
    let transform = f.app().plot.transform().expect("plot drawn");
    let y = transform.frame().center().y + 20.0;
    let from = pos2(transform.position_from_point_x(x_of(f, 0)), y);
    let to = pos2(transform.position_from_point_x(to), y);
    f.drag(from, to, Modifiers::NONE);
    f.frames(2);
}

/// Whether `x` is the time of a sample.
fn on_a_sample(x: f64) -> bool {
    (x / 50e-6 - (x / 50e-6).round()).abs() < 1e-9
}

#[test]
fn snapping_to_samples_rests_the_cursor_on_them() {
    let mut f = attached();
    assert!(
        !on_a_sample(x_of(&f, 0)),
        "attached cursors move freely by default"
    );
    // A fast drag: the pointer is far from the cursor by the time the drag is recognized.
    drag_x1(&mut f, 2.017e-3);
    let x = x_of(&f, 0);
    assert!((x - 2.017e-3).abs() < 20e-6 && !on_a_sample(x), "{x}");
    // Close the X2 cursor out of the way, then switch snapping on.
    f.app_mut().plot.place_x(1, 4.9e-3);
    f.frames(2);
    f.harness.get_by_label("Snap to samples X1").click();
    f.frames(3);
    assert!(on_a_sample(x_of(&f, 0)), "{}", x_of(&f, 0));
    drag_x1(&mut f, 3.337e-3);
    let x = x_of(&f, 0);
    assert!(on_a_sample(x) && (x - 3.337e-3).abs() < 100e-6, "{x}");
    // The value shown is the sample's own.
    let expected = (std::f64::consts::TAU * 1000.0 * x).sin();
    let shown = drawn_texts(&f);
    let text = rigelspice_core::units::format_engineering(expected, "V");
    assert!(shown.iter().any(|(t, _)| *t == text), "{text}: {shown:?}");
}

#[test]
fn jumping_between_peaks_measures_one_period() {
    let mut f = attached();
    f.harness.get_by_label("Next X1").click();
    f.frames(3);
    assert!((x_of(&f, 0) - 1.25e-3).abs() <= 50e-6, "{}", x_of(&f, 0));
    // X2 is moved to the peak after the next one's start.
    let first = x_of(&f, 0);
    f.app_mut().plot.place_x(1, first);
    f.frames(2);
    f.harness.get_by_label("Next X2").click();
    f.frames(3);
    let period = x_of(&f, 1) - x_of(&f, 0);
    assert!((period - 1e-3).abs() <= 50e-6, "{period}");
    f.harness.get_by_label("Previous X2").click();
    f.frames(3);
    assert!((x_of(&f, 1) - x_of(&f, 0)).abs() < 1e-12);
}

#[test]
fn the_feature_choice_selects_valleys_and_zero_crossings() {
    let mut f = attached();
    f.app_mut().plot.set_feature(0, Feature::Valley);
    f.frames(2);
    f.harness.get_by_label("Next X1").click();
    f.frames(3);
    assert!((x_of(&f, 0) - 1.75e-3).abs() <= 50e-6);
    f.app_mut().plot.set_feature(0, Feature::ZeroCrossing);
    f.frames(2);
    f.harness.get_by_label("Next X1").click();
    f.frames(3);
    assert!((x_of(&f, 0) - 2.0e-3).abs() <= 1e-9, "{}", x_of(&f, 0));
}

#[test]
fn without_a_further_feature_the_cursor_stays_and_says_so() {
    let mut f = attached();
    f.app_mut().plot.place_x(0, 4.6e-3);
    f.frames(2);
    f.harness.get_by_label("Next X1").click();
    f.frames(3);
    assert_eq!(x_of(&f, 0), 4.6e-3);
    assert_eq!(f.app().status_text(), "No further peak in this direction");
}

#[test]
fn a_target_outside_the_view_is_brought_into_it() {
    let mut f = attached();
    f.app_mut().plot.zoom_x(0.9e-3, 1.1e-3);
    f.frames(3);
    f.harness.get_by_label("Next X1").click();
    f.frames(4);
    let x = x_of(&f, 0);
    assert!((x - 1.25e-3).abs() <= 50e-6, "{x}");
    let bounds = *f.app().plot.transform().unwrap().bounds();
    assert!(bounds.min()[0] < x && x < bounds.max()[0], "{bounds:?}");
}

#[test]
fn hiding_the_signal_frees_the_cursor_where_it_is() {
    let mut f = attached();
    f.harness.get_by_label("Snap to samples X1").click();
    f.frames(3);
    let x = x_of(&f, 0);
    f.harness.get_by_label("v(ramp)").click();
    f.frames(2);
    // The signal's check box in the header: the topmost, above the legend entry of that name.
    f.harness
        .get_all_by_role_and_label(Role::CheckBox, "v(out)")
        .min_by(|a, b| a.rect().top().total_cmp(&b.rect().top()))
        .expect("signal check box")
        .click();
    f.frames(3);
    let cursor = f.app().plot.x_cursors[0].clone().expect("kept");
    assert_eq!(cursor.x, x);
    assert!(cursor.attach.is_none());
}

#[test]
fn the_attachment_survives_a_new_run() {
    let mut f = attached();
    f.harness.get_by_label("Snap to samples X1").click();
    f.frames(3);
    simulate(&mut f, sine());
    let cursor = f.app().plot.x_cursors[0].clone().expect("kept");
    let attach = cursor.attach.expect("still attached");
    assert_eq!(
        (attach.signal.as_str(), attach.snap),
        ("v(out)", Snap::Samples)
    );
}

#[test]
fn data_without_one_x_direction_offers_no_snapping() {
    let mut f = fixture();
    let sweeps = ResultSet {
        plots: vec![PlotData {
            name: "DC transfer characteristic".into(),
            analysis: AnalysisKind::DcSweep,
            scale: vector("v-sweep", vec![0.0, 1.0, 0.0, 1.0]),
            vectors: vec![vector("v(out)", vec![0.0, 1.0, 2.0, 3.0])],
        }],
    };
    simulate(&mut f, sweeps);
    f.harness.get_by_label("X1").click();
    f.frames(3);
    assert!(f.harness.query_by_label("Snap cursors").is_none());
    assert!(f.harness.query_by_label("Next X1").is_none());
    assert!(f.harness.query_by_label("Snap to samples X1").is_none());
}
