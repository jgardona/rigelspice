//! The built-in model library against a real ngspice (ngspice-47 on PATH).
//!
//! Enabled by the `ngspice-tests` feature, which the quality gate turns on with
//! `cargo test --all-features`.

#![cfg(feature = "ngspice-tests")]

mod common;

// The test circuits of the generator, so that both judge a part alike.
#[path = "../examples/model_library/family_check.rs"]
mod family_check;

use std::collections::BTreeMap;
use std::path::Path;
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;

use common::TempDir;
use family_check::Outcome;
use rigelspice_core::document::Document;
use rigelspice_core::document::io::{load, save};
use rigelspice_core::geometry::{GridPoint, Orientation};
use rigelspice_core::library::ModelLibrary;
use rigelspice_core::netlist::elements::{part_element_line, part_element_name};
use rigelspice_core::netlist::generate;
use rigelspice_core::schematic::edit::{add_label, add_text_block, place_component, set_param};
use rigelspice_core::schematic::{
    ComponentKind, LibraryPart, NodeName, PartSymbol, Schematic, TextOrigin,
};
use rigelspice_core::units::Value;
use serde_json::Value as Json;

/// SC-003: every offered part simulates and behaves like a part of its family. The criteria are
/// those of research R5 of feature 010.
#[test]
fn every_part_passes_its_family_check() {
    let library = ModelLibrary::bundled().expect("the built-in library loads");
    let parts: Vec<_> = library.groups().iter().flat_map(|g| &g.parts).collect();
    let dir = TempDir::new("library-families");
    let next = AtomicUsize::new(0);
    let failures = Mutex::new(Vec::new());
    thread::scope(|scope| {
        for _ in 0..thread::available_parallelism().map_or(4, |n| n.get()) {
            scope.spawn(|| {
                loop {
                    let i = next.fetch_add(1, Ordering::Relaxed);
                    let Some(entry) = parts.get(i) else {
                        break;
                    };
                    let part = &entry.part;
                    let tag = format!("p{i}");
                    let outcome = family_check::check(part, Path::new("ngspice"), dir.path(), &tag);
                    if outcome != Outcome::Pass {
                        failures.lock().expect("no poisoned lock").push(format!(
                            "{}/{}: {outcome:?}",
                            part.library(),
                            part.name()
                        ));
                    }
                }
            });
        }
    });
    let mut failures = failures.into_inner().expect("no poisoned lock");
    failures.sort();
    assert!(
        failures.is_empty(),
        "{} of {} parts fail:\n{}",
        failures.len(),
        parts.len(),
        failures.join("\n")
    );
}

/// Runs `ngspice -b` on a netlist file and returns the values it prints as `name = value`.
fn run_file(path: &Path) -> BTreeMap<String, f64> {
    let dir = path.parent().expect("a folder");
    let output = Command::new("ngspice")
        .arg("-b")
        .arg(path)
        .current_dir(dir)
        .env("HOME", dir)
        .output()
        .expect("ngspice runs");
    let text = String::from_utf8_lossy(&output.stdout);
    let values: BTreeMap<String, f64> = text
        .lines()
        .filter_map(|l| {
            let (name, value) = l.split_once(" = ")?;
            Some((name.trim().to_owned(), value.trim().parse().ok()?))
        })
        .collect();
    assert!(
        !values.is_empty(),
        "{}: no result\n{text}\n{}",
        path.display(),
        String::from_utf8_lossy(&output.stderr)
    );
    values
}

fn run_text(dir: &TempDir, name: &str, netlist: &str) -> BTreeMap<String, f64> {
    let path = dir.path().join(format!("{name}.cir"));
    std::fs::write(&path, netlist).expect("write the netlist");
    run_file(&path)
}

/// Within 1% of each other, or both tiny.
fn assert_close(what: &str, expected: &BTreeMap<String, f64>, actual: &BTreeMap<String, f64>) {
    assert_eq!(
        expected.keys().collect::<Vec<_>>(),
        actual.keys().collect::<Vec<_>>(),
        "{what}"
    );
    for (name, e) in expected {
        let a = actual[name];
        assert!(
            (a - e).abs() <= 0.01 * e.abs() + 1e-9,
            "{what}, {name}: {a} where {e} is expected"
        );
    }
}

fn point(x: i32, y: i32) -> GridPoint {
    GridPoint::new(x, y)
}

fn label(s: &mut Schematic, at: GridPoint, name: &str) {
    add_label(s, at, NodeName::new(name).expect("a node name"));
}

/// A half-wave rectifier: a 5 V sine, the diode and a 1 kΩ load; the script prints the largest
/// output voltage and the mean of the output.
fn rectifier(part: Option<&Arc<LibraryPart>>) -> Schematic {
    let mut s = Schematic::new("rectifier");
    let upright = Orientation::default();
    let source = place_component(&mut s, ComponentKind::AcVoltageSource, point(0, 0), upright);
    set_param(&mut s, source, "sin_ampl", Value::new("5"));
    set_param(&mut s, source, "sin_freq", Value::new("1k"));
    label(&mut s, point(0, -2), "in");
    place_component(&mut s, ComponentKind::Ground, point(0, 2), upright);
    let diode = place_component(&mut s, ComponentKind::Diode, point(10, 0), upright);
    label(&mut s, point(8, 0), "in");
    label(&mut s, point(12, 0), "out");
    if let Some(part) = part {
        s.component_mut(diode)
            .expect("placed")
            .params
            .set_library_part(Arc::clone(part))
            .expect("a diode part");
    }
    place_component(&mut s, ComponentKind::Resistor, point(20, 0), upright);
    label(&mut s, point(18, 0), "out");
    place_component(&mut s, ComponentKind::Ground, point(22, 0), upright);
    add_text_block(
        &mut s,
        point(0, 10),
        ".control\ntran 2u 3m\nlet peak = vecmax(v(out))\nlet average = mean(v(out))\n\
         print peak average\nquit\n.endc",
        TextOrigin::User,
    );
    s
}

/// SC-006: the saved file runs with ngspice alone, without the library, and gives the results of
/// the netlist the application simulates.
#[test]
fn a_saved_circuit_runs_without_the_library() {
    let library = ModelLibrary::bundled().expect("the built-in library loads");
    let part = &library.entry("Diodes", "1N4148").expect("the part").part;
    let dir = TempDir::new("library-rectifier");
    let results = |name: &str, s: Schematic| {
        let application = generate(&s).expect("a netlist").text();
        let from_application = run_text(&dir, &format!("{name}-app"), &application);
        let path = dir.path().join(format!("{name}.cir"));
        save(&mut Document::from_loaded(s.clone(), None), &path).expect("saved");
        let from_file = run_file(&path);
        assert_close(name, &from_application, &from_file);
        let loaded = load(&path).expect("loaded");
        assert!(loaded.document.schematic.content_eq(&s), "{name}");
        from_file
    };
    let with_part = results("part", rectifier(Some(part)));
    let built_in = results("built-in", rectifier(None));
    // The 1N4148 has a higher emission coefficient and series resistance than the built-in
    // diode, so its forward voltage differs by more than 20 mV.
    assert!(
        (with_part["peak"] - built_in["peak"]).abs() > 0.02,
        "{with_part:?} {built_in:?}"
    );
    // A model of the same name in a text block moves the part to another name, not its results.
    let mut clash = rectifier(Some(part));
    add_text_block(
        &mut clash,
        point(0, 30),
        ".model Diodes_1N4148 D(is=1p)",
        TextOrigin::User,
    );
    assert!(
        generate(&clash)
            .expect("a netlist")
            .text()
            .contains("Diodes_1N4148_2")
    );
    assert_close("suffixed", &with_part, &results("clash", clash));
}

/// The sources around a part of `symbol` in the comparison circuit, and its script.
fn surroundings(symbol: PartSymbol) -> (&'static str, &'static str) {
    match symbol {
        PartSymbol::Diode | PartSymbol::Zener | PartSymbol::Schottky | PartSymbol::Led => (
            "V1 s 0 DC 5 PULSE(-1 5 10n 1n 1n 40n 100n)\nR1 s a 1k\nR2 k 0 1",
            "op\nprint v(a) v(k)\ntran 0.2n 100n\nlet mean_a = mean(v(a))\nprint mean_a",
        ),
        PartSymbol::Npn => (
            "V1 vcc 0 DC 5\nR1 vcc c 100\nI1 0 b DC 100u PULSE(0 1m 10n 1n 1n 40n 100n)\nR2 e 0 1",
            "op\nprint v(c) v(b)\ntran 0.2n 100n\nlet mean_c = mean(v(c))\nprint mean_c",
        ),
        PartSymbol::Pnp => (
            "V1 vcc 0 DC -5\nR1 vcc c 100\nI1 b 0 DC 100u PULSE(0 1m 10n 1n 1n 40n 100n)\nR2 e 0 1",
            "op\nprint v(c) v(b)\ntran 0.2n 100n\nlet mean_c = mean(v(c))\nprint mean_c",
        ),
        PartSymbol::Nmos => (
            "V1 vdd 0 DC 5\nR1 vdd d 100\nV2 g 0 DC 5 PULSE(0 10 10n 1n 1n 40n 100n)\nR2 s 0 0.01",
            "op\nprint v(d)\ntran 0.2n 100n\nlet mean_d = mean(v(d))\nprint mean_d",
        ),
        PartSymbol::Pmos => (
            "V1 vdd 0 DC -5\nR1 vdd d 100\nV2 g 0 DC -5 PULSE(0 -10 10n 1n 1n 40n 100n)\nR2 s 0 0.01",
            "op\nprint v(d)\ntran 0.2n 100n\nlet mean_d = mean(v(d))\nprint mean_d",
        ),
        PartSymbol::Njf => (
            "V1 vdd 0 DC 5\nR1 vdd d 100\nV2 g 0 DC -4 PULSE(-4 0 10n 1n 1n 40n 100n)\nR2 s 0 0.01",
            "op\nprint v(d)\ntran 0.2n 100n\nlet mean_d = mean(v(d))\nprint mean_d",
        ),
        PartSymbol::Pjf => (
            "V1 vdd 0 DC -5\nR1 vdd d 100\nV2 g 0 DC 4 PULSE(4 0 10n 1n 1n 40n 100n)\nR2 s 0 0.01",
            "op\nprint v(d)\ntran 0.2n 100n\nlet mean_d = mean(v(d))\nprint mean_d",
        ),
        // An amplifier of gain 10.
        PartSymbol::OpAmp => (
            "V1 vp 0 15\nV2 vn 0 -15\nV3 inp 0 DC 0.1 PULSE(0 0.5 1u 10n 10n 5u 10u)\n\
             R1 inn 0 1k\nR2 out inn 9k\nR3 out 0 10k",
            "op\nprint v(out)\ntran 10n 10u\nlet mean_out = mean(v(out))\nprint mean_out",
        ),
    }
}

/// The netlist of the comparison circuit around `element` and its definition.
fn comparison(symbol: PartSymbol, element: &str, definition: &[String]) -> String {
    let (sources, script) = surroundings(symbol);
    format!(
        "comparison\n{sources}\n{element}\n{}\n.control\n{script}\nquit\n.endc\n.end\n",
        definition.join("\n")
    )
}

/// SC-004: each reference part gives in RigelSpice's netlist what it gives in the netlist that
/// Qucs-S wrote (`tests/data/library_reference`, written by the generator from Qucs-S 26.1.1,
/// from the corrected line for a corrected part).
fn compare_with_qucs(libraries: &[&str]) {
    let library = ModelLibrary::bundled().expect("the built-in library loads");
    let dir = TempDir::new("library-reference");
    for name in libraries {
        let text = common::data_text(&format!("library_reference/{name}.json"));
        let reference: Json = serde_json::from_str(&text).expect("a reference file");
        let parts = reference["parts"].as_array().expect("parts");
        assert!(!parts.is_empty(), "{name}");
        for expected in parts {
            let part_name = expected["name"].as_str().expect("a name");
            let part = &library.entry(name, part_name).expect("the part").part;
            let words = |key: &str| -> Vec<String> {
                expected[key]
                    .as_array()
                    .expect("a list")
                    .iter()
                    .map(|v| v.as_str().expect("text").to_owned())
                    .collect()
            };
            // Qucs-S's element line, with its nodes named after the terminals.
            let nodes = words("nodes");
            let mut element: Vec<&str> = expected["element"]
                .as_str()
                .expect("a line")
                .split_whitespace()
                .collect();
            for (i, node) in nodes.iter().enumerate() {
                element[i + 1] = node;
            }
            let qucs = comparison(part.symbol(), &element.join(" "), &words("definition"));
            let ours = part_element_line(
                &part_element_name("U1", part),
                str::to_owned,
                part,
                part.model().as_str(),
            );
            // The element letter decides what a device line is, as for any component.
            let letter = element[0].chars().next().expect("a name");
            let ours = if ours.starts_with('X') {
                ours
            } else {
                format!("{letter}{ours}")
            };
            let ours = comparison(part.symbol(), &ours, part.definition());
            let tag = format!("{name}-{}", part.model());
            let expected = run_text(&dir, &format!("{tag}-qucs"), &qucs);
            let actual = run_text(&dir, &format!("{tag}-ours"), &ours);
            assert_close(&tag, &expected, &actual);
        }
    }
}

#[test]
fn diode_parts_agree_with_qucs() {
    compare_with_qucs(&[
        "Diodes",
        "DiodesSchottky",
        "Diodes_Extended",
        "GeDiodes",
        "LEDs",
        "PIN_Diodes",
        "Varactor",
        "Varactor_RF",
        "Z-Diodes",
    ]);
}

#[test]
fn transistor_parts_agree_with_qucs() {
    compare_with_qucs(&[
        "BJT_Darlington",
        "BJT_Extended",
        "MOSFETs",
        "NMOSFETs",
        "PMOSFETs",
        "Transistors",
        "VDMOS",
        "VDMOS_IR",
    ]);
}

#[test]
fn op_amp_parts_agree_with_qucs() {
    compare_with_qucs(&["OpAmp_140", "OpAmp_544", "SpiceOpamp"]);
}

/// One component with a library part, its terminals labeled with their names, and the rest of
/// the circuit in a text block.
fn around(kind: ComponentKind, part: &Arc<LibraryPart>, circuit: &str) -> Schematic {
    let mut s = Schematic::new("around a part");
    let id = place_component(&mut s, kind, point(0, 0), Orientation::default());
    let component = s.component_mut(id).expect("placed");
    component
        .params
        .set_library_part(Arc::clone(part))
        .expect("a part of the kind");
    let component = s.component(id).expect("placed");
    let ends: Vec<_> = component
        .terminal_points()
        .into_iter()
        .zip(
            component
                .params
                .terminals()
                .iter()
                .map(|t| t.name.to_string()),
        )
        .collect();
    for (at, name) in ends {
        label(&mut s, at, &name);
    }
    add_text_block(&mut s, point(0, 10), circuit, TextOrigin::User);
    s
}

/// SC-006 for the other families: saved files that run with ngspice alone.
#[test]
fn saved_transistor_and_op_amp_circuits_run_without_the_library() {
    let library = ModelLibrary::bundled().expect("the built-in library loads");
    let switch = "V1 vcc 0 12\nR1 vcc c 100\nV2 in 0 5\nR2 in b 1k\nR3 e 0 0.01\n\
                  .control\nop\nprint v(c)\nquit\n.endc";
    let mos = "V1 vdd 0 12\nR1 vdd d 10\nV2 g 0 10\nR2 s 0 0.01\n\
               .control\nop\nprint v(d)\nquit\n.endc";
    let follower = "V1 vp 0 15\nV2 vn 0 -15\nV3 inp 0 1\nR1 out inn 1\nR2 out 0 10k\n\
                    .control\nop\nprint v(out)\nquit\n.endc";
    let dir = TempDir::new("library-saved");
    for (kind, group, name, circuit, read, low, high) in [
        // Switched on, the collector or drain is pulled towards ground.
        (
            ComponentKind::Npn,
            "BJT_Darlington",
            "TIP142",
            switch,
            "v(c)",
            0.0,
            3.0,
        ),
        (
            ComponentKind::Nmos,
            "VDMOS_IR",
            "IRF740",
            mos,
            "v(d)",
            0.0,
            3.0,
        ),
        (
            ComponentKind::OpAmp,
            "SpiceOpamp",
            "LM324",
            follower,
            "v(out)",
            0.95,
            1.05,
        ),
        (
            ComponentKind::OpAmp,
            "SpiceOpamp",
            "TL071",
            follower,
            "v(out)",
            0.95,
            1.05,
        ),
    ] {
        let part = &library.entry(group, name).expect("the part").part;
        let s = around(kind, part, circuit);
        let application = generate(&s).expect("a netlist").text();
        let expected = run_text(&dir, &format!("{name}-app"), &application);
        let path = dir.path().join(format!("{name}.cir"));
        save(&mut Document::from_loaded(s.clone(), None), &path).expect("saved");
        let actual = run_file(&path);
        assert_close(name, &expected, &actual);
        let value = actual[read];
        assert!(low <= value && value <= high, "{name}: {read} = {value}");
        let loaded = load(&path).expect("loaded");
        assert!(loaded.warnings.is_empty(), "{name}: {:?}", loaded.warnings);
        assert!(loaded.document.schematic.content_eq(&s), "{name}");
    }
}
