//! Shared support for the tests of the bundled model library (feature 036).

#![allow(dead_code)] // Each test file uses a different part of this module.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

/// The bundled library at the repository root.
pub fn models() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../models")
}

/// One row of `REPORT.csv`.
#[derive(Clone, Debug)]
pub struct Row {
    pub source: String,
    pub part: String,
    pub kind: String,
    pub outcome: String,
    pub category: String,
    pub mode: String,
    pub reason: String,
}

/// Splits one CSV line with RFC 4180 quoting.
fn fields(line: &str) -> Vec<String> {
    let mut out = vec![String::new()];
    let mut quoted = false;
    let mut chars = line.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '"' if quoted && chars.peek() == Some(&'"') => {
                chars.next();
                out.last_mut().unwrap().push('"');
            }
            '"' => quoted = !quoted,
            ',' if !quoted => out.push(String::new()),
            _ => out.last_mut().unwrap().push(c),
        }
    }
    out
}

/// The rows of `models/REPORT.csv`, after checking its header.
pub fn report() -> Vec<Row> {
    let text = fs::read_to_string(models().join("REPORT.csv")).expect("models/REPORT.csv");
    let mut lines = text.lines();
    assert_eq!(
        lines.next(),
        Some("source,part,kind,outcome,category,mode,corrections,rule,reason")
    );
    lines
        .map(|l| {
            let f = fields(l);
            assert_eq!(f.len(), 9, "{l}");
            Row {
                source: f[0].clone(),
                part: f[1].clone(),
                kind: f[2].clone(),
                outcome: f[3].clone(),
                category: f[4].clone(),
                mode: f[5].clone(),
                reason: f[8].clone(),
            }
        })
        .collect()
}

/// Every `.lib` file of the bundled library, sorted.
pub fn files() -> Vec<PathBuf> {
    fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
        for entry in fs::read_dir(dir).expect("readable folder").flatten() {
            let p = entry.path();
            if p.is_dir() {
                walk(&p, out);
            } else if p.extension().is_some_and(|e| e == "lib") {
                out.push(p);
            }
        }
    }
    let mut out = Vec::new();
    walk(&models(), &mut out);
    out.sort();
    out
}

/// The value after `* <label>: ` in the header of a bundled file.
pub fn header(text: &str, label: &str) -> Option<String> {
    let prefix = format!("* {label}: ");
    text.lines()
        .take_while(|l| l.starts_with('*'))
        .find_map(|l| l.strip_prefix(&prefix).map(str::to_owned))
}

/// The elements of the tool's test circuit for a `.model` (research R3).
pub fn model_circuit(name: &str, device_type: &str) -> Option<String> {
    Some(match device_type.to_ascii_lowercase().as_str() {
        "d" => format!("D1 a 0 {name}\nR1 s a 1k\nV1 s 0 5"),
        "npn" => format!("Q1 c b 0 {name}\nRB s b 100k\nRC s c 1k\nV1 s 0 5"),
        "pnp" | "lpnp" => format!("Q1 c b s {name}\nRB b 0 100k\nRC c 0 1k\nV1 s 0 5"),
        "nmos" => format!("M1 d g 0 0 {name}\nRD s d 1k\nVG g 0 3\nV1 s 0 5"),
        "pmos" => format!("M1 d g s s {name}\nRD d 0 1k\nVG g 0 2\nV1 s 0 5"),
        "vdmos" => format!("M1 d g 0 {name}\nRD s d 1k\nVG g 0 5\nV1 s 0 10"),
        "njf" => format!("J1 d 0 0 {name}\nRD s d 1k\nV1 s 0 5"),
        "pjf" => format!("J1 d 0 0 {name}\nRD d s 1k\nV1 s 0 -5"),
        _ => return None,
    })
}

/// The elements of the tool's test circuit for a sub-circuit (research R3).
pub fn subcircuit_circuit(name: &str, pins: &[String]) -> String {
    let mut lines = vec![format!(
        "X1 {} {name}",
        (1..=pins.len())
            .map(|i| format!("rsn{i}"))
            .collect::<Vec<_>>()
            .join(" ")
    )];
    for (i, pin) in pins.iter().enumerate() {
        let v = match pin.to_ascii_lowercase().as_str() {
            "vcc" | "vdd" | "v+" | "vp" | "vpos" | "vplus" | "vs+" | "vcc+" => Some(5),
            "vee" | "vss" | "v-" | "vn" | "vneg" | "vminus" | "vs-" | "vcc-" => Some(-5),
            _ => None,
        };
        lines.push(match v {
            Some(v) => format!("VS{i} rsn{} 0 {v}", i + 1),
            None => format!("RL{i} rsn{} 0 1Meg", i + 1),
        });
    }
    lines.join("\n")
}

static RUNS: AtomicUsize = AtomicUsize::new(0);

/// Runs `netlist` in a fresh folder holding `ext.inc` with `include`, in `mode`; returns ngspice's
/// whole output.
pub fn ngspice(include: &str, netlist: &str, mode: Option<&str>) -> String {
    let n = RUNS.fetch_add(1, Ordering::Relaxed);
    let dir =
        std::env::temp_dir().join(format!("rigelspice-kicad-test-{}-{n}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("ext.inc"), include).unwrap();
    fs::write(dir.join("t.cir"), netlist).unwrap();
    let init = mode.map_or(String::new(), |m| format!("set ngbehavior={m}\n"));
    fs::write(dir.join(".spiceinit"), init).unwrap();
    let out = Command::new("ngspice")
        .args(["-b", "t.cir"])
        .current_dir(&dir)
        .output()
        .expect("ngspice on PATH");
    fs::remove_dir_all(&dir).ok();
    let mut text = String::from_utf8_lossy(&out.stdout).into_owned();
    text.push_str(&String::from_utf8_lossy(&out.stderr));
    text
}

/// The first line of ngspice's output that shows a failure (the tool's pass rule).
pub fn failure(output: &str) -> Option<String> {
    const WORDS: [&str; 8] = [
        "error",
        "fatal",
        "unknown",
        "undefined",
        "singular",
        "aborted",
        "too small",
        "no convergence",
    ];
    output
        .lines()
        .find(|l| {
            let lower = l.to_ascii_lowercase();
            WORDS.iter().any(|w| lower.contains(w))
        })
        .map(str::to_owned)
}

/// The number printed by ngspice as `name = value`.
pub fn value(output: &str, name: &str) -> Option<f64> {
    output.lines().find_map(|l| {
        let (left, right) = l.split_once('=')?;
        if !left.trim().eq_ignore_ascii_case(name) {
            return None;
        }
        right.split_whitespace().next()?.parse().ok()
    })
}
