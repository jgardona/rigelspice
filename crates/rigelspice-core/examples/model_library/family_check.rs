//! Simulating a library part in a test circuit of its family (research R5).
//!
//! The generator uses this to choose the parts to offer, and `tests/library_sim.rs` includes it
//! to check every offered part, so it depends only on the public interface of the core.

use std::fs;
use std::path::Path;
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use rigelspice_core::netlist::elements::{part_element_line, part_element_name};
use rigelspice_core::schematic::{LibraryPart, PartSymbol};

/// The longest an operating point may take.
const TIME_LIMIT: Duration = Duration::from_secs(30);

/// How a part did in its family check.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// It behaves like a part of its family.
    Pass,
    /// It simulates but does not behave like one.
    Behavior(String),
    /// ngspice gives no result.
    Error(String),
}

/// One operating point: the sources around the part, the node of every terminal and the node
/// whose voltage is read.
struct Circuit<'a> {
    designator: &'a str,
    sources: String,
    nodes: &'a [(&'a str, &'a str)],
    read: &'a str,
}

/// The netlist of a circuit around `part`.
fn netlist(part: &LibraryPart, circuit: &Circuit<'_>) -> String {
    let element = part_element_name(circuit.designator, part);
    let node = |terminal: &str| {
        circuit
            .nodes
            .iter()
            .find(|(name, _)| *name == terminal)
            .map_or_else(|| "0".to_owned(), |(_, node)| (*node).to_owned())
    };
    let line = part_element_line(&element, node, part, part.model().as_str());
    format!(
        "family check\n{}\n{line}\n{}\n.control\nop\nprint v({})\nquit\n.endc\n.end\n",
        circuit.sources,
        part.definition().join("\n"),
        circuit.read
    )
}

/// Runs a netlist in `dir` and returns the voltage it prints.
fn simulate(ngspice: &Path, dir: &Path, tag: &str, text: &str, read: &str) -> Result<f64, String> {
    let input = dir.join(format!("{tag}.cir"));
    let output = dir.join(format!("{tag}.out"));
    let home = dir.join("home");
    fs::create_dir_all(&home).map_err(|e| e.to_string())?;
    fs::write(&input, text).map_err(|e| e.to_string())?;
    let log = fs::File::create(&output).map_err(|e| e.to_string())?;
    let errors = log.try_clone().map_err(|e| e.to_string())?;
    let mut child = Command::new(ngspice)
        .arg("-b")
        .arg(&input)
        .current_dir(dir)
        .env("HOME", &home)
        .stdin(Stdio::null())
        .stdout(log)
        .stderr(errors)
        .spawn()
        .map_err(|e| format!("cannot run ngspice: {e}"))?;
    let started = Instant::now();
    while child.try_wait().map_err(|e| e.to_string())?.is_none() {
        if started.elapsed() > TIME_LIMIT {
            // The result is a failure either way.
            let _ = child.kill();
            let _ = child.wait();
            return Err("time limit".to_owned());
        }
        thread::sleep(Duration::from_millis(5));
    }
    let said = fs::read(&output).map_err(|e| e.to_string())?;
    let said = String::from_utf8_lossy(&said);
    let wanted = format!("v({read}) = ");
    said.lines()
        .find_map(|l| l.strip_prefix(&wanted)?.trim().parse().ok())
        .ok_or_else(|| {
            let problems: Vec<&str> = said
                .lines()
                .filter(|l| {
                    let l = l.to_ascii_lowercase();
                    ["error", "fail", "unknown", "singular", "aborted"]
                        .iter()
                        .any(|w| l.contains(w))
                })
                .map(str::trim)
                .take(2)
                .collect();
            if problems.is_empty() {
                "no result".to_owned()
            } else {
                problems.join("; ")
            }
        })
}

/// Checks `part` with the program `ngspice`, writing its files into `dir`. `tag` names them, so
/// that parts may be checked side by side.
pub fn check(part: &LibraryPart, ngspice: &Path, dir: &Path, tag: &str) -> Outcome {
    match measure(part, ngspice, dir, tag) {
        Ok(None) => Outcome::Pass,
        Ok(Some(behavior)) => Outcome::Behavior(behavior),
        Err(error) => Outcome::Error(error),
    }
}

/// `None` when the part behaves, otherwise what it did.
fn measure(
    part: &LibraryPart,
    ngspice: &Path,
    dir: &Path,
    tag: &str,
) -> Result<Option<String>, String> {
    let run = |step: &str, circuit: Circuit<'_>| {
        let text = netlist(part, &circuit);
        simulate(ngspice, dir, &format!("{tag}{step}"), &text, circuit.read)
    };
    let sign = match part.symbol() {
        PartSymbol::Pnp | PartSymbol::Pmos | PartSymbol::Pjf => -1.0,
        _ => 1.0,
    };
    Ok(match part.symbol() {
        PartSymbol::Diode | PartSymbol::Zener | PartSymbol::Schottky | PartSymbol::Led => {
            let at = |step: &str, volts: i32| {
                run(
                    step,
                    Circuit {
                        designator: "D1",
                        sources: format!("V1 s 0 {volts}\nR1 s a 1k"),
                        nodes: &[("a", "a"), ("k", "0")],
                        read: "a",
                    },
                )
            };
            let forward = at("f", 5)?;
            let reverse = at("r", -1)?;
            let conducts = forward > 0.02 && forward < 4.8;
            (!(conducts && reverse < -0.8))
                .then(|| format!("{forward} V forward, {reverse} V reverse"))
        }
        PartSymbol::Npn | PartSymbol::Pnp => {
            let at = |step: &str, base: &str| {
                let current = if sign > 0.0 {
                    format!("I1 0 b {base}")
                } else {
                    format!("I1 b 0 {base}")
                };
                run(
                    step,
                    Circuit {
                        designator: "Q1",
                        sources: format!("V1 s 0 {}\nR1 s c 100\n{current}", 5.0 * sign),
                        nodes: &[("c", "c"), ("b", "b"), ("e", "0")],
                        read: "c",
                    },
                )
            };
            let on = at("n", "1m")? * sign;
            let off = at("o", "0")? * sign;
            let gain = (5.0 - on) / 100.0 / 1e-3;
            (!(gain > 3.0 && off > 4.0)).then(|| format!("gain {gain:.3}, {off} V when off"))
        }
        PartSymbol::Nmos | PartSymbol::Pmos => {
            let at = |step: &str, gate: f64| {
                run(
                    step,
                    Circuit {
                        designator: "M1",
                        sources: format!(
                            "V1 s 0 {}\nR1 s d 1k\nV2 g 0 {}",
                            5.0 * sign,
                            gate * sign
                        ),
                        nodes: &[("d", "d"), ("g", "g"), ("s", "0")],
                        read: "d",
                    },
                )
            };
            let on = at("n", 20.0)? * sign;
            let off = at("o", -20.0)? * sign;
            (!(on < 2.5 && off > 4.5)).then(|| format!("{on} V when on, {off} V when off"))
        }
        PartSymbol::Njf | PartSymbol::Pjf => {
            // A junction FET conducts with the gate at the source and is off with the gate far
            // below it (n-channel) or above it (p-channel).
            let at = |step: &str, gate: f64| {
                run(
                    step,
                    Circuit {
                        designator: "J1",
                        sources: format!(
                            "V1 s 0 {}\nR1 s d 1k\nV2 g 0 {}",
                            5.0 * sign,
                            gate * sign
                        ),
                        nodes: &[("d", "d"), ("g", "g"), ("s", "0")],
                        read: "d",
                    },
                )
            };
            let on = at("n", 0.0)? * sign;
            let off = at("o", -20.0)? * sign;
            (!(on < 2.5 && off > 4.5)).then(|| format!("{on} V when on, {off} V when off"))
        }
        PartSymbol::OpAmp => {
            let out = run(
                "",
                Circuit {
                    designator: "X1",
                    sources: "V1 vp 0 15\nV2 vn 0 -15\nV3 inp 0 1\nR1 out 0 10k".to_owned(),
                    nodes: &[
                        ("inp", "inp"),
                        ("inn", "out"),
                        ("vp", "vp"),
                        ("vn", "vn"),
                        ("out", "out"),
                    ],
                    read: "out",
                },
            )?;
            ((out - 1.0).abs() > 0.05).then(|| format!("follower output {out} V for 1 V"))
        }
    })
}
