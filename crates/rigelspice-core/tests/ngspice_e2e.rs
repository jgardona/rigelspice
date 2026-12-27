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
use rigelspice_core::document::io::save;
use rigelspice_core::geometry::{GridPoint, Orientation};
use rigelspice_core::measure::{
    Amplitude, Series, Timing, Unavailable, Window, amplitude, delay_phase, interpolate, response,
    step, timing, to_db,
};
use rigelspice_core::netlist::{generate, import};
use rigelspice_core::painting::{Alpha, Area, Fill, PaintPoint, Picture, Shape, Stroke};
use rigelspice_core::schematic::edit::{
    add_label, add_painting, add_text_block, place_component, set_param,
};
use rigelspice_core::schematic::{
    ComponentId, ComponentKind, NodeName, PwlPoint, Schematic, TextOrigin,
};
use rigelspice_core::signal::unlabeled::UnlabeledNodes;
use rigelspice_core::sim::ngspice::NgspiceSimulator;
use rigelspice_core::sim::{
    AnalysisKind, CompatMode, LogLine, ResultSet, RunHandle, RunOutput, RunRequest, RunStatus,
    SimError, Simulator, VectorData,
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
        compat_mode: Default::default(),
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
    /// The symbol drawn for node `0`.
    ground: ComponentKind,
}

impl Builder {
    fn new() -> Self {
        Self {
            s: Schematic::new("generated"),
            x: 0,
            ground: ComponentKind::Ground,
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
        self.connect(id, nodes);
        id
    }

    /// A MOSFET with its bulk terminal exposed.
    fn add_exposed(&mut self, kind: ComponentKind, nodes: &[&str]) -> ComponentId {
        let id = self.add(kind, &[], &[]);
        let component = self.s.component_mut(id).unwrap();
        component.params.set_bulk_exposed(true);
        self.connect(id, nodes);
        id
    }

    /// Labels or grounds the terminals of a component.
    fn connect(&mut self, id: ComponentId, nodes: &[&str]) {
        let points = self.s.component(id).unwrap().terminal_points();
        for (point, node) in points.into_iter().zip(nodes) {
            if *node == "0" {
                place_component(&mut self.s, self.ground, point, Orientation::default());
            } else {
                add_label(&mut self.s, point, NodeName::new(node).unwrap());
            }
        }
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

/// Runs a netlist with the fixture directory as working directory, so that `.include` works.
fn run_fixture(netlist: &str) -> ResultSet {
    let mut req = request(netlist);
    req.working_dir_hint = Some(common::data("import"));
    let mut handle = NgspiceSimulator::new().start(req).expect("start");
    match wait(handle.as_mut(), Duration::from_secs(60)) {
        RunStatus::Succeeded(out) => out.results.clone().expect("results"),
        other => panic!("run failed: {other:?}\n{netlist}"),
    }
}

#[test]
fn imported_fixtures_simulate_like_the_originals() {
    for name in [
        "rc_with_diode.cir",
        "switches.cir",
        "continuations.cir",
        "pulse_and_subckt.cir",
        "shared_model.cir",
        // Feature 002 (T086).
        "semiconductors.cir",
        "sources.cir",
        "controlled.cir",
        "behavioral.cir",
        "unsupported.cir",
    ] {
        let original = common::data_text(&format!("import/{name}"));
        // Expected values: ngspice-47 run on the original fixture.
        let reference = run_fixture(&original);
        let (schematic, _) = import(&original).unwrap();
        let generated = generate(&schematic).unwrap().text();
        let candidate = run_fixture(&generated);
        assert_equivalent(&reference, &candidate, name);
    }
}

/// A circuit holding every component kind that ngspice can solve.
fn every_kind_circuit() -> Schematic {
    use ComponentKind::*;
    let mut b = Builder::new();
    b.add(DcVoltageSource, &["sup", "0"], &[("dc", "5")]);
    for (i, kind) in ComponentKind::ALL.into_iter().enumerate() {
        let (a, c) = (format!("a{i}"), format!("c{i}"));
        let (a, c) = (a.as_str(), c.as_str());
        // A resistor feeds the node of each component from the supply.
        match kind {
            // Grounds are drawn where a node is `0`.
            _ if kind.is_ground() => continue,
            // They need a file or a model of their own; `external_sim` runs them.
            _ if kind.is_file_component() => continue,
            VoltageSwitch => {
                b.add(kind, &[a, "0", "sup", "0"], &[]);
            }
            CurrentSwitch => {
                b.add(kind, &[a, "0"], &[("control", "V1")]);
            }
            Npn => {
                b.add(Resistor, &["sup", c], &[("r", "100k")]);
                b.add(kind, &[a, c, "0"], &[]);
            }
            Pnp => {
                b.add(Resistor, &[c, "0"], &[("r", "100k")]);
                b.add(kind, &[a, c, "sup"], &[]);
            }
            Nmos => {
                b.add(kind, &[a, "sup", "0"], &[]);
            }
            Pmos => {
                b.add(kind, &[a, "0", "sup"], &[]);
            }
            Vcvs | Vccs => {
                b.add(kind, &[a, "0", "sup", "0"], &[]);
            }
            Cccs | Ccvs => {
                b.add(Resistor, &["sup", c], &[]);
                b.add(kind, &[a, "0", c, "0"], &[]);
            }
            OpAmp => {
                b.add(Resistor, &[a, c], &[]);
                b.add(kind, &["sup", c, a], &[]);
            }
            // Feature 024: each secondary or second winding sees a load, so that no node floats.
            Transformer | MutualInductors | TransmissionLine4 => {
                b.add(Resistor, &[c, "0"], &[]);
                b.add(kind, &[a, "0", c, "0"], &[]);
            }
            SymmetricTransformer | MutualInductors3 => {
                let d = format!("d{i}");
                b.add(Resistor, &[c, "0"], &[]);
                b.add(Resistor, &[d.as_str(), "0"], &[]);
                b.add(kind, &[a, "0", c, "0", d.as_str(), "0"], &[]);
            }
            TransmissionLine => {
                b.add(Resistor, &[c, "0"], &[]);
                b.add(kind, &[a, c], &[]);
            }
            // The gate sits at the source, where a junction FET conducts.
            Njfet => {
                b.add(kind, &[a, "0", "0"], &[]);
            }
            Pjfet => {
                b.add(kind, &[a, "sup", "sup"], &[]);
            }
            _ => {
                b.add(kind, &[a, "0"], &[]);
            }
        }
        b.add(Resistor, &["sup", a], &[]);
    }
    // Gear integration: with the ideal lines and coupled windings of feature 024 in one circuit,
    // the default trapezoidal method fails on a few nodes for lack of damping (observed with
    // ngspice-47); each part runs alone under the default method in `missing_parts_sim`.
    // One load on each of the other ground symbols.
    for kind in [ChassisGround, DigitalGround] {
        b.ground = kind;
        b.add(Resistor, &["sup", "0"], &[]);
    }
    b.analysis(".options method=gear\n.tran 10u 2m")
}

#[test]
fn saved_files_with_every_kind_run_in_plain_ngspice() {
    let dir = TempDir::new("everykind");
    let schematic = every_kind_circuit();
    for kind in ComponentKind::ALL
        .into_iter()
        .filter(|k| !k.is_file_component())
    {
        assert!(
            schematic.components.iter().any(|c| c.kind() == kind),
            "{kind:?}"
        );
    }
    let mut doc = Document::from_loaded(schematic, None);
    let path = dir.path().join("every.cir");
    rigelspice_core::document::io::save(&mut doc, &path).unwrap();
    let out = std::process::Command::new("ngspice")
        .arg("-b")
        .arg("-r")
        .arg(dir.path().join("out.raw"))
        .arg(&path)
        .output()
        .expect("ngspice on PATH");
    assert!(
        out.status.success(),
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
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

// ---------------------------------------------------------------- Feature 002, FR-025 (T004)

/// A circuit built once with `{value}` replaced by a parameter name and once by the number.
fn check_name(what: &str, number: &str, build: impl Fn(&str) -> Schematic) {
    // Expected values: ngspice-47 run on the same circuit written with the number itself.
    let reference = run_ok(&generate(&build(number)).unwrap().text());
    let netlist = generate(&build("pname")).unwrap().text();
    let candidate = run_ok(&netlist);
    assert_equivalent(&reference, &candidate, what);
}

/// A source driving a series resistor into one component under test, between `a` and ground.
fn divider(kind: ComponentKind, params: &[(&str, &str)], directives: &str) -> Schematic {
    let mut b = Builder::new();
    b.add(ComponentKind::DcVoltageSource, &["in", "0"], &[("dc", "1")]);
    b.add(ComponentKind::Resistor, &["in", "a"], &[("r", "1k")]);
    b.add(kind, &["a", "0"], params);
    b.analysis(directives)
}

#[test]
fn parameter_names_in_passive_values_match_numbers() {
    use ComponentKind::*;
    for (what, kind, key, number, analysis) in [
        ("resistance", Resistor, "r", "2k", ".op"),
        ("capacitance", Capacitor, "c", "1u", ".tran 10u 2m uic"),
        ("inductance", Inductor, "l", "100m", ".tran 1u 500u uic"),
    ] {
        check_name(what, number, |value| {
            let directives = format!(".param pname={number}\n{analysis}");
            divider(kind, &[(key, value)], &directives)
        });
    }
}

#[test]
fn parameter_names_in_ac_source_fields_match_numbers() {
    for (what, key, number, analysis) in [
        ("AC magnitude", "ac_mag", "2", ".ac dec 5 10 1k"),
        ("SIN offset", "sin_offset", "1", ".tran 10u 2m"),
    ] {
        check_name(what, number, |value| {
            let mut b = Builder::new();
            b.add(ComponentKind::AcVoltageSource, &["a", "0"], &[(key, value)]);
            b.add(ComponentKind::Resistor, &["a", "0"], &[("r", "1k")]);
            b.analysis(&format!(".param pname={number}\n{analysis}"))
        });
    }
}

#[test]
fn parameter_names_in_switch_roff_match_numbers() {
    use ComponentKind::*;
    check_name("voltage switch roff", "2k", |value| {
        let mut b = Builder::new();
        b.add(DcVoltageSource, &["sup", "0"], &[("dc", "5")]);
        b.add(Resistor, &["sup", "a"], &[("r", "1k")]);
        b.add(VoltageSwitch, &["a", "0", "0", "0"], &[("roff", value)]);
        b.analysis(".param pname=2k\n.op")
    });
    check_name("current switch roff", "2k", |value| {
        let mut b = Builder::new();
        b.add(DcVoltageSource, &["sup", "0"], &[("dc", "5")]);
        b.add(Resistor, &["sup", "a"], &[("r", "1k")]);
        b.add(DcVoltageSource, &["c", "0"], &[("dc", "0")]);
        b.add(Resistor, &["c", "0"], &[("r", "1k")]);
        b.add(
            CurrentSwitch,
            &["a", "0"],
            &[("control", "V2"), ("roff", value)],
        );
        b.analysis(".param pname=2k\n.op")
    });
}

#[test]
fn version_1_file_with_parameter_names_runs_after_loading() {
    let text = common::data_text("files/v1_param_names.cir");
    let parsed = rigelspice_core::document::format::from_text(&text).unwrap();
    assert!(parsed.warnings.is_empty(), "{:?}", parsed.warnings);
    run_ok(&generate(&parsed.schematic).unwrap().text());
}

// ---------------------------------------------------------------- Feature 002, US2 (T034)

#[test]
fn semiconductors_match_hand_written_netlists() {
    use ComponentKind::*;
    // Half-wave rectifier.
    let mut b = Builder::new();
    b.add(AcVoltageSource, &["in", "0"], &[("sin_ampl", "5")]);
    b.add(Diode, &["in", "out"], &[]);
    b.add(Resistor, &["out", "0"], &[]);
    check_kind("diode_rectifier.cir", b.analysis(".tran 10u 3m"));

    // Every diode variant with its default model.
    let mut b = Builder::new();
    b.add(DcVoltageSource, &["in", "0"], &[("dc", "0")]);
    for (kind, node, nodes) in [
        (Diode, "a", ["a", "0"]),
        (ZenerDiode, "z", ["0", "z"]),
        (SchottkyDiode, "s", ["s", "0"]),
        (Led, "l", ["l", "0"]),
    ] {
        b.add(Resistor, &["in", node], &[("r", "100")]);
        b.add(kind, &nodes, &[]);
    }
    check_kind("diode_variants.cir", b.analysis(".dc V1 0 10 0.25"));

    // NPN common-emitter amplifier.
    let mut b = Builder::new();
    b.add(DcVoltageSource, &["vcc", "0"], &[("dc", "12")]);
    b.add(AcVoltageSource, &["in", "0"], &[("sin_ampl", "10m")]);
    b.add(Capacitor, &["in", "b"], &[]);
    b.add(Resistor, &["vcc", "b"], &[("r", "47k")]);
    b.add(Resistor, &["b", "0"], &[("r", "10k")]);
    b.add(Resistor, &["vcc", "c"], &[("r", "4.7k")]);
    b.add(Resistor, &["e", "0"], &[]);
    b.add(Npn, &["c", "b", "e"], &[]);
    check_kind("common_emitter.cir", b.analysis(".ac dec 10 10 1meg"));

    // PNP.
    let mut b = Builder::new();
    b.add(DcVoltageSource, &["vcc", "0"], &[("dc", "5")]);
    b.add(Resistor, &["b", "0"], &[("r", "100k")]);
    b.add(Resistor, &["c", "0"], &[]);
    b.add(Pnp, &["c", "b", "vcc"], &[]);
    check_kind("bjt_pnp.cir", b.analysis(".dc V1 0 5 0.25"));

    // CMOS inverter.
    let mut b = Builder::new();
    b.add(DcVoltageSource, &["vdd", "0"], &[("dc", "5")]);
    b.add(DcVoltageSource, &["in", "0"], &[("dc", "0")]);
    b.add(Resistor, &["out", "0"], &[("r", "100k")]);
    b.add(Nmos, &["out", "in", "0"], &[]);
    b.add(Pmos, &["out", "in", "vdd"], &[]);
    check_kind("cmos_inverter.cir", b.analysis(".dc V2 0 5 0.05"));

    // MOSFET with its bulk wired separately.
    let mut b = Builder::new();
    b.add(DcVoltageSource, &["sup", "0"], &[("dc", "5")]);
    b.add(DcVoltageSource, &["g", "0"], &[("dc", "0")]);
    b.add(DcVoltageSource, &["sub", "0"], &[("dc", "-1")]);
    b.add(Resistor, &["sup", "d"], &[]);
    b.add_exposed(Nmos, &["d", "g", "0", "sub"]);
    check_kind("mosfet_exposed_bulk.cir", b.analysis(".dc V2 0 5 0.25"));
}

/// Operating point voltage of `node` for `kind` between the nodes, fed by a current source
/// written in the text block.
fn forced_voltage(kind: ComponentKind, nodes: [&str; 2], node: &str, amps: &str) -> f64 {
    let mut b = Builder::new();
    b.add(kind, &nodes, &[]);
    let s = b.analysis(&format!("I1 0 {node} DC {amps}\n.op"));
    let rs = run_ok(&generate(&s).unwrap().text());
    op_voltage(&rs, node)
}

/// The voltage of `node` in an operating point result.
fn op_voltage(rs: &ResultSet, node: &str) -> f64 {
    // An operating point has no independent variable: ngspice's first vector, which the reader
    // takes as the scale, is an ordinary node voltage.
    let plot = &rs.plots[0];
    let name = format!("v({node})");
    if plot.scale.name.eq_ignore_ascii_case(&name) {
        plot.scale.data.real_parts()[0]
    } else {
        real(rs, &name).1[0]
    }
}

#[test]
fn default_diode_voltages_are_realistic() {
    use ComponentKind::*;
    // Ranges: spec SC-004 (typical silicon, Schottky, LED and 5.1 V Zener behavior).
    for (kind, low, high) in [
        (Diode, 0.6, 0.8),
        (SchottkyDiode, 0.2, 0.4),
        (Led, 1.8, 2.4),
    ] {
        let v = forced_voltage(kind, ["a", "0"], "a", "10m");
        assert!(v > low && v < high, "{kind:?}: {v} V");
    }
    let v = forced_voltage(ZenerDiode, ["0", "z"], "z", "5m");
    assert!(v > 5.0 && v < 5.3, "Zener: {v} V");
}

#[test]
fn parameter_names_in_semiconductor_fields_match_numbers() {
    use ComponentKind::*;
    let diode: &[(&str, &str)] = &[
        ("is", "1e-12"),
        ("rs", "3"),
        ("n", "1.5"),
        ("cjo", "10p"),
        ("tt", "1u"),
    ];
    let zener: &[(&str, &str)] = &[("bv", "3.3"), ("ibv", "2m"), ("is", "1e-12")];
    let bjt: &[(&str, &str)] = &[
        ("is", "1e-14"),
        ("bf", "60"),
        ("br", "2"),
        ("vaf", "50"),
        ("cje", "10p"),
        ("cjc", "5p"),
        ("tf", "1n"),
    ];
    let mos: &[(&str, &str)] = &[
        ("vto", "0.8"),
        ("kp", "100u"),
        ("lambda", "0.02"),
        ("w", "20u"),
        ("l", "2u"),
    ];
    for (kind, fields) in [(Diode, diode), (ZenerDiode, zener), (Npn, bjt), (Nmos, mos)] {
        let build = |named: bool| {
            let mut b = Builder::new();
            b.add(AcVoltageSource, &["in", "0"], &[("sin_ampl", "5")]);
            b.add(Resistor, &["in", "a"], &[]);
            let params: Vec<(&str, String)> = fields
                .iter()
                .map(|&(key, number)| {
                    let value = if named {
                        format!("p_{key}")
                    } else {
                        number.to_owned()
                    };
                    (key, value)
                })
                .collect();
            let params: Vec<(&str, &str)> = params.iter().map(|(k, v)| (*k, v.as_str())).collect();
            match kind {
                Npn => b.add(kind, &["a", "in", "0"], &params),
                Nmos => b.add(kind, &["a", "in", "0"], &params),
                ZenerDiode => b.add(kind, &["0", "a"], &params),
                _ => b.add(kind, &["a", "0"], &params),
            };
            let defines: String = fields
                .iter()
                .map(|(key, number)| format!(".param p_{key}={number}\n"))
                .collect();
            b.analysis(&format!("{defines}.tran 10u 2m"))
        };
        // Expected values: ngspice-47 on the same circuit written with numbers.
        let reference = run_ok(&generate(&build(false)).unwrap().text());
        let candidate = run_ok(&generate(&build(true)).unwrap().text());
        assert_equivalent(&reference, &candidate, &format!("{kind:?}"));
    }
}

// ---------------------------------------------------------------- Feature 002, US3 (T052)

#[test]
fn new_sources_match_hand_written_netlists() {
    use ComponentKind::*;
    for (file, kind) in [
        ("pulse_voltage.cir", PulseVoltageSource),
        ("pwl_voltage.cir", PwlVoltageSource),
    ] {
        let mut b = Builder::new();
        b.add(kind, &["in", "0"], &[]);
        b.add(Resistor, &["in", "out"], &[]);
        b.add(Capacitor, &["out", "0"], &[("c", "100n")]);
        check_kind(file, b.analysis(".tran 5u 3m"));
    }

    let mut b = Builder::new();
    b.add(DcCurrentSource, &["0", "a"], &[]);
    b.add(Resistor, &["a", "0"], &[]);
    b.add(Resistor, &["a", "b"], &[]);
    b.add(Resistor, &["b", "0"], &[]);
    check_kind("dc_current.cir", b.analysis(".dc I1 0 2m 0.25m"));

    for (file, analysis) in [
        ("ac_current_ac.cir", ".ac dec 10 10 100k"),
        ("ac_current_tran.cir", ".tran 10u 3m"),
    ] {
        let mut b = Builder::new();
        b.add(AcCurrentSource, &["0", "a"], &[]);
        b.add(Resistor, &["a", "0"], &[]);
        b.add(Capacitor, &["a", "0"], &[]);
        check_kind(file, b.analysis(analysis));
    }

    for (file, kind) in [
        ("pulse_current.cir", PulseCurrentSource),
        ("pwl_current.cir", PwlCurrentSource),
    ] {
        let mut b = Builder::new();
        b.add(kind, &["0", "a"], &[]);
        b.add(Resistor, &["a", "0"], &[]);
        b.add(Capacitor, &["a", "0"], &[("c", "100n")]);
        check_kind(file, b.analysis(".tran 5u 3m"));
    }
}

#[test]
fn current_flows_from_p_through_the_source_to_n() {
    // Analytical: 1 mA into 1 kOhm is 1 V; the sign follows the terminal at the resistor.
    for (nodes, expected) in [(["0", "a"], 1.0), (["a", "0"], -1.0)] {
        let mut b = Builder::new();
        b.add(ComponentKind::DcCurrentSource, &nodes, &[]);
        b.add(ComponentKind::Resistor, &["a", "0"], &[]);
        let rs = run_ok(&generate(&b.analysis(".op")).unwrap().text());
        let v = op_voltage(&rs, "a");
        assert!((v - expected).abs() < 1e-9, "{v}");
    }
}

#[test]
fn parameter_names_in_new_source_fields_match_numbers() {
    use ComponentKind::*;
    let pulse: &[(&str, &str)] = &[
        ("v1", "0.5"),
        ("v2", "3"),
        ("td", "100u"),
        ("tr", "20u"),
        ("tf", "30u"),
        ("pw", "300u"),
        ("per", "800u"),
        ("dc", "1"),
        ("ac_mag", "2"),
        ("ac_phase", "30"),
    ];
    let ac: &[(&str, &str)] = &[
        ("dc", "1"),
        ("ac_mag", "2"),
        ("ac_phase", "30"),
        ("sin_offset", "0.5"),
        ("sin_ampl", "2"),
        ("sin_freq", "2k"),
        ("sin_delay", "100u"),
        ("sin_damping", "100"),
        ("sin_phase", "45"),
    ];
    let small: &[(&str, &str)] = &[("dc", "1"), ("ac_mag", "2"), ("ac_phase", "30")];
    // Times and values of the piecewise-linear points.
    let points = [("0.1", "0.5"), ("300u", "3"), ("1m", "1")];
    for (kind, fields) in [
        (PulseVoltageSource, pulse),
        (PulseCurrentSource, pulse),
        (AcCurrentSource, ac),
        (DcCurrentSource, &small[..1]),
        (PwlVoltageSource, small),
        (PwlCurrentSource, small),
    ] {
        for analysis in [".tran 5u 2m", ".ac dec 5 10 1k"] {
            let build = |named: bool| {
                let mut b = Builder::new();
                let params: Vec<(&str, String)> = fields
                    .iter()
                    .map(|&(key, number)| {
                        let value = if named {
                            format!("p_{key}")
                        } else {
                            number.to_owned()
                        };
                        (key, value)
                    })
                    .collect();
                let params: Vec<(&str, &str)> =
                    params.iter().map(|(k, v)| (*k, v.as_str())).collect();
                let id = b.add(kind, &["a", "0"], &params);
                let mut defines: String = fields
                    .iter()
                    .map(|(key, number)| format!(".param p_{key}={number}\n"))
                    .collect();
                if let Some(list) = b.s.component_mut(id).unwrap().params.points_mut() {
                    list.clear();
                    for (i, (time, value)) in points.into_iter().enumerate() {
                        let time = if i == 0 { "0" } else { time };
                        let name = |what: &str, number: &str| {
                            if named {
                                format!("p_{what}{i}")
                            } else {
                                number.to_owned()
                            }
                        };
                        list.push(PwlPoint::new(&name("t", time), &name("v", value)));
                        defines.push_str(&format!(".param p_t{i}={time} p_v{i}={value}\n"));
                    }
                }
                b.add(Resistor, &["a", "0"], &[]);
                b.analysis(&format!("{defines}{analysis}"))
            };
            // Expected values: ngspice-47 on the same circuit written with numbers.
            let reference = run_ok(&generate(&build(false)).unwrap().text());
            let candidate = run_ok(&generate(&build(true)).unwrap().text());
            assert_equivalent(&reference, &candidate, &format!("{kind:?} {analysis}"));
        }
    }
}

// ---------------------------------------------------------------- Feature 002, US4 (T068)

#[test]
fn controlled_and_behavioral_sources_match_hand_written_netlists() {
    use ComponentKind::*;
    for (file, kind, nodes, gain) in [
        ("vcvs.cir", Vcvs, ["out", "0", "c", "0"], "3"),
        ("vccs.cir", Vccs, ["0", "out", "c", "0"], "2m"),
    ] {
        let mut b = Builder::new();
        b.add(DcVoltageSource, &["c", "0"], &[]);
        b.add(kind, &nodes, &[("gain", gain)]);
        b.add(Resistor, &["out", "0"], &[]);
        check_kind(file, b.analysis(".dc V1 0 2 0.5"));
    }
    for (file, kind, nodes, gain) in [
        ("cccs.cir", Cccs, ["0", "out", "s", "0"], "2"),
        ("ccvs.cir", Ccvs, ["out", "0", "s", "0"], "1k"),
    ] {
        let mut b = Builder::new();
        b.add(DcVoltageSource, &["in", "0"], &[]);
        b.add(Resistor, &["in", "s"], &[]);
        b.add(kind, &nodes, &[("gain", gain)]);
        b.add(Resistor, &["out", "0"], &[]);
        check_kind(file, b.analysis(".dc V1 0 2 0.5"));
    }

    let mut b = Builder::new();
    b.add(DcVoltageSource, &["a", "0"], &[("dc", "2")]);
    b.add(DcVoltageSource, &["b", "0"], &[("dc", "4")]);
    b.add(
        BehavioralVoltageSource,
        &["out", "0"],
        &[("expr", "v(a)*v(b) + v(a,b)")],
    );
    b.add(Resistor, &["out", "0"], &[]);
    check_kind("behavioral_v.cir", b.analysis(".dc V1 0 2 0.5"));

    let mut b = Builder::new();
    b.add(DcVoltageSource, &["a", "0"], &[("dc", "2")]);
    b.add(
        BehavioralCurrentSource,
        &["0", "out"],
        &[("expr", "v(a) > 1 ? 2m : 1m")],
    );
    b.add(Resistor, &["out", "0"], &[]);
    check_kind("behavioral_i.cir", b.analysis(".dc V1 0 2 0.5"));

    let mut b = Builder::new();
    b.add(AcVoltageSource, &["in", "0"], &[("sin_ampl", "0.1")]);
    b.add(Resistor, &["in", "inv"], &[]);
    b.add(Resistor, &["inv", "out"], &[("r", "10k")]);
    b.add(OpAmp, &["0", "inv", "out"], &[]);
    check_kind("opamp.cir", b.analysis(".tran 10u 3m"));
}

#[test]
fn op_amps_follow_their_own_settings() {
    use ComponentKind::*;
    let mut b = Builder::new();
    b.add(DcVoltageSource, &["in", "0"], &[("dc", "0.1")]);
    for (inverting, out, gain) in [("a", "outa", "100k"), ("b", "outb", "10")] {
        b.add(Resistor, &["in", inverting], &[]);
        b.add(Resistor, &[inverting, out], &[("r", "10k")]);
        b.add(OpAmp, &["0", inverting, out], &[("gain", gain)]);
    }
    let rs = run_ok(&generate(&b.analysis(".op")).unwrap().text());
    // Analytical: an inverting amplifier of gain -10 (spec scenario 4.1, within 0.1 %).
    let high = op_voltage(&rs, "outa");
    assert!((high + 1.0).abs() < 1e-3, "{high}");
    // With an open-loop gain A of 10 the closed loop gain is -10 A / (A + 11) = -4.76,
    // neglecting the input and output resistances. Tolerance 1 %.
    let low = op_voltage(&rs, "outb");
    assert!((low + 0.476).abs() < 0.005, "{low}");
}

#[test]
fn behavioral_expressions_and_control_currents() {
    use ComponentKind::*;
    let mut b = Builder::new();
    b.add(DcVoltageSource, &["a", "0"], &[("dc", "2")]);
    b.add(DcVoltageSource, &["b", "0"], &[("dc", "4")]);
    b.add(
        BehavioralVoltageSource,
        &["m", "0"],
        &[("expr", "v(a)*v(b)")],
    );
    b.add(
        BehavioralCurrentSource,
        &["0", "c"],
        &[("expr", "v(a) > thr ? gm*v(a) : 0")],
    );
    b.add(Resistor, &["c", "0"], &[]);
    b.add(Resistor, &["a", "s"], &[]);
    b.add(Cccs, &["0", "f", "s", "0"], &[]);
    b.add(Resistor, &["f", "0"], &[]);
    b.add(Resistor, &["m", "0"], &[]);
    // `thr`, not `limit`, which is an ngspice function.
    let s = b.analysis(".param thr=1 gm=1.5m\n.op");
    let rs = run_ok(&generate(&s).unwrap().text());
    // Analytical values.
    assert!((op_voltage(&rs, "m") - 8.0).abs() < 1e-9);
    assert!((op_voltage(&rs, "c") - 3.0).abs() < 1e-9);
    assert!((op_voltage(&rs, "f") - 2.0).abs() < 1e-9);
    let current = real(&rs, "i(v_f1)").1[0];
    assert!((current - 2e-3).abs() < 1e-12, "{current}");
}

#[test]
fn parameter_names_in_controlled_fields_match_numbers() {
    use ComponentKind::*;
    let cases: &[(ComponentKind, &[(&str, &str)])] = &[
        (Vcvs, &[("gain", "3")]),
        (Vccs, &[("gain", "2m")]),
        (Cccs, &[("gain", "2")]),
        (Ccvs, &[("gain", "500")]),
        (OpAmp, &[("gain", "1k"), ("rin", "1meg"), ("rout", "100")]),
    ];
    for &(kind, fields) in cases {
        let build = |named: bool| {
            let mut b = Builder::new();
            b.add(DcVoltageSource, &["in", "0"], &[]);
            b.add(Resistor, &["in", "s"], &[]);
            let params: Vec<(&str, String)> = fields
                .iter()
                .map(|&(key, number)| {
                    let value = if named {
                        format!("p_{key}")
                    } else {
                        number.to_owned()
                    };
                    (key, value)
                })
                .collect();
            let params: Vec<(&str, &str)> = params.iter().map(|(k, v)| (*k, v.as_str())).collect();
            if kind == OpAmp {
                b.add(kind, &["s", "out", "out"], &params);
            } else {
                b.add(kind, &["out", "0", "s", "0"], &params);
            }
            b.add(Resistor, &["out", "0"], &[]);
            let defines: String = fields
                .iter()
                .map(|(key, number)| format!(".param p_{key}={number}\n"))
                .collect();
            b.analysis(&format!("{defines}.dc V1 0 2 0.5"))
        };
        // Expected values: ngspice-47 on the same circuit written with numbers.
        let reference = run_ok(&generate(&build(false)).unwrap().text());
        let candidate = run_ok(&generate(&build(true)).unwrap().text());
        assert_equivalent(&reference, &candidate, &format!("{kind:?}"));
    }
}

// ------------------------------------------------ Feature 003: automatic measurements (SC-004)

/// Runs `netlist` and measures `v(out)` over the whole result.
fn measured(netlist: &str) -> (Amplitude, Timing) {
    let rs = run_ok(netlist);
    let (t, v) = real(&rs, "v(out)");
    let series = Series::new(&t, &v).expect("ascending time");
    let window = Window::new(t[0], t[t.len() - 1], &series).expect("window");
    (
        amplitude(&series, window).expect("amplitude"),
        timing(&series, window).expect("timing"),
    )
}

/// Within `percent` of `expected`, or of `scale` when zero is expected.
fn within(value: f64, expected: f64, percent: f64, scale: f64) {
    let reference = if expected == 0.0 {
        scale
    } else {
        expected.abs()
    };
    assert!(
        (value - expected).abs() <= percent / 100.0 * reference,
        "{value} differs from {expected} by more than {percent} %"
    );
}

#[test]
fn measurements_of_a_simulated_sine() {
    // Analytical, 200 samples per period.
    let (a, t) = measured("sine\nV1 out 0 SIN(0 1 1k)\nR1 out 0 1k\n.tran 5u 10m 0 5u\n.end\n");
    within(a.minimum, -1.0, 0.5, 2.0);
    within(a.maximum, 1.0, 0.5, 2.0);
    within(a.peak_to_peak, 2.0, 0.5, 2.0);
    within(a.mean, 0.0, 0.5, 2.0);
    within(a.rms, std::f64::consts::FRAC_1_SQRT_2, 0.5, 2.0);
    within(t.period.unwrap(), 1e-3, 1.0, 0.0);
    within(t.frequency.unwrap(), 1000.0, 1.0, 0.0);
    within(t.duty_cycle.unwrap(), 0.5, 1.0, 0.0);
    let rise = 2.0 * 0.8f64.asin() / (std::f64::consts::TAU * 1000.0);
    within(t.rise_time.unwrap(), rise, 1.0, 0.0);
    within(t.fall_time.unwrap(), rise, 1.0, 0.0);
}

#[test]
fn measurements_of_a_simulated_pulse_train() {
    // Analytical trapezoid: 1 µs edges and 249 µs flat top in 1 ms, so a quarter of the time is
    // above the middle; the mean is 0.25 and the mean square (249 + 2/3) µs / 1 ms.
    let (a, t) = measured(
        "pulse\nV1 out 0 PULSE(0 1 0 1u 1u 249u 1m)\nR1 out 0 1k\n.tran 1u 10m 0 1u\n.end\n",
    );
    within(a.minimum, 0.0, 0.5, 1.0);
    within(a.maximum, 1.0, 0.5, 1.0);
    within(a.mean, 0.25, 0.5, 1.0);
    within(a.rms, ((249.0 + 2.0 / 3.0) * 1e-3_f64).sqrt(), 0.5, 1.0);
    within(t.period.unwrap(), 1e-3, 1.0, 0.0);
    within(t.duty_cycle.unwrap(), 0.25, 1.0, 0.0);
    within(t.rise_time.unwrap(), 0.8e-6, 1.0, 0.0);
    within(t.fall_time.unwrap(), 0.8e-6, 1.0, 0.0);
}

#[test]
fn measurements_of_a_simulated_rc_step() {
    // Analytical: τ = 100 µs, rise time τ·ln 9; over 15 τ the mean is 1 − 1/15.
    let (a, t) = measured(
        "rc\nV1 in 0 DC 1\nR1 in out 1k\nC1 out 0 100n ic=0\n.tran 0.5u 1.5m 0 0.5u uic\n.end\n",
    );
    within(a.maximum, 1.0, 0.5, 1.0);
    within(a.minimum, 0.0, 0.5, 1.0);
    within(a.mean, 1.0 - 1.0 / 15.0, 0.5, 1.0);
    within(t.rise_time.unwrap(), 100e-6 * 9f64.ln(), 1.0, 0.0);
    assert_eq!(t.period, Err(Unavailable::NoFullPeriod));
}

#[test]
fn step_measurements_of_a_simulated_rlc_circuit() {
    // Analytical: natural frequency 10 000 rad/s and damping 0.1.
    let rs = run_ok(
        "rlc\nV1 in 0 DC 1\nR1 in a 20\nL1 a out 10m ic=0\nC1 out 0 1u ic=0\n\
         .tran 2u 10m 0 2u uic\n.end\n",
    );
    let (t, v) = real(&rs, "v(out)");
    let series = Series::new(&t, &v).expect("ascending time");
    let end = t[t.len() - 1];
    let s = step(&series, Window::new(t[0], end, &series).unwrap()).expect("step");
    let root = (1.0 - 0.01_f64).sqrt();
    within(
        s.overshoot,
        (-std::f64::consts::PI * 0.1 / root).exp(),
        1.0,
        0.0,
    );
    // The 2 % settling time of the analytical response, searched on a grid of 5 ns.
    let response = |t: f64| {
        let angle = 1e4 * root * t;
        1.0 - (-1e3 * t).exp() * (angle.cos() + 0.1 / root * angle.sin())
    };
    let last = response(end);
    let settled = (0..=2_000_000)
        .rev()
        .map(|i| end * f64::from(i) / 2e6)
        .find(|&t| (response(t) - last).abs() > 0.02 * last)
        .expect("starts outside the band");
    within(s.settling_time.expect("settled"), settled, 1.0, 0.0);
}

#[test]
fn delay_and_phase_of_two_simulated_sines() {
    // Analytical: the second sine starts a quarter period later.
    let rs = run_ok(
        "pair\nV1 a 0 SIN(0 1 1k)\nV2 b 0 SIN(0 1 1k 0.25m)\nR1 a 0 1k\nR2 b 0 1k\n\
         .tran 5u 10m 0 5u\n.end\n",
    );
    let (t, a) = real(&rs, "v(a)");
    let (_, b) = real(&rs, "v(b)");
    let first = Series::new(&t, &a).unwrap();
    let second = Series::new(&t, &b).unwrap();
    let window = Window::new(t[0], t[t.len() - 1], &first).unwrap();
    let pair = delay_phase(&first, &second, window).expect("pair");
    within(pair.delay, 0.25e-3, 1.0, 0.0);
    within(pair.phase.expect("same period"), -90.0, 1.0, 0.0);
}

#[test]
fn frequency_response_of_a_simulated_rc_low_pass() {
    // Analytical: cutoff 1/(2π·1 kΩ·100 nF).
    let rs = run_ok("lp\nV1 in 0 AC 1\nR1 in out 1k\nC1 out 0 100n\n.ac dec 100 10 1meg\n.end\n");
    let plot = &rs.plots[0];
    let f = plot.scale.data.real_parts();
    let VectorData::Complex(v) = &plot.vector("v(out)").expect("v(out)").data else {
        panic!("complex");
    };
    let db: Vec<f64> = v.iter().map(|&c| to_db(c)).collect();
    let series = Series::new(&f, &db).unwrap();
    let window = Window::new(f[0], f[f.len() - 1], &series).unwrap();
    let r = response(&series, window).expect("response");
    within(
        r.upper_cutoff.expect("cutoff"),
        1.0 / (std::f64::consts::TAU * 1e-4),
        1.0,
        0.0,
    );
    assert_eq!(r.lower_cutoff, Err(Unavailable::NoCutoff));
}

// ---------------------------------------------------------------- feature 007: paintings

/// A resistor to ground with a source, and an operating point.
fn painted_divider() -> Schematic {
    let mut s = Schematic::new("painted");
    let at = |x, y| GridPoint::new(x, y);
    let source = place_component(
        &mut s,
        ComponentKind::DcVoltageSource,
        at(0, 10),
        Orientation::default(),
    );
    let resistor = place_component(
        &mut s,
        ComponentKind::Resistor,
        at(10, 5),
        Orientation::default(),
    );
    set_param(&mut s, source, "dc", Value::new("2"));
    set_param(&mut s, resistor, "r", Value::new("1k"));
    let points = |s: &Schematic, id| s.component(id).unwrap().terminal_points();
    let (v, r) = (points(&s, source), points(&s, resistor));
    add_label(&mut s, v[0], NodeName::new("top").unwrap());
    add_label(&mut s, r[0], NodeName::new("top").unwrap());
    for p in [v[1], r[1]] {
        let ground = place_component(&mut s, ComponentKind::Ground, p, Orientation::default());
        assert_eq!(points(&s, ground)[0], p);
    }
    add_text_block(&mut s, at(0, 30), ".op", TextOrigin::User);
    s
}

/// Lines across the terminals, an area over the whole circuit and an embedded picture.
fn paint(s: &mut Schematic) {
    let u = PaintPoint::from_grid;
    for component in s.components.clone() {
        let terminals = component.terminal_points();
        for t in terminals {
            let line = Shape::Line {
                a: u(t),
                b: u(t) + PaintPoint::new(100, 0),
                stroke: Stroke::default(),
            };
            add_painting(s, line).unwrap();
        }
    }
    let area = Area::new(PaintPoint::new(-100, -100), PaintPoint::new(400, 400));
    let rect = Shape::Rectangle {
        area,
        stroke: Stroke::default(),
        fill: Fill {
            enabled: true,
            ..Fill::default()
        },
    };
    add_painting(s, rect).unwrap();
    let image = Shape::Image {
        area,
        picture: Picture::new((0..20_000_u32).map(|i| i as u8).collect::<Vec<_>>()).unwrap(),
        opacity: Alpha::default(),
        keep_aspect: true,
        orientation: Orientation::default(),
    };
    add_painting(s, image).unwrap();
}

#[test]
fn paintings_change_neither_the_netlist_nor_the_results() {
    let plain = painted_divider();
    let mut painted = plain.clone();
    paint(&mut painted);
    let netlist = generate(&plain).unwrap().text();
    assert_eq!(generate(&painted).unwrap().text(), netlist);
    // Ohm's law: 2 V across 1 kΩ draws 2 mA from the source.
    let results = run_ok(&generate(&painted).unwrap().text());
    let (_, current) = real(&results, "i(v1)");
    assert!((current[0] + 2e-3).abs() < 1e-9, "{current:?}");
}

#[test]
fn a_saved_file_with_paintings_runs_with_ngspice() {
    let mut s = painted_divider();
    paint(&mut s);
    let dir = TempDir::new("painted");
    let path = dir.path().join("painted.cir");
    save(&mut Document::from_loaded(s, None), &path).unwrap();
    let out = std::process::Command::new("ngspice")
        .arg("-b")
        .arg(&path)
        .output()
        .expect("ngspice on PATH");
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(out.status.success(), "{text}");
    assert!(text.contains("v1#branch"), "{text}");
}

// ---------------------------------------------------------------- spec 011: unlabeled nodes

/// `count` resistors in series from grid x = -2 to ground, with `labels[i]` on the node left of
/// resistor `i`; the further nodes have no label. `text` goes into a text block.
fn resistor_chain(count: i32, labels: &[&str], text: &str) -> Schematic {
    let mut s = Schematic::new("chain");
    let straight = Orientation::default();
    for i in 0..count {
        let at = GridPoint::new(4 * i, 0);
        place_component(&mut s, ComponentKind::Resistor, at, straight);
    }
    let end = GridPoint::new(4 * count - 2, 0);
    place_component(&mut s, ComponentKind::Ground, end, straight);
    for (name, i) in labels.iter().zip(0..) {
        let at = GridPoint::new(4 * i - 2, 0);
        add_label(&mut s, at, NodeName::new(name).unwrap());
    }
    add_text_block(&mut s, GridPoint::new(0, 8), text, TextOrigin::User);
    s
}

/// Runs the drawing and takes the unlabeled voltages out of the results. Returns the sorted names
/// of the signals that stay, those of the first plot.
fn listed_signals(s: &Schematic, working_dir: Option<PathBuf>) -> (Vec<String>, ResultSet) {
    let netlist = generate(s).unwrap();
    let mut req = request(&netlist.text());
    req.working_dir_hint = working_dir;
    let mut handle = NgspiceSimulator::new().start(req).expect("start");
    let mut results = match wait(handle.as_mut(), Duration::from_secs(60)) {
        RunStatus::Succeeded(out) => out.results.clone().expect("results"),
        other => panic!("run failed: {other:?}\n{}", netlist.text()),
    };
    let all = results.clone();
    UnlabeledNodes::of(&netlist).remove_from(&mut results);
    (sorted_names(&results), all)
}

fn sorted_names(results: &ResultSet) -> Vec<String> {
    let mut names: Vec<String> = results.plots[0]
        .vectors
        .iter()
        .map(|v| v.name.clone())
        .collect();
    names.sort();
    names
}

#[test]
fn unlabeled_and_subcircuit_voltages_of_ngspice_are_removed() {
    let dir = TempDir::new("unlabeled");
    let include = ".subckt leaf a b\nR1 a m 1k\nR2 m b 1k\n.ends\n\
                   .subckt outer a b\nXin a b leaf\n.ends\n\
                   Xinc Vin 0 leaf\nXo Vin 0 outer\n";
    std::fs::write(dir.path().join("inner.inc"), include).unwrap();
    let text = "V1 Vin 0 DC 1\nX1 Vin out pair\nR9 out 0 1k\n\
                .subckt pair a b\nR1 a m 1k\nR2 m b 1k\n.ends\n\
                .include inner.inc\n.tran 1u 3u";
    // The node between the two drawn resistors has no label.
    let s = resistor_chain(2, &["Vin"], text);
    let (listed, all) = listed_signals(&s, Some(dir.path().to_path_buf()));
    assert_eq!(listed, ["i(v1)", "v(out)", "v(vin)"]);
    // The exact names that ngspice gave to what was removed.
    assert_eq!(
        sorted_names(&all),
        [
            "i(v1)",
            "v(n001)",
            "v(out)",
            "v(vin)",
            "v(x1.m)",
            "v(xinc.m)",
            "v(xo.xin.m)",
        ]
    );
}

#[test]
fn the_divider_lists_its_labels_its_current_and_the_script_signal() {
    // Spec 011, SC-001: the divider of the quickstart.
    let text = "V1 Vin 0 DC 1\n.tran 1u 10m\n.control\n    run\n    \
                let first_drop = v(vin) - v(vin1)\n.endc";
    let s = resistor_chain(4, &["Vin", "Vin1", "Vin2"], text);
    let (listed, _) = listed_signals(&s, None);
    assert_eq!(
        listed,
        ["first_drop", "i(v1)", "v(vin)", "v(vin1)", "v(vin2)"]
    );
}

#[test]
fn a_script_reaches_what_is_inside_a_subcircuit() {
    let text = "V1 Vin 0 DC 1\nX1 Vin 0 pair\n\
                .subckt pair a b\nV2 a s 0\nR1 s m 1k\nR2 m b 1k\n.ends\n\
                .tran 1u 3u\n.control\nsave all\nrun\n\
                let inner = v(x1.m)\nlet supply = i(v.x1.v2)\n.endc";
    let s = resistor_chain(1, &["Vin"], text);
    let (listed, all) = listed_signals(&s, None);
    for name in ["v(x1.m)", "i(v.x1.v2)"] {
        assert!(sorted_names(&all).contains(&name.to_owned()), "{name}");
    }
    assert_eq!(listed, ["i(supply)", "i(v1)", "v(inner)", "v(vin)"]);
}

/// Runs the drawing with `commands` in a control section and a subcircuit that has a source,
/// resistors and a controlled source inside. Returns what stays offered, per plot, after checking
/// that ngspice did give signals that must not be offered. The node between the two drawn
/// resistors has no label.
fn offered_per_plot(options: &str, commands: &str) -> Vec<(AnalysisKind, Vec<String>)> {
    let text = format!(
        "V1 Vin 0 DC 1 AC 1\nX1 Vin out sub\nR9 out 0 1k\n\
         .subckt sub a b\nV2 a m 0\nR1 m k 1k\nE1 k2 0 k 0 1\nR3 k2 k 1k\nR4 k b 1\n.ends\n\
         {options}\n.control\nsave all\n{commands}\n.endc"
    );
    let s = resistor_chain(2, &["Vin"], &text);
    let netlist = generate(&s).unwrap();
    let mut results = run_ok(&netlist.text());
    let inside = |name: &str| name.contains("x1.") || name == "v(n001)";
    let given = results.plots.iter().filter(|p| {
        std::iter::once(&p.scale)
            .chain(&p.vectors)
            .any(|v| inside(&v.name))
    });
    assert!(given.count() >= 2);
    let hidden = UnlabeledNodes::of(&netlist).remove_from(&mut results);
    results
        .plots
        .iter()
        .map(|plot| {
            let scale = Some(&plot.scale).filter(|v| !hidden.contains(&v.name));
            let offered: Vec<String> = scale
                .into_iter()
                .chain(&plot.vectors)
                .map(|v| v.name.clone())
                .collect();
            for name in &offered {
                assert!(!inside(name), "{}: {name} is offered", plot.name);
            }
            (plot.analysis.clone(), offered)
        })
        .collect()
}

fn has(offered: &[String], name: &str) -> bool {
    offered.iter().any(|n| n == name)
}

#[test]
fn every_analysis_hides_unlabeled_voltages_and_subcircuit_currents() {
    let plots = offered_per_plot(
        "",
        "op\ndc v1 0 1 0.5\nac dec 2 1 10\ntran 1u 3u\ntf v(out) v1",
    );
    for kind in [
        AnalysisKind::Op,
        AnalysisKind::DcSweep,
        AnalysisKind::Ac,
        AnalysisKind::Transient,
    ] {
        let (_, offered) = plots.iter().find(|(k, _)| *k == kind).expect("it ran");
        // What the user named, and the current of the source of the circuit itself.
        for name in ["v(vin)", "v(out)", "i(v1)"] {
            assert!(has(offered, name), "{kind:?}: {offered:?}");
        }
    }
    assert!(
        plots
            .iter()
            .any(|(_, offered)| has(offered, "v(v1#input_impedance)")),
        "the transfer function keeps its input impedance: {plots:?}"
    );
}

#[test]
fn saved_device_currents_inside_a_subcircuit_are_hidden() {
    // ngspice-47 cannot write the results of every analysis with `savecurrents`, so only these.
    let plots = offered_per_plot(".options savecurrents", "op\ntran 1u 3u");
    for (kind, offered) in &plots {
        assert!(has(offered, "i(@r9[i])"), "{kind:?}: {offered:?}");
    }
}

// ---------------------------------------------------------------- spec 013: compatibility modes

/// A working folder whose start-up file keeps the developer's own configuration out of a test:
/// ngspice looks there before `HOME`.
fn configured(spiceinit: &str) -> TempDir {
    assert!(
        std::env::var_os("SPICE_USERINIT_DIR").is_none(),
        "unset SPICE_USERINIT_DIR: ngspice would read that folder first"
    );
    let dir = TempDir::new("compat");
    std::fs::write(dir.path().join(".spiceinit"), spiceinit).expect("write .spiceinit");
    dir
}

/// Runs a netlist in `dir` with a compatibility mode.
fn run_in_mode(netlist: &str, dir: &TempDir, mode: CompatMode) -> std::sync::Arc<RunOutput> {
    let mut run = request(netlist);
    run.working_dir_hint = Some(dir.path().to_path_buf());
    run.compat_mode = mode;
    let mut handle = NgspiceSimulator::new().start(run).expect("start");
    match wait(handle.as_mut(), Duration::from_secs(60)) {
        RunStatus::Succeeded(out) => out,
        other => panic!("run in {mode:?} failed: {other:?}\n{netlist}"),
    }
}

/// The last line in which ngspice says which compatibility modes it selected.
fn reported_mode(log: &[LogLine]) -> &str {
    log.iter()
        .rev()
        .map(|line| line.text.trim())
        .find(|text| {
            text.contains("Compatibility modes selected:")
                || text.contains("No compatibility mode selected!")
        })
        .expect("ngspice reports the mode")
}

/// A resistor written `4K7` is 4 kΩ for ngspice and 4.7 kΩ in the LTspice modes.
const RKM: &str = "compat\nV1 a 0 DC 1\nR9 a 0 4K7\n.op\n.end\n";

#[test]
fn a_mode_changes_how_a_value_is_read() {
    let dir = configured("* test\n");
    // Ohm's law across 1 V; ngspice 47 reads the value so (spec 013, research R5).
    for (mode, ohms) in [
        (CompatMode::NotSet, 4000.0),
        (CompatMode::LtNetlist, 4700.0),
    ] {
        let out = run_in_mode(RKM, &dir, mode);
        let results = out.results.as_ref().expect("results");
        let current = results.plots[0].vector("i(v1)").expect("i(v1)");
        let amperes = current.data.real_parts()[0].abs();
        let expected = 1.0 / ohms;
        assert!(
            (amperes - expected).abs() / expected < 1e-3,
            "{mode:?}: {amperes} A, expected {expected} A"
        );
    }
}

#[test]
fn every_mode_is_the_one_ngspice_reports() {
    let dir = configured("* test\n");
    let reports = [
        "ps", "ps a", "lt", "lt a", "ps lt", "ps lt a", "hs", "hs a", "spe", "ki", "s3",
    ];
    let modes = CompatMode::ALL.into_iter().filter(|m| m.code().is_some());
    assert_eq!(modes.clone().count(), reports.len());
    for (mode, report) in modes.zip(reports) {
        let out = run_in_mode(RKM, &dir, mode);
        assert_eq!(
            reported_mode(&out.log),
            format!("Note: Compatibility modes selected: {report}"),
            "{mode:?}"
        );
    }
}

#[test]
fn the_chosen_mode_wins_and_the_other_settings_stay() {
    let config = "set ngbehavior=ps\necho kept-user-setting\n";
    let dir = configured(config);
    for (mode, report) in [(CompatMode::LtNetlist, "lt a"), (CompatMode::NotSet, "ps")] {
        let out = run_in_mode(RKM, &dir, mode);
        assert!(
            reported_mode(&out.log).ends_with(&format!(": {report}")),
            "{:?}",
            out.log
        );
        assert!(
            out.log.iter().any(|l| l.text.contains("kept-user-setting")),
            "{mode:?}: {:?}",
            out.log
        );
    }
    // Nothing is written beside the circuit, and the user's file is as it was.
    let files: Vec<_> = std::fs::read_dir(dir.path())
        .expect("list")
        .map(|entry| entry.expect("entry").file_name())
        .collect();
    assert_eq!(files, [".spiceinit"]);
    assert_eq!(
        std::fs::read_to_string(dir.path().join(".spiceinit")).expect("read"),
        config
    );
}

#[test]
fn every_mode_names_the_signals_alike() {
    let netlist = "ref\n.param rl=1k\nV1 in 0 DC 0 AC 1 PULSE(0 1 0 1n 1n 1m 2m)\n\
                   R1 in out {rl}\nC1 out 0 1u\nD1 out 0 dm\n.model dm D(IS=1n N=1.8)\n\
                   B1 b 0 V=v(out)^2\nR2 b 0 1k\n.tran 10u 1m\n.ac dec 2 10 1k\n.end\n";
    let dir = configured("* test\n");
    let names = |mode| -> Vec<(String, Vec<String>)> {
        let out = run_in_mode(netlist, &dir, mode);
        out.results
            .as_ref()
            .expect("results")
            .plots
            .iter()
            .map(|plot| {
                let mut vectors: Vec<String> =
                    plot.vectors.iter().map(|v| v.name.clone()).collect();
                vectors.sort();
                (plot.name.clone(), vectors)
            })
            .collect()
    };
    let expected = names(CompatMode::NotSet);
    assert_eq!(expected.len(), 2, "{expected:?}");
    assert!(
        expected
            .iter()
            .all(|(_, v)| v.iter().any(|n| n == "v(out)")),
        "{expected:?}"
    );
    for mode in CompatMode::ALL {
        assert_eq!(names(mode), expected, "{mode:?}");
    }
}

#[test]
fn a_running_simulation_gives_its_output_as_it_arrives() {
    let netlist = "long\nV1 a 0 SIN(0 1 1k)\nR1 a 0 1k\n.tran 1n 10\n.end\n";
    let mut handle = NgspiceSimulator::new()
        .start(request(netlist))
        .expect("start");
    let start = Instant::now();
    let mut lines = Vec::new();
    let mut progress = std::collections::BTreeSet::new();
    while progress.len() < 3 {
        assert_eq!(handle.poll(), RunStatus::Running);
        let update = handle.read_output();
        lines.extend(update.lines);
        progress.extend(update.progress);
        assert!(start.elapsed() < Duration::from_secs(30), "{progress:?}");
        std::thread::sleep(Duration::from_millis(20));
    }
    assert!(!lines.is_empty());
    handle.cancel();
    let status = wait(handle.as_mut(), Duration::from_secs(10));
    let log = &status.output().expect("output").log;
    assert!(log.len() >= lines.len());
    // Each line was given once: what was read is part of the complete log, without repeats.
    for line in &lines {
        let count = |all: &[LogLine]| all.iter().filter(|l| *l == line).count();
        assert!(count(&lines) <= count(log), "{line:?}");
    }
    assert!(
        !log.iter().any(|l| l.text.contains("Reference value")),
        "{log:?}"
    );
}

/// Feature 038: every ground symbol is node `0`.
#[test]
fn every_ground_kind_gives_the_same_operating_point() {
    for kind in ComponentKind::ALL.into_iter().filter(|k| k.is_ground()) {
        let mut b = Builder::new();
        b.ground = kind;
        b.add(
            ComponentKind::DcVoltageSource,
            &["in", "0"],
            &[("dc", "10")],
        );
        b.add(ComponentKind::Resistor, &["in", "mid"], &[("r", "3k")]);
        b.add(ComponentKind::Resistor, &["mid", "0"], &[("r", "1k")]);
        let schematic = b.analysis(".op");
        let rs = run_ok(&generate(&schematic).unwrap().text());
        let VectorData::Real(v) = &rs.plots[0].vector("v(mid)").unwrap().data else {
            panic!("v(mid) is not real");
        };
        // Analytical: 10 V × 1k / (3k + 1k).
        assert!((v[0] - 2.5).abs() < 1e-9, "{kind:?}: {}", v[0]);
    }
}
