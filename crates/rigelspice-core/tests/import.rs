//! Import of hand-written netlists (FR-031a, contracts/netlist-import.md).

mod common;

use rigelspice_core::netlist::import;
use rigelspice_core::schematic::{ComponentKind, Schematic, SwitchState, TextOrigin};

fn import_fixture(name: &str) -> (Schematic, rigelspice_core::netlist::ImportReport) {
    import(&common::data_text(&format!("import/{name}"))).expect("import")
}

fn designators(s: &Schematic) -> Vec<String> {
    let mut v: Vec<String> = s
        .components
        .iter()
        .filter_map(|c| c.designator.as_ref().map(ToString::to_string))
        .collect();
    v.sort();
    v
}

fn label_names(s: &Schematic) -> Vec<String> {
    let mut v: Vec<String> = s.labels.iter().map(|l| l.name.to_string()).collect();
    v.sort();
    v.dedup();
    v
}

fn imported_text(s: &Schematic) -> &str {
    let blocks: Vec<_> = s
        .text_blocks
        .iter()
        .filter(|t| t.origin == TextOrigin::Imported)
        .collect();
    assert_eq!(blocks.len(), 1);
    &blocks[0].text
}

#[test]
fn rc_with_diode() {
    // Feature 002 changes this: the diode, once kept as text, is now a symbol (FR-022).
    let (s, report) = import_fixture("rc_with_diode.cir");
    assert_eq!(report.placed_elements, 4);
    assert_eq!(report.verbatim_lines, 1, "only .tran");
    assert_eq!(designators(&s), ["C1", "D1", "R1", "V1"]);
    assert_eq!(label_names(&s), ["in", "out"]);
    assert!(
        s.components
            .iter()
            .any(|c| c.kind() == ComponentKind::Ground)
    );
    let d1 = s.component_by_designator("D1").unwrap();
    assert_eq!(d1.kind(), ComponentKind::Diode);
    assert_eq!(d1.params.external_model(), None);
    assert_eq!(d1.params.get("is").unwrap().as_str(), "1e-14");
    assert_eq!(d1.params.get("rs").unwrap().as_str(), "");
    let text = imported_text(&s);
    assert!(!text.contains(".model"), "the model is consumed");
    assert!(text.contains(".tran 10u 5m uic"));
}

#[test]
fn switches_take_parameters_from_their_models() {
    let (s, report) = import_fixture("switches.cir");
    assert_eq!(report.placed_elements, 8);
    assert_eq!(report.verbatim_lines, 1, "only .tran");
    let text = imported_text(&s);
    assert!(!text.contains(".model"), "switch models are consumed");
    let s1 = s.component_by_designator("S1").unwrap();
    assert_eq!(s1.kind(), ComponentKind::VoltageSwitch);
    assert_eq!(s1.params.get("vt").unwrap().as_str(), "1");
    assert_eq!(s1.params.get("vh").unwrap().as_str(), "0.1");
    assert_eq!(s1.params.switch_state(), Some(SwitchState::Off));
    let w1 = s.component_by_designator("W1").unwrap();
    assert_eq!(w1.kind(), ComponentKind::CurrentSwitch);
    assert_eq!(w1.params.get("control").unwrap().as_str(), "Vsense");
    assert_eq!(w1.params.get("it").unwrap().as_str(), "1m");
    assert_eq!(w1.params.get("ih").unwrap().as_str(), "0.1m");
    let vdrive = s.component_by_designator("Vdrive").unwrap();
    assert_eq!(vdrive.kind(), ComponentKind::AcVoltageSource);
}

#[test]
fn continuations_comments_and_case() {
    let (s, report) = import_fixture("continuations.cir");
    assert_eq!(report.placed_elements, 3);
    assert_eq!(report.verbatim_lines, 1);
    assert_eq!(
        s.component_by_designator("VIN")
            .unwrap()
            .params
            .get("dc")
            .unwrap()
            .as_str(),
        "1"
    );
    assert_eq!(
        s.component_by_designator("r1")
            .unwrap()
            .params
            .get("r")
            .unwrap()
            .as_str(),
        "2k"
    );
    // GND and gnd are ground: two ground symbols (VIN- and C1-).
    let grounds = s
        .components
        .iter()
        .filter(|c| c.kind() == ComponentKind::Ground)
        .count();
    assert_eq!(grounds, 2);
    assert!(imported_text(&s).contains(".TRAN 10u\n+ 5m"));
}

#[test]
fn pulse_subcircuit_and_control_are_verbatim() {
    // Feature 002 changes this: the pulse source is now a symbol (FR-022).
    let (s, report) = import_fixture("pulse_and_subckt.cir");
    assert_eq!(designators(&s), ["R9", "V1"]);
    assert_eq!(report.placed_elements, 2);
    assert_eq!(
        report.verbatim_lines, 3,
        "X1, .subckt block, .control block"
    );
    let v1 = s.component_by_designator("V1").unwrap();
    assert_eq!(v1.kind(), ComponentKind::PulseVoltageSource);
    assert_eq!(v1.params.get("pw").unwrap().as_str(), "1m");
    let text = imported_text(&s);
    for needle in [
        "X1 in out rc",
        ".subckt rc a b",
        ".ends",
        ".control",
        ".endc",
    ] {
        assert!(text.contains(needle), "{needle}");
    }
}

#[test]
fn shared_model_keeps_every_involved_line() {
    let (s, report) = import_fixture("shared_model.cir");
    assert_eq!(designators(&s), ["Ra", "Rb", "V1", "V2"]);
    assert_eq!(report.verbatim_lines, 6);
    let text = imported_text(&s);
    assert!(text.contains("S1 s a c 0 smod"));
    assert!(text.contains("S2 s b c 0 smod"));
    assert!(text.contains(".model smod"));
}

#[test]
fn layout_is_deterministic_and_does_not_overlap() {
    for name in [
        "rc_with_diode.cir",
        "switches.cir",
        "continuations.cir",
        "pulse_and_subckt.cir",
        "shared_model.cir",
    ] {
        let (a, _) = import_fixture(name);
        let (b, _) = import_fixture(name);
        assert!(a.content_eq(&b), "{name}");
        let mut positions: Vec<_> = a
            .components
            .iter()
            .filter(|c| c.designator.is_some())
            .map(|c| c.position)
            .collect();
        let n = positions.len();
        positions.sort();
        positions.dedup();
        assert_eq!(positions.len(), n, "{name}: overlapping components");
        // Symbols are at most 6 grid units wide including stubs; neighbors are 12 apart.
        for (i, p) in positions.iter().enumerate() {
            for q in &positions[i + 1..] {
                assert!((p.x - q.x).abs() >= 8 || (p.y - q.y).abs() >= 8, "{name}");
            }
        }
    }
}

// ---------------------------------------------------------------- Feature 002, US5 (T085)

/// Every element line of a fixture must end up somewhere: as a component, as the sense source
/// of one, or verbatim in the imported text.
fn assert_nothing_lost(name: &str, s: &Schematic) {
    let fixture = common::data_text(&format!("import/{name}"));
    let text: String = s.text_blocks.iter().map(|t| t.text.as_str()).collect();
    let mut inside_subcircuit = false;
    for line in fixture.lines().skip(1) {
        let line = line.trim();
        let first = line.split_whitespace().next().unwrap_or("");
        match first {
            ".subckt" => inside_subcircuit = true,
            ".ends" => inside_subcircuit = false,
            _ => {}
        }
        if inside_subcircuit || !first.starts_with(|c: char| c.is_ascii_alphabetic()) {
            continue;
        }
        let kept_as_text = text.lines().any(|l| l.trim() == line);
        let placed = s.component_by_designator(first).is_some();
        let sense = s.sense_names().any(|n| n.eq_ignore_ascii_case(first));
        assert_eq!(
            [kept_as_text, placed, sense].iter().filter(|&&x| x).count(),
            1,
            "{name}: {line}"
        );
    }
}

fn kind_of(s: &Schematic, designator: &str) -> ComponentKind {
    s.component_by_designator(designator)
        .unwrap_or_else(|| panic!("{designator} is not placed"))
        .kind()
}

fn value(s: &Schematic, designator: &str, key: &str) -> String {
    s.component_by_designator(designator)
        .unwrap()
        .params
        .get(key)
        .unwrap_or_else(|| panic!("{designator} has no {key}"))
        .to_string()
}

fn external(s: &Schematic, designator: &str) -> Option<String> {
    s.component_by_designator(designator)
        .unwrap()
        .params
        .external_model()
        .map(ToString::to_string)
}

#[test]
fn semiconductors_take_or_refer_to_their_models() {
    use ComponentKind::*;
    let (s, report) = import_fixture("semiconductors.cir");
    assert_nothing_lost("semiconductors.cir", &s);
    assert_eq!(report.placed_elements, 16);
    for (designator, kind) in [
        ("D1", Diode),
        ("D2", Diode),
        ("D3", Diode),
        ("Q1", Npn),
        ("M1", Nmos),
        ("M2", Nmos),
    ] {
        assert_eq!(kind_of(&s, designator), kind, "{designator}");
    }
    // A shared model the popup can hold is copied into every user.
    for d in ["D1", "D2"] {
        assert_eq!(external(&s, d), None);
        assert_eq!(value(&s, d, "is"), "2e-14");
        assert_eq!(value(&s, d, "rs"), "1");
        assert_eq!(value(&s, d, "n"), "");
    }
    // Parameters the popup does not offer keep the model by name.
    assert_eq!(external(&s, "D3").as_deref(), Some("dext"));
    assert_eq!(external(&s, "M2").as_deref(), Some("nbody"));
    assert_eq!(value(&s, "Q1", "bf"), "80");
    let m1 = s.component_by_designator("M1").unwrap();
    assert_eq!(m1.params.bulk_exposed(), Some(true));
    assert_eq!(value(&s, "M1", "w"), "20u");
    assert_eq!(value(&s, "M1", "vto"), "1");
    let m2 = s.component_by_designator("M2").unwrap();
    assert_eq!(m2.params.bulk_exposed(), Some(false));
    let text = imported_text(&s);
    assert!(text.contains(".model dext") && text.contains(".model nbody"));
    for consumed in ["dshared", ".model qn", ".model nm "] {
        assert!(!text.contains(consumed), "{consumed}: {text}");
    }
}

#[test]
fn every_source_form_is_placed() {
    use ComponentKind::*;
    let (s, report) = import_fixture("sources.cir");
    assert_nothing_lost("sources.cir", &s);
    assert_eq!(report.placed_elements, 21);
    assert_eq!(report.verbatim_lines, 2, ".param and .tran");
    for (designator, kind) in [
        ("V1", DcVoltageSource),
        ("V2", AcVoltageSource),
        ("V3", PulseVoltageSource),
        ("V4", PulseVoltageSource),
        ("V5", PwlVoltageSource),
        ("I1", DcCurrentSource),
        ("I2", AcCurrentSource),
        ("I3", PulseCurrentSource),
        ("I4", PwlCurrentSource),
        ("V6", AcVoltageSource),
    ] {
        assert_eq!(kind_of(&s, designator), kind, "{designator}");
    }
    assert_eq!(value(&s, "V3", "td"), "");
    assert_eq!(value(&s, "V4", "dc"), "0");
    let v5 = s.component_by_designator("V5").unwrap();
    assert_eq!(v5.params.points().unwrap().len(), 3);
    assert_eq!(value(&s, "V6", "ac_mag"), "amp");
    assert_eq!(value(&s, "R10", "r"), "rv");
    assert_eq!(value(&s, "C1", "c"), "1u");
}

#[test]
fn sense_sources_become_control_terminals() {
    use ComponentKind::*;
    let (s, report) = import_fixture("controlled.cir");
    assert_nothing_lost("controlled.cir", &s);
    // Each sense source counts as part of its component.
    assert_eq!(report.placed_elements, 11);
    for (designator, kind) in [("F1", Cccs), ("H1", Ccvs), ("E1", Vcvs), ("G1", Vccs)] {
        assert_eq!(kind_of(&s, designator), kind);
    }
    let mut kept: Vec<&str> = s.sense_names().collect();
    kept.sort_unstable();
    assert_eq!(kept, ["Vs1", "Vs2"]);
    assert!(s.component_by_designator("Vs1").is_none());
    // The control terminals keep the nodes of the sense source.
    assert!(label_names(&s).iter().any(|n| n == "a"));
    let generated = rigelspice_core::netlist::generate(&s).unwrap().text();
    for line in ["F1 0 f Vs1 2", "Vs1 a 0 DC 0", "Vs2 b 0 DC 0"] {
        assert!(
            generated.lines().any(|l| l.eq_ignore_ascii_case(line)),
            "{line}\n{generated}"
        );
    }
}

#[test]
fn behavioral_sources_keep_their_expressions() {
    use ComponentKind::*;
    let (s, report) = import_fixture("behavioral.cir");
    assert_nothing_lost("behavioral.cir", &s);
    assert_eq!(report.placed_elements, 9);
    assert_eq!(kind_of(&s, "B1"), BehavioralVoltageSource);
    assert_eq!(kind_of(&s, "B2"), BehavioralCurrentSource);
    assert_eq!(kind_of(&s, "B3"), BehavioralVoltageSource);
    assert_eq!(value(&s, "B2", "expr"), "v(a,b) < 0 ? 1m : 2m");
    assert_eq!(value(&s, "B3", "expr"), "i(V1)*1k + v(m)");
    for node in ["a", "b", "m"] {
        assert!(label_names(&s).iter().any(|n| n == node), "{node}");
    }
}

#[test]
fn unsupported_forms_stay_as_text_with_a_note_each() {
    let (s, report) = import_fixture("unsupported.cir");
    assert_nothing_lost("unsupported.cir", &s);
    assert_eq!(
        designators(&s),
        [
            "R1", "R10", "R2", "R3", "R4", "R5", "R6", "R7", "R8", "R9", "V1", "Vs", "W1"
        ]
    );
    for element in [
        "D1", "Q1", "V2", "V3", "E1", "E2", "B1", "F1", "H1", "Q2", "X1",
    ] {
        assert!(
            report
                .notes
                .iter()
                .any(|n| n.starts_with(&format!("{element}:"))),
            "{element}: {:?}",
            report.notes
        );
    }
    let note = |element: &str| {
        report
            .notes
            .iter()
            .find(|n| n.starts_with(element))
            .unwrap()
            .clone()
    };
    assert!(note("F1:").contains("zero-volt"));
    assert!(note("H1:").contains("zero-volt"));
    assert!(note("Q2:").contains("model is not in the netlist"));
}

#[test]
fn imported_layouts_do_not_overlap() {
    for name in [
        "semiconductors.cir",
        "sources.cir",
        "controlled.cir",
        "behavioral.cir",
        "unsupported.cir",
    ] {
        let (s, _) = import_fixture(name);
        let placed: Vec<_> = s
            .components
            .iter()
            .filter(|c| c.designator.is_some())
            .collect();
        for (i, a) in placed.iter().enumerate() {
            for b in &placed[i + 1..] {
                let apart = (a.position.x - b.position.x).abs() >= 8
                    || (a.position.y - b.position.y).abs() >= 8;
                assert!(apart, "{name}: {:?} {:?}", a.position, b.position);
            }
        }
        // No terminal of one component touches a terminal or wire of another by accident.
        let mut seen = std::collections::HashSet::new();
        for c in &placed {
            for point in c.terminal_points() {
                assert!(seen.insert(point), "{name}: {point:?}");
            }
        }
    }
}
