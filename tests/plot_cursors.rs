//! US2 and US4: cursor labels, the pointer readout, and snapping cursors to a signal.

mod common;

use common::{
    Fixture, drawn_texts, fixture, fixture_with_tall_pane, simulate, toggle_signal, tran_results,
};
use eframe::egui::accesskit::{Role, Toggled};
use eframe::egui::{self, Color32, Key, Modifiers, Pos2, Rect, pos2, vec2};
use egui_kittest::kittest::{NodeT, Queryable};
use rigelspice::settings::ThemeChoice;
use rigelspice::ui::menu::Command;
use rigelspice::ui::plot_pane::{Layout, PlotKey, PlotSlot, Snap};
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
        // The name and the level (spec 027, FR-006).
        let found: Vec<Pos2> = drawn_texts(&f)
            .into_iter()
            .filter(|(t, pos)| t.starts_with(&format!("{name} ")) && area.contains(*pos))
            .map(|(_, pos)| pos)
            .collect();
        assert_eq!(found.len(), 1, "{name}: {found:?}");
        assert!(found[0].x - area.left() < 40.0, "{name} at the left edge");
    }
}

/// The pointer readout, if one is drawn: its text and where it starts.
fn pointer_box(f: &Fixture) -> Option<(String, Pos2)> {
    drawn_texts(f)
        .into_iter()
        .find(|(text, _)| text.starts_with("x "))
}

fn pointer_readout(f: &Fixture) -> Option<String> {
    pointer_box(f).map(|(text, _)| text)
}

/// Spec 003, FR-011, and spec 027: the values under the pointer, in a box beside the pointer
/// rather than in a corner of the plot, with each signal's value at the pointer's X.
#[test]
fn the_pointer_readout_gives_both_axes_and_follows_the_pointer() {
    let mut f = voltage_and_current();
    assert_eq!(pointer_readout(&f), None);
    let center = frame(&f).center();
    f.harness.event(egui::Event::PointerMoved(center));
    f.frames(3);
    let (first, at) = pointer_box(&f).expect("readout under the pointer");
    let lines: Vec<&str> = first.lines().collect();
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
    // Every shown signal follows, in its own unit.
    let signals = &lines[3..];
    assert!(
        signals
            .iter()
            .any(|l| l.starts_with("i(v1)") && l.ends_with('A')),
        "{first}"
    );
    assert!(signals.iter().any(|l| l.ends_with('V')), "{first}");
    // Beside the pointer, below and to the right of it.
    let offset = at - center;
    assert!(
        (10.0..30.0).contains(&offset.x) && (10.0..30.0).contains(&offset.y),
        "box at {at:?} for the pointer at {center:?}"
    );
    let moved = pos2(center.x, center.y) + vec2(60.0, 20.0);
    f.harness.event(egui::Event::PointerMoved(moved));
    f.frames(3);
    let (second, at) = pointer_box(&f).expect("readout under the pointer");
    assert_ne!(second, first);
    // Near the bottom of the plot it goes above the pointer, still to its right.
    assert!(
        at.x > moved.x && at.y < moved.y && (at.x - moved.x) < 30.0,
        "box at {at:?} for the pointer at {moved:?} in {:?}",
        frame(&f)
    );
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
    f.app_mut().plot.select_plot_of(PlotKey {
        slot: PlotSlot::MAIN,
        unit: Unit::Ampere,
    });
    f.frames(3);
    assert!(toggled(&f, "Y1"));
    toggle_signal(&mut f, "i(v1)");
    f.frames(3);
    assert!(f.app().plot.y_cursors[0].is_none());
    assert!(!toggled(&f, "Y1"));
}

/// The Y buttons show the cursors of the selected plot: off when it has none, on for each one it
/// has; a button pressed there puts the cursor in that plot.
#[test]
fn the_y_buttons_follow_the_selected_plot() {
    let mut f = voltage_and_current();
    f.app_mut().plot.set_layout(Layout::Stacked);
    f.frames(5);
    let volts = PlotKey {
        slot: PlotSlot::MAIN,
        unit: Unit::Volt,
    };
    let amps = PlotKey {
        slot: PlotSlot::MAIN,
        unit: Unit::Ampere,
    };
    f.app_mut().plot.place_y_in(0, 0.0, amps);
    f.frames(3);
    // The top plot is selected and has no Y cursor.
    assert!(!toggled(&f, "Y1") && !toggled(&f, "Y2"));
    f.app_mut().plot.select_plot_of(amps);
    f.frames(3);
    assert!(toggled(&f, "Y1") && !toggled(&f, "Y2"));
    // Back to the top plot, a press puts the cursor there, out of the other plot.
    f.app_mut().plot.select_plot_of(volts);
    f.frames(3);
    press(&mut f, "Y1");
    assert_eq!(f.app().plot.y_cursors[0].map(|c| c.key()), Some(volts));
    assert!(toggled(&f, "Y1"));
}

// ---- Spec 027: the look of the cursors.

/// The cursor colors of contracts/trace-colors.md: (first, second) for dark, then light.
const DARK_CURSORS: (Color32, Color32) = (
    Color32::from_rgb(0xf2, 0xb8, 0x24),
    Color32::from_rgb(0xcd, 0xd4, 0xd9),
);
const LIGHT_CURSORS: (Color32, Color32) = (
    Color32::from_rgb(0x8f, 0x64, 0x00),
    Color32::from_rgb(0x34, 0x3c, 0x42),
);

/// Every line segment drawn in the last frame.
fn segments(f: &Fixture) -> Vec<([Pos2; 2], egui::Stroke)> {
    fn walk(shape: &egui::Shape, out: &mut Vec<([Pos2; 2], egui::Stroke)>) {
        match shape {
            egui::Shape::Vec(shapes) => shapes.iter().for_each(|s| walk(s, out)),
            egui::Shape::LineSegment { points, stroke } => out.push((*points, *stroke)),
            _ => {}
        }
    }
    let mut out = Vec::new();
    for clipped in &f.harness.output().shapes {
        walk(&clipped.shape, &mut out);
    }
    out
}

/// The colors of the lines that cross the whole plot area: (vertical, horizontal).
fn cursor_line_colors(f: &Fixture) -> (Vec<Color32>, Vec<Color32>) {
    let area = frame(f);
    let (mut vertical, mut horizontal) = (Vec::new(), Vec::new());
    for ([a, b], stroke) in segments(f) {
        if !area.expand(1.0).contains(a) || !area.expand(1.0).contains(b) {
            continue;
        }
        if a.x == b.x && (a.y - b.y).abs() >= area.height() - 1.0 {
            vertical.push(stroke.color);
        } else if a.y == b.y && (a.x - b.x).abs() >= area.width() - 1.0 {
            horizontal.push(stroke.color);
        }
    }
    (vertical, horizontal)
}

fn set_theme(f: &mut Fixture, theme: ThemeChoice) {
    let ctx = f.harness.ctx.clone();
    f.app_mut().execute(&ctx, Command::Theme(theme));
    f.frames(4);
}

/// Spec 027, US1 scenarios 1 to 3 and 5: each cursor of a pair in its own opaque color, and the
/// colors follow the theme without moving the cursors.
#[test]
fn each_cursor_of_a_pair_has_its_own_color_in_both_themes() {
    let mut f = voltage_and_current();
    set_theme(&mut f, ThemeChoice::Dark);
    for name in ["X1", "X2", "Y1", "Y2"] {
        f.harness.get_by_label(name).click();
        f.frames(3);
    }
    let placed = (
        f.app().plot.x_cursors.clone().map(|c| c.map(|c| c.x)),
        f.app().plot.y_cursors.map(|c| c.map(|c| c.y)),
    );
    for (theme, (first, second)) in [
        (ThemeChoice::Dark, DARK_CURSORS),
        (ThemeChoice::Light, LIGHT_CURSORS),
    ] {
        set_theme(&mut f, theme);
        let (vertical, horizontal) = cursor_line_colors(&f);
        for (lines, kind) in [(&vertical, "X"), (&horizontal, "Y")] {
            assert!(
                lines.contains(&first),
                "{theme:?}: {kind}1 in {first:?}: {lines:?}"
            );
            assert!(
                lines.contains(&second),
                "{theme:?}: {kind}2 in {second:?}: {lines:?}"
            );
        }
        let current = (
            f.app().plot.x_cursors.clone().map(|c| c.map(|c| c.x)),
            f.app().plot.y_cursors.map(|c| c.map(|c| c.y)),
        );
        assert_eq!(
            current, placed,
            "{theme:?}: the cursors stay where they were"
        );
    }
}

/// Every text drawn in the last frame: its text, the rectangle it covers and its color.
fn texts(f: &Fixture) -> Vec<(String, Rect, Color32)> {
    fn walk(shape: &egui::Shape, out: &mut Vec<(String, Rect, Color32)>) {
        match shape {
            egui::Shape::Vec(shapes) => shapes.iter().for_each(|s| walk(s, out)),
            egui::Shape::Text(t) => {
                let color = t
                    .galley
                    .job
                    .sections
                    .first()
                    .map_or(t.fallback_color, |s| s.format.color);
                let rect = Rect::from_min_size(t.pos, t.galley.size());
                out.push((t.galley.text().to_owned(), rect, color));
            }
            _ => {}
        }
    }
    let mut out = Vec::new();
    for clipped in &f.harness.output().shapes {
        walk(&clipped.shape, &mut out);
    }
    out
}

/// The one text inside the plot area that is `text`, or that starts with it and a space.
fn plot_text(f: &Fixture, text: &str) -> (String, Rect, Color32) {
    let area = frame(f);
    let found: Vec<_> = texts(f)
        .into_iter()
        .filter(|(t, r, _)| {
            (t == text || t.starts_with(&format!("{text} "))) && area.contains(r.center())
        })
        .collect();
    assert_eq!(found.len(), 1, "{text}: {found:?}");
    found.into_iter().next().expect("one")
}

/// Every filled rectangle drawn in the last frame, with its fill.
fn filled_rects(f: &Fixture) -> Vec<(Rect, Color32)> {
    fn walk(shape: &egui::Shape, out: &mut Vec<(Rect, Color32)>) {
        match shape {
            egui::Shape::Vec(shapes) => shapes.iter().for_each(|s| walk(s, out)),
            egui::Shape::Rect(r) if r.fill.a() > 0 => out.push((r.rect, r.fill)),
            _ => {}
        }
    }
    let mut out = Vec::new();
    for clipped in &f.harness.output().shapes {
        walk(&clipped.shape, &mut out);
    }
    out
}

/// The dark-theme application with a voltage and a current shown.
fn dark() -> Fixture {
    let mut f = voltage_and_current();
    set_theme(&mut f, ThemeChoice::Dark);
    f
}

fn place_x(f: &mut Fixture, index: usize, x: f64) {
    f.app_mut().plot.place_x(index, x);
    f.frames(3);
}

fn place_y(f: &mut Fixture, index: usize, y: f64) {
    f.app_mut().plot.place_y(index, y);
    f.frames(3);
}

/// The plot coordinate at a fraction of the visible X or Y range.
fn at_fraction(f: &Fixture, x: f64, y: f64) -> (f64, f64) {
    let b = *f.app().plot.transform().expect("drawn").bounds();
    (
        b.min()[0] + x * (b.max()[0] - b.min()[0]),
        b.min()[1] + y * (b.max()[1] - b.min()[1]),
    )
}

/// Spec 027, US2 scenario 1: an X cursor is named by a tab of its color on the top edge,
/// centered on its line, with the name in the color of the plot.
#[test]
fn an_x_cursor_is_named_by_a_tab_on_the_top_edge() {
    let mut f = dark();
    let (x, _) = at_fraction(&f, 0.4, 0.0);
    place_x(&mut f, 0, x);
    let area = frame(&f);
    let (_, text, color) = plot_text(&f, "X1");
    assert_eq!(color, f.harness.ctx.global_style().visuals.extreme_bg_color);
    let line = f
        .app()
        .plot
        .transform()
        .expect("drawn")
        .position_from_point_x(x);
    let tab = filled_rects(&f)
        .into_iter()
        .find(|(r, fill)| *fill == DARK_CURSORS.0 && r.contains(text.center()))
        .map(|(r, _)| r)
        .expect("a tab of X1's color under its name");
    assert!(
        (tab.top() - area.top()).abs() <= 1.0,
        "{tab:?} at the top of {area:?}"
    );
    assert!(
        (tab.center().x - line).abs() <= 1.0,
        "{tab:?} centered on {line}"
    );
    assert!(
        (tab.height() - 13.0).abs() < 0.5 && tab.width() >= 14.0,
        "{tab:?}"
    );
}

/// Spec 027, US2 scenarios 2 and 3: close cursors keep readable names, and a cursor at the edge
/// keeps its whole tab inside the plot.
#[test]
fn tabs_of_close_cursors_and_at_the_edge_stay_readable() {
    let mut f = dark();
    let (x, _) = at_fraction(&f, 0.5, 0.0);
    let (near, _) = at_fraction(&f, 0.502, 0.0);
    place_x(&mut f, 0, x);
    place_x(&mut f, 1, near);
    let (_, one, _) = plot_text(&f, "X1");
    let (_, two, _) = plot_text(&f, "X2");
    assert!(!one.intersects(two), "{one:?} and {two:?}");
    let (left, _) = at_fraction(&f, 0.0, 0.0);
    place_x(&mut f, 0, left);
    let area = frame(&f);
    let (_, text, _) = plot_text(&f, "X1");
    let tab = filled_rects(&f)
        .into_iter()
        .find(|(r, fill)| *fill == DARK_CURSORS.0 && r.contains(text.center()))
        .map(|(r, _)| r)
        .expect("X1's tab");
    assert!(area.expand(0.5).contains_rect(tab), "{tab:?} in {area:?}");
}

/// Spec 027, US2 scenarios 4, 5 and 7, and FR-008: a Y cursor shows its name and level in its
/// own color, as the readout reads it, above its line or below it at the top; no translucent
/// boxes are left.
#[test]
fn a_y_cursor_shows_its_level_in_its_color() {
    let mut f = dark();
    let (_, y) = at_fraction(&f, 0.0, 0.5);
    place_y(&mut f, 0, y);
    let cursor = f.app().plot.y_cursors[0].expect("placed");
    let expected = format!(
        "Y1 {}",
        rigelspice_core::units::format_engineering(cursor.y, cursor.pane.symbol())
    );
    let (text, rect, color) = plot_text(&f, "Y1");
    assert_eq!(text, expected);
    // The left axis holds the volts; the current on the right does not change the reading.
    assert!(text.ends_with('V'), "{text}");
    assert_eq!(color, DARK_CURSORS.0);
    let line = f
        .app()
        .plot
        .transform()
        .expect("drawn")
        .position_from_point_y(cursor.y);
    assert!(
        rect.bottom() <= line && line - rect.bottom() < 6.0,
        "{rect:?} above {line}"
    );
    assert!(
        rect.left() - frame(&f).left() < 10.0,
        "{rect:?} at the left edge"
    );
    // Near the top there is no room above: the label goes below.
    let (_, top) = at_fraction(&f, 0.0, 0.995);
    place_y(&mut f, 0, top);
    let line = f
        .app()
        .plot
        .transform()
        .expect("drawn")
        .position_from_point_y(top);
    let (_, rect, _) = plot_text(&f, "Y1");
    assert!(rect.top() >= line, "{rect:?} below {line}");
    // A dark veil sits behind the label, so that it reads over traces and other labels.
    let (_, label, _) = plot_text(&f, "Y1");
    let veil = f
        .harness
        .ctx
        .global_style()
        .visuals
        .extreme_bg_color
        .gamma_multiply(0.7);
    assert!(
        filled_rects(&f)
            .iter()
            .any(|(r, fill)| *fill == veil && r.contains_rect(label)),
        "a translucent box behind the label"
    );
}

/// Spec 027, US2 scenario 6: with both Y cursors on one plot, the ΔY mark gives their signed
/// difference as the readout does, and the change on the right axis when there is one.
#[test]
fn two_y_cursors_are_dimensioned_by_delta_y() {
    let mut f = dark();
    let (_, low) = at_fraction(&f, 0.0, 0.3);
    let (_, high) = at_fraction(&f, 0.0, 0.7);
    place_y(&mut f, 0, high);
    assert!(
        !texts(&f).iter().any(|(t, ..)| t.starts_with("ΔY ")),
        "no ΔY with one Y cursor"
    );
    place_y(&mut f, 1, low);
    let [a, b] = f.app().plot.y_cursors.map(|c| c.expect("placed"));
    let expected = format!(
        "ΔY {}",
        rigelspice_core::units::format_engineering(b.y - a.y, a.pane.symbol())
    );
    let (text, rect, _) = plot_text(&f, "ΔY");
    // The plot has a right axis too: its change comes on a second line.
    let (left, right) = text.split_once('\n').expect("two lines");
    assert_eq!(left, expected);
    assert!(right.starts_with("ΔY right "), "{right:?}");
    assert!(
        frame(&f).right() - rect.right() < 30.0,
        "{rect:?} at the right edge"
    );
}

/// The visible X range of the plot.
fn x_range(f: &Fixture) -> (f64, f64) {
    let b = *f.app().plot.transform().expect("drawn").bounds();
    (b.min()[0], b.max()[0])
}

/// The text naming a cursor outside the view: the arrow and the name, in either order.
fn off_view_text(f: &Fixture, name: &str) -> Option<(String, Rect, Color32)> {
    let area = frame(f);
    texts(f).into_iter().find(|(t, r, _)| {
        t != name
            && t.contains(name)
            && t.chars().count() == name.chars().count() + 1
            && area.contains(r.center())
    })
}

fn zoom(f: &mut Fixture, lo: f64, hi: f64) {
    f.app_mut().plot.zoom_x(lo, hi);
    f.frames(4);
}

/// Spec 027, US3 scenarios 1, 3 and 4: an X cursor after the view is shown by a tab at the top
/// right, and a click on it centers the view on it with the same width.
#[test]
fn a_cursor_after_the_view_is_brought_back_by_its_tab() {
    let mut f = dark();
    let (x, _) = at_fraction(&f, 0.8, 0.0);
    place_x(&mut f, 1, x);
    let (lo, _) = at_fraction(&f, 0.1, 0.0);
    let (hi, _) = at_fraction(&f, 0.5, 0.0);
    zoom(&mut f, lo, hi);
    let (text, rect, color) = off_view_text(&f, "X2").expect("an off-view tab for X2");
    assert!(text.starts_with("X2"), "{text}: the arrow points right");
    assert_eq!(color, f.harness.ctx.global_style().visuals.extreme_bg_color);
    let area = frame(&f);
    assert!(
        area.right() - rect.right() < 10.0 && rect.top() - area.top() < 10.0,
        "{rect:?}"
    );
    let width = x_range(&f).1 - x_range(&f).0;
    f.harness.get_by_label("Bring X2 into view").click();
    f.frames(4);
    let (lo, hi) = x_range(&f);
    let pixel = width / f64::from(frame(&f).width());
    assert!(
        ((lo + hi) / 2.0 - x).abs() <= pixel,
        "centered on {x}: {lo}..{hi}"
    );
    assert!(
        (hi - lo - width).abs() <= pixel,
        "width kept: {} vs {width}",
        hi - lo
    );
    assert!(off_view_text(&f, "X2").is_none(), "back in view");
    plot_text(&f, "X2");
}

/// Spec 027, US3 scenario 2: two cursors before the view have two tabs side by side at the left.
#[test]
fn two_cursors_before_the_view_have_tabs_side_by_side() {
    let mut f = dark();
    let (one, _) = at_fraction(&f, 0.1, 0.0);
    let (two, _) = at_fraction(&f, 0.2, 0.0);
    place_x(&mut f, 0, one);
    place_x(&mut f, 1, two);
    let (lo, _) = at_fraction(&f, 0.5, 0.0);
    let (hi, _) = at_fraction(&f, 0.9, 0.0);
    zoom(&mut f, lo, hi);
    let (t1, r1, _) = off_view_text(&f, "X1").expect("X1's tab");
    let (t2, r2, _) = off_view_text(&f, "X2").expect("X2's tab");
    assert!(
        t1.ends_with("X1") && t2.ends_with("X2"),
        "{t1} {t2}: the arrows point left"
    );
    assert!(!r1.intersects(r2), "{r1:?} {r2:?}");
    let area = frame(&f);
    assert!(r1.left() - area.left() < 40.0 && r2.left() - area.left() < 60.0);
    assert!(f.harness.query_by_label("Bring X1 into view").is_some());
    assert!(f.harness.query_by_label("Bring X2 into view").is_some());
}

/// An AC result over five decades.
fn ac_decades() -> ResultSet {
    let n = 501;
    let frequencies: Vec<f64> = (0..n).map(|i| 10f64.powf(f64::from(i) / 100.0)).collect();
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
                        .map(|f| rigelspice_core::sim::Complex64::new(*f, 0.0))
                        .collect(),
                ),
            },
            vectors: vec![Vector {
                name: "v(out)".into(),
                quantity: Quantity::Voltage,
                data: VectorData::Complex(
                    frequencies
                        .iter()
                        .map(|f| rigelspice_core::sim::Complex64::new(1.0 / (1.0 + f / 1e3), 0.0))
                        .collect(),
                ),
            }],
        }],
    }
}

/// Spec 027, US3 scenario 4 on a logarithmic axis: the width is kept in decades.
#[test]
fn bringing_a_cursor_into_view_keeps_the_decades_shown() {
    let mut f = fixture();
    simulate(&mut f, ac_decades());
    f.frames(4);
    // 10 kHz, in powers of ten.
    place_x(&mut f, 0, 4.0);
    zoom(&mut f, 1.0, 2.5);
    f.harness.get_by_label("Bring X1 into view").click();
    f.frames(4);
    let (lo, hi) = x_range(&f);
    assert!(((lo + hi) / 2.0 - 4.0).abs() < 0.01, "{lo}..{hi}");
    assert!((hi - lo - 1.5).abs() < 0.01, "{lo}..{hi}");
}
