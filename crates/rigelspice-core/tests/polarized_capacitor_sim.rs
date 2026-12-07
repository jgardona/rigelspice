//! A polarized capacitor against a real ngspice: results equal a plain capacitor's. The expected
//! value of each test is analytical (an RC low-pass, v(out) = 1 / sqrt(1 + (2 pi f R C)^2)).

#![cfg(feature = "ngspice-tests")]

use std::time::{Duration, Instant};

use rigelspice_core::geometry::{GridPoint, Orientation};
use rigelspice_core::netlist::generate;
use rigelspice_core::schematic::edit::{add_label, add_text_block, place_component, set_param};
use rigelspice_core::schematic::{ComponentKind, NodeName, Schematic, TextOrigin};
use rigelspice_core::sim::ngspice::NgspiceSimulator;
use rigelspice_core::sim::{PlotData, RunRequest, RunStatus, Simulator, VectorData};
use rigelspice_core::units::Value;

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

fn low_pass(kind: ComponentKind) -> Schematic {
    let mut s = Schematic::new("rc");
    part(
        &mut s,
        ComponentKind::AcVoltageSource,
        &["in", "0"],
        &[("ac_mag", "1")],
    );
    part(
        &mut s,
        ComponentKind::Resistor,
        &["in", "out"],
        &[("r", "1k")],
    );
    part(&mut s, kind, &["out", "0"], &[("c", "1u")]);
    add_text_block(
        &mut s,
        GridPoint::new(0, 30),
        ".ac lin 5 100 1k",
        TextOrigin::User,
    );
    s
}

#[test]
fn an_rc_low_pass_gives_the_same_response_with_either_kind() {
    let plain = series(&run(&low_pass(ComponentKind::Capacitor)), "v(out)");
    let polar = series(&run(&low_pass(ComponentKind::PolarizedCapacitor)), "v(out)");
    assert_eq!(plain, polar);
    // Analytical check at the first point, 100 Hz: 1 / sqrt(1 + (2 pi 100 1k 1u)^2).
    let w = 2.0 * std::f64::consts::PI * 100.0 * 1e3 * 1e-6;
    let expected = 1.0 / (1.0 + w * w).sqrt();
    assert!(
        (polar[0] - expected).abs() < 1e-3 * expected,
        "{} vs {expected}",
        polar[0]
    );
}

/// Source: a capacitor with `ic` starts a transient from that voltage across pin 1 to pin 2.
#[test]
fn the_initial_voltage_applies_from_the_positive_pin() {
    let mut s = Schematic::new("discharge");
    part(
        &mut s,
        ComponentKind::PolarizedCapacitor,
        &["a", "0"],
        &[("c", "1u"), ("ic", "3")],
    );
    part(&mut s, ComponentKind::Resistor, &["a", "0"], &[("r", "1k")]);
    add_text_block(
        &mut s,
        GridPoint::new(0, 30),
        ".tran 10u 1m uic",
        TextOrigin::User,
    );
    let v = series(&run(&s), "v(a)");
    assert!((v[0] - 3.0).abs() < 1e-3, "{}", v[0]);
}
