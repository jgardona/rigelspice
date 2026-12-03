//! The readings of the meters against a real ngspice (spec 018). Expected values are analytical.

#![cfg(feature = "ngspice-tests")]

use std::time::{Duration, Instant};

use rigelspice_core::geometry::{GridPoint, Orientation};
use rigelspice_core::netlist::{Netlist, generate};
use rigelspice_core::schematic::edit::{add_label, add_text_block, place_component, set_param};
use rigelspice_core::schematic::{ComponentKind, NodeName, Schematic, TextOrigin};
use rigelspice_core::sim::ngspice::NgspiceSimulator;
use rigelspice_core::sim::{ResultSet, RunRequest, RunStatus, Simulator, VectorData};
use rigelspice_core::units::Value;

/// Places `kind` and joins its terminals, in order, to `nodes`; `0` is ground.
fn part(s: &mut Schematic, kind: ComponentKind, nodes: [&str; 2], value: Option<(&str, &str)>) {
    let x = i32::try_from(s.components.len()).unwrap() * 12;
    let id = place_component(s, kind, GridPoint::new(x, 0), Orientation::default());
    if let Some((key, value)) = value {
        set_param(s, id, key, Value::new(value));
    }
    let points = s.component(id).unwrap().terminal_points();
    for (point, node) in points.into_iter().zip(nodes) {
        if node == "0" {
            place_component(s, ComponentKind::Ground, point, Orientation::default());
        } else {
            add_label(s, point, NodeName::new(node).unwrap());
        }
    }
}

fn run(s: &Schematic) -> (Netlist, ResultSet) {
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
                let mut results = out.results.clone().expect("results");
                results.name_readings(&netlist.meters);
                return (netlist, results);
            }
            status if status.is_terminal() => panic!("{status:?}\n{}", netlist.text()),
            _ => assert!(start.elapsed() < Duration::from_secs(60), "too slow"),
        }
        std::thread::sleep(Duration::from_millis(10));
    }
}

/// The first value of the signal `name` of the first plot, which may be its scale.
fn value(results: &ResultSet, name: &str) -> f64 {
    let plot = &results.plots[0];
    let vector = std::iter::once(&plot.scale)
        .chain(&plot.vectors)
        .find(|v| v.name.eq_ignore_ascii_case(name))
        .unwrap_or_else(|| panic!("no {name}"));
    match &vector.data {
        VectorData::Real(d) => d[0],
        VectorData::Complex(d) => d[0].abs(),
    }
}

/// 10 V across two 1 kΩ resistors, the lower one between `mid` and ground.
fn divider(top: &str) -> Schematic {
    let mut s = Schematic::new("divider");
    part(
        &mut s,
        ComponentKind::DcVoltageSource,
        ["in", "0"],
        Some(("dc", "10")),
    );
    part(&mut s, ComponentKind::Resistor, [top, "mid"], None);
    part(&mut s, ComponentKind::Resistor, ["mid", "0"], None);
    add_text_block(&mut s, GridPoint::new(0, 20), ".op", TextOrigin::User);
    s
}

fn close(actual: f64, expected: f64, tolerance: f64) {
    assert!(
        (actual - expected).abs() <= tolerance,
        "{actual} != {expected}"
    );
}

#[test]
fn a_voltmeter_reads_plus_minus_and_nothing_across_one_net() {
    let mut s = divider("in");
    part(&mut s, ComponentKind::Voltmeter, ["mid", "0"], None);
    part(&mut s, ComponentKind::Voltmeter, ["0", "mid"], None);
    part(&mut s, ComponentKind::Voltmeter, ["mid", "mid"], None);
    part(&mut s, ComponentKind::Voltmeter, ["mid", "0"], None);
    let (_, results) = run(&s);
    // Three 100 MΩ meters beside the lower 1 kΩ lower it by about 3 parts in 100 000.
    close(value(&results, "v(vm1)"), 5.0, 1e-3);
    close(value(&results, "v(vm2)"), -5.0, 1e-3);
    close(value(&results, "v(vm3)"), 0.0, 1e-9);
    close(value(&results, "v(vm4)"), 5.0, 1e-3);
    let plot = &results.plots[0];
    assert!(
        std::iter::once(&plot.scale)
            .chain(&plot.vectors)
            .all(|v| !v.name.starts_with("i(e")),
        "no current of the inside of a voltmeter"
    );
}

#[test]
fn an_ammeter_reads_the_current_from_its_first_pin_and_changes_nothing() {
    let plain = run(&divider("in")).1;
    let mut s = divider("a");
    part(&mut s, ComponentKind::Ammeter, ["in", "a"], None);
    let (_, results) = run(&s);
    close(value(&results, "i(am1)"), 5e-3, 1e-9);
    assert!(results.plots[0].vector("i(vam1)").is_none());
    for name in ["v(mid)", "v(in)", "i(v1)"] {
        close(value(&results, name), value(&plain, name), 1e-9);
    }
    let mut reversed = divider("a");
    part(&mut reversed, ComponentKind::Ammeter, ["a", "in"], None);
    close(value(&run(&reversed).1, "i(am1)"), -5e-3, 1e-9);
}

#[test]
fn a_voltmeter_follows_the_phase_of_an_ac_analysis() {
    let mut s = Schematic::new("rc");
    part(&mut s, ComponentKind::AcVoltageSource, ["in", "0"], None);
    part(&mut s, ComponentKind::Resistor, ["in", "out"], None);
    part(&mut s, ComponentKind::Capacitor, ["out", "0"], None);
    part(&mut s, ComponentKind::Voltmeter, ["out", "0"], None);
    // The corner of 1 kΩ and 1 µF: 1 / (2π·1 ms).
    add_text_block(
        &mut s,
        GridPoint::new(0, 20),
        ".ac lin 1 159.1549 159.1549",
        TextOrigin::User,
    );
    let (_, results) = run(&s);
    let VectorData::Complex(d) = &results.plots[0].vector("v(vm1)").expect("reading").data else {
        panic!("not complex");
    };
    // 1 / (1 + j) of the 1 V small signal.
    close(d[0].re, 0.5, 1e-4);
    close(d[0].im, -0.5, 1e-4);
}
