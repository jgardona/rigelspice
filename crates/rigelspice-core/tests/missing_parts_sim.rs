//! The transformers, mutual inductors, JFETs and transmission lines of feature 024 against a
//! real ngspice. Every expected value is analytical; its source is stated at the test.

#![cfg(feature = "ngspice-tests")]

use std::time::{Duration, Instant};

use rigelspice_core::geometry::{GridPoint, Orientation};
use rigelspice_core::netlist::generate;
use rigelspice_core::schematic::edit::{add_label, add_text_block, place_component, set_param};
use rigelspice_core::schematic::{ComponentKind, NodeName, Schematic, TextOrigin};
use rigelspice_core::sim::ngspice::NgspiceSimulator;
use rigelspice_core::sim::{PlotData, RunRequest, RunStatus, Simulator, VectorData};
use rigelspice_core::units::Value;

/// Places `kind` and joins its terminals, in order, to `nodes`; `0` is ground.
fn part(s: &mut Schematic, kind: ComponentKind, nodes: &[&str], params: &[(&str, &str)]) {
    let x = i32::try_from(s.components.len()).unwrap() * 14;
    let id = place_component(s, kind, GridPoint::new(x, 0), Orientation::default());
    for (key, value) in params {
        assert!(set_param(s, id, key, Value::new(*value)), "{key}");
    }
    let points = s.component(id).unwrap().terminal_points();
    for (point, node) in points.into_iter().zip(nodes) {
        if *node == "0" {
            place_component(s, ComponentKind::Ground, point, Orientation::default());
        } else {
            add_label(s, point, NodeName::new(node).unwrap());
        }
    }
}

fn resistor(s: &mut Schematic, a: &str, b: &str, ohms: &str) {
    part(s, ComponentKind::Resistor, &[a, b], &[("r", ohms)]);
}

fn run(s: &Schematic) -> PlotData {
    let netlist = generate(s).unwrap();
    let mut handle = NgspiceSimulator::new()
        .start(RunRequest {
            netlist: netlist.text(),
            working_dir_hint: None,
            ngspice_path: None,
            compat_mode: Default::default(),
        })
        .expect("start");
    let start = Instant::now();
    loop {
        match handle.poll() {
            RunStatus::Succeeded(out) => {
                return out.results.as_ref().expect("results").plots[0].clone();
            }
            status if status.is_terminal() => panic!("{status:?}\n{}", netlist.text()),
            _ => assert!(start.elapsed() < Duration::from_secs(60), "too slow"),
        }
        std::thread::sleep(Duration::from_millis(10));
    }
}

fn series(plot: &PlotData, name: &str) -> Vec<f64> {
    let vector = std::iter::once(&plot.scale)
        .chain(&plot.vectors)
        .find(|v| v.name.eq_ignore_ascii_case(name))
        .unwrap_or_else(|| panic!("no {name}"));
    match &vector.data {
        VectorData::Real(d) => d.clone(),
        VectorData::Complex(d) => d.iter().map(|c| c.abs()).collect(),
    }
}

fn close(what: &str, actual: f64, expected: f64, relative: f64) {
    assert!(
        (actual - expected).abs() <= relative * expected.abs().max(1e-12),
        "{what}: {actual} != {expected}"
    );
}

fn analysis(s: &mut Schematic, text: &str) {
    add_text_block(s, GridPoint::new(0, 30), text, TextOrigin::User);
}

fn dc_source(s: &mut Schematic, node: &str, volts: &str) {
    part(
        s,
        ComponentKind::DcVoltageSource,
        &[node, "0"],
        &[("dc", volts)],
    );
}

/// Source: the definition of an ideal transformer, the secondary voltage is the primary voltage
/// divided by the turns ratio.
#[test]
fn an_ideal_transformer_divides_the_voltage_by_its_ratio() {
    let mut s = Schematic::new("transformer");
    dc_source(&mut s, "a", "10");
    part(
        &mut s,
        ComponentKind::Transformer,
        &["a", "0", "b", "0"],
        &[("ratio", "2")],
    );
    resistor(&mut s, "b", "0", "1k");
    analysis(&mut s, ".op");
    close("secondary", series(&run(&s), "v(b)")[0], 5.0, 0.01);
}

#[test]
fn the_halves_of_a_symmetric_transformer_follow_their_own_ratios() {
    let mut s = Schematic::new("symmetric");
    dc_source(&mut s, "a", "10");
    part(
        &mut s,
        ComponentKind::SymmetricTransformer,
        &["a", "0", "b", "0", "c", "0"],
        &[("ratio1", "2"), ("ratio2", "4")],
    );
    resistor(&mut s, "b", "0", "1k");
    resistor(&mut s, "c", "0", "1k");
    analysis(&mut s, ".op");
    let plot = run(&s);
    close("first half", series(&plot, "v(b)")[0], 5.0, 0.01);
    close("second half", series(&plot, "v(c)")[0], 2.5, 0.01);
}

#[test]
fn a_transformer_works_in_a_small_signal_analysis() {
    let mut s = Schematic::new("ac");
    part(
        &mut s,
        ComponentKind::AcVoltageSource,
        &["a", "0"],
        &[("dc", "0"), ("ac_mag", "10")],
    );
    part(
        &mut s,
        ComponentKind::Transformer,
        &["a", "0", "b", "0"],
        &[("ratio", "2")],
    );
    resistor(&mut s, "b", "0", "1k");
    analysis(&mut s, ".ac lin 1 1k 1k");
    close("secondary", series(&run(&s), "v(b)")[0], 5.0, 0.01);
}

/// Source: two coupled inductors with an open secondary give `k * sqrt(L2 / L1)` times the
/// primary voltage (the ideal-coupling relation of the mutual inductance).
#[test]
fn mutual_inductors_pass_the_coupling_factor() {
    for (k, expected) in [("0.5", 0.5), ("0.9", 0.9)] {
        let mut s = Schematic::new("mutual");
        part(
            &mut s,
            ComponentKind::AcVoltageSource,
            &["a", "0"],
            &[("dc", "0"), ("ac_mag", "1")],
        );
        part(
            &mut s,
            ComponentKind::MutualInductors,
            &["a", "0", "b", "0"],
            &[("l1", "10m"), ("l2", "10m"), ("k", k)],
        );
        resistor(&mut s, "b", "0", "1G");
        analysis(&mut s, ".ac lin 1 1k 1k");
        close(k, series(&run(&s), "v(b)")[0], expected, 0.01);
    }
}

#[test]
fn no_coupling_gives_no_voltage() {
    let mut s = Schematic::new("uncoupled");
    part(
        &mut s,
        ComponentKind::AcVoltageSource,
        &["a", "0"],
        &[("dc", "0"), ("ac_mag", "1")],
    );
    part(
        &mut s,
        ComponentKind::MutualInductors,
        &["a", "0", "b", "0"],
        &[("k", "0")],
    );
    resistor(&mut s, "b", "0", "1k");
    analysis(&mut s, ".ac lin 1 1k 1k");
    assert!(series(&run(&s), "v(b)")[0] < 1e-9);
}

/// Source: the Shichman-Hodges model of the ngspice manual, `id = beta * (vgs - vto)^2` in
/// saturation with `lambda = 0`.
#[test]
fn a_jfet_follows_its_square_law() {
    for (kind, sign) in [(ComponentKind::Njfet, 1.0), (ComponentKind::Pjfet, -1.0)] {
        let mut s = Schematic::new("jfet");
        // ngspice gives the threshold of both polarities a negative value.
        let vto = "-2";
        dc_source(&mut s, "d", &format!("{}", 5.0 * sign));
        part(
            &mut s,
            ComponentKind::DcVoltageSource,
            &["g", "0"],
            &[("dc", "0")],
        );
        part(
            &mut s,
            kind,
            &["d", "g", "0"],
            &[("vto", vto), ("beta", "1m")],
        );
        analysis(&mut s, &format!(".dc V2 {} {} {}", -2.0 * sign, 0.0, sign));
        let plot = run(&s);
        let current = series(&plot, "i(v1)");
        // Gate-source voltages of `.dc V2 -2 0 1` (or 2 0 -1 for the p-channel): at the threshold
        // there is no current, then 1 mA and 4 mA.
        let expected = [0.0, 1e-3, 4e-3];
        assert_eq!(current.len(), 3);
        for (actual, expected) in current.iter().zip(expected) {
            assert!(
                (actual.abs() - expected).abs() <= 0.02 * 4e-3,
                "{kind:?}: {actual} != {expected}"
            );
        }
    }
}

/// Time at which `v` rises through `level`, by interpolation.
fn crossing(time: &[f64], v: &[f64], level: f64) -> f64 {
    let at = v
        .windows(2)
        .position(|w| w[0] < level && w[1] >= level)
        .expect("a crossing");
    time[at] + (level - v[at]) * (time[at + 1] - time[at]) / (v[at + 1] - v[at])
}

/// Source: the delay of a lossless line is its length divided by the speed of light (3 m is
/// 10.007 ns). A pulse of 2 V behind 50 ohms into a matched line gives 1 V at the input.
fn line_circuit(kind: ComponentKind, load: &str) -> Schematic {
    let mut s = Schematic::new("line");
    part(
        &mut s,
        ComponentKind::PulseVoltageSource,
        &["s", "0"],
        &[
            ("v1", "0"),
            ("v2", "2"),
            ("td", "1n"),
            ("tr", "0.1n"),
            ("tf", "0.1n"),
            ("pw", "200n"),
            ("per", "400n"),
        ],
    );
    resistor(&mut s, "s", "a", "50");
    if kind == ComponentKind::TransmissionLine {
        part(&mut s, kind, &["a", "b"], &[("z", "50"), ("length", "3")]);
    } else {
        part(
            &mut s,
            kind,
            &["a", "0", "b", "0"],
            &[("z", "50"), ("length", "3")],
        );
    }
    resistor(&mut s, "b", "0", load);
    analysis(&mut s, ".tran 0.05n 45n");
    s
}

#[test]
fn a_line_delays_the_edge_by_its_length_over_the_speed_of_light() {
    for kind in [
        ComponentKind::TransmissionLine,
        ComponentKind::TransmissionLine4,
    ] {
        let plot = run(&line_circuit(kind, "50"));
        let time = series(&plot, "time");
        let at_input = crossing(&time, &series(&plot, "v(a)"), 0.5);
        let at_output = crossing(&time, &series(&plot, "v(b)"), 0.5);
        let delay = 3.0 / 299_792_458.0;
        close(&format!("{kind:?}"), at_output - at_input, delay, 0.015);
    }
}

#[test]
fn a_mismatched_load_reflects_a_third_of_the_wave() {
    let plot = run(&line_circuit(ComponentKind::TransmissionLine, "100"));
    let time = series(&plot, "time");
    let input = series(&plot, "v(a)");
    // Before the echo returns (about 21 ns) the input holds 1 V; afterwards the divider
    // 2 * 100 / (50 + 100) = 1.333 V (reflection coefficient (100 - 50) / (100 + 50) = 1 / 3).
    let at = |t: f64| input[time.iter().position(|&x| x >= t).unwrap()];
    close("before the echo", at(15e-9), 1.0, 0.02);
    close("after the echo", at(40e-9), 4.0 / 3.0, 0.02);
}
