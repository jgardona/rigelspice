//! Feature 036: the bundled model library in ngspice 47 (research R10). Expected values come from
//! ngspice-47 runs of 2026-12-17, recorded in specs/036-kicad-model-library/research.md.

#![cfg(feature = "ngspice-tests")]

#[path = "common/kicad.rs"]
mod kicad;
// The reader of the maintainer tool; each test file uses only a part of it.
#[allow(dead_code)]
#[path = "../examples/kicad_library/toplevel.rs"]
mod toplevel;

use std::fs;
use std::path::Path;

use kicad::{
    failure, files, header, model_circuit, models, ngspice, report, subcircuit_circuit, value,
};
use rigelspice_core::external::{DiskReader, ModelFile};

fn netlist(elements: &str, analysis: &str) -> String {
    format!("* check\n.include ext.inc\n{elements}\n{analysis}\n.end\n")
}

fn mode_of(text: &str) -> Option<String> {
    header(text, "Compatibility mode").filter(|m| m != "none")
}

/// US2: each bundled file, included whole, loads with the mode its name states.
#[test]
fn every_bundled_file_loads_whole() {
    let mut failures = Vec::new();
    for path in files() {
        let text = fs::read_to_string(&path).unwrap();
        let out = ngspice(
            &text,
            &netlist("R1 a 0 1k\nV1 a 0 1", ".op"),
            mode_of(&text).as_deref(),
        );
        if let Some(line) = failure(&out) {
            failures.push(format!("{}: {line}", path.display()));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

/// US2: a fixed sample of 300 bundled parts passes its operating point again (SC-001).
#[test]
fn a_sample_of_bundled_parts_still_passes() {
    let bundled: Vec<_> = report()
        .into_iter()
        .filter(|r| r.outcome == "bundled")
        .collect();
    let step = (bundled.len() / 300).max(1);
    let mut by_file = std::collections::BTreeMap::new();
    for path in files() {
        let text = fs::read_to_string(&path).unwrap();
        let category = path
            .parent()
            .unwrap()
            .file_name()
            .unwrap()
            .to_string_lossy()
            .into_owned();
        let source = header(&text, "Source").unwrap();
        let mode = mode_of(&text).unwrap_or_default();
        by_file.insert((category, source, mode), path);
    }
    let mut failures = Vec::new();
    for r in bundled.iter().step_by(step) {
        let key = (
            r.category.clone(),
            format!("KiCad SPICE Library, Models/{}", r.source),
            r.mode.clone(),
        );
        let path = &by_file[&key];
        let shown = path.display().to_string();
        let file = ModelFile::read(&DiskReader, path, &shown, None).unwrap();
        let mode = (!r.mode.is_empty()).then_some(r.mode.as_str());
        let (include, elements) = if r.kind == "subckt" {
            let def = file.definition(&r.part).unwrap();
            (
                def.lines().join("\n"),
                subcircuit_circuit(&r.part, def.pins()),
            )
        } else {
            let text = fs::read_to_string(path).unwrap();
            let top = toplevel::top_level(&file, &text);
            let m = top
                .models
                .into_iter()
                .find(|m| m.name.eq_ignore_ascii_case(&r.part))
                .unwrap();
            let mut lines = top.globals;
            lines.push(m.line);
            (
                lines.join("\n"),
                model_circuit(&m.name, &m.device_type).unwrap(),
            )
        };
        if let Some(line) = failure(&ngspice(&include, &netlist(&elements, ".op"), mode)) {
            failures.push(format!("{shown}: {}: {line}", r.part));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

/// The definition of `part` in a bundled file, as the SPICE library device copies it.
fn definition(file: &str, part: &str) -> String {
    let path = models().join(file);
    let f = ModelFile::read(&DiskReader, &path, file, None).unwrap();
    f.definition(part).unwrap().lines().join("\n")
}

/// US1, SC-005: a 1N4148 fed from 5 V through 1 kΩ drops 0.6 V to 0.7 V.
#[test]
fn the_1n4148_conducts_as_a_silicon_diode() {
    let text = fs::read_to_string(models().join("Diodes/DIODE2.lib")).unwrap();
    let out = ngspice(
        &text,
        &netlist(
            "V1 s 0 5\nR1 s a 1k\nD1 a 0 1N4148",
            ".control\nop\nprint v(a)\n.endc",
        ),
        None,
    );
    assert_eq!(failure(&out), None, "{out}");
    let v = value(&out, "v(a)").expect("v(a) printed");
    assert!((0.6..=0.7).contains(&v), "{v}");
}

/// US1, SC-005: the LM358 as a follower on 12 V follows a 4 V to 8 V input within 0.1 V.
#[test]
fn the_lm358_follows_its_input() {
    let def = definition("Op-Amps/Lm358.lib", "LM358/NS");
    let out = ngspice(
        &def,
        &netlist(
            "V1 vcc 0 12\nVin in 0 SIN(6 2 1k)\nXU1 in out vcc 0 out LM358/NS\nRL out 0 10k",
            ".tran 10u 3m\n.control\nrun\nmeas tran vmax MAX v(out) from=1m\n\
             meas tran vmin MIN v(out) from=1m\n.endc",
        ),
        None,
    );
    assert_eq!(failure(&out), None, "{out}");
    let max = value(&out, "vmax").expect("vmax");
    let min = value(&out, "vmin").expect("vmin");
    assert!((max - 8.0).abs() < 0.1, "{max}");
    assert!((min - 4.0).abs() < 0.1, "{min}");
}

/// The bundled library is present where the tests expect it.
#[test]
fn the_library_folder_exists() {
    assert!(Path::new(&models()).join("README.md").is_file());
}

/// US3, SC-006: the 555 astable of the manual oscillates at the frequency the page states.
#[test]
fn the_555_astable_of_the_manual_oscillates() {
    const STATED_HZ: f64 = 739.0;
    let def = definition("Timers/timers.lib", "LM555");
    let circuit = fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/kicad/ne555_astable.cir"),
    )
    .unwrap();
    let circuit = circuit.replacen('\n', "\n.include ext.inc\n", 1);
    let out = ngspice(&def, &circuit, None);
    assert_eq!(failure(&out), None, "{out}");
    let freq = value(&out, "freq").expect("freq");
    let duty = value(&out, "duty").expect("duty");
    let textbook = 1.44 / ((1e3 + 2.0 * 10e3) * 100e-9);
    assert!((freq - STATED_HZ).abs() / STATED_HZ < 0.02, "{freq} Hz");
    assert!(
        (freq - textbook).abs() / textbook < 0.15,
        "{freq} Hz against {textbook}"
    );
    assert!((0.45..0.65).contains(&duty), "{duty}");
    assert!(value(&out, "vhi").expect("vhi") > 7.0);
}
