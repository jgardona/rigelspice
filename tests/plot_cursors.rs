//! US2 and US4: cursor labels, the pointer readout, and snapping cursors to a signal.

mod common;

use common::{
    Fixture, drawn_texts, fixture, fixture_with_tall_pane, simulate, toggle_signal, tran_results,
};
use eframe::egui::accesskit::{Role, Toggled};
use eframe::egui::{self, Key, Modifiers, Pos2, Rect, pos2, vec2};
use egui_kittest::kittest::{NodeT, Queryable};
use rigelspice::ui::plot_pane::{Layout, Snap};
use rigelspice_core::measure::Feature;
use rigelspice_core::signal::unit::Unit;
use rigelspice_core::sim::{AnalysisKind, PlotData, Quantity, ResultSet, Vector, VectorData};

/// The application showing a voltage and a current.
fn voltage_and_current() -> Fixture {
    let mut f = fixture();
    simulate(&mut f, tran_results());
    toggle_signal(&mut f, "i(v1)");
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
    // The controls of both cursors and the values below them are on screen.
    let mut f = fixture_with_tall_pane();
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
    toggle_signal(&mut f, "v(ramp)");
    toggle_signal(&mut f, "v(out)");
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

const BUTTONS: [&str; 4] = ["X1", "X2", "Y1", "Y2"];

/// Whether the cursor button `name` is shown as toggled.
fn toggled(f: &Fixture, name: &str) -> bool {
    f.harness
        .get_by_role_and_label(Role::Button, name)
        .accesskit_node()
        .toggled()
        == Some(Toggled::True)
}

fn toggled_all(f: &Fixture) -> [bool; 4] {
    BUTTONS.map(|name| toggled(f, name))
}

fn press(f: &mut Fixture, name: &str) {
    f.harness.get_by_role_and_label(Role::Button, name).click();
    f.frames(3);
}

/// The positions of X1, X2, Y1 and Y2.
fn positions(f: &Fixture) -> [Option<f64>; 4] {
    let plot = &f.app().plot;
    let x = |i: usize| plot.x_cursors[i].as_ref().map(|c| c.x);
    let y = |i: usize| plot.y_cursors[i].map(|c| c.y);
    [x(0), x(1), y(0), y(1)]
}

#[test]
fn each_button_removes_only_its_cursor_and_adds_it_again() {
    for (index, name) in BUTTONS.into_iter().enumerate() {
        let mut f = voltage_and_current();
        f.app_mut().plot.place_x(0, 1e-4);
        f.app_mut().plot.place_x(1, 2e-4);
        f.app_mut().plot.place_y(0, 0.25);
        f.app_mut().plot.place_y(1, 0.75);
        f.frames(3);
        let mut expected = positions(&f);
        assert!(expected.iter().all(Option::is_some));

        press(&mut f, name);
        expected[index] = None;
        assert_eq!(positions(&f), expected, "{name} removed");

        // The default position: a sixth of the visible range off its center.
        let bounds = *f.app().plot.transform().expect("plot drawn").bounds();
        let axis = index / 2;
        let (lo, hi) = (bounds.min()[axis], bounds.max()[axis]);
        let side = if index % 2 == 0 { -1.0 } else { 1.0 };
        let default = (lo + hi) / 2.0 + side * (hi - lo) / 6.0;
        press(&mut f, name);
        let again = positions(&f)[index].expect("added again");
        assert!(
            (again - default).abs() <= 1e-9 * (hi - lo),
            "{name}: {again}"
        );
    }
}

#[test]
fn a_removed_cursor_loses_its_attachment_and_its_differences() {
    let mut f = voltage_and_current();
    press(&mut f, "X1");
    press(&mut f, "X2");
    f.app_mut().plot.attach(0, Some("v(in)"));
    f.app_mut().plot.set_snap(0, Snap::Samples);
    f.frames(3);
    assert!(f.harness.query_by_label("ΔX").is_some());

    press(&mut f, "X1");
    assert!(f.app().plot.x_cursors[0].is_none());
    assert!(f.app().plot.x_cursors[1].is_some());
    assert!(f.harness.query_by_label("ΔX").is_none());

    press(&mut f, "X1");
    let cursor = f.app().plot.x_cursors[0].as_ref().expect("added again");
    assert_eq!(cursor.attach, None);
}

#[test]
fn the_buttons_follow_the_cursors_however_they_change() {
    // Not `voltage_and_current`: its signal list leaves the focus, which keeps the cursor keys.
    let mut f = fixture();
    simulate(&mut f, tran_results());
    assert_eq!(toggled_all(&f), [false; 4]);

    let center = frame(&f).center();
    f.harness.event(egui::Event::PointerMoved(center));
    f.frames(2);
    for (key, modifiers) in [
        (Key::Num1, Modifiers::NONE),
        (Key::Num2, Modifiers::NONE),
        (Key::Num1, Modifiers::SHIFT),
        (Key::Num2, Modifiers::SHIFT),
    ] {
        f.key(key, modifiers);
        f.frames(2);
    }
    assert_eq!(toggled_all(&f), [true; 4]);

    // A key moves its cursor and never removes it.
    f.key(Key::Num1, Modifiers::NONE);
    f.frames(2);
    assert!(toggled(&f, "X1"));

    press(&mut f, "Clear cursors");
    assert_eq!(toggled_all(&f), [false; 4]);
    assert_eq!(positions(&f), [None; 4]);
}

#[test]
fn a_y_cursor_removed_with_its_plot_leaves_its_button_off() {
    let mut f = voltage_and_current();
    f.app_mut().plot.set_layout(Layout::Stacked);
    f.frames(5);
    f.app_mut().plot.place_y_on(0, 0.0, Unit::Ampere);
    f.frames(3);
    assert!(toggled(&f, "Y1"));
    toggle_signal(&mut f, "i(v1)");
    f.frames(3);
    assert!(f.app().plot.y_cursors[0].is_none());
    assert!(!toggled(&f, "Y1"));
}
