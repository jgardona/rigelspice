//! US3 and US5: automatic measurements in the plot pane.

mod common;

use std::f64::consts::{FRAC_1_SQRT_2, TAU};

use common::{
    Fixture, choose_ac_view, drawn_texts, fixture, fixture_with_tall_pane, simulate, toggle_signal,
};
use eframe::egui::{self, OutputCommand, pos2};
use egui_kittest::kittest::Queryable;
use rigelspice_core::sim::{
    AnalysisKind, Complex64, PlotData, Quantity, ResultSet, Vector, VectorData,
};
use rigelspice_core::units::format_engineering;

fn vector(name: &str, quantity: Quantity, data: Vec<f64>) -> Vector {
    Vector {
        name: name.into(),
        quantity,
        data: VectorData::Real(data),
    }
}

/// Ten milliseconds of a 1 kHz sine of 1 V on each named node.
fn sines(names: &[&str]) -> ResultSet {
    let t: Vec<f64> = (0..=2000).map(|i| f64::from(i) * 5e-6).collect();
    let v: Vec<f64> = t.iter().map(|t| (TAU * 1000.0 * t).sin()).collect();
    ResultSet {
        plots: vec![PlotData {
            name: "Transient Analysis".into(),
            analysis: AnalysisKind::Transient,
            scale: vector("time", Quantity::Time, t),
            vectors: names
                .iter()
                .map(|n| vector(n, Quantity::Voltage, v.clone()))
                .collect(),
        }],
    }
}

/// Switches on the measurements of `signal` with the two actions of SC-005.
fn measure(f: &mut Fixture, signal: &str) {
    f.harness.get_by_label("Measure").click();
    f.frames(2);
    f.harness.get_by_label(&format!("Measure {signal}")).click();
    f.frames(2);
    // Close the menu.
    f.harness.key_press(egui::Key::Escape);
    f.frames(3);
}

/// The value shown beside the measurement `label`.
fn shown(f: &Fixture, label: &str) -> Option<String> {
    let texts = drawn_texts(f);
    let at = texts.iter().find(|(t, _)| t == label)?.1;
    texts
        .iter()
        .filter(|(_, p)| (p.y - at.y).abs() < 3.0 && p.x > at.x)
        .min_by(|a, b| a.1.x.total_cmp(&b.1.x))
        .map(|(t, _)| t.clone())
}

fn has_text(f: &Fixture, text: &str) -> bool {
    drawn_texts(f).iter().any(|(t, _)| t == text)
}

#[test]
fn frequency_and_rms_are_read_in_two_actions() {
    let mut f = fixture();
    simulate(&mut f, sines(&["v(out)"]));
    assert!(!has_text(&f, "Measurements"));
    measure(&mut f, "v(out)");
    assert!(has_text(&f, "Measurements"));
    assert!(has_text(&f, "v(out), visible range"));
    assert_eq!(shown(&f, "Frequency").as_deref(), Some("1 kHz"));
    // Straight lines between 200 samples a period lie just inside the sine: the mean square
    // is (2 + cos 1.8°) / 6, so the RMS is 707.0 mV rather than 707.1 mV.
    assert_eq!(shown(&f, "RMS").as_deref(), Some("707 mV"));
    assert_eq!(shown(&f, "Peak-to-peak").as_deref(), Some("2 V"));
    // Not among the defaults.
    assert_eq!(shown(&f, "Rise time"), None);
}

#[test]
fn measurements_follow_the_window_between_the_x_cursors() {
    let mut f = fixture_with_tall_pane();
    simulate(&mut f, sines(&["v(out)"]));
    measure(&mut f, "v(out)");
    // The first positive half wave.
    f.app_mut().plot.place_x(0, 0.0);
    f.app_mut().plot.place_x(1, 0.5e-3);
    f.frames(3);
    assert!(has_text(&f, "v(out), between X1 and X2"));
    assert_eq!(shown(&f, "Minimum").as_deref(), Some("0 V"));
    assert_eq!(shown(&f, "Maximum").as_deref(), Some("1 V"));
    assert_eq!(
        shown(&f, "Frequency").as_deref(),
        Some("not available: no full period")
    );
    // Drag X2 to the right: the values change with it.
    let transform = f.app().plot.transform().expect("plot drawn");
    let y = transform.frame().center().y;
    let from = pos2(transform.position_from_point_x(0.5e-3), y);
    let to = pos2(transform.position_from_point_x(3.75e-3), y);
    f.drag(from, to, egui::Modifiers::NONE);
    f.frames(3);
    assert_eq!(shown(&f, "Minimum").as_deref(), Some("-1 V"));
    assert_eq!(shown(&f, "Frequency").as_deref(), Some("1 kHz"));
}

#[test]
fn kinds_are_chosen_in_the_measure_menu() {
    let mut f = fixture();
    simulate(&mut f, sines(&["v(out)"]));
    measure(&mut f, "v(out)");
    f.harness.get_by_label("Measure").click();
    f.frames(2);
    f.harness
        .get_by_label_contains("Choose measurements")
        .click();
    f.frames(3);
    f.harness.get_by_label("Rise time").click();
    f.frames(3);
    let kinds = &f.app().plot.measured[0].kinds;
    assert!(kinds.iter().any(|k| k.label() == "Rise time"), "{kinds:?}");
}

#[test]
fn copy_puts_every_row_on_the_clipboard() {
    let mut f = fixture();
    simulate(&mut f, sines(&["v(out)"]));
    measure(&mut f, "v(out)");
    f.harness.get_by_label("Copy").click();
    let mut copied = None;
    for _ in 0..4 {
        f.harness.step();
        for command in &f.harness.output().platform_output.commands {
            if let OutputCommand::CopyText(text) = command {
                copied = Some(text.clone());
            }
        }
    }
    let copied = copied.expect("copied");
    assert!(copied.starts_with("v(out), visible range\n"), "{copied}");
    assert!(copied.contains("Frequency\t1 kHz"), "{copied}");
    assert!(copied.contains("RMS\t707 mV"), "{copied}");
    assert_eq!(copied.lines().count(), 7, "heading and six rows: {copied}");
}

#[test]
fn an_operating_point_offers_no_measurements() {
    let mut f = fixture();
    simulate(&mut f, sines(&["v(out)"]));
    assert!(f.harness.query_by_label("Measure").is_some());
    let op = ResultSet {
        plots: vec![PlotData {
            name: "Operating Point".into(),
            analysis: AnalysisKind::Op,
            scale: vector("v(out)", Quantity::Voltage, vec![1.0]),
            vectors: vec![],
        }],
    };
    simulate(&mut f, op);
    assert!(f.harness.query_by_label("Measure").is_none());
    assert!(!has_text(&f, "Measurements"));
}

#[test]
fn a_signal_that_vanishes_leaves_the_measurements() {
    let mut f = fixture();
    simulate(&mut f, sines(&["v(out)", "v(gone)"]));
    toggle_signal(&mut f, "v(gone)");
    measure(&mut f, "v(out)");
    measure(&mut f, "v(gone)");
    assert_eq!(f.app().plot.measured.len(), 2);
    simulate(&mut f, sines(&["v(out)"]));
    let signals: Vec<&str> = f
        .app()
        .plot
        .measured
        .iter()
        .map(|m| m.signal.as_str())
        .collect();
    assert_eq!(signals, ["v(out)"]);
    assert!(has_text(&f, "v(out), visible range"));
}

/// Chooses `signal` as side `side` ("A" or "B") of the comparison.
fn compare(f: &mut Fixture, side: &str, signal: &str) {
    f.harness.get_by_label("Measure").click();
    f.frames(2);
    f.harness.get_by_label_contains("Compare").click();
    f.frames(3);
    f.harness
        .get_by_label_contains(&format!("Compare {side}"))
        .click();
    f.frames(3);
    f.harness.get_by_label(&format!("{side}: {signal}")).click();
    f.frames(3);
    f.harness.key_press(egui::Key::Escape);
    f.frames(3);
}

/// Opens the choice of measurements for the only measured signal.
fn open_choices(f: &mut Fixture) {
    f.harness.get_by_label("Measure").click();
    f.frames(2);
    f.harness
        .get_by_label_contains("Choose measurements")
        .click();
    f.frames(3);
}

#[test]
fn step_measurements_are_offered_for_transient_signals() {
    let mut f = fixture();
    simulate(&mut f, sines(&["v(out)"]));
    measure(&mut f, "v(out)");
    open_choices(&mut f);
    for label in ["Overshoot", "Settling time"] {
        assert!(f.harness.query_by_label(label).is_some(), "{label}");
    }
    for label in ["Delay", "Phase", "Peak gain", "Upper cutoff"] {
        assert!(f.harness.query_by_label(label).is_none(), "{label}");
    }
    f.harness.get_by_label("Overshoot").click();
    f.frames(3);
    // The sine ends where it started.
    assert_eq!(
        shown(&f, "Overshoot").as_deref(),
        Some("not available: no step")
    );
}

/// A 1 kHz sine on `v(a)` and the same a quarter period later on `v(b)`.
fn shifted() -> ResultSet {
    let t: Vec<f64> = (0..=2000).map(|i| f64::from(i) * 5e-6).collect();
    let sine = |shift: f64| {
        t.iter()
            .map(|t| (TAU * (1000.0 * t - shift)).sin())
            .collect()
    };
    ResultSet {
        plots: vec![PlotData {
            name: "Transient Analysis".into(),
            analysis: AnalysisKind::Transient,
            scale: vector("time", Quantity::Time, t.clone()),
            vectors: vec![
                vector("v(a)", Quantity::Voltage, sine(0.0)),
                vector("v(b)", Quantity::Voltage, sine(0.25)),
            ],
        }],
    }
}

#[test]
fn comparing_two_signals_shows_delay_and_phase() {
    let mut f = fixture();
    simulate(&mut f, shifted());
    toggle_signal(&mut f, "v(b)");
    f.frames(3);
    compare(&mut f, "A", "v(a)");
    assert_eq!(shown(&f, "Delay"), None, "one signal is not a comparison");
    compare(&mut f, "B", "v(b)");
    assert!(has_text(&f, "v(a) → v(b), visible range"));
    assert_eq!(shown(&f, "Delay").as_deref(), Some("250 µs"));
    assert_eq!(shown(&f, "Phase").as_deref(), Some("-90 °"));
    // The comparison goes when one of its signals does.
    simulate(&mut f, sines(&["v(a)"]));
    assert_eq!(f.app().plot.compare, [None, None]);
    assert_eq!(shown(&f, "Delay"), None);
}

/// The AC response of an RC low-pass with its cutoff near 1.59 kHz.
fn low_pass() -> ResultSet {
    let f: Vec<f64> = (0..=500)
        .map(|i| 10f64.powf(1.0 + f64::from(i) / 100.0))
        .collect();
    let cutoff = 1.0 / (TAU * 1e-4);
    let gain = f
        .iter()
        .map(|f| {
            let r = f / cutoff;
            Complex64::new(1.0 / (1.0 + r * r), -r / (1.0 + r * r))
        })
        .collect();
    ResultSet {
        plots: vec![PlotData {
            name: "AC Analysis".into(),
            analysis: AnalysisKind::Ac,
            scale: Vector {
                name: "frequency".into(),
                quantity: Quantity::Frequency,
                data: VectorData::Complex(f.iter().map(|&f| Complex64::new(f, 0.0)).collect()),
            },
            vectors: vec![Vector {
                name: "v(out)".into(),
                quantity: Quantity::Voltage,
                data: VectorData::Complex(gain),
            }],
        }],
    }
}

const RESPONSE: [&str; 5] = [
    "Peak gain",
    "Peak frequency",
    "Lower cutoff",
    "Upper cutoff",
    "Bandwidth",
];

#[test]
fn a_gain_in_decibels_offers_the_frequency_response() {
    let mut f = fixture();
    simulate(&mut f, low_pass());
    measure(&mut f, "v(out) dB");
    for label in RESPONSE {
        open_choices(&mut f);
        f.harness.get_by_label(label).click();
        f.frames(3);
        f.harness.key_press(egui::Key::Escape);
        f.frames(3);
    }
    assert_eq!(shown(&f, "Peak frequency").as_deref(), Some("10 Hz"));
    let upper = shown(&f, "Upper cutoff").expect("row");
    assert!(
        upper.starts_with("1.59") && upper.ends_with("kHz"),
        "{upper}"
    );
    for label in ["Lower cutoff", "Bandwidth"] {
        let value = shown(&f, label).expect("row");
        assert!(value.starts_with("not available:"), "{label}: {value}");
    }
    // Nothing to compare in a frequency response.
    f.harness.get_by_label("Measure").click();
    f.frames(2);
    assert!(f.harness.query_by_label_contains("Compare").is_none());
}

#[test]
fn a_phase_in_degrees_offers_no_frequency_response() {
    let mut f = fixture();
    simulate(&mut f, low_pass());
    choose_ac_view(&mut f, "Phase");
    measure(&mut f, "v(out) phase");
    open_choices(&mut f);
    // The menu's check box, beside the row of that name.
    assert!(f.harness.query_all_by_label("Minimum").count() >= 2);
    for label in RESPONSE {
        assert!(f.harness.query_by_label(label).is_none(), "{label}");
    }
}

// --- Spec 012: linear AC views ---------------------------------------------------------------

/// The number in an engineering text such as `999.9 mV`, in the unit itself.
fn volts(text: &str) -> f64 {
    let (number, unit) = text.split_once(' ').expect("a number and a unit");
    let scale = match unit {
        "V" => 1.0,
        "mV" => 1e-3,
        other => panic!("not volts: {other}"),
    };
    number.parse::<f64>().expect("a number") * scale
}

#[test]
fn the_linear_view_reads_magnitudes_at_the_cursor() {
    let mut f = fixture_with_tall_pane();
    simulate(&mut f, low_pass());
    choose_ac_view(&mut f, "Linear");
    // Analytical first-order response: |H| = 1/√2 at the cutoff 1 / (2π · 100 µs), and
    // 1/√(1 + (10 Hz / fc)²) at 10 Hz. Tolerance 0.1 % (SC-002).
    let cutoff: f64 = 1.0 / (TAU * 1e-4);
    f.app_mut().plot.place_x(0, cutoff.log10());
    f.frames(4);
    let at_cutoff = shown(&f, "  v(out) mag @X1").expect("readout");
    assert_eq!(at_cutoff, format_engineering(FRAC_1_SQRT_2, "V"));
    f.app_mut().plot.place_x(0, 1.0);
    f.frames(4);
    let low = volts(&shown(&f, "  v(out) mag @X1").expect("readout"));
    let expected = 1.0 / (1.0 + (10.0 / cutoff).powi(2)).sqrt();
    assert!((low - expected).abs() <= 1e-3 * expected, "{low}");
}

#[test]
fn a_gain_of_20_db_reads_ten_in_the_linear_view() {
    let mut results = low_pass();
    results.plots[0].scale.data =
        VectorData::Complex(vec![Complex64::new(10.0, 0.0), Complex64::new(100.0, 0.0)]);
    results.plots[0].vectors[0].data =
        VectorData::Complex(vec![Complex64::new(1.0, 0.0), Complex64::new(0.0, 10.0)]);
    let mut f = fixture_with_tall_pane();
    simulate(&mut f, results);
    f.app_mut().plot.place_x(0, 2.0);
    f.frames(4);
    assert_eq!(shown(&f, "  v(out) dB @X1").as_deref(), Some("20 dB"));
    choose_ac_view(&mut f, "Linear");
    f.frames(4);
    assert_eq!(shown(&f, "  v(out) mag @X1").as_deref(), Some("10 V"));
}

#[test]
fn a_ratio_is_drawn_and_measured_without_a_unit() {
    let mut results = low_pass();
    let VectorData::Complex(out) = &results.plots[0].vectors[0].data else {
        panic!("complex");
    };
    let input = Vector {
        name: "v(in)".into(),
        quantity: Quantity::Voltage,
        data: VectorData::Complex(vec![Complex64::new(2.0, 0.0); out.len()]),
    };
    results.plots[0].vectors.push(input);
    let mut f = fixture_with_tall_pane();
    simulate(&mut f, results.clone());
    f.app_mut()
        .plot
        .save_math(None, "gain", "v(out)/v(in)", &results.plots[0])
        .expect("a good expression");
    f.app_mut().plot.selected = ["gain"].into_iter().collect();
    choose_ac_view(&mut f, "Linear");
    assert!(has_text(&f, "gain mag"), "{:?}", drawn_texts(&f));
    measure(&mut f, "gain mag");
    // The largest gain is at 10 Hz: just under 1 V / 2 V.
    let maximum = shown(&f, "Maximum").expect("row");
    assert!(
        maximum.starts_with("500") && maximum.ends_with('m'),
        "{maximum}"
    );
}

#[test]
fn a_linear_trace_offers_extremes_only_and_stays_measured() {
    let mut f = fixture_with_tall_pane();
    simulate(&mut f, low_pass());
    choose_ac_view(&mut f, "Linear");
    measure(&mut f, "v(out) mag");
    for (label, unit) in [("Minimum", "V"), ("Maximum", "V"), ("Peak-to-peak", "V")] {
        let value = shown(&f, label).expect("row");
        assert!(value.ends_with(unit), "{label}: {value}");
    }
    open_choices(&mut f);
    for label in RESPONSE {
        assert!(f.harness.query_by_label(label).is_none(), "{label}");
    }
    f.harness.key_press(egui::Key::Escape);
    f.frames(3);
    simulate(&mut f, low_pass());
    assert!(f.app().plot.is_measured("v(out) mag"));
    assert!(has_text(&f, "Peak-to-peak"));
}

/// The visible X range in plot coordinates.
fn visible_x(f: &Fixture) -> (f64, f64) {
    let bounds = *f.app().plot.transform().expect("plot drawn").bounds();
    (bounds.min()[0], bounds.max()[0])
}

#[test]
fn showing_the_readout_beside_the_plot_keeps_the_whole_result_in_view() {
    // Regression: when the readout area appeared and the plot moved and narrowed, the view
    // collapsed to the first samples and crept back over many frames.
    for results in [low_pass(), sines(&["v(out)"])] {
        let scale = &results.plots[0].scale.data.real_parts();
        let log = results.plots[0].analysis == AnalysisKind::Ac;
        let end = if log {
            scale[scale.len() - 1].log10()
        } else {
            scale[scale.len() - 1]
        };
        let name = if log { "v(out) dB" } else { "v(out)" };
        let mut f = fixture();
        simulate(&mut f, results);
        let before = visible_x(&f);
        assert!(before.1 >= end, "{before:?}");
        measure(&mut f, name);
        let after = visible_x(&f);
        assert!(after.1 >= end, "{name}: view {after:?}, data to {end}");
        // And it does not move while the readout changes.
        f.app_mut().plot.place_x(0, end / 2.0);
        f.frames(1);
        assert!(visible_x(&f).1 >= end);
        f.app_mut()
            .plot
            .set_measured(name, false, &AnalysisKind::Transient);
        f.app_mut().plot.x_cursors = [None, None];
        f.frames(1);
        assert!(visible_x(&f).1 >= end, "{:?}", visible_x(&f));
    }
}

#[test]
fn the_zoom_is_kept_when_the_readout_appears_and_goes() {
    // Regression: the plot lost its state when the readout area moved it.
    let mut f = fixture();
    simulate(&mut f, sines(&["v(out)"]));
    f.app_mut().plot.zoom_x(2e-3, 3e-3);
    f.frames(3);
    let close = |view: (f64, f64)| (view.0 - 2e-3).abs() < 1e-9 && (view.1 - 3e-3).abs() < 1e-9;
    assert!(close(visible_x(&f)), "{:?}", visible_x(&f));
    f.app_mut().plot.place_x(0, 2.5e-3);
    f.frames(3);
    assert!(close(visible_x(&f)), "with a readout: {:?}", visible_x(&f));
    f.harness.get_by_label("Clear cursors").click();
    f.frames(3);
    assert!(close(visible_x(&f)), "without again: {:?}", visible_x(&f));
}
