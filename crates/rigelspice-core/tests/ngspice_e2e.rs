//! End-to-end tests against a real ngspice (ngspice-47 on PATH).
//!
//! Enabled by the `ngspice-tests` feature, which the quality gate turns on with
//! `cargo test --all-features`. Expected values come either from analytical solutions or from
//! ngspice-47 runs of hand-written netlists, as stated in each test.

#![cfg(feature = "ngspice-tests")]

mod common;

use std::path::PathBuf;
use std::time::{Duration, Instant};

use common::TempDir;
use rigelspice_core::document::Document;
use rigelspice_core::geometry::{GridPoint, Orientation};
use rigelspice_core::measure::interpolate;
use rigelspice_core::netlist::{generate, import};
use rigelspice_core::schematic::edit::{add_label, add_text_block, place_component, set_param};
use rigelspice_core::schematic::{ComponentId, ComponentKind, NodeName, Schematic, TextOrigin};
use rigelspice_core::sim::ngspice::NgspiceSimulator;
use rigelspice_core::sim::{
    AnalysisKind, ResultSet, RunHandle, RunRequest, RunStatus, SimError, Simulator, VectorData,
};
use rigelspice_core::units::Value;

fn wait(handle: &mut dyn RunHandle, timeout: Duration) -> RunStatus {
    let start = Instant::now();
    loop {
        let status = handle.poll();
        if status.is_terminal() {
            return status;
        }
        assert!(
            start.elapsed() < timeout,
            "simulation did not finish in {timeout:?}"
        );
        std::thread::sleep(Duration::from_millis(10));
    }
}

fn request(netlist: &str) -> RunRequest {
    RunRequest {
        netlist: netlist.to_owned(),
        working_dir_hint: None,
        ngspice_path: None,
    }
}

fn run_ok(netlist: &str) -> ResultSet {
    let mut handle = NgspiceSimulator::new()
        .start(request(netlist))
        .expect("start");
    match wait(handle.as_mut(), Duration::from_secs(60)) {
        RunStatus::Succeeded(out) => out.results.clone().expect("results"),
        other => panic!("run failed: {other:?}\n{netlist}"),
    }
}

fn real(rs: &ResultSet, name: &str) -> (Vec<f64>, Vec<f64>) {
    let plot = &rs.plots[0];
    let v = plot
        .vector(name)
        .unwrap_or_else(|| panic!("no vector {name}"));
    let VectorData::Real(y) = &v.data else {
        panic!("{name} is not real");
    };
    (plot.scale.data.real_parts(), y.clone())
}

// ---------------------------------------------------------------- US1 (T025)

const RC: &str = "rc\nV1 in 0 DC 1\nR1 in out 1k\nC1 out 0 1u ic=0\n.tran 1u 5m uic\n.end\n";

#[test]
fn rc_transient_matches_analytical_step_response() {
    let rs = run_ok(RC);
    let (t, v) = real(&rs, "v(out)");
    let at_tau = interpolate(&t, &v, 1e-3).unwrap();
    // Analytical: 1 − e⁻¹ at t = RC = 1 ms. Tolerance 0.5 %.
    let expected = 1.0 - (-1.0f64).exp();
    assert!((at_tau - expected).abs() / expected < 5e-3, "{at_tau}");
}

#[test]
fn netlist_errors_fail_with_the_error_lines() {
    let netlist = "bad\nR1 a 0 1k\nX1 a b foo\n.op\n.end\n";
    let mut handle = NgspiceSimulator::new().start(request(netlist)).unwrap();
    match wait(handle.as_mut(), Duration::from_secs(30)) {
        RunStatus::Failed(out, err) => {
            assert!(out.results.is_none());
            assert!(out.log.iter().any(|l| l.is_error()), "{:?}", out.log);
            // Regression: ngspice-47 crashed with SIGSEGV on this netlist when given `-r`, which
            // shows up as an exit without a code. It must now exit normally with a failure code.
            assert_eq!(err, SimError::Exit { code: Some(1) });
        }
        other => panic!("expected failure, got {other:?}"),
    }
}

#[test]
fn cancel_stops_the_process() {
    let netlist = "long\nV1 a 0 SIN(0 1 1k)\nR1 a 0 1k\n.tran 1n 10\n.end\n";
    let mut handle = NgspiceSimulator::new().start_run(request(netlist)).unwrap();
    let pid = handle.pid();
    std::thread::sleep(Duration::from_millis(200));
    handle.cancel();
    let status = wait(&mut handle, Duration::from_secs(5));
    assert!(matches!(status, RunStatus::Stopped(_)), "{status:?}");
    #[cfg(target_os = "linux")]
    assert!(
        !std::path::Path::new(&format!("/proc/{pid}")).exists(),
        "ngspice process {pid} is still alive"
    );
    let _ = pid;
}

#[test]
fn missing_configured_path_then_path_search() {
    let sim = NgspiceSimulator::new();
    let mut bad = request(RC);
    bad.ngspice_path = Some(PathBuf::from("/nonexistent/ngspice"));
    let err = sim.start(bad).err().expect("must fail");
    assert_eq!(
        err,
        SimError::NotFound {
            searched: vec![PathBuf::from("/nonexistent/ngspice")]
        }
    );
    // The same simulator then succeeds with the PATH search: the path is per request.
    let mut handle = sim.start(request(RC)).unwrap();
    assert!(matches!(
        wait(handle.as_mut(), Duration::from_secs(30)),
        RunStatus::Succeeded(_)
    ));
}

#[test]
fn control_block_still_produces_results() {
    let rs = run_ok("ctl\nV1 a 0 2\nR1 a 0 1k\n.control\nop\n.endc\n.end\n");
    assert!(rs.plots.iter().any(|p| p.analysis == AnalysisKind::Op));
}

#[test]
fn working_dir_with_spaces_and_non_ascii_include() {
    let dir = TempDir::new("ação dir");
    std::fs::write(dir.path().join("sub.inc"), "R1 in out 1k\n").unwrap();
    let netlist = "inc\nV1 in 0 1\n.include sub.inc\nC1 out 0 1u ic=0\n.tran 10u 2m uic\n.end\n";
    let mut req = request(netlist);
    req.working_dir_hint = Some(dir.path().to_path_buf());
    let mut handle = NgspiceSimulator::new().start(req).unwrap();
    match wait(handle.as_mut(), Duration::from_secs(30)) {
        RunStatus::Succeeded(out) => assert!(out.results.is_some()),
        other => panic!("{other:?}"),
    }
}

// ---------------------------------------------------------------- US1 (T026, SC-002)

/// Builds schematics whose nodes are named by labels (or ground), so their netlists can be
/// compared with hand-written references.
struct Builder {
    s: Schematic,
    x: i32,
}

impl Builder {
    fn new() -> Self {
        Self {
            s: Schematic::new("generated"),
            x: 0,
        }
    }

    fn add(&mut self, kind: ComponentKind, nodes: &[&str], params: &[(&str, &str)]) -> ComponentId {
        let id = place_component(
            &mut self.s,
            kind,
            GridPoint::new(self.x, 0),
            Orientation::default(),
        );
        self.x += 10;
        for (key, value) in params {
            assert!(set_param(&mut self.s, id, key, Value::new(*value)), "{key}");
        }
        let points = self.s.component(id).unwrap().terminal_points();
        for (point, node) in points.into_iter().zip(nodes) {
            if *node == "0" {
                place_component(
                    &mut self.s,
                    ComponentKind::Ground,
                    point,
                    Orientation::default(),
                );
            } else {
                add_label(&mut self.s, point, NodeName::new(node).unwrap());
            }
        }
        id
    }

    fn analysis(mut self, text: &str) -> Schematic {
        add_text_block(&mut self.s, GridPoint::new(0, 20), text, TextOrigin::User);
        self.s
    }
}

/// (re, im) pairs of a vector; real data has im = 0.
type Points = Vec<(f64, f64)>;

/// Compares every vector of `reference` with the same vector of `candidate`, point by point,
/// within 0.1 % of the vector's peak magnitude.
fn assert_equivalent(reference: &ResultSet, candidate: &ResultSet, what: &str) {
    for (rp, cp) in reference.plots.iter().zip(&candidate.plots) {
        assert_eq!(rp.analysis, cp.analysis, "{what}");
        for rv in &rp.vectors {
            let cv = cp
                .vector(&rv.name)
                .unwrap_or_else(|| panic!("{what}: generated netlist lacks {}", rv.name));
            let (r, c): (Points, Points) = match (&rv.data, &cv.data) {
                (VectorData::Real(a), VectorData::Real(b)) => (
                    a.iter().map(|&x| (x, 0.0)).collect(),
                    b.iter().map(|&x| (x, 0.0)).collect(),
                ),
                (VectorData::Complex(a), VectorData::Complex(b)) => (
                    a.iter().map(|z| (z.re, z.im)).collect(),
                    b.iter().map(|z| (z.re, z.im)).collect(),
                ),
                _ => panic!("{what}: {} differs in kind", rv.name),
            };
            assert_eq!(r.len(), c.len(), "{what}: {} length", rv.name);
            let peak = r
                .iter()
                .map(|(a, b)| a.hypot(*b))
                .fold(0.0, f64::max)
                .max(1e-12);
            for (i, ((ra, rb), (ca, cb))) in r.iter().zip(&c).enumerate() {
                let diff = (ra - ca).hypot(rb - cb);
                assert!(
                    diff <= 1e-3 * peak,
                    "{what}: {}[{i}] = {ca},{cb} vs reference {ra},{rb}",
                    rv.name
                );
            }
        }
    }
}

fn check_kind(reference_file: &str, schematic: Schematic) {
    // Expected values: ngspice-47 run on the hand-written reference netlist.
    let reference = run_ok(&common::data_text(&format!(
        "netlists/equiv/{reference_file}"
    )));
    let generated = generate(&schematic).expect("generate").text();
    let candidate = run_ok(&generated);
    assert_equivalent(&reference, &candidate, reference_file);
}

#[test]
fn every_kind_matches_hand_written_netlists() {
    use ComponentKind::*;
    // Resistor with tc1.
    let mut b = Builder::new();
    b.add(DcVoltageSource, &["in", "0"], &[("dc", "1")]);
    b.add(Resistor, &["in", "out"], &[("r", "1k"), ("tc1", "1e-3")]);
    b.add(Resistor, &["out", "0"], &[("r", "1k")]);
    check_kind("resistor.cir", b.analysis(".dc V1 0 2 0.5"));

    // Capacitor with ic.
    let mut b = Builder::new();
    b.add(DcVoltageSource, &["in", "0"], &[("dc", "1")]);
    b.add(Resistor, &["in", "out"], &[("r", "1k")]);
    b.add(Capacitor, &["out", "0"], &[("c", "1u"), ("ic", "0.5")]);
    check_kind("capacitor.cir", b.analysis(".tran 10u 3m uic"));

    // Inductor with ic.
    let mut b = Builder::new();
    b.add(DcVoltageSource, &["in", "0"], &[("dc", "1")]);
    b.add(Resistor, &["in", "out"], &[("r", "1k")]);
    b.add(Inductor, &["out", "0"], &[("l", "100m"), ("ic", "1m")]);
    check_kind("inductor.cir", b.analysis(".tran 10u 1m uic"));

    // DC source.
    let mut b = Builder::new();
    b.add(DcVoltageSource, &["in", "0"], &[("dc", "2")]);
    b.add(Resistor, &["in", "0"], &[("r", "1k")]);
    check_kind("dc_source.cir", b.analysis(".op"));

    // AC source, small signal and transient.
    for (file, analysis) in [
        ("ac_source_ac.cir", ".ac dec 10 1 100k"),
        ("ac_source_tran.cir", ".tran 10u 3m"),
    ] {
        let mut b = Builder::new();
        b.add(AcVoltageSource, &["in", "0"], &[]);
        b.add(Resistor, &["in", "out"], &[("r", "1k")]);
        b.add(Capacitor, &["out", "0"], &[("c", "1u")]);
        check_kind(file, b.analysis(analysis));
    }

    // Voltage-controlled switch.
    let mut b = Builder::new();
    b.add(
        AcVoltageSource,
        &["ctl", "0"],
        &[("ac_mag", "0"), ("sin_ampl", "2")],
    );
    b.add(DcVoltageSource, &["sup", "0"], &[("dc", "5")]);
    b.add(
        VoltageSwitch,
        &["sup", "a", "ctl", "0"],
        &[("vt", "1"), ("vh", "0.2"), ("ron", "1"), ("roff", "1meg")],
    );
    b.add(Resistor, &["a", "0"], &[("r", "1k")]);
    check_kind("voltage_switch.cir", b.analysis(".tran 10u 3m"));

    // Current-controlled switch.
    let mut b = Builder::new();
    b.add(
        AcVoltageSource,
        &["d", "0"],
        &[("ac_mag", "0"), ("sin_ampl", "2")],
    );
    b.add(DcVoltageSource, &["d", "e"], &[("dc", "0")]);
    b.add(Resistor, &["e", "0"], &[("r", "1k")]);
    b.add(DcVoltageSource, &["sup", "0"], &[("dc", "5")]);
    b.add(
        CurrentSwitch,
        &["sup", "a"],
        &[
            ("control", "V2"),
            ("it", "1m"),
            ("ih", "0.2m"),
            ("ron", "1"),
            ("roff", "1meg"),
        ],
    );
    b.add(Resistor, &["a", "0"], &[("r", "1k")]);
    check_kind("current_switch.cir", b.analysis(".tran 10u 3m"));
}

// ---------------------------------------------------------------- US3 (T048)

#[test]
fn saved_files_run_in_plain_ngspice() {
    let dir = TempDir::new("sc004");
    let mut b = Builder::new();
    b.add(ComponentKind::DcVoltageSource, &["in", "0"], &[]);
    b.add(ComponentKind::Resistor, &["in", "out"], &[]);
    b.add(ComponentKind::Capacitor, &["out", "0"], &[("ic", "0")]);
    let mut doc = Document::from_loaded(b.analysis(".tran 10u 2m uic"), None);
    let path = dir.path().join("saved.cir");
    rigelspice_core::document::io::save(&mut doc, &path).unwrap();
    let status = std::process::Command::new("ngspice")
        .arg("-b")
        .arg("-r")
        .arg(dir.path().join("out.raw"))
        .arg(&path)
        .output()
        .expect("ngspice on PATH");
    assert!(
        status.status.success(),
        "{}",
        String::from_utf8_lossy(&status.stdout)
    );
}

#[test]
fn imported_fixtures_simulate_like_the_originals() {
    for name in [
        "rc_with_diode.cir",
        "switches.cir",
        "continuations.cir",
        "pulse_and_subckt.cir",
        "shared_model.cir",
    ] {
        let original = common::data_text(&format!("import/{name}"));
        // Expected values: ngspice-47 run on the original fixture.
        let reference = run_ok(&original);
        let (schematic, _) = import(&original).unwrap();
        let generated = generate(&schematic).unwrap().text();
        let candidate = run_ok(&generated);
        assert_equivalent(&reference, &candidate, name);
    }
}

// ---------------------------------------------------------------- US4 (T059, SC-007)

#[test]
fn rise_time_measured_with_cursors() {
    let rs = run_ok("rc\nV1 in 0 DC 1\nR1 in out 1k\nC1 out 0 1u ic=0\n.tran 1u 10m uic\n.end\n");
    let (t, v) = real(&rs, "v(out)");
    // Inverse interpolation on the monotonic response: time at 10 % and 90 %.
    let t10 = interpolate(&v, &t, 0.1).unwrap();
    let t90 = interpolate(&v, &t, 0.9).unwrap();
    // Analytical: RC·ln 9 = 2.197 ms. Tolerance 1 %.
    let expected = 1e-3 * 9f64.ln();
    assert!(
        ((t90 - t10) - expected).abs() / expected < 0.01,
        "{}",
        t90 - t10
    );
}

// ---------------------------------------------------------------- US5 (T066)

#[test]
fn param_from_text_block_is_used() {
    let mut b = Builder::new();
    b.add(ComponentKind::DcVoltageSource, &["in", "0"], &[]);
    b.add(ComponentKind::Resistor, &["in", "out"], &[("r", "{rval}")]);
    b.add(ComponentKind::Capacitor, &["out", "0"], &[("ic", "0")]);
    let s = b.analysis(".param rval=2k\n.tran 10u 20m uic");
    let rs = run_ok(&generate(&s).unwrap().text());
    let (t, v) = real(&rs, "v(out)");
    // Analytical with τ = 2 kΩ · 1 µF = 2 ms: v(2 ms) = 1 − e⁻¹. Tolerance 0.5 %.
    let got = interpolate(&t, &v, 2e-3).unwrap();
    let expected = 1.0 - (-1.0f64).exp();
    assert!((got - expected).abs() / expected < 5e-3, "{got}");
}

// ---------------------------------------------------------------- Polish (T076, SC-005)

#[test]
fn results_are_ready_within_a_second_of_exit() {
    let mut netlist = String::from("rc ladder\nV1 n0 0 DC 1\n");
    for i in 0..25 {
        netlist.push_str(&format!("R{i} n{i} n{} 1k\nC{i} n{} 0 1n\n", i + 1, i + 1));
    }
    netlist.push_str(".tran 1u 10m\n.end\n");
    let mut handle = NgspiceSimulator::new().start(request(&netlist)).unwrap();
    match wait(handle.as_mut(), Duration::from_secs(60)) {
        RunStatus::Succeeded(out) => {
            assert!(
                out.post_exit < Duration::from_secs(1),
                "{:?}",
                out.post_exit
            );
        }
        other => panic!("{other:?}"),
    }
}
