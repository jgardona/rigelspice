//! Features 009 and 014: the example circuits keep the rules of
//! specs/009-qucs-ngspice-examples/contracts/examples.md, as changed by
//! specs/014-prometheuscs-examples/contracts/examples.md. No simulator is needed.

mod common;
#[path = "common/example_rules.rs"]
mod example_rules;

use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

use common::{TempDir, data_text};
use example_rules::{
    Pins, SCHEMATICS, check_examples, check_index, examples, files, repository_examples,
};
use rigelspice_core::document::Document;
use rigelspice_core::document::io::{load, save};
use rigelspice_core::geometry::{GridPoint, Orientation};
use rigelspice_core::library::ModelLibrary;
use rigelspice_core::netlist::generate;
use rigelspice_core::netlist::reader::{Line, read};
use rigelspice_core::painting::{Angle, Ink, PaintPoint, Shape, TextSize};
use rigelspice_core::schematic::edit::{add_painting, add_text_block, add_wire, place_component};
use rigelspice_core::schematic::{ComponentKind, ComponentParams, Schematic, TextOrigin};
use rigelspice_core::units::parse_spice_number;

#[test]
fn every_example_keeps_the_file_rules() {
    let root = repository_examples();
    let failures = check_examples(&root);
    assert!(failures.is_empty(), "\n{}", failures.join("\n"));
    assert!(!examples(&root).is_empty(), "there is no example");
}

/// The examples that measure a current, with the labels of their ammeters
/// (specs/022-example-ammeters/contracts/examples.md).
const AMMETERS: [(&str, &[&str]); 17] = [
    ("b-sources/tunnel-diode-b-source.cir", &["AM1"]),
    ("devices/bjt-characteristics.cir", &["Ic"]),
    ("devices/bjt-dc-curves.cir", &["AM1"]),
    ("devices/bjt-temper-sweep.cir", &["AM1"]),
    ("devices/bjt-temperature-sweep.cir", &["AM1"]),
    ("devices/diode-double-sweep.cir", &["AM1"]),
    ("devices/diode-sweep.cir", &["AM1"]),
    (
        "general-electronics/2n3904-follower.cir",
        &["AM1", "AM2", "AM3"],
    ),
    ("general-electronics/dac-output-filter.cir", &["Neg", "Pos"]),
    ("ngspice-features/parameter-sweep.cir", &["AM1"]),
    ("passive-circuits/wheatstone-bridge.cir", &["AM1"]),
    (
        "rf/amplifiers/distortion-simulations/distortion.cir",
        &["AM1"],
    ),
    ("rf/amplifiers/q2n2222a/bjt-amplifier.cir", &["AM1"]),
    ("rf/amplifiers/q2n2222a/bjt-fourier.cir", &["AM1"]),
    ("rf/amplifiers/q2n2222a/bjt-load-sweep.cir", &["AM1"]),
    ("rf/amplifiers/q2n2222a/bjt-noise.cir", &["AM1"]),
    ("rf/miscellaneous/rcl-resonance.cir", &["AM1"]),
];

fn listed_example(file: &str) -> Schematic {
    load(&repository_examples().join(file))
        .unwrap_or_else(|e| panic!("{file}: {e}"))
        .document
        .schematic
}

#[test]
fn examples_that_measure_a_current_use_ammeters() {
    for (file, expected) in AMMETERS {
        let s = listed_example(file);
        let mut labels: Vec<&str> = s
            .components
            .iter()
            .filter(|c| c.kind() == ComponentKind::Ammeter)
            .filter_map(|c| c.designator.as_ref().map(|d| d.as_str()))
            .collect();
        labels.sort_unstable();
        assert_eq!(labels, expected, "{file}: A1");
        for c in &s.components {
            let ComponentParams::DcVoltageSource(p) = &c.params else {
                continue;
            };
            let name = c.designator.as_ref().map_or("", |d| d.as_str());
            // The script of the distortion example sets the value of V3.
            let set_by_script = file.ends_with("distortion.cir") && name == "V3";
            let zero = p
                .values()
                .iter()
                .all(|v| matches!(v.to_string().trim(), "" | "0"));
            assert!(!zero || set_by_script, "{file}: A2: {name} is a 0 V source");
        }
    }
}

#[test]
fn texts_name_the_signals_of_the_ammeters() {
    for (file, _) in AMMETERS {
        let s = listed_example(file);
        let netlist = generate(&s).unwrap_or_else(|e| panic!("{file}: {e}"));
        let signals: Vec<&str> = netlist.meters.iter().map(|m| m.signal.as_str()).collect();
        for p in &s.paintings {
            let Shape::Text { text, .. } = &p.shape else {
                continue;
            };
            let text = text.to_ascii_lowercase();
            for old in ["i(vpr", "i(vic)", "i(v2)", "current probe"] {
                assert!(!text.contains(old), "{file}: A3: a text says `{old}`");
            }
            for (at, _) in text.match_indices("i(") {
                // Only the current itself, not the end of a longer name.
                if text[..at].ends_with(|c: char| c.is_ascii_alphanumeric()) {
                    continue;
                }
                let named = &text[at..=at + text[at..].find(')').unwrap_or(1)];
                assert!(signals.contains(&named), "{file}: A3: no signal {named}");
            }
        }
    }
}

/// How the names of the entries begin that mark places in the source files of the library. All
/// their values are defaults, so a model written with defaults equals them without being such a
/// part.
const MARKER: &str = "ENDOF";

/// A `.model` statement: its name, its device type and its parameters by lower-case name.
struct Model {
    name: String,
    kind: String,
    values: BTreeMap<String, String>,
}

/// The `.model` statements among these netlist lines.
fn models(lines: &str) -> Vec<Model> {
    read(&format!("title\n{lines}"))
        .lines
        .iter()
        .filter_map(|line| match line {
            Line::Directive { text, .. } => model(text),
            _ => None,
        })
        .collect()
}

fn model(statement: &str) -> Option<Model> {
    let plain = statement.replace(['(', ')'], " ").replace('=', " = ");
    let mut words = plain.split_whitespace();
    if !words.next()?.eq_ignore_ascii_case(".model") {
        return None;
    }
    let (name, kind) = (words.next()?.to_owned(), words.next()?.to_ascii_lowercase());
    let rest: Vec<&str> = words.collect();
    let values = rest
        .windows(3)
        .filter(|w| w[1] == "=")
        .map(|w| (w[0].to_ascii_lowercase(), w[2].to_ascii_lowercase()))
        .collect();
    Some(Model { name, kind, values })
}

/// Whether two models describe one device: the same type and parameters with the same values.
fn same(a: &Model, b: &Model) -> bool {
    let equal = |x: &str, y: &str| match (parse_spice_number(x), parse_spice_number(y)) {
        (Some(x), Some(y)) => (x - y).abs() <= 1e-9 * x.abs().max(y.abs()),
        _ => x == y,
    };
    a.kind == b.kind
        && a.values.len() == b.values.len()
        && a.values
            .iter()
            .all(|(key, x)| b.values.get(key).is_some_and(|y| equal(x, y)))
}

#[test]
fn models_are_compared_by_their_values() {
    let of = |text: &str| models(text).pop().expect("a model");
    let one = of(".MODEL a npn (Is=14.34F Bf=200\n+ Rb=10)");
    assert_eq!(one.values.len(), 3);
    assert!(same(
        &one,
        &of(".model b NPN(is=1.434e-14 BF = 200.0 rb=10)")
    ));
    assert!(!same(&one, &of(".model b npn(is=14.34f bf=201 rb=10)")));
    assert!(!same(&one, &of(".model b pnp(is=14.34f bf=200 rb=10)")));
    assert!(!same(&one, &of(".model b npn(is=14.34f bf=200)")));
}

// Regression (bug examples-inline-models).
#[test]
fn no_example_declares_a_model_that_the_library_has() {
    let library = ModelLibrary::bundled().expect("the built-in library loads");
    let parts: Vec<(String, Model)> = library
        .groups()
        .iter()
        .flat_map(|group| &group.parts)
        .filter(|entry| !entry.part.name().starts_with(MARKER))
        .flat_map(|entry| {
            let part = &entry.part;
            let label = format!("{} / {}", part.library(), part.name());
            models(&part.definition().join("\n"))
                .into_iter()
                .map(move |m| (label.clone(), m))
        })
        .collect();
    let root = repository_examples();
    let mut failures = Vec::new();
    for file in examples(&root) {
        let loaded = load(&root.join(&file)).unwrap_or_else(|e| panic!("{file}: {e}"));
        for block in &loaded.document.schematic.text_blocks {
            for declared in models(&block.text) {
                if let Some((part, _)) = parts.iter().find(|(_, m)| same(m, &declared)) {
                    failures.push(format!("{file}: {} is the part {part}", declared.name));
                }
            }
        }
    }
    assert!(failures.is_empty(), "\n{}", failures.join("\n"));
}

const SCRIPT: &str = ".control\ntran 1u 1m\nquit\n.endc";

fn text(s: &mut Schematic, y: i32, text: &str) {
    add_painting(
        s,
        Shape::Text {
            at: PaintPoint::new(0, y),
            text: text.to_owned(),
            size: TextSize::default(),
            angle: Angle::default(),
            ink: Ink::default(),
        },
    )
    .expect("a valid text");
}

/// A source and a resistor between two wires and ground, with the texts and script of an example.
fn valid(script: &str) -> Schematic {
    let p = GridPoint::new;
    let mut s = Schematic::new("Divider");
    let place = |s: &mut Schematic, kind, at| {
        place_component(s, kind, at, Orientation::default());
    };
    place(&mut s, ComponentKind::DcVoltageSource, p(0, 0));
    place(&mut s, ComponentKind::Resistor, p(8, -4));
    place(&mut s, ComponentKind::Ground, p(0, 4));
    for points in [
        vec![p(0, -2), p(0, -4), p(6, -4)],
        vec![p(10, -4), p(12, -4), p(12, 4), p(0, 4)],
        vec![p(0, 2), p(0, 4)],
    ] {
        add_wire(&mut s, &points).expect("a straight wire");
    }
    add_text_block(&mut s, p(0, 8), script, TextOrigin::User);
    text(
        &mut s,
        -100,
        "A divider. Look at the voltage of the source.",
    );
    s
}

fn saved(s: Schematic) -> String {
    let dir = TempDir::new("saved-example");
    let path: PathBuf = dir.path().join("example.cir");
    save(&mut Document::from_loaded(s, None), &path).expect("save");
    fs::read_to_string(path).expect("read")
}

/// The failures for a folder that holds only `contents` as `devices/divider.cir`.
fn failures_of(contents: &str) -> Vec<String> {
    let dir = TempDir::new("rule");
    let folder = dir.path().join("devices");
    fs::create_dir_all(&folder).expect("folder");
    fs::write(folder.join("divider.cir"), contents).expect("write");
    check_examples(dir.path())
}

#[track_caller]
fn assert_breaks(contents: &str, rule: &str) {
    let failures = failures_of(contents);
    let wanted = format!("devices/divider.cir: {rule}:");
    assert!(
        failures.iter().any(|f| f.starts_with(&wanted)),
        "no {rule} in {failures:?}"
    );
}

#[test]
fn a_valid_example_breaks_nothing() {
    assert_eq!(failures_of(&saved(valid(SCRIPT))), Vec::<String>::new());
}

#[test]
fn a_file_that_is_not_a_circuit_of_rigelspice_breaks_e1() {
    assert_breaks("title\nR1 a 0 1k\nV1 a 0 1\n.end\n", "E1");
}

#[test]
fn a_file_saved_otherwise_breaks_e2() {
    let contents = saved(valid(SCRIPT)).replace(".end\n", "\n.end\n");
    assert_breaks(&contents, "E2");
}

#[test]
fn a_missing_wire_breaks_e3() {
    let mut s = valid(SCRIPT);
    s.wires.pop();
    assert_breaks(&saved(s), "E3");
}

#[test]
fn a_drawing_that_names_another_program_breaks_e4() {
    for name in ["Qucs", "qucs_{_}s", "CircuitJS1", "PrometheusCS"] {
        let mut s = valid(SCRIPT);
        text(&mut s, -60, &format!("Taken from {name}."));
        assert_breaks(&saved(s), "E4");
    }
    let script = format!("* as in QUCS\n{SCRIPT}");
    assert_breaks(&saved(valid(&script)), "E4");
}

#[test]
fn a_missing_title_or_description_breaks_e5() {
    let mut s = valid(SCRIPT);
    s.title = String::new();
    assert_breaks(&saved(s), "E5");
    let mut s = valid(SCRIPT);
    s.paintings.remove(0);
    assert_breaks(&saved(s), "E5");
}

#[test]
fn a_script_that_is_missing_doubled_or_open_breaks_e6() {
    assert_breaks(&saved(valid(".tran 1u 1m")), "E6");
    assert_breaks(&saved(valid(&format!("{SCRIPT}\n{SCRIPT}"))), "E6");
    assert_breaks(&saved(valid(".control\ntran 1u 1m\n.endc")), "E6");
}

#[test]
fn a_script_that_writes_or_discards_results_breaks_e7() {
    for command in [
        "write out.raw",
        "wrdata out.txt v(a)",
        "destroy all",
        "reset",
        "shell ls",
        "print v(a) > out.txt",
    ] {
        let script = format!(".control\ntran 1u 1m\n{command}\nquit\n.endc");
        assert_breaks(&saved(valid(&script)), "E7");
    }
}

#[test]
fn destroying_one_plot_is_allowed() {
    let script = ".control\ntran 1u 1m\ndestroy $curplot\nquit\n.endc";
    assert_eq!(failures_of(&saved(valid(script))), Vec::<String>::new());
}

#[test]
fn a_reference_to_another_file_breaks_e8() {
    let script = format!(".include parts.lib\n{SCRIPT}");
    assert_breaks(&saved(valid(&script)), "E8");
    let script = format!("* from /home/someone/parts\n{SCRIPT}");
    assert_breaks(&saved(valid(&script)), "E8");
}

#[test]
fn a_long_text_line_breaks_e9() {
    let script = format!("* {}\n{SCRIPT}", "x".repeat(90));
    assert_breaks(&saved(valid(&script)), "E9");
}

#[test]
fn text_outside_ascii_breaks_e10_but_paintings_may_hold_it() {
    let script = format!("* r\u{e9}sistance\n{SCRIPT}");
    assert_breaks(&saved(valid(&script)), "E10");
    let mut s = valid(SCRIPT);
    text(&mut s, -60, "10 \u{3a9}");
    assert_eq!(failures_of(&saved(s)), Vec::<String>::new());
}

#[test]
fn a_foreign_file_in_the_folder_is_reported() {
    let dir = TempDir::new("foreign");
    fs::write(dir.path().join("notes.txt"), "x").expect("write");
    fs::write(dir.path().join("README.md"), "x").expect("write");
    let failures = check_examples(dir.path());
    assert_eq!(failures.len(), 1, "{failures:?}");
    assert!(failures[0].starts_with("notes.txt:"));
}

// ---------------------------------------------------------------- the index

fn repository_pins() -> Pins {
    Pins::parse(&data_text("examples/sources.json")).expect("sources.json")
}

#[test]
fn the_index_lists_every_example_and_explains_every_omission() {
    let failures = check_index(&repository_examples(), &repository_pins());
    assert!(failures.is_empty(), "\n{}", failures.join("\n"));
}

/// The rows and pins of a folder with one example and every other schematic left out.
#[derive(Clone)]
struct Index {
    ported: Vec<String>,
    omitted: Vec<String>,
    pins: Pins,
}

/// The failures for a folder with one example and an index changed by `change`.
fn index_failures(change: impl Fn(&mut Index)) -> Vec<String> {
    let dir = TempDir::new("index");
    let folder = dir.path().join("devices");
    fs::create_dir_all(&folder).expect("folder");
    fs::write(folder.join("divider.cir"), saved(valid(SCRIPT))).expect("write");
    let others: Vec<String> = (1..SCHEMATICS)
        .map(|i| format!("Devices/other{i}.sch"))
        .collect();
    let mut index = Index {
        ported: vec![
            "| Devices | [divider.cir](devices/divider.cir) | A divider | Transient | \
             `Devices/divider.sch` | None |"
                .to_owned(),
        ],
        omitted: others
            .iter()
            .map(|source| format!("| `{source}` | Missing part: relay |"))
            .collect(),
        pins: Pins {
            ported: [(
                "devices/divider.cir".to_owned(),
                "Devices/divider.sch".to_owned(),
            )]
            .into(),
            not_ported: others,
        },
    };
    change(&mut index);
    let text = format!(
        "# Examples\n\n## Ported\n\n| a | b | c | d | e | f |\n|-|-|-|-|-|-|\n{}\n\n\
         ## Not ported\n\n| a | b |\n|-|-|\n{}\n",
        index.ported.join("\n"),
        index.omitted.join("\n")
    );
    fs::write(dir.path().join("README.md"), text).expect("write the index");
    check_index(dir.path(), &index.pins)
}

#[track_caller]
fn assert_index_breaks(failures: Vec<String>, rule: &str, about: &str) {
    assert!(
        failures
            .iter()
            .any(|f| f.contains(rule) && f.contains(about)),
        "no {rule} about {about} in {failures:?}"
    );
}

/// Adds a source without an example to the rows and to the pins.
fn omit(index: &mut Index, source: &str) {
    index
        .omitted
        .push(format!("| `{source}` | Missing part: relay |"));
    index.pins.not_ported.push(source.to_owned());
}

#[test]
fn a_complete_index_breaks_nothing() {
    assert_eq!(index_failures(|_| ()), Vec::<String>::new());
    let with_a_circuit = index_failures(|i| omit(i, "circuits/neon.txt"));
    assert_eq!(with_a_circuit, Vec::<String>::new());
}

#[test]
fn an_unlisted_doubled_or_missing_file_breaks_i1() {
    let unlisted = index_failures(|i| {
        i.ported.clear();
        i.omitted
            .push("| `Devices/divider.sch` | License: unclear |".to_owned());
    });
    assert_index_breaks(unlisted, "I1", "devices/divider.cir");
    let doubled = index_failures(|i| i.ported.push(i.ported[0].clone()));
    assert_index_breaks(doubled, "I1", "devices/divider.cir");
    let missing = index_failures(|i| {
        i.ported[0] = i.ported[0].replace("devices/divider.cir)", "devices/gone.cir)");
    });
    assert_index_breaks(missing, "I1", "devices/gone.cir");
}

#[test]
fn a_source_without_a_row_or_a_pin_breaks_i2() {
    let no_row = index_failures(|i| {
        i.omitted.pop();
    });
    assert_index_breaks(no_row, "I2", "pinned but has no row");
    let no_pin = index_failures(|i| {
        i.pins.not_ported.pop();
    });
    assert_index_breaks(no_pin, "I2", "is not pinned");
}

#[test]
fn a_source_listed_or_pinned_twice_breaks_i2() {
    let listed = index_failures(|i| i.omitted.push(i.omitted[0].clone()));
    assert_index_breaks(listed, "I2", "has two rows");
    let pinned = index_failures(|i| i.pins.not_ported.push("Devices/divider.sch".to_owned()));
    assert_index_breaks(pinned, "I2", "is pinned twice");
}

#[test]
fn a_schematic_missing_from_rows_and_pins_breaks_i2() {
    let failures = index_failures(|i| {
        i.omitted.pop();
        i.pins.not_ported.pop();
    });
    assert_index_breaks(failures, "I2", "108 Qucs-S schematics");
}

#[test]
fn a_source_of_an_unknown_form_breaks_i2() {
    for source in ["circuits/.txt", "circuits/a/b.txt", "neon.txt", ".sch"] {
        let failures = index_failures(|i| omit(i, source));
        assert_index_breaks(failures, "I2", "is not a source");
    }
}

#[test]
fn a_row_naming_another_source_than_its_pin_breaks_i3() {
    let other = index_failures(|i| {
        i.ported[0] = i.ported[0].replace("Devices/divider.sch", "Devices/else.sch");
    });
    assert_index_breaks(other, "I3", "devices/divider.cir");
}

#[test]
fn an_omission_without_an_accepted_reason_breaks_i4() {
    for reason in ["Too hard", "Missing part:", ""] {
        let failures = index_failures(|i| {
            i.omitted[0] = format!("| `Devices/other1.sch` | {reason} |");
        });
        assert_index_breaks(failures, "I4", "Devices/other1.sch");
    }
}

#[test]
fn pins_that_are_not_the_expected_json_are_refused() {
    for text in [
        "",
        "{}",
        "{\"ported\": {}, \"not_ported\": [1]}",
        "{\"ported\": [], \"not_ported\": []}",
    ] {
        assert!(Pins::parse(text).is_err(), "{text}");
    }
}

// ---------------------------------------------------------------- damage

/// A copy of the examples folder of the repository.
fn copy_of_the_examples() -> TempDir {
    let root = repository_examples();
    let dir = TempDir::new("copy");
    for file in files(&root) {
        let to = dir.path().join(&file);
        fs::create_dir_all(to.parent().expect("a folder")).expect("create the folder");
        fs::copy(root.join(&file), to).expect("copy");
    }
    dir
}

const SAMPLE: &str = "general-electronics/schmitt-trigger.cir";

#[test]
fn an_example_that_lost_a_wire_is_reported() {
    let dir = copy_of_the_examples();
    let path = dir.path().join(SAMPLE);
    let text = fs::read_to_string(&path).expect("the example");
    let mut removed = false;
    let damaged: Vec<&str> = text
        .lines()
        .filter(|l| {
            let wire = !removed && l.starts_with("*@rigel {\"w\":");
            removed |= wire;
            !wire
        })
        .collect();
    assert!(removed, "the example has no wire");
    fs::write(&path, format!("{}\n", damaged.join("\n"))).expect("write");
    let failures = check_examples(dir.path());
    assert!(
        !failures.is_empty() && failures.iter().all(|f| f.starts_with(SAMPLE)),
        "{failures:?}"
    );
}

#[test]
fn an_added_file_is_reported() {
    let dir = copy_of_the_examples();
    fs::copy(
        dir.path().join(SAMPLE),
        dir.path().join("devices/extra.cir"),
    )
    .expect("copy");
    assert_index_breaks(
        check_index(dir.path(), &repository_pins()),
        "I1",
        "devices/extra.cir",
    );
}

#[test]
fn a_deleted_file_is_reported() {
    let dir = copy_of_the_examples();
    fs::remove_file(dir.path().join(SAMPLE)).expect("delete");
    assert_index_breaks(check_index(dir.path(), &repository_pins()), "I1", SAMPLE);
}
