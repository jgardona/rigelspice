//! The plot pane keeps its view while cursors are used (spec 026, US4), draws the grid of a
//! logarithmic axis (US1), and lets signals choose their axis and plot (US2, US3).

mod common;

use common::{
    Fixture, drawn_texts, fixture, open_signals, signals_button, simulate, toggle_signal, transient,
};
use eframe::egui::accesskit::Role;
use eframe::egui::{Key, Modifiers, Pos2, pos2};
use egui_kittest::kittest::{NodeT, Queryable};
use rigelspice::ui::plot_pane::{PlotSlot, Side};
use rigelspice_core::sim::{
    AnalysisKind, Complex64, PlotData, Quantity, ResultSet, Vector, VectorData,
};

/// A transient result of one voltage, displayed.
fn plotted() -> Fixture {
    let mut f = fixture();
    simulate(&mut f, transient(&[("v(a)", Quantity::Voltage)]));
    f.app_mut().plot.selected = ["v(a)"].into_iter().collect();
    f.frames(6);
    f
}

/// The visible X and Y ranges of the plot.
fn ranges(f: &Fixture) -> ([f64; 2], [f64; 2]) {
    let bounds = *f.app().plot.transform().expect("plot drawn").bounds();
    (
        [bounds.min()[0], bounds.max()[0]],
        [bounds.min()[1], bounds.max()[1]],
    )
}

fn assert_same(before: ([f64; 2], [f64; 2]), after: ([f64; 2], [f64; 2]), what: &str) {
    for (a, b) in before
        .0
        .iter()
        .chain(&before.1)
        .zip(after.0.iter().chain(&after.1))
    {
        assert!(
            (a - b).abs() <= 1e-9 * a.abs().max(b.abs()).max(1e-12),
            "{what}: {before:?} became {after:?}"
        );
    }
}

fn over_plot(f: &Fixture) -> Pos2 {
    f.app()
        .plot
        .transform()
        .expect("plot drawn")
        .frame()
        .center()
}

#[test]
fn placing_cursors_far_outside_the_data_does_not_change_the_view() {
    // Regression: the cursor lines were plot items, which took part in the automatic bounds, so an
    // X cursor changed the X range and a Y cursor the Y range.
    let mut f = plotted();
    let before = ranges(&f);
    let view = &mut f.app_mut().plot;
    view.place_x(0, 1.0);
    view.place_x(1, -1.0);
    view.place_y(0, 100.0);
    view.place_y(1, -100.0);
    f.frames(6);
    assert_same(before, ranges(&f), "cursors outside the data");
}

#[test]
fn cursor_keys_do_not_change_the_view() {
    let mut f = plotted();
    let before = ranges(&f);
    let at = over_plot(&f);
    f.harness.event(eframe::egui::Event::PointerMoved(at));
    f.frames(2);
    f.key(Key::Num1, Modifiers::NONE);
    f.key(Key::Num2, Modifiers::SHIFT);
    f.frames(4);
    let view = &f.app().plot;
    assert!(
        view.x_cursors[0].is_some() && view.y_cursors[1].is_some(),
        "cursors placed"
    );
    assert_same(before, ranges(&f), "cursor keys");
}

#[test]
fn a_deliberate_zoom_is_kept_while_cursors_are_used() {
    let mut f = plotted();
    f.app_mut().plot.zoom_x(0.0, 1e-3);
    f.frames(6);
    let zoomed = ranges(&f);
    let view = &mut f.app_mut().plot;
    view.place_x(0, 5e-3);
    view.place_y(0, 50.0);
    f.frames(6);
    assert_same(zoomed, ranges(&f), "zoom with cursors");
}

#[test]
fn a_cursor_dragged_past_the_plot_rests_at_its_edge() {
    let mut f = plotted();
    f.app_mut().plot.place_x(0, 1e-3);
    f.frames(4);
    let before = ranges(&f);
    let transform = f.app().plot.transform().expect("plot drawn");
    let frame = *transform.frame();
    let from = pos2(transform.position_from_point_x(1e-3), frame.center().y);
    f.drag(from, pos2(frame.right() + 20.0, from.y), Modifiers::NONE);
    f.frames(4);
    let x = f.app().plot.x_cursors[0].as_ref().expect("placed").x;
    assert!(
        (x - before.0[1]).abs() <= 1e-9 * before.0[1].abs(),
        "at the edge: {x}"
    );
    assert_same(before, ranges(&f), "drag past the plot");
}

/// An AC result of one low-pass response from 1 Hz to 1 MHz.
fn ac_result() -> ResultSet {
    let frequencies: Vec<f64> = (0..=60).map(|i| 10f64.powf(f64::from(i) / 10.0)).collect();
    let vector = |name: &str, quantity, data| Vector {
        name: name.into(),
        quantity,
        data: VectorData::Complex(data),
    };
    let response = frequencies
        .iter()
        .map(|f| {
            let r = f / 1e3;
            Complex64::new(1.0 / (1.0 + r * r), -r / (1.0 + r * r))
        })
        .collect();
    ResultSet {
        plots: vec![PlotData {
            name: "AC Analysis".into(),
            analysis: AnalysisKind::Ac,
            scale: vector(
                "frequency",
                Quantity::Frequency,
                frequencies
                    .iter()
                    .map(|&f| Complex64::new(f, 0.0))
                    .collect(),
            ),
            vectors: vec![vector("v(out)", Quantity::Voltage, response)],
        }],
    }
}

#[test]
fn a_logarithmic_axis_is_labelled_at_the_decades() {
    // Spec 026, US1: the grid has lines at 1 to 9 times each power of ten and labels at the
    // powers; the rendering must not fail and must name the decades.
    let mut f = fixture();
    simulate(&mut f, ac_result());
    f.app_mut().plot.selected = ["v(out)"].into_iter().collect();
    f.frames(6);
    let texts: Vec<String> = drawn_texts(&f).into_iter().map(|(t, _)| t).collect();
    for label in ["10 Hz", "100 Hz", "1 kHz", "10 kHz", "100 kHz"] {
        assert!(
            texts.iter().any(|t| t == label),
            "no label {label} in {texts:?}"
        );
    }
}

/// A transient result of the signals `names`, all displayed.
fn with_signals(names: &[(&str, Quantity)]) -> Fixture {
    let mut f = fixture();
    simulate(&mut f, transient(names));
    f.app_mut().plot.selected = names.iter().map(|(n, _)| *n).collect();
    f.frames(6);
    f
}

fn click_axis(f: &mut Fixture, side: &str, signal: &str) {
    signals_button(f)
        .get_by_role_and_label(Role::Button, &format!("{side} axis for {signal}"))
        .click();
    f.frames(4);
}

#[test]
fn the_axis_toggle_moves_a_signal_to_the_right_axis_and_back() {
    let mut f = with_signals(&[("v(a)", Quantity::Voltage), ("v(b)", Quantity::Voltage)]);
    assert!(
        f.app().plot.right_axis_value(0.0).is_none(),
        "one axis to start with"
    );
    open_signals(&mut f);
    click_axis(&mut f, "Right", "v(b)");
    assert_eq!(f.app().plot.placement("v(b)").side, Some(Side::Right));
    assert!(
        f.app().plot.right_axis_value(0.0).is_some(),
        "a right axis appears"
    );
    click_axis(&mut f, "Left", "v(b)");
    assert!(
        f.app().plot.right_axis_value(0.0).is_none(),
        "and goes with its last signal"
    );
}

#[test]
fn a_side_that_holds_another_unit_cannot_be_chosen() {
    let mut f = with_signals(&[
        ("v(a)", Quantity::Voltage),
        ("v(b)", Quantity::Voltage),
        ("i(c)", Quantity::Current),
    ]);
    open_signals(&mut f);
    let right = signals_button(&f).get_by_role_and_label(Role::Button, "Right axis for v(b)");
    assert!(
        right.accesskit_node().is_disabled(),
        "amperes are on the right"
    );
    let left = signals_button(&f).get_by_role_and_label(Role::Button, "Left axis for v(b)");
    assert!(!left.accesskit_node().is_disabled());
}

#[test]
fn the_choice_is_kept_when_a_signal_is_hidden_and_shown() {
    let mut f = with_signals(&[("v(a)", Quantity::Voltage), ("v(b)", Quantity::Voltage)]);
    open_signals(&mut f);
    click_axis(&mut f, "Right", "v(b)");
    f.key(Key::Escape, Modifiers::NONE);
    toggle_signal(&mut f, "v(b)");
    toggle_signal(&mut f, "v(b)");
    assert_eq!(f.app().plot.placement("v(b)").side, Some(Side::Right));
}

#[test]
fn a_signal_can_be_stacked_in_a_plot_of_its_own_and_brought_back() {
    let mut f = with_signals(&[("v(a)", Quantity::Voltage), ("i(c)", Quantity::Current)]);
    assert_eq!(f.app().plot.panes().len(), 1);
    open_signals(&mut f);
    // The button of the action row adds an empty plot; the plot selector of the row fills it.
    signals_button(&f)
        .get_by_role_and_label(Role::Button, "New plot")
        .click();
    f.frames(4);
    assert_eq!(f.app().plot.panes().len(), 2, "the empty plot is drawn");
    signals_button(&f)
        .get_by_role_and_label(Role::Button, "Plot of i(c)")
        .click();
    f.frames(3);
    f.harness.get_by_label("Plot 2").click();
    f.frames(4);
    let slot = PlotSlot::stacked(2).expect("a stacked plot");
    assert_eq!(f.app().plot.placement("i(c)").slot, slot);
    assert_eq!(
        f.app().plot.panes().len(),
        2,
        "the main plot and the new one"
    );
    assert_eq!(f.app().plot.panes()[1].slot, slot);
    // And back.
    assert!(f.app_mut().plot.send_to_plot("i(c)", PlotSlot::MAIN));
    f.frames(4);
    assert_eq!(f.app().plot.panes().len(), 1, "the plot has gone");
}

#[test]
fn the_plot_menu_of_a_signal_has_no_new_plot_entry() {
    let mut f = with_signals(&[("v(a)", Quantity::Voltage), ("i(c)", Quantity::Current)]);
    open_signals(&mut f);
    signals_button(&f)
        .get_by_role_and_label(Role::Button, "New plot")
        .click();
    f.frames(4);
    signals_button(&f)
        .get_by_role_and_label(Role::Button, "Plot of i(c)")
        .click();
    f.frames(3);
    assert_eq!(
        f.harness.query_all_by_label("New plot").count(),
        1,
        "only the button of the action row"
    );
    f.harness.get_by_label("Main");
    f.harness.get_by_label("Plot 2");
}

#[test]
fn a_plot_goes_with_its_last_signal_and_returns_with_it() {
    let mut f = with_signals(&[("v(a)", Quantity::Voltage), ("i(c)", Quantity::Current)]);
    let slot = f.app().plot.free_slot().expect("room");
    assert!(f.app_mut().plot.send_to_plot("i(c)", slot));
    f.frames(4);
    assert_eq!(f.app().plot.panes().len(), 2);
    toggle_signal(&mut f, "i(c)");
    assert_eq!(f.app().plot.panes().len(), 1, "no signal to show, no plot");
    toggle_signal(&mut f, "i(c)");
    assert_eq!(f.app().plot.panes().len(), 2, "back with its signal");
    assert_eq!(f.app().plot.panes()[1].slot, slot);
}

#[test]
fn a_y_cursor_stays_in_the_plot_where_it_was_placed() {
    let mut f = with_signals(&[("v(a)", Quantity::Voltage), ("i(c)", Quantity::Current)]);
    let slot = f.app().plot.free_slot().expect("room");
    assert!(f.app_mut().plot.send_to_plot("i(c)", slot));
    f.frames(4);
    let key = rigelspice::ui::plot_pane::PlotKey {
        slot,
        unit: rigelspice_core::signal::unit::Unit::Ampere,
    };
    f.app_mut().plot.place_y_in(0, 0.5, key);
    f.frames(4);
    let cursor = f.app().plot.y_cursors[0].expect("placed");
    assert_eq!((cursor.slot, cursor.pane), (slot, key.unit));
    // Its plot goes away, and so does the cursor.
    assert!(f.app_mut().plot.send_to_plot("i(c)", PlotSlot::MAIN));
    f.frames(4);
    assert!(f.app().plot.y_cursors[0].is_none());
}

#[test]
fn the_choices_survive_a_new_run() {
    let mut f = with_signals(&[("v(a)", Quantity::Voltage), ("v(b)", Quantity::Voltage)]);
    assert!(f.app_mut().plot.set_side("v(b)", Side::Right));
    simulate(
        &mut f,
        transient(&[("v(a)", Quantity::Voltage), ("v(b)", Quantity::Voltage)]),
    );
    assert_eq!(f.app().plot.placement("v(b)").side, Some(Side::Right));
}

#[test]
fn zooming_far_out_thins_the_grid_and_its_labels() {
    // Regression: with hundreds of decades in view every power of ten and every line between was
    // drawn and labelled, and the labels ran together into a bar.
    let mut f = fixture();
    simulate(&mut f, ac_result());
    f.app_mut().plot.selected = ["v(out)"].into_iter().collect();
    f.frames(6);
    for (lo, hi) in [(-150.0, 150.0), (-5.0, 40.0), (-1e6, 1e6)] {
        f.app_mut().plot.zoom_x(lo, hi);
        f.frames(6);
        let labels = drawn_texts(&f)
            .into_iter()
            .filter(|(t, _)| t.ends_with("Hz"))
            .count();
        assert!(labels <= 30, "{labels} labels over {lo}..{hi}");
        // The range stays within the powers of ten that exist, so no label reads 0 or infinity.
        let shown = ranges(&f).0;
        assert!(
            shown[0] >= -300.5 && shown[1] <= 300.5,
            "{shown:?} over {lo}..{hi}"
        );
        let texts: Vec<String> = drawn_texts(&f).into_iter().map(|(t, _)| t).collect();
        for bad in ["inf Hz", "0 Hz", "0 aHz"] {
            assert!(
                !texts.iter().any(|t| t == bad),
                "label {bad} over {lo}..{hi}"
            );
        }
        // None of them on top of another.
        let mut at: Vec<f32> = drawn_texts(&f)
            .into_iter()
            .filter(|(t, _)| t.ends_with("Hz"))
            .map(|(_, p)| p.x)
            .collect();
        at.sort_by(f32::total_cmp);
        assert!(
            at.windows(2).all(|w| w[1] - w[0] > 20.0),
            "{at:?} over {lo}..{hi}"
        );
    }
}

/// The rect of the control of `signal` that has the accessibility `label`, in the open list.
fn control_rect(f: &Fixture, label: &str) -> eframe::egui::Rect {
    signals_button(f)
        .get_by_role_and_label(Role::Button, label)
        .rect()
}

#[test]
fn the_controls_of_the_rows_line_up_in_columns() {
    let mut f = with_signals(&[
        ("v(a)", Quantity::Voltage),
        ("v(bb)", Quantity::Voltage),
        ("i(c)", Quantity::Current),
    ]);
    // A plot with a longer name than "Main", so that the rows differ in what they show.
    open_signals(&mut f);
    signals_button(&f)
        .get_by_role_and_label(Role::Button, "New plot")
        .click();
    f.frames(4);
    assert!(
        f.app_mut()
            .plot
            .send_to_plot("i(c)", PlotSlot::stacked(2).unwrap())
    );
    f.frames(4);
    let rows: Vec<_> = ["v(a)", "v(bb)", "i(c)"]
        .iter()
        .map(|n| {
            [
                control_rect(&f, &format!("Plot of {n}")),
                control_rect(&f, &format!("Left axis for {n}")),
                control_rect(&f, &format!("Right axis for {n}")),
                control_rect(&f, &format!("Only {n}")),
            ]
        })
        .collect();
    for column in 0..4 {
        let first = rows[0][column];
        for row in &rows[1..] {
            assert!(
                (row[column].min.x - first.min.x).abs() < 0.5
                    && (row[column].width() - first.width()).abs() < 0.5,
                "column {column}: {first:?} against {:?}",
                row[column]
            );
        }
    }
}
