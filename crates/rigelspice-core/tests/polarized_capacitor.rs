//! The polarized capacitor of feature 025: the same element line as a plain capacitor, a kind
//! that survives saving, and an import that never invents it.

use rigelspice_core::document::format::{FormatError, from_text, to_text};
use rigelspice_core::geometry::{GridPoint, Orientation, Rotation};
use rigelspice_core::netlist::{generate, import};
use rigelspice_core::schematic::edit::{add_label, place_component, set_param};
use rigelspice_core::schematic::{ComponentKind, NodeName, Schematic};
use rigelspice_core::units::Value;

/// Places `kind` with the given values and joins its two terminals to the nodes `a` and `b`
/// (`0` is ground).
fn capacitor(
    s: &mut Schematic,
    kind: ComponentKind,
    x: i32,
    nodes: [&str; 2],
    values: &[(&str, &str)],
) {
    let id = place_component(s, kind, GridPoint::new(x, 0), Orientation::default());
    for (key, value) in values {
        assert!(set_param(s, id, key, Value::new(*value)), "{key}");
    }
    let points = s.component(id).unwrap().terminal_points();
    for (point, node) in points.into_iter().zip(nodes) {
        if node == "0" {
            place_component(s, ComponentKind::Ground, point, Orientation::default());
        } else {
            add_label(s, point, NodeName::new(node).unwrap());
        }
    }
}

fn body(s: &Schematic) -> Vec<String> {
    generate(s)
        .expect("a netlist")
        .text()
        .lines()
        .filter(|l| l.starts_with('C'))
        .map(str::to_owned)
        .collect()
}

fn mixed() -> Schematic {
    let mut s = Schematic::new("capacitors");
    capacitor(
        &mut s,
        ComponentKind::Capacitor,
        0,
        ["a", "0"],
        &[("c", "1u")],
    );
    capacitor(
        &mut s,
        ComponentKind::PolarizedCapacitor,
        14,
        ["b", "0"],
        &[("c", "4.7u"), ("ic", "2")],
    );
    s
}

/// Source: both kinds write the one element line of ngspice's `C`; polarity has no netlist form.
#[test]
fn a_polarized_capacitor_writes_the_line_of_a_plain_one() {
    let mut plain = Schematic::new("t");
    capacitor(
        &mut plain,
        ComponentKind::Capacitor,
        0,
        ["a", "0"],
        &[("c", "1u"), ("ic", "0")],
    );
    let mut polar = Schematic::new("t");
    capacitor(
        &mut polar,
        ComponentKind::PolarizedCapacitor,
        0,
        ["a", "0"],
        &[("c", "1u"), ("ic", "0")],
    );
    assert_eq!(body(&plain), ["C1 a 0 1u ic=0"]);
    assert_eq!(body(&polar), body(&plain));
}

#[test]
fn it_is_a_capacitor_in_name_letter_and_designator() {
    let kind = ComponentKind::PolarizedCapacitor;
    assert_eq!(kind.letter(), Some('C'));
    assert_eq!(kind.display_name(), "Polarized Capacitor");
    let s = mixed();
    let designators: Vec<_> = s
        .components
        .iter()
        .map(|c| {
            c.designator
                .as_ref()
                .map(ToString::to_string)
                .unwrap_or_default()
        })
        .collect();
    assert!(designators.contains(&"C1".to_owned()) && designators.contains(&"C2".to_owned()));
}

#[test]
fn both_kinds_survive_saving_and_reading() {
    let mut s = mixed();
    // Rotation and mirroring are kept too.
    let id = s.components.last().unwrap().id;
    s.component_mut(id).unwrap().orientation = Orientation {
        rotation: Rotation::R270,
        mirrored: true,
    };
    let text = to_text(&s);
    let parsed = from_text(&text).expect("a document");
    assert!(parsed.warnings.is_empty(), "{:?}", parsed.warnings);
    assert!(s.content_eq(&parsed.schematic));
    let kinds: Vec<_> = parsed
        .schematic
        .components
        .iter()
        .map(|c| c.kind())
        .collect();
    assert!(kinds.contains(&ComponentKind::Capacitor));
    assert!(kinds.contains(&ComponentKind::PolarizedCapacitor));
}

#[test]
fn only_the_polarized_part_is_marked_and_the_version_is_eight() {
    let text = to_text(&mixed());
    assert_eq!(text.matches("\"k\":\"polcap\"").count(), 1, "{text}");
    assert!(text.contains("\"version\":8"), "{text}");
    // The saved file is still a netlist with ordinary capacitor lines.
    assert!(text.lines().any(|l| l == "C2 b 0 4.7u ic=2"), "{text}");
}

#[test]
fn a_file_without_one_keeps_its_older_version() {
    let mut s = Schematic::new("plain");
    capacitor(&mut s, ComponentKind::Capacitor, 0, ["a", "0"], &[]);
    let text = to_text(&s);
    assert!(!text.contains("\"version\":8"), "{text}");
    assert!(!text.contains("polcap"), "{text}");
}

#[test]
fn a_newer_file_than_this_build_reads_is_refused() {
    let text = "t\n*@rigel {\"format\":\"rigelspice\",\"version\":10}\n.end\n";
    assert!(matches!(
        from_text(text),
        Err(FormatError::UnsupportedVersion { found: 10 })
    ));
}

#[test]
fn a_capacitor_line_without_the_hint_imports_plain() {
    let (s, report) = import("t\nC1 a 0 1u\n.end\n").unwrap();
    assert_eq!(report.placed_elements, 1);
    assert_eq!(s.components[0].kind(), ComponentKind::Capacitor);
}

#[test]
fn a_hint_in_a_file_makes_the_capacitor_polarized_and_a_stray_hint_is_dropped() {
    let text = "t\n*@rigel {\"format\":\"rigelspice\",\"version\":8}\n\
*@rigel {\"at\":[20,24],\"c\":\"C1\",\"k\":\"polcap\",\"mir\":false,\"rot\":0}\n\
*@rigel {\"at\":[40,24],\"c\":\"R1\",\"k\":\"polcap\",\"mir\":false,\"rot\":0}\n\
C1 a 0 1u\nR1 a 0 1k\n.end\n";
    let parsed = from_text(text).expect("a document");
    let kind_of = |name: &str| {
        parsed
            .schematic
            .components
            .iter()
            .find(|c| {
                c.designator
                    .as_ref()
                    .map(ToString::to_string)
                    .unwrap_or_default()
                    == name
            })
            .unwrap()
            .kind()
    };
    assert_eq!(kind_of("C1"), ComponentKind::PolarizedCapacitor);
    assert_eq!(kind_of("R1"), ComponentKind::Resistor);
    assert!(!parsed.warnings.is_empty(), "the stray hint should warn");
}
