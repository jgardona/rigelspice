//! Probes against real results (spec 015): the data of unlabeled nets that the run left out is
//! still there, and what a probe names equals what ngspice computed.
//!
//! Enabled by the `ngspice-tests` feature. The circuit is a source feeding two equal resistors in
//! series, so the middle node is half the top one at every sample (an analytical divider).

#![cfg(feature = "ngspice-tests")]

use std::collections::HashSet;
use std::time::{Duration, Instant};

use rigelspice_core::connectivity::{Connectivity, Net};
use rigelspice_core::geometry::{GridPoint, Orientation};
use rigelspice_core::netlist::generate;
use rigelspice_core::netlist::writer::text_tokens;
use rigelspice_core::schematic::edit::{add_text_block, add_wire, place_component};
use rigelspice_core::schematic::{ComponentId, ComponentKind, Schematic, TextOrigin};
use rigelspice_core::signal::math::Expression;
use rigelspice_core::signal::probe::{
    ProbeChange, ProbeError, ProbeSet, current_names, voltage_signal,
};
use rigelspice_core::signal::unlabeled::{HiddenSignals, UnlabeledNodes};
use rigelspice_core::sim::ngspice::NgspiceSimulator;
use rigelspice_core::sim::{PlotData, ResultSet, RunRequest, RunStatus, Simulator, VectorData};

fn p(x: i32, y: i32) -> GridPoint {
    GridPoint::new(x, y)
}

struct Divider {
    s: Schematic,
    v1: ComponentId,
    r1: ComponentId,
}

/// V1 on the left, R1 and R2 in series to ground; `extra` is added to the text block.
fn divider(extra: &str) -> Divider {
    let mut s = Schematic::default();
    let v1 = place_component(
        &mut s,
        ComponentKind::DcVoltageSource,
        p(0, 0),
        Orientation::default(),
    );
    let r1 = place_component(
        &mut s,
        ComponentKind::Resistor,
        p(8, -2),
        Orientation::default(),
    );
    place_component(
        &mut s,
        ComponentKind::Resistor,
        p(14, -2),
        Orientation::default(),
    );
    place_component(
        &mut s,
        ComponentKind::Ground,
        p(0, 4),
        Orientation::default(),
    );
    add_wire(&mut s, &[p(0, -2), p(6, -2)]).unwrap();
    add_wire(&mut s, &[p(10, -2), p(12, -2)]).unwrap();
    add_wire(&mut s, &[p(16, -2), p(16, 4), p(0, 4)]).unwrap();
    add_wire(&mut s, &[p(0, 2), p(0, 4)]).unwrap();
    let text = format!(".tran 1u 10u\n{extra}");
    add_text_block(&mut s, p(0, 10), &text, TextOrigin::User);
    Divider { s, v1, r1 }
}

fn run(netlist: &str) -> ResultSet {
    let request = RunRequest {
        netlist: netlist.to_owned(),
        working_dir_hint: None,
        ngspice_path: None,
        compat_mode: Default::default(),
    };
    let mut handle = NgspiceSimulator::new().start(request).expect("start");
    let start = Instant::now();
    loop {
        match handle.poll() {
            RunStatus::Succeeded(out) => return out.results.clone().expect("results"),
            status if status.is_terminal() => panic!("run failed: {status:?}\n{netlist}"),
            _ => {}
        }
        assert!(start.elapsed() < Duration::from_secs(60), "too slow");
        std::thread::sleep(Duration::from_millis(10));
    }
}

/// A run of `d`: its results without the unlabeled signals, and what was taken out.
fn simulate(d: &Divider) -> (ResultSet, HiddenSignals) {
    let netlist = generate(&d.s).unwrap();
    let mut results = run(&netlist.text());
    let hidden = UnlabeledNodes::of(&netlist).remove_from(&mut results);
    (results, hidden)
}

fn samples<'a>(plot: &'a PlotData, name: &str) -> &'a [f64] {
    match &plot
        .vector(name)
        .unwrap_or_else(|| panic!("no vector {name}"))
        .data
    {
        VectorData::Real(v) => v,
        VectorData::Complex(_) => panic!("{name} is complex"),
    }
}

fn nets(d: &Divider) -> (Net, Net) {
    let c = Connectivity::build(&d.s, &text_tokens(&d.s));
    let top = c.terminal_net(d.v1, 0).expect("net").clone();
    let mid = c.terminal_net(d.r1, 1).expect("net").clone();
    assert!(top.generated && mid.generated, "both nets have no label");
    (top, mid)
}

#[test]
fn the_data_of_an_unlabeled_net_is_still_there_after_the_run() {
    let d = divider("");
    let (results, hidden) = simulate(&d);
    let (top, mid) = nets(&d);
    let plot = &results.plots[0];
    let (top_sig, mid_sig) = (voltage_signal(&top), voltage_signal(&mid));
    assert!(plot.vector(&mid_sig).is_none(), "{mid_sig} is not listed");
    let kept_top = hidden.withheld(0, &top_sig).expect("top withheld");
    let kept_mid = hidden.withheld(0, &mid_sig).expect("mid withheld");
    let (VectorData::Real(top_v), VectorData::Real(mid_v)) = (&kept_top.data, &kept_mid.data)
    else {
        panic!("a transient result is real");
    };
    assert!(
        top_v.iter().any(|v| v.abs() > 1e-3),
        "the source drives the circuit"
    );
    // Two equal resistors halve the voltage (analytical solution).
    for (t, m) in top_v.iter().zip(mid_v) {
        assert!(
            (m - t / 2.0).abs() < 1e-9 * t.abs().max(1.0),
            "{m} vs {t}/2"
        );
    }
}

#[test]
fn a_voltage_probe_names_the_withheld_vector_and_a_difference_equals_the_calculation() {
    let d = divider("");
    let (mut results, mut hidden) = simulate(&d);
    let (top, mid) = nets(&d);
    let (top_sig, mid_sig) = (voltage_signal(&top), voltage_signal(&mid));
    let holds = |n: &str| hidden.withheld(0, n).is_some() || results.plots[0].vector(n).is_some();
    let mut probes = ProbeSet::default();
    assert_eq!(
        probes.toggle_voltage(&mid, p(10, -2), &holds),
        Ok(ProbeChange::Added)
    );
    probes.start_differential(&top, p(0, -2), &holds).unwrap();
    let second = probes.finish_differential(&mid, p(10, -2), &holds);
    assert_eq!(second, Ok(ProbeChange::Added));
    let difference = probes.probes()[1].signal.clone();
    assert_eq!(difference, format!("{top_sig} - {mid_sig}"));

    // What the application does: give the plot the vectors the probes need, and let math use them.
    hidden.set_revealed([top_sig.as_str(), mid_sig.as_str()]);
    let plot = &mut results.plots[0];
    for sig in [&top_sig, &mid_sig] {
        plot.vectors.push(hidden.withheld(0, sig).unwrap().clone());
    }
    let (data, _) = Expression::parse(&difference)
        .unwrap()
        .evaluate(plot)
        .unwrap();
    let VectorData::Real(got) = data else {
        panic!("real expected");
    };
    let (a, b) = (samples(plot, &top_sig), samples(plot, &mid_sig));
    assert_eq!(got.len(), a.len());
    for ((g, x), y) in got.iter().zip(a).zip(b) {
        assert!((g - (x - y)).abs() < 1e-12, "{g} vs {x} - {y}");
    }
}

#[test]
fn a_source_current_is_saved_and_a_resistor_current_needs_save() {
    let d = divider("");
    let (results, _) = simulate(&d);
    let plot = &results.plots[0];
    let has = |element: &str| {
        current_names(element)
            .iter()
            .any(|n| plot.vector(n).is_some())
    };
    assert!(has("V1"), "ngspice saves the current of a source");
    assert!(!has("R1"), "and not that of a resistor, without .save");

    // Asked for with `.save`, the resistor's current is in the result, under a name probes find.
    let d = divider(".save all @r1[i]");
    let (results, _) = simulate(&d);
    let plot = &results.plots[0];
    let holds = |n: &str| plot.vector(n).is_some();
    let mut probes = ProbeSet::default();
    assert_eq!(
        probes.toggle_current(d.r1, p(8, -2), "R1", ComponentKind::Resistor, &holds),
        Ok(ProbeChange::Added)
    );
    let name = probes.probes()[0].signal.clone();
    // The same signal the list would offer: the current is nonzero and constant in this circuit.
    let current = samples(plot, &name);
    assert!(current.iter().any(|i| i.abs() > 0.0), "{name}");

    // Without the `.save`, the message says what to add.
    let d = divider("");
    let (results, _) = simulate(&d);
    let holds = |n: &str| results.plots[0].vector(n).is_some();
    let mut probes = ProbeSet::default();
    let error = probes
        .toggle_current(d.r1, p(8, -2), "R1", ComponentKind::Resistor, &holds)
        .unwrap_err();
    assert_eq!(
        error,
        ProbeError::CurrentNotInResult {
            element: "R1".into(),
            needs_save: true
        }
    );
    assert!(error.to_string().contains(".save @r1[i]"));
}

#[test]
fn current_names_are_lower_case() {
    // The names are looked up under lower case, whatever the drawing's case.
    let names: HashSet<String> = current_names("R1").into_iter().collect();
    assert!(names.contains("i(@r1[i])") && names.contains("@r1[i]"));
}
