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
    let (s, report) = import_fixture("rc_with_diode.cir");
    assert_eq!(report.placed_elements, 3);
    assert_eq!(report.verbatim_lines, 3, "D1, its .model and .tran");
    assert_eq!(designators(&s), ["C1", "R1", "V1"]);
    assert_eq!(label_names(&s), ["in", "out"]);
    assert!(
        s.components
            .iter()
            .any(|c| c.kind() == ComponentKind::Ground)
    );
    let text = imported_text(&s);
    assert!(text.contains("D1 out 0 dclamp"));
    assert!(text.contains(".model dclamp D(IS=1e-14)"));
    assert!(text.contains(".tran 10u 5m uic"));
    assert!(report.notes.iter().any(|n| n.starts_with("D1:")));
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
    let (s, report) = import_fixture("pulse_and_subckt.cir");
    assert_eq!(designators(&s), ["R9"]);
    assert_eq!(report.placed_elements, 1);
    assert_eq!(
        report.verbatim_lines, 4,
        "V1 PULSE, X1, .subckt block, .control block"
    );
    let text = imported_text(&s);
    for needle in [
        "PULSE(0 1 0 1u 1u 1m 2m)",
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
