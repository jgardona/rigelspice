//! The transformers, mutual inductors, JFETs and transmission lines of feature 024: netlist
//! lines, the circuit file and the checks before a run. Expected lines follow
//! `specs/024-missing-parts/contracts/`.

use rigelspice_core::check::{CheckWarning, check};
use rigelspice_core::connectivity::Connectivity;
use rigelspice_core::document::format::{FormatError, from_text, to_text};
use rigelspice_core::geometry::{GridPoint, Orientation};
use rigelspice_core::netlist::generate;
use rigelspice_core::schematic::edit::{add_label, add_text_block, place_component, set_param};
use rigelspice_core::schematic::{ComponentKind, NodeName, Schematic, TextOrigin};
use rigelspice_core::units::Value;

/// Places `kind` and joins its terminals, in order, to `nodes`; `0` is ground.
fn part(s: &mut Schematic, kind: ComponentKind, nodes: &[&str], params: &[(&str, &str)]) {
    let x = i32::try_from(s.components.len()).unwrap() * 14;
    let id = place_component(s, kind, GridPoint::new(x, 0), Orientation::default());
    for (key, value) in params {
        assert!(set_param(s, id, key, Value::new(*value)), "{key}");
    }
    let points = s.component(id).unwrap().terminal_points();
    for (point, node) in points.into_iter().zip(nodes) {
        if *node == "0" {
            place_component(s, ComponentKind::Ground, point, Orientation::default());
        } else {
            add_label(s, point, NodeName::new(node).unwrap());
        }
    }
}

fn netlist_of(s: &Schematic) -> String {
    generate(s).expect("a netlist").text()
}

fn count(text: &str, needle: &str) -> usize {
    text.matches(needle).count()
}

#[test]
fn a_transformer_calls_the_shared_definition_once() {
    let mut s = Schematic::new("t");
    part(
        &mut s,
        ComponentKind::Transformer,
        &["a", "0", "b", "0"],
        &[("ratio", "2")],
    );
    part(
        &mut s,
        ComponentKind::Transformer,
        &["c", "0", "d", "0"],
        &[],
    );
    let text = netlist_of(&s);
    assert!(text.contains("X1 a 0 b 0 rigel_xfmr RATIO=2"), "{text}");
    assert!(text.contains("X2 c 0 d 0 rigel_xfmr RATIO=1"), "{text}");
    assert_eq!(count(&text, ".subckt rigel_xfmr"), 1, "{text}");
}

#[test]
fn a_circuit_without_a_transformer_has_no_definition() {
    let mut s = Schematic::new("t");
    part(&mut s, ComponentKind::Resistor, &["a", "0"], &[]);
    assert_eq!(count(&netlist_of(&s), "rigel_xfmr"), 0);
}

#[test]
fn a_symmetric_transformer_calls_it_twice_from_one_primary() {
    let mut s = Schematic::new("t");
    part(
        &mut s,
        ComponentKind::SymmetricTransformer,
        &["p", "0", "a", "0", "b", "0"],
        &[("ratio1", "2"), ("ratio2", "4")],
    );
    let text = netlist_of(&s);
    assert!(text.contains("X1_1 p 0 a 0 rigel_xfmr RATIO=2"), "{text}");
    assert!(text.contains("X1_2 p 0 b 0 rigel_xfmr RATIO=4"), "{text}");
}

#[test]
fn mutual_inductors_write_inductors_and_couplings() {
    let mut s = Schematic::new("t");
    part(
        &mut s,
        ComponentKind::MutualInductors3,
        &["a", "0", "b", "0", "c", "0"],
        &[("k13", "0")],
    );
    let text = netlist_of(&s);
    for line in [
        "LK1_1 a 0 1m",
        "LK1_2 b 0 1m",
        "LK1_3 c 0 1m",
        "KK1_12 LK1_1 LK1_2 0.9",
        "KK1_23 LK1_2 LK1_3 0.9",
    ] {
        assert!(text.contains(line), "{line}\n{text}");
    }
    assert!(
        !text.contains("KK1_13"),
        "a zero coupling writes no line\n{text}"
    );
}

#[test]
fn a_jfet_has_a_model_of_its_own() {
    let mut s = Schematic::new("t");
    part(
        &mut s,
        ComponentKind::Njfet,
        &["d", "g", "0"],
        &[("vto", "-3")],
    );
    part(&mut s, ComponentKind::Pjfet, &["d2", "g", "0"], &[]);
    let text = netlist_of(&s);
    assert!(text.contains("J1 d g 0 j_J1"), "{text}");
    assert!(text.contains(".model j_J1 NJF"), "{text}");
    assert!(text.contains("vto=-3"), "{text}");
    assert!(text.contains(".model j_J2 PJF"), "{text}");
    assert!(text.contains(".model j_J2 PJF"), "{text}");
}

#[test]
fn lines_use_the_delay_of_their_length() {
    let mut s = Schematic::new("t");
    part(
        &mut s,
        ComponentKind::TransmissionLine,
        &["a", "b"],
        &[("z", "75"), ("alpha", "3")],
    );
    part(
        &mut s,
        ComponentKind::TransmissionLine4,
        &["a", "0", "b", "0"],
        &[],
    );
    let text = netlist_of(&s);
    assert!(
        text.contains("T1 a 0 b 0 Z0=75 TD={(1)/299792458}"),
        "{text}"
    );
    assert!(
        text.contains("T2 a 0 b 0 Z0=50 TD={(1)/299792458}"),
        "{text}"
    );
    assert!(!text.contains("alpha"), "loss is never written\n{text}");
}

/// A circuit with one of every new part, wired and with changed values.
fn with_every_part() -> Schematic {
    let mut s = Schematic::new("new parts");
    part(
        &mut s,
        ComponentKind::Transformer,
        &["a", "0", "b", "0"],
        &[("ratio", "3")],
    );
    part(
        &mut s,
        ComponentKind::SymmetricTransformer,
        &["a", "0", "b", "0", "c", "0"],
        &[("ratio1", "2"), ("ratio2", "0.5")],
    );
    part(
        &mut s,
        ComponentKind::MutualInductors,
        &["a", "0", "b", "0"],
        &[("k", "0.5")],
    );
    part(
        &mut s,
        ComponentKind::MutualInductors3,
        &["a", "0", "b", "0", "c", "0"],
        &[("l3", "2m"), ("k23", "0.25")],
    );
    part(
        &mut s,
        ComponentKind::Njfet,
        &["a", "b", "0"],
        &[("beta", "2m")],
    );
    part(&mut s, ComponentKind::Pjfet, &["a", "b", "0"], &[]);
    part(
        &mut s,
        ComponentKind::TransmissionLine,
        &["a", "b"],
        &[
            ("z", "75"),
            ("length", "0.3"),
            ("alpha", "2"),
            ("temp", "40"),
        ],
    );
    part(
        &mut s,
        ComponentKind::TransmissionLine4,
        &["a", "0", "b", "0"],
        &[("z", "zc")],
    );
    add_text_block(
        &mut s,
        GridPoint::new(0, 30),
        ".param zc=60\n.op",
        TextOrigin::User,
    );
    s
}

#[test]
fn every_new_part_survives_saving_and_reading() {
    let s = with_every_part();
    let parsed = from_text(&to_text(&s)).expect("a document");
    assert!(parsed.warnings.is_empty(), "{:?}", parsed.warnings);
    assert!(s.content_eq(&parsed.schematic));
}

#[test]
fn the_file_version_rises_only_with_a_new_part() {
    let mut plain = Schematic::new("plain");
    part(&mut plain, ComponentKind::Resistor, &["a", "0"], &[]);
    assert!(!to_text(&plain).contains("\"version\":7"));
    assert!(to_text(&with_every_part()).contains("\"version\":7"));
}

#[test]
fn a_file_of_a_newer_version_is_refused() {
    let text = "t\n*@rigel {\"format\":\"rigelspice\",\"version\":99}\n.end\n";
    assert!(matches!(
        from_text(text),
        Err(FormatError::UnsupportedVersion { found: 99 })
    ));
}

fn warnings_of(s: &Schematic) -> Vec<CheckWarning> {
    check(
        s,
        &Connectivity::build(s, &std::collections::HashSet::new()),
    )
}

#[test]
fn values_that_cannot_work_are_reported_with_the_part_and_the_parameter() {
    for (kind, key, value, parameter) in [
        (ComponentKind::Transformer, "ratio", "0", "Turns ratio"),
        (ComponentKind::Transformer, "ratio", "-2", "Turns ratio"),
        (ComponentKind::MutualInductors, "l1", "0", "L1"),
        (ComponentKind::MutualInductors, "k", "1.5", "k"),
        (ComponentKind::MutualInductors, "k", "-0.1", "k"),
        (ComponentKind::TransmissionLine, "z", "0", "Z0"),
        (ComponentKind::TransmissionLine4, "length", "-1", "Length"),
    ] {
        let mut s = Schematic::new("bad");
        part(
            &mut s,
            kind,
            &["a", "0", "b", "0"][..kind_terminals(kind)],
            &[(key, value)],
        );
        let warnings = warnings_of(&s);
        assert!(
            warnings.iter().any(|w| matches!(w,
                CheckWarning::BadValue { parameter: p, .. } if p == parameter)),
            "{kind:?} {key}={value}: {warnings:?}"
        );
    }
}

fn kind_terminals(kind: ComponentKind) -> usize {
    rigelspice_core::schematic::ComponentParams::defaults(kind)
        .terminals()
        .len()
        .min(4)
}

#[test]
fn good_values_names_and_the_edges_of_the_coupling_range_are_accepted() {
    let mut s = Schematic::new("good");
    part(
        &mut s,
        ComponentKind::MutualInductors,
        &["a", "0", "b", "0"],
        &[("k", "0"), ("l1", "{lp}")],
    );
    part(
        &mut s,
        ComponentKind::MutualInductors,
        &["a", "0", "b", "0"],
        &[("k", "1")],
    );
    let warnings = warnings_of(&s);
    assert!(
        !warnings
            .iter()
            .any(|w| matches!(w, CheckWarning::BadValue { .. })),
        "{warnings:?}"
    );
}

#[test]
fn a_loss_value_on_a_line_is_reported_as_unused() {
    let mut s = Schematic::new("loss");
    part(
        &mut s,
        ComponentKind::TransmissionLine,
        &["a", "b"],
        &[("alpha", "1")],
    );
    assert!(
        warnings_of(&s)
            .iter()
            .any(|w| matches!(w, CheckWarning::LossIgnored { .. }))
    );
    let mut s = Schematic::new("no loss");
    part(&mut s, ComponentKind::TransmissionLine, &["a", "b"], &[]);
    assert!(
        !warnings_of(&s)
            .iter()
            .any(|w| matches!(w, CheckWarning::LossIgnored { .. }))
    );
}

#[test]
fn a_hand_written_coupling_line_stays_text() {
    use rigelspice_core::netlist::import;
    let (s, report) = import("t\nL1 a 0 1m\nL2 b 0 1m\nK1 L1 L2 0.9\n.end\n").unwrap();
    assert_eq!(report.placed_elements, 2);
    assert!(
        s.text_blocks
            .iter()
            .any(|b| b.text.contains("K1 L1 L2 0.9"))
    );
}

#[test]
fn hand_written_jfets_and_lines_become_parts() {
    use rigelspice_core::netlist::import;
    let text = "t\nJ1 d g 0 jm\n.model jm NJF(vto=-3 beta=2m)\nT1 a 0 b 0 Z0=75 TD={(0.3)/299792458}\n.end\n";
    let (s, report) = import(text).unwrap();
    assert_eq!(report.placed_elements, 2, "{report:?}");
    let kinds: Vec<_> = s.components.iter().map(|c| c.kind()).collect();
    assert!(kinds.contains(&ComponentKind::Njfet), "{kinds:?}");
    assert!(
        kinds.contains(&ComponentKind::TransmissionLine),
        "{kinds:?}"
    );
    let jfet = s
        .components
        .iter()
        .find(|c| c.kind() == ComponentKind::Njfet)
        .unwrap();
    assert_eq!(jfet.params.get("vto").unwrap().as_str(), "-3");
    assert_eq!(jfet.params.get("beta").unwrap().as_str(), "2m");
}
