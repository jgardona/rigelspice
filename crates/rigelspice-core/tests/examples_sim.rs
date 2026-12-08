//! Feature 009: every example simulates, in RigelSpice and with ngspice alone, and gives the
//! results of the original (rules E12 to E15 of
//! specs/009-qucs-ngspice-examples/contracts/examples.md).
//!
//! The expected values in `tests/data/examples/checkpoints.json` come from ngspice-47 runs of
//! the netlists that Qucs-S 26.1.1 exports for the source schematics; each entry names the signal
//! or expression of that run in `origin`.

#![cfg(feature = "ngspice-tests")]

mod common;
#[path = "common/example_rules.rs"]
mod example_rules;

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread::{scope, sleep};
use std::time::{Duration, Instant};

use common::{TempDir, data_text};
use example_rules::{examples, repository_examples};
use rigelspice_core::document::io::load;
use rigelspice_core::measure::{Series, Window, amplitude, interpolate, timing};
use rigelspice_core::netlist::{Netlist, generate};
use rigelspice_core::signal::unlabeled::UnlabeledNodes;
use rigelspice_core::sim::ngspice::NgspiceSimulator;
use rigelspice_core::sim::{
    LogLine, PlotData, Quantity, ResultSet, RunRequest, RunStatus, Simulator, Stream, Vector,
    VectorData,
};
use serde_json::Value as Json;

/// The longest an example may simulate (SC-006).
const LIMIT: Duration = Duration::from_secs(30);

/// How many examples are simulated at a time.
const WORKERS: usize = 4;

/// The accepted relative difference from the reference value (feature 009 SC-003, and feature
/// 014 SC-003 for circuits of resistors, capacitors, inductors and independent sources).
const TOLERANCE: f64 = 0.01;

/// The accepted difference for circuits with other parts (feature 014 SC-003), which a
/// checkpoint has to state.
const WIDE_TOLERANCE: f64 = 0.05;

// ---------------------------------------------------------------- checkpoints

/// What a checkpoint reads from a signal.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Measure {
    /// The value at a position of the scale.
    At(f64),
    Max,
    Min,
    PeakToPeak,
    Frequency,
}

/// One expected result of an example.
#[derive(Clone, Debug, PartialEq)]
struct Checkpoint {
    example: String,
    plot: String,
    signal: String,
    measure: Measure,
    expected: f64,
    floor: f64,
    tolerance: f64,
    origin: String,
}

fn checkpoint(v: &Json) -> Result<Checkpoint, String> {
    let text = |key: &str| {
        v.get(key)
            .and_then(Json::as_str)
            .filter(|s| !s.is_empty())
            .map(str::to_owned)
            .ok_or_else(|| format!("`{key}` is missing in {v}"))
    };
    let number = |key: &str| {
        v.get(key)
            .and_then(Json::as_f64)
            .ok_or_else(|| format!("`{key}` is missing in {v}"))
    };
    let measure = match text("measure")?.as_str() {
        "at" => Measure::At(number("x")?),
        "max" => Measure::Max,
        "min" => Measure::Min,
        "peak_to_peak" => Measure::PeakToPeak,
        "frequency" => Measure::Frequency,
        other => return Err(format!("unknown measure `{other}`")),
    };
    let tolerance = match v.get("tolerance") {
        None => TOLERANCE,
        Some(t) => t
            .as_f64()
            .filter(|t| *t == TOLERANCE || *t == WIDE_TOLERANCE)
            .ok_or_else(|| format!("`tolerance` is neither 0.01 nor 0.05 in {v}"))?,
    };
    Ok(Checkpoint {
        example: text("example")?,
        plot: text("plot")?,
        signal: text("signal")?,
        measure,
        expected: number("expected")?,
        floor: v.get("floor").and_then(Json::as_f64).unwrap_or(0.0),
        tolerance,
        origin: text("origin")?,
    })
}

fn checkpoints() -> Vec<Checkpoint> {
    let json: Json = serde_json::from_str(&data_text("examples/checkpoints.json"))
        .expect("checkpoints.json is JSON");
    json.as_array()
        .expect("checkpoints.json is a list")
        .iter()
        .map(|v| checkpoint(v).unwrap_or_else(|e| panic!("{e}")))
        .collect()
}

/// The signal of a checkpoint and its plot: the first plot of that name that has the signal.
fn find<'a>(results: &'a ResultSet, c: &Checkpoint) -> Option<(&'a PlotData, &'a Vector)> {
    results
        .plots
        .iter()
        .filter(|p| p.name.trim().eq_ignore_ascii_case(&c.plot))
        .find_map(|p| {
            std::iter::once(&p.scale)
                .chain(&p.vectors)
                .find(|v| v.name.eq_ignore_ascii_case(&c.signal))
                .map(|v| (p, v))
        })
}

/// The values of a signal; the magnitude of complex data.
fn values(data: &VectorData) -> Vec<f64> {
    match data {
        VectorData::Real(v) => v.clone(),
        VectorData::Complex(v) => v.iter().map(|c| c.abs()).collect(),
    }
}

/// Reads `measure` from the samples `ys` over `xs`.
fn read(measure: Measure, xs: &[f64], ys: &[f64]) -> Result<f64, String> {
    // A single point, as of an operating point, has one value wherever it is read.
    if let (Measure::At(_), [only]) = (measure, ys) {
        return Ok(*only);
    }
    if let Measure::At(x) = measure {
        return interpolate(xs, ys, x).ok_or_else(|| format!("no value at {x}"));
    }
    let series = Series::new(xs, ys).ok_or("the scale does not ascend")?;
    let (Some(&first), Some(&last)) = (xs.first(), xs.last()) else {
        return Err("no samples".to_owned());
    };
    let window = Window::new(first, last, &series).map_err(|e| e.to_string())?;
    let amplitude = || amplitude(&series, window).map_err(|e| e.to_string());
    match measure {
        Measure::Max => Ok(amplitude()?.maximum),
        Measure::Min => Ok(amplitude()?.minimum),
        Measure::PeakToPeak => Ok(amplitude()?.peak_to_peak),
        Measure::Frequency => timing(&series, window)
            .and_then(|t| t.frequency)
            .map_err(|e| e.to_string()),
        Measure::At(_) => unreachable!("read above"),
    }
}

fn passes(actual: f64, expected: f64, tolerance: f64, floor: f64) -> bool {
    (actual - expected).abs() <= (tolerance * expected.abs()).max(floor)
}

/// Checks one checkpoint against the results (E15).
fn check_point(results: &ResultSet, c: &Checkpoint) -> Result<(), String> {
    let label = format!("E15: {} of `{}` ({})", c.signal, c.plot, c.origin);
    let (plot, vector) = find(results, c).ok_or_else(|| {
        let names: Vec<&str> = results.plots.iter().map(|p| p.name.as_str()).collect();
        format!("{label}: no such signal; the plots are {names:?}")
    })?;
    let xs = plot.scale.data.real_parts();
    let actual =
        read(c.measure, &xs, &values(&vector.data)).map_err(|e| format!("{label}: {e}"))?;
    if passes(actual, c.expected, c.tolerance, c.floor) {
        Ok(())
    } else {
        Err(format!(
            "{label}: {:?} is {actual:e}, expected {:e}",
            c.measure, c.expected
        ))
    }
}

// ---------------------------------------------------------------- runs

/// Whether a message of ngspice reports a failure (E14). ngspice exits with success even after a
/// misspelled command, so the messages must be read.
fn is_failure(line: &str) -> bool {
    let log = LogLine {
        stream: Stream::Stdout,
        text: line.to_owned(),
    };
    let lower = line.to_ascii_lowercase();
    log.is_error()
        || ["no such", "aborted", "not available"]
            .iter()
            .any(|word| lower.contains(word))
}

fn failures_in<'a>(lines: impl Iterator<Item = &'a str>, run: &str) -> Vec<String> {
    lines
        .filter(|l| is_failure(l))
        .map(|l| format!("E14: {run}: {}", l.trim()))
        .collect()
}

/// Runs the circuit the way the application does (E12, E14, E15).
fn run_in_rigelspice(path: &Path, expected: &[Checkpoint]) -> Vec<String> {
    let netlist = match load(path)
        .map_err(|e| e.to_string())
        .and_then(|l| generate(&l.document.schematic).map_err(|e| e.to_string()))
    {
        Ok(netlist) => netlist.text(),
        Err(e) => return vec![format!("E12: {e}")],
    };
    let dir = TempDir::new("run");
    let handle = NgspiceSimulator::new().start(RunRequest {
        netlist,
        working_dir_hint: Some(dir.path().to_path_buf()),
        ngspice_path: None,
        compat_mode: Default::default(),
    });
    let mut handle = match handle {
        Ok(handle) => handle,
        Err(e) => return vec![format!("E12: {e}")],
    };
    let start = Instant::now();
    let status = loop {
        let status = handle.poll();
        if status.is_terminal() {
            break status;
        }
        if start.elapsed() > LIMIT {
            handle.cancel();
            return vec![format!("E12: not finished after {LIMIT:?}")];
        }
        sleep(Duration::from_millis(10));
    };
    let mut failures = Vec::new();
    if let Some(output) = status.output() {
        failures.extend(failures_in(
            output.log.iter().map(|l| l.text.as_str()),
            "RigelSpice",
        ));
    }
    match &status {
        RunStatus::Succeeded(output) => match &output.results {
            Some(results) => failures.extend(
                expected
                    .iter()
                    .filter_map(|c| check_point(results, c).err()),
            ),
            None => failures.push("E12: no results".to_owned()),
        },
        RunStatus::Failed(_, e) => failures.push(format!("E12: {e}")),
        other => failures.push(format!("E12: {other:?}")),
    }
    if fs::read_dir(dir.path()).is_ok_and(|mut entries| entries.next().is_some()) {
        failures.push("E12: the run wrote files into the circuit's folder".to_owned());
    }
    failures
}

/// Runs `ngspice -b` on the file itself (E13, E14).
fn run_with_ngspice(path: &Path) -> Vec<String> {
    let dir = TempDir::new("standalone");
    let log = dir.path().join("log.txt");
    let started = fs::File::create(&log).and_then(|out| {
        let path = fs::canonicalize(path)?;
        Command::new("ngspice")
            .arg("-b")
            .arg(path)
            .current_dir(dir.path())
            .stdin(Stdio::null())
            .stderr(out.try_clone()?)
            .stdout(out)
            .spawn()
    });
    let mut child = match started {
        Ok(child) => child,
        Err(e) => return vec![format!("E13: {e}")],
    };
    let start = Instant::now();
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) if start.elapsed() <= LIMIT => sleep(Duration::from_millis(10)),
            outcome => {
                let _ = child.kill();
                let _ = child.wait();
                return vec![format!("E13: not finished: {outcome:?}")];
            }
        }
    };
    let text = String::from_utf8_lossy(&fs::read(&log).unwrap_or_default()).into_owned();
    let mut failures = failures_in(text.lines(), "ngspice -b");
    if !status.success() {
        failures.push(format!("E13: ngspice -b ended with {status}"));
    }
    failures
}

/// Every broken simulation rule of one example, each message naming the file.
fn check_simulation(root: &Path, file: &str, all: &[Checkpoint]) -> Vec<String> {
    let path = root.join(file);
    let expected: Vec<Checkpoint> = all.iter().filter(|c| c.example == file).cloned().collect();
    run_in_rigelspice(&path, &expected)
        .into_iter()
        .chain(run_with_ngspice(&path))
        .map(|failure| format!("{file}: {failure}"))
        .collect()
}

/// Rule I5: every example has a checkpoint, and every checkpoint names an example.
fn check_coverage(files: &[String], all: &[Checkpoint]) -> Vec<String> {
    let unchecked = files
        .iter()
        .filter(|f| !all.iter().any(|c| c.example == **f))
        .map(|f| format!("{f}: I5: has no checkpoint"));
    let unknown = all
        .iter()
        .filter(|c| !files.contains(&c.example))
        .map(|c| format!("{}: I5: a checkpoint names no example", c.example));
    unchecked.chain(unknown).collect()
}

#[test]
fn every_example_has_checkpoints() {
    let failures = check_coverage(&examples(&repository_examples()), &checkpoints());
    assert!(failures.is_empty(), "\n{}", failures.join("\n"));
}

#[test]
fn every_example_simulates_and_matches_the_original() {
    let root = repository_examples();
    let files = examples(&root);
    assert!(!files.is_empty(), "there is no example");
    let expected = checkpoints();
    let failures = in_parallel(&files, |file| check_simulation(&root, file, &expected));
    assert!(failures.is_empty(), "\n{}", failures.join("\n"));
}

/// Runs `check` on every file, [`WORKERS`] files at a time, and returns the failures in the
/// order of the files.
fn in_parallel(files: &[String], check: impl Fn(&str) -> Vec<String> + Sync) -> Vec<String> {
    let next = AtomicUsize::new(0);
    let found = Mutex::new(BTreeMap::new());
    scope(|threads| {
        for _ in 0..WORKERS {
            threads.spawn(|| {
                loop {
                    let index = next.fetch_add(1, Ordering::Relaxed);
                    let Some(file) = files.get(index) else {
                        break;
                    };
                    let failures = check(file);
                    found
                        .lock()
                        .expect("no worker panicked while it held the lock")
                        .insert(index, failures);
                }
            });
        }
    });
    let found = found.into_inner().expect("every worker ended");
    found.into_values().flatten().collect()
}

#[test]
fn every_file_is_checked_and_the_failures_keep_their_order() {
    let files: Vec<String> = (0..50).map(|i| format!("{i:02}")).collect();
    let failures = in_parallel(&files, |file| vec![format!("{file}: broken")]);
    let expected: Vec<String> = files.iter().map(|f| format!("{f}: broken")).collect();
    assert_eq!(failures, expected);
    assert!(in_parallel(&[], |_| vec!["never".to_owned()]).is_empty());
}

// ---------------------------------------------------------------- spec 011: listed signals

/// Simulates the circuit of `path` as the application does.
fn simulate(path: &Path) -> Result<(Netlist, ResultSet), String> {
    let loaded = load(path).map_err(|e| e.to_string())?;
    let netlist = generate(&loaded.document.schematic).map_err(|e| e.to_string())?;
    let dir = TempDir::new("listed");
    let mut handle = NgspiceSimulator::new()
        .start(RunRequest {
            netlist: netlist.text(),
            working_dir_hint: Some(dir.path().to_path_buf()),
            ngspice_path: None,
            compat_mode: Default::default(),
        })
        .map_err(|e| e.to_string())?;
    let start = Instant::now();
    loop {
        match handle.poll() {
            RunStatus::Succeeded(out) => {
                let results = out.results.clone().ok_or("no results")?;
                return Ok((netlist, results));
            }
            RunStatus::Running if start.elapsed() < LIMIT => sleep(Duration::from_millis(10)),
            other => return Err(format!("{other:?}")),
        }
    }
}

/// What is wrong with the signals that stay offered when `netlist` gave `results` (SC-002), and
/// how many were hidden.
fn check_listed(netlist: &Netlist, results: &ResultSet) -> (Vec<String>, usize) {
    let lower = |names: &[String]| -> Vec<String> {
        names.iter().map(|n| n.to_ascii_lowercase()).collect()
    };
    let generated = lower(&netlist.generated_nodes);
    let labeled = lower(&netlist.labeled_nodes);
    // Whether a signal is one that must not be offered: the voltage of a generated node, of a
    // node inside a subcircuit or of an internal node of a device such as a transmission line
    // (`t1#int1`), or a current inside a subcircuit.
    let unwanted = |v: &Vector| -> bool {
        let name = v.name.to_ascii_lowercase();
        let of = |prefix: &str| name.strip_prefix(prefix)?.strip_suffix(')');
        match v.quantity {
            Quantity::Voltage => of("v(").is_some_and(|n| {
                !labeled.iter().any(|l| l == n)
                    && (generated.iter().any(|g| g == n)
                        || (n.starts_with('x') && n.contains('.'))
                        || (n.contains('#') && !n.ends_with("_impedance")))
            }),
            Quantity::Current => of("i(").is_some_and(|element| {
                let parts: Vec<&str> = element.split('.').collect();
                parts.len() > 2 && parts[1].starts_with('x')
            }),
            _ => false,
        }
    };
    let mut listed = results.clone();
    let hidden = UnlabeledNodes::of(netlist).remove_from(&mut listed);
    let mut failures = Vec::new();
    let mut removed = 0;
    for (all, kept) in results.plots.iter().zip(&listed.plots) {
        let mut check = |v: &Vector, stays: bool| {
            removed += usize::from(!stays);
            if stays == unwanted(v) {
                let what = if stays { "is listed" } else { "is hidden" };
                failures.push(format!("{}: {} {what}", all.name, v.name));
            }
        };
        // The first signal of an operating point is stored as its scale.
        if all.is_operating_point() {
            check(&all.scale, !hidden.contains(&all.scale.name));
        }
        for v in &all.vectors {
            check(v, kept.vector(&v.name).is_some());
        }
    }
    (failures, removed)
}

#[test]
fn only_what_is_not_offered_leaves_the_results_of_the_examples() {
    let root = repository_examples();
    let manual = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/manual/examples");
    let paths: Vec<_> = [root, manual]
        .iter()
        .flat_map(|folder| examples(folder).into_iter().map(|file| folder.join(file)))
        .collect();
    assert!(paths.len() > 3, "there are too few examples");
    let mut failures = Vec::new();
    let mut removed = 0;
    for path in &paths {
        match simulate(path) {
            Ok((netlist, results)) => {
                let (wrong, count) = check_listed(&netlist, &results);
                removed += count;
                failures.extend(wrong.iter().map(|w| format!("{}: {w}", path.display())));
            }
            Err(e) => failures.push(format!("{}: {e}", path.display())),
        }
    }
    assert!(failures.is_empty(), "\n{}", failures.join("\n"));
    assert!(removed > 0, "the examples have unlabeled voltages");
}

// ---------------------------------------------------------------- the checks themselves

#[test]
fn values_pass_within_the_tolerance_or_the_floor() {
    assert!(passes(1.009, 1.0, TOLERANCE, 0.0));
    assert!(passes(-1.009, -1.0, TOLERANCE, 0.0));
    assert!(!passes(1.011, 1.0, TOLERANCE, 0.0));
    assert!(passes(1.049, 1.0, WIDE_TOLERANCE, 0.0));
    assert!(!passes(1.051, 1.0, WIDE_TOLERANCE, 0.0));
    assert!(passes(1e-9, 0.0, TOLERANCE, 1e-8));
    assert!(!passes(1e-7, 0.0, TOLERANCE, 1e-8));
    assert!(!passes(f64::NAN, 1.0, TOLERANCE, 0.0));
}

#[test]
fn a_checkpoint_states_one_of_two_tolerances() {
    let with = |tolerance: Option<Json>| {
        let mut v = serde_json::json!({
            "example": "a.cir", "plot": "operating point", "signal": "v(out)", "measure": "max",
            "expected": 1.0, "origin": "v(out)"
        });
        if let Some(t) = tolerance {
            v["tolerance"] = t;
        }
        checkpoint(&v).map(|c| c.tolerance)
    };
    assert_eq!(with(None), Ok(TOLERANCE));
    assert_eq!(with(Some(0.01.into())), Ok(TOLERANCE));
    assert_eq!(with(Some(0.05.into())), Ok(WIDE_TOLERANCE));
    for bad in [Json::from(0.1), Json::from(0.0), Json::from("0.05")] {
        assert!(with(Some(bad.clone())).is_err(), "{bad}");
    }
}

#[test]
fn each_measure_reads_its_value() {
    let xs: Vec<f64> = (0..=400).map(|i| f64::from(i) / 100.0).collect();
    let ys: Vec<f64> = xs
        .iter()
        .map(|x| 1.0 + 2.0 * (std::f64::consts::TAU * x).sin())
        .collect();
    let value = |m| read(m, &xs, &ys).expect("a value");
    // Analytical values of the sine 1 + 2·sin(2πx).
    assert!(passes(value(Measure::At(0.25)), 3.0, TOLERANCE, 0.0));
    assert!(passes(value(Measure::Max), 3.0, TOLERANCE, 0.0));
    assert!(passes(value(Measure::Min), -1.0, TOLERANCE, 0.0));
    assert!(passes(value(Measure::PeakToPeak), 4.0, TOLERANCE, 0.0));
    assert!(passes(value(Measure::Frequency), 1.0, TOLERANCE, 0.0));
    assert!(read(Measure::At(5.0), &xs, &ys).is_err());
    assert_eq!(read(Measure::At(7.0), &[0.0], &[2.5]), Ok(2.5));
}

#[test]
fn a_checkpoint_needs_its_fields() {
    let full = serde_json::json!({
        "example": "a.cir", "plot": "ac analysis", "signal": "v(out)", "measure": "at",
        "x": 10.0, "expected": 1.0, "origin": "v(out)"
    });
    assert_eq!(checkpoint(&full).map(|c| c.measure), Ok(Measure::At(10.0)));
    for key in [
        "example", "plot", "signal", "measure", "x", "expected", "origin",
    ] {
        let mut part = full.clone();
        part.as_object_mut().expect("an object").remove(key);
        assert!(checkpoint(&part).is_err(), "{key}");
    }
}

#[test]
fn messages_of_failures_are_recognized() {
    for line in [
        "Error: no such plot named h2",
        "bogus: no such command available in ngspice",
        "tran simulation(s) aborted",
        "Warning from checkvalid: vector h2.out is not available or has zero length.",
    ] {
        assert!(is_failure(line), "{line}");
    }
    assert!(!is_failure("Warning: singular matrix:  check node source"));
    assert!(!is_failure("Note: No compatibility mode selected!"));
}

// ---------------------------------------------------------------- damage

/// A copy of one example of the repository in a folder of its own, changed by `change`.
fn damaged(file: &str, change: impl Fn(String) -> String) -> TempDir {
    let text = fs::read_to_string(repository_examples().join(file)).expect("the example");
    let dir = TempDir::new("damaged");
    let name = dir.path().join(file);
    fs::create_dir_all(name.parent().expect("a folder")).expect("create the folder");
    fs::write(name, change(text)).expect("write the copy");
    dir
}

const SAMPLE: &str = "general-electronics/schmitt-trigger.cir";

#[test]
fn a_misspelled_command_is_reported_with_the_file() {
    let dir = damaged(SAMPLE, |text| text.replace("  tran ", "  trna "));
    let failures = check_simulation(dir.path(), SAMPLE, &checkpoints());
    assert!(
        failures
            .iter()
            .any(|f| f.starts_with(SAMPLE) && f.contains("no such")),
        "{failures:?}"
    );
}

#[test]
fn another_result_is_reported_with_the_file() {
    let dir = damaged(SAMPLE, |text| text);
    let mut expected = checkpoints();
    for c in &mut expected {
        c.expected = c.expected * 2.0 + 1.0;
    }
    let failures = check_simulation(dir.path(), SAMPLE, &expected);
    assert!(
        !failures.is_empty()
            && failures
                .iter()
                .all(|f| f.starts_with(SAMPLE) && f.contains("E15")),
        "{failures:?}"
    );
}

#[test]
fn an_example_without_a_checkpoint_and_a_checkpoint_without_an_example_break_i5() {
    let all = checkpoints();
    let files = vec!["devices/new.cir".to_owned()];
    let failures = check_coverage(&files, &all[..1]);
    assert_eq!(failures.len(), 2, "{failures:?}");
    assert!(failures[0].starts_with("devices/new.cir: I5:"));
    assert!(failures[1].starts_with(&format!("{}: I5:", all[0].example)));
}

// ---------------------------------------------------------------- decibel signals

/// Regression for the double decibel: `let av = db(...)` reaches the results typed as decibels,
/// with the value that ngspice computed, so that the plot can draw it as it is.
#[test]
fn the_gain_of_the_follower_example_is_typed_as_decibels() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/general-electronics");
    let (_, results) = simulate(&root.join("2n3904-follower.cir")).expect("the example runs");
    let ac = results
        .plots
        .iter()
        .find(|p| p.analysis == rigelspice_core::sim::AnalysisKind::Ac)
        .expect("an AC plot");
    let av = ac.vectors.iter().find(|v| v.name == "av").expect("av");
    assert_eq!(
        rigelspice_core::signal::unit::Unit::from(&av.quantity),
        rigelspice_core::signal::unit::Unit::Decibel
    );
    let VectorData::Complex(values) = &av.data else {
        panic!("AC vectors are complex");
    };
    // Analytical: C3 (10 uF) with R4 || R3 (3.33 k) is a high-pass at 4.8 Hz, so the gain of the
    // follower is -13.9 dB at 1 Hz (Qucs-S shows the same) and about 0 dB far above it.
    assert!((values[0].re + 13.9).abs() < 0.3, "{}", values[0].re);
    assert!(values[values.len() / 2].re.abs() < 0.2);
}

/// The `fft` command makes a plot named Spectrum, which is a frequency-domain plot of its own.
#[test]
fn the_fft_command_makes_a_spectrum_plot() {
    let dir = TempDir::new("fft");
    let netlist = "fft\nV1 in 0 SIN(0 1 1k)\nR1 in 0 1k\n.control\n\
                   tran 10u 10m\nlinearize v(in)\nfft v(in)\n.endc\n.end\n";
    let mut handle = NgspiceSimulator::new()
        .start(RunRequest {
            netlist: netlist.to_owned(),
            working_dir_hint: Some(dir.path().to_path_buf()),
            ngspice_path: None,
            compat_mode: Default::default(),
        })
        .expect("starts");
    let start = Instant::now();
    let results = loop {
        match handle.poll() {
            RunStatus::Succeeded(out) => break out.results.clone().expect("results"),
            RunStatus::Running if start.elapsed() < LIMIT => sleep(Duration::from_millis(10)),
            other => panic!("{other:?}"),
        }
    };
    let spectrum = results
        .plots
        .iter()
        .find(|p| p.analysis == rigelspice_core::sim::AnalysisKind::Spectrum)
        .expect("a Spectrum plot");
    assert!(matches!(spectrum.scale.data, VectorData::Complex(_)));
}
