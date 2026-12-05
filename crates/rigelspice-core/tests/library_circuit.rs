//! Components that use library parts: netlists and the circuit file (feature 010,
//! contracts/circuit-file.md and research R10).

use std::cell::Cell;
use std::sync::Arc;

use rigelspice_core::check::{CheckWarning, check};
use rigelspice_core::connectivity::Connectivity;
use rigelspice_core::document::Document;
use rigelspice_core::document::format::{ParsedDocument, from_text, to_text};
use rigelspice_core::geometry::{GridPoint, Orientation, Rotation};
use rigelspice_core::library::ModelLibrary;
use rigelspice_core::netlist::writer::text_tokens;
use rigelspice_core::netlist::{generate, import};
use rigelspice_core::painting::{Area, Fill, PaintPoint, Shape, Stroke};
use rigelspice_core::schematic::edit::{
    Selection, add_label, add_painting, add_text_block, add_wire, copy_items, delete_items, paste,
    place_component,
};
use rigelspice_core::schematic::{
    ComponentId, ComponentKind, ComponentParams, LibraryPart, ModelName, NodeName, PartFields,
    Schematic, TextOrigin,
};

fn p(x: i32, y: i32) -> GridPoint {
    GridPoint::new(x, y)
}

fn part(library: &str, name: &str) -> Arc<LibraryPart> {
    static LIBRARY: std::sync::OnceLock<ModelLibrary> = std::sync::OnceLock::new();
    let library_data = LIBRARY.get_or_init(|| ModelLibrary::bundled().expect("it loads"));
    Arc::clone(
        &library_data
            .entry(library, name)
            .unwrap_or_else(|| panic!("{library}/{name}"))
            .part,
    )
}

/// `part` with another definition under the same names.
fn changed(part: &LibraryPart) -> Arc<LibraryPart> {
    let mut definition = part.definition().to_vec();
    definition.insert(0, "* changed".to_owned());
    Arc::new(
        LibraryPart::new(PartFields {
            library: part.library().to_owned(),
            name: part.name().to_owned(),
            symbol: part.symbol(),
            form: part.form(),
            model: part.model().as_str().to_owned(),
            nodes: part.nodes().iter().map(|n| n.as_str().to_owned()).collect(),
            instance: part.instance().to_owned(),
            definition,
        })
        .expect("still a part"),
    )
}

/// Places a diode at `(x, 0)` with `part`, its anode labeled `in<x>` and its cathode `out<x>`.
fn diode(s: &mut Schematic, x: i32, part: &Arc<LibraryPart>) -> ComponentId {
    let id = place_component(s, ComponentKind::Diode, p(x, 0), Orientation::default());
    add_label(s, p(x - 2, 0), NodeName::new(&format!("in{x}")).unwrap());
    add_label(s, p(x + 2, 0), NodeName::new(&format!("out{x}")).unwrap());
    set(s, id, part);
    id
}

fn set(s: &mut Schematic, id: ComponentId, part: &Arc<LibraryPart>) {
    s.component_mut(id)
        .unwrap()
        .params
        .set_library_part(Arc::clone(part))
        .expect("the part fits");
}

fn netlist(s: &Schematic) -> String {
    generate(s).unwrap().text()
}

fn lines_starting<'a>(text: &'a str, start: &str) -> Vec<&'a str> {
    text.lines().filter(|l| l.starts_with(start)).collect()
}

fn reload(s: &Schematic) -> ParsedDocument {
    from_text(&to_text(s)).unwrap()
}

fn assert_round_trip(s: &Schematic) {
    let loaded = reload(s);
    assert!(loaded.warnings.is_empty(), "{:?}", loaded.warnings);
    assert!(
        s.content_eq(&loaded.schematic),
        "{}\n{:#?}",
        to_text(s),
        loaded.schematic
    );
    assert_eq!(to_text(&loaded.schematic), to_text(s), "stable text");
}

#[test]
fn a_part_is_accepted_only_by_its_own_kind() {
    let diode_part = part("Diodes", "1N4148");
    for kind in ComponentKind::ALL {
        let mut params = ComponentParams::defaults(kind);
        let before = params.clone();
        let result = params.set_library_part(Arc::clone(&diode_part));
        if kind == ComponentKind::Diode {
            assert_eq!(result, Ok(()));
            assert_eq!(params.library_part(), Some(&diode_part));
            assert_eq!(params.external_model(), None);
            assert_eq!(params.main_value(), "1N4148");
            assert!(params.meta().is_empty());
            assert!(params.values().is_empty());
            assert_eq!(params.model_field_count(), 0);
        } else {
            assert!(result.is_err(), "{kind:?}");
            assert_eq!(params, before);
        }
    }
    assert!(ComponentKind::Diode.offers_library_parts());
    assert!(!ComponentKind::Resistor.offers_library_parts());
}

/// One part of every symbol.
const SAMPLES: [(ComponentKind, &str, &str); 9] = [
    (ComponentKind::Diode, "Diodes", "1N4148"),
    (ComponentKind::ZenerDiode, "Z-Diodes", "1N746"),
    (ComponentKind::SchottkyDiode, "DiodesSchottky", "1N5711"),
    (ComponentKind::Led, "LEDs", "red"),
    (ComponentKind::Npn, "Transistors", "2N2219A"),
    (ComponentKind::Pnp, "Transistors", "2N2905A"),
    (ComponentKind::Nmos, "VDMOS_IR", "IRF740"),
    (ComponentKind::Pmos, "VDMOS_IR", "IRLML6401_AB"),
    (ComponentKind::OpAmp, "SpiceOpamp", "LM324"),
];

#[test]
fn every_kind_with_a_symbol_takes_its_own_parts_only() {
    for kind in ComponentKind::ALL {
        let expected = SAMPLES.iter().any(|(k, ..)| *k == kind);
        assert_eq!(kind.offers_library_parts(), expected, "{kind:?}");
        for (of, library, name) in SAMPLES {
            let mut params = ComponentParams::defaults(kind);
            let result = params.set_library_part(part(library, name));
            assert_eq!(result.is_ok(), kind == of, "{kind:?} {name}");
            if kind == of {
                assert_eq!(params.main_value(), name);
                assert!(params.meta().is_empty(), "{kind:?}");
            }
        }
    }
}

/// Places `kind` at `(x, 0)` with a part and labels every terminal `<terminal><x>`.
fn labeled(s: &mut Schematic, x: i32, kind: ComponentKind, part: &Arc<LibraryPart>) -> ComponentId {
    let id = place_component(s, kind, p(x, 0), Orientation::default());
    set(s, id, part);
    let c = s.component(id).unwrap();
    let ends: Vec<(GridPoint, String)> = c
        .terminal_points()
        .into_iter()
        .zip(c.params.terminals().iter().map(|t| t.name.to_string()))
        .collect();
    for (at, name) in ends {
        add_label(s, at, NodeName::new(&format!("{name}{x}")).unwrap());
    }
    id
}

#[test]
fn a_mos_part_fixes_the_geometry_and_has_no_bulk_terminal() {
    let mut s = Schematic::new("t");
    let id = place_component(&mut s, ComponentKind::Nmos, p(0, 0), Orientation::default());
    s.component_mut(id).unwrap().params.set_bulk_exposed(true);
    assert_eq!(s.component(id).unwrap().params.terminals().len(), 4);
    set(&mut s, id, &part("MOSFETs", "BSS123"));
    let params = &mut s.component_mut(id).unwrap().params;
    assert_eq!(params.bulk_exposed(), None);
    assert_eq!(params.terminals().len(), 3);
    assert!(params.meta().is_empty() && params.values().is_empty());
    assert!(!params.set("w", rigelspice_core::units::Value::new("1u")));
    params.set_bulk_exposed(true);
    assert_eq!(params.terminals().len(), 3, "the part has no bulk terminal");

    let mut s = Schematic::new("t");
    labeled(&mut s, 0, ComponentKind::Nmos, &part("MOSFETs", "BSS123"));
    let text = netlist(&s);
    let line = lines_starting(&text, "M1 ")[0];
    assert!(
        line.starts_with("M1 d0 g0 s0 s0 MOSFETs_BSS123 L="),
        "{line}"
    );
    assert!(line.contains(" W="), "{line}");
    assert_round_trip(&s);
}

#[test]
fn transistor_subcircuits_connect_their_terminals_by_name() {
    let mut s = Schematic::new("t");
    labeled(
        &mut s,
        0,
        ComponentKind::Npn,
        &part("BJT_Darlington", "TIP142"),
    );
    labeled(&mut s, 10, ComponentKind::Nmos, &part("NMOSFETs", "BS170"));
    let text = netlist(&s);
    assert!(
        text.contains("\nXQ1 0 c0 b0 e0 BJT_Darlington_TIP142\n"),
        "{text}"
    );
    assert!(
        text.contains("\nXM1 0 g10 d10 s10 NMOSFETs_BS170\n"),
        "{text}"
    );
    assert_round_trip(&s);
}

#[test]
fn every_symbol_round_trips() {
    let mut s = Schematic::new("every symbol");
    for (i, (kind, library, name)) in SAMPLES.into_iter().enumerate() {
        labeled(&mut s, 10 * i as i32, kind, &part(library, name));
    }
    assert_round_trip(&s);
    let text = netlist(&s);
    // The op-amp keeps its own designator as the element name.
    assert!(
        text.contains("\nX1 0 inp80 inn80 vp80 vn80 out80 SpiceOpamp_LM324\n"),
        "{text}"
    );
}

#[test]
fn a_library_op_amp_has_supply_terminals_that_follow_its_orientation() {
    let names = |params: &ComponentParams| -> Vec<String> {
        params
            .terminals()
            .iter()
            .map(|t| t.name.to_string())
            .collect()
    };
    let turned = Orientation {
        rotation: Rotation::R90,
        mirrored: true,
    };
    let mut s = Schematic::new("t");
    let id = place_component(&mut s, ComponentKind::OpAmp, p(0, 0), turned);
    let before = s.component(id).unwrap().terminal_points();
    assert_eq!(
        names(&s.component(id).unwrap().params),
        ["inp", "inn", "out"]
    );
    add_wire(&mut s, &[before[0], p(before[0].x + 9, before[0].y)]).unwrap();
    let wires = s.wires.clone();
    set(&mut s, id, &part("SpiceOpamp", "LM324"));
    let c = s.component(id).unwrap();
    assert_eq!(names(&c.params), ["inp", "inn", "out", "vp", "vn"]);
    let points = c.terminal_points();
    assert_eq!(&points[..3], &before[..], "the old terminals stay");
    let supply = |y| turned.apply(p(0, y));
    assert_eq!(points[3..], [supply(-2), supply(2)]);
    assert_eq!(s.wires, wires);

    // Back to the ideal op-amp: the wires stay.
    s.component_mut(id).unwrap().params.set_external_model(None);
    let c = s.component(id).unwrap();
    assert_eq!(c.params, ComponentParams::defaults(ComponentKind::OpAmp));
    assert_eq!(s.wires, wires);
}

#[test]
fn unwired_supplies_are_reported_before_a_run() {
    let mut s = Schematic::new("t");
    let id = place_component(
        &mut s,
        ComponentKind::OpAmp,
        p(0, 0),
        Orientation::default(),
    );
    set(&mut s, id, &part("SpiceOpamp", "LM324"));
    let warnings = check(&s, &Connectivity::build(&s, &text_tokens(&s)));
    for terminal in ["vp", "vn"] {
        assert!(
            warnings.contains(&CheckWarning::UnconnectedTerminal {
                designator: "X1".into(),
                terminal: terminal.into(),
            }),
            "{warnings:?}"
        );
    }
    assert!(
        !warnings
            .iter()
            .any(|w| matches!(w, CheckWarning::UndefinedModel { .. })),
        "{warnings:?}"
    );
}

#[test]
fn an_ideal_op_amp_is_written_as_before() {
    let mut s = Schematic::new("t");
    place_component(
        &mut s,
        ComponentKind::OpAmp,
        p(0, 0),
        Orientation::default(),
    );
    let text = to_text(&s);
    assert!(text.contains("\"version\":2"), "{text}");
    assert!(
        text.contains(
            ".subckt opamp_X1 inp inn out\nRin inp inn r=10meg\nE1 int 0 inp inn 100k\n\
             Rout int out r=10\n.ends opamp_X1\n"
        ),
        "{text}"
    );
    assert!(!text.contains("part"), "{text}");
    assert_round_trip(&s);
}

#[test]
fn choosing_a_name_or_the_built_in_model_leaves_the_part() {
    let mut params = ComponentParams::defaults(ComponentKind::Diode);
    params.set_library_part(part("Diodes", "1N4148")).unwrap();
    let name = ModelName::new("own").unwrap();
    params.set_external_model(Some(name.clone()));
    assert_eq!(params.library_part(), None);
    assert_eq!(params.external_model(), Some(&name));
    params.set_library_part(part("Diodes", "1N4148")).unwrap();
    assert_eq!(params.external_model(), None);
    params.set_external_model(None);
    assert_eq!(params, ComponentParams::defaults(ComponentKind::Diode));
}

#[test]
fn a_device_part_is_an_element_with_a_model() {
    let mut s = Schematic::new("t");
    diode(&mut s, 0, &part("Diodes", "1N4148"));
    let text = netlist(&s);
    assert!(text.contains("\nD1 in0 out0 Diodes_1N4148\n"), "{text}");
    let models = lines_starting(&text, ".MODEL ");
    assert_eq!(models.len(), 1);
    assert!(models[0].starts_with(".MODEL Diodes_1N4148 D ("), "{text}");
}

#[test]
fn a_subcircuit_part_is_an_x_element() {
    let mut s = Schematic::new("t");
    diode(&mut s, 0, &part("Varactor_RF", "BB439"));
    let text = netlist(&s);
    assert!(
        text.contains("\nXD1 0 out0 in0 Varactor_RF_BB439\n"),
        "{text}"
    );
    assert!(text.contains(".SUBCKT Varactor_RF_BB439 "), "{text}");
}

#[test]
fn users_of_one_part_share_its_definition() {
    let mut s = Schematic::new("t");
    let shared = part("Diodes", "1N4148");
    let first = diode(&mut s, 0, &shared);
    let second = diode(&mut s, 10, &shared);
    diode(&mut s, 20, &part("Diodes", "1N4007"));
    let text = netlist(&s);
    assert_eq!(lines_starting(&text, ".MODEL ").len(), 2);
    // Definitions are in the order of their names.
    let at = |name: &str| text.find(name).unwrap();
    assert!(at(".MODEL Diodes_1N4007") < at(".MODEL Diodes_1N4148"));
    assert_round_trip(&s);

    // The definition goes with its last user.
    let delete = |s: &mut Schematic, id| {
        let selection = Selection {
            components: [id].into(),
            ..Selection::default()
        };
        delete_items(s, &selection);
    };
    delete(&mut s, first);
    assert!(netlist(&s).contains(".MODEL Diodes_1N4148"));
    delete(&mut s, second);
    assert!(!netlist(&s).contains("1N4148"));
}

#[test]
fn a_name_a_text_block_defines_is_not_taken() {
    for definition in [
        ".model Diodes_1N4148 D(is=1n)",
        ".MODEL diodes_1n4148 D",
        ".subckt Diodes_1N4148 a k\nR1 a k 1\n.ends",
    ] {
        let mut s = Schematic::new("t");
        diode(&mut s, 0, &part("Diodes", "1N4148"));
        add_text_block(&mut s, p(0, 10), definition, TextOrigin::User);
        let text = netlist(&s);
        assert!(text.contains("\nD1 in0 out0 Diodes_1N4148_2\n"), "{text}");
        assert!(text.contains(".MODEL Diodes_1N4148_2 D ("), "{text}");
        assert_round_trip(&s);
    }
}

#[test]
fn a_name_that_text_only_mentions_stays() {
    let mut s = Schematic::new("t");
    diode(&mut s, 0, &part("Diodes", "1N4148"));
    add_text_block(
        &mut s,
        p(0, 10),
        "* uses Diodes_1N4148 and XD1\n.save @d1[id]",
        TextOrigin::User,
    );
    assert!(netlist(&s).contains("\nD1 in0 out0 Diodes_1N4148\n"));
}

#[test]
fn an_external_model_and_a_differing_part_keep_their_own_names() {
    let mut s = Schematic::new("t");
    let original = part("Diodes", "1N4148");
    diode(&mut s, 0, &original);
    let external = place_component(
        &mut s,
        ComponentKind::Diode,
        p(10, 0),
        Orientation::default(),
    );
    s.component_mut(external)
        .unwrap()
        .params
        .set_external_model(Some(ModelName::new("Diodes_1N4148").unwrap()));
    let text = netlist(&s);
    assert!(text.contains("D1 in0 out0 Diodes_1N4148_2"), "{text}");

    let mut s = Schematic::new("t");
    diode(&mut s, 0, &original);
    diode(&mut s, 10, &changed(&original));
    let text = netlist(&s);
    assert!(text.contains("\nD1 in0 out0 Diodes_1N4148\n"), "{text}");
    assert!(text.contains("\nD2 in10 out10 Diodes_1N4148_2\n"), "{text}");
    assert_eq!(lines_starting(&text, ".MODEL ").len(), 2);
    assert_round_trip(&s);
}

#[test]
fn element_names_are_unique() {
    let mut s = Schematic::new("t");
    diode(&mut s, 0, &part("Varactor_RF", "BB439"));
    let amp = place_component(
        &mut s,
        ComponentKind::OpAmp,
        p(20, 0),
        Orientation::default(),
    );
    s.component_mut(amp).unwrap().designator =
        Some(rigelspice_core::schematic::Designator::new("XD1", 'X').unwrap());
    let text = netlist(&s);
    assert!(
        text.contains("\nXD1_2 0 out0 in0 Varactor_RF_BB439\n"),
        "{text}"
    );
    assert_round_trip(&s);
}

#[test]
fn a_saved_circuit_holds_its_parts() {
    let mut s = Schematic::new("parts");
    diode(&mut s, 0, &part("Diodes", "1N4148"));
    diode(&mut s, 10, &part("Varactor_RF", "BB439"));
    let text = to_text(&s);
    assert!(text.contains("\"version\":4"), "{text}");
    assert!(text.contains(r#""part":"Diodes_1N4148""#), "{text}");
    assert!(text.contains(r#""el":"XD2""#), "{text}");
    assert!(
        text.contains(r#""part_begin":"Varactor_RF_BB439""#),
        "{text}"
    );
    assert!(text.contains(r#""part_end":"Varactor_RF_BB439""#), "{text}");
    assert_round_trip(&s);
}

#[test]
fn the_version_depends_on_the_content() {
    let version = |s: &Schematic| {
        let text = to_text(s);
        [2, 3, 4]
            .into_iter()
            .find(|v| text.contains(&format!("\"version\":{v}")))
            .expect("a version")
    };
    let mut s = Schematic::new("t");
    place_component(
        &mut s,
        ComponentKind::Diode,
        p(0, 0),
        Orientation::default(),
    );
    assert_eq!(version(&s), 2);
    add_painting(
        &mut s,
        Shape::Rectangle {
            area: Area::new(PaintPoint::new(0, 0), PaintPoint::new(100, 100)),
            stroke: Stroke::default(),
            fill: Fill::default(),
        },
    )
    .unwrap();
    assert_eq!(version(&s), 3);
    diode(&mut s, 10, &part("Diodes", "1N4148"));
    assert_eq!(version(&s), 4);
}

/// The saved text of one diode with a sub-circuit part, edited by `edit`.
fn edited(edit: impl Fn(&str) -> Option<String>) -> ParsedDocument {
    let mut s = Schematic::new("t");
    diode(&mut s, 0, &part("Varactor_RF", "BB439"));
    let text: String = to_text(&s)
        .lines()
        .filter_map(edit)
        .map(|l| l + "\n")
        .collect();
    from_text(&text).unwrap()
}

fn kept_text(loaded: &ParsedDocument) -> String {
    loaded
        .schematic
        .text_blocks
        .iter()
        .map(|t| t.text.as_str())
        .collect::<Vec<_>>()
        .join("\n")
}

fn assert_kept(loaded: &ParsedDocument, expected: &[&str]) {
    assert!(
        loaded.warnings.iter().any(|w| w.message.contains("D1")),
        "{:?}",
        loaded.warnings
    );
    assert!(loaded.schematic.component_by_designator("D1").is_none());
    let text = kept_text(loaded);
    for part in expected {
        assert!(text.contains(part), "{part} in {text}");
    }
}

#[test]
fn a_damaged_part_is_kept_as_text() {
    // The section markers are gone: the lines of the definition are ordinary netlist lines.
    let no_element = edited(|l| (!l.starts_with("XD1 ")).then(|| l.to_owned()));
    assert_kept(&no_element, &[".SUBCKT Varactor_RF_BB439"]);

    let other_name = edited(|l| {
        Some(if l.starts_with("XD1 ") {
            "XD1 0 a b something_else".to_owned()
        } else {
            l.to_owned()
        })
    });
    assert_kept(
        &other_name,
        &["XD1 0 a b something_else", ".SUBCKT Varactor_RF_BB439"],
    );

    let inside = Cell::new(false);
    let no_section = edited(|l| {
        if l.contains("part_begin") || l.contains("part_end") {
            inside.set(l.contains("part_begin"));
            return None;
        }
        (!inside.get()).then(|| l.to_owned())
    });
    assert_kept(&no_section, &["XD1 0 out0 in0 Varactor_RF_BB439"]);

    let broken = edited(|l| (l.trim() != ".ENDS").then(|| l.to_owned()));
    assert_kept(
        &broken,
        &[
            "XD1 0 out0 in0 Varactor_RF_BB439",
            ".SUBCKT Varactor_RF_BB439",
        ],
    );
}

#[test]
fn an_unused_section_is_kept_as_text() {
    let loaded =
        edited(|l| (!(l.starts_with("XD1 ") || l.contains(r#""c":"D1""#))).then(|| l.to_owned()));
    let text = kept_text(&loaded);
    assert!(text.contains(".SUBCKT Varactor_RF_BB439"), "{text}");
}

#[test]
fn copy_paste_and_undo_keep_the_part() {
    let shared = part("Diodes", "1N4148");
    let mut doc = Document::new();
    let id =
        doc.apply(|s| place_component(s, ComponentKind::Diode, p(0, 0), Orientation::default()));
    doc.apply(|s| set(s, id, &shared));
    let selection = Selection {
        components: [id].into(),
        ..Selection::default()
    };
    let clip = copy_items(&doc.schematic, &selection);
    let mut other = Schematic::new("other");
    let pasted = paste(&mut other, &clip, p(5, 5));
    let pasted = *pasted.components.iter().next().unwrap();
    assert_eq!(
        other.component(pasted).unwrap().params.library_part(),
        Some(&shared)
    );
    assert!(netlist(&other).contains(".MODEL Diodes_1N4148"));

    doc.apply(|s| s.component_mut(id).unwrap().params.set_external_model(None));
    assert!(doc.undo());
    assert_eq!(
        doc.schematic.component(id).unwrap().params.library_part(),
        Some(&shared)
    );
}

#[test]
fn a_foreign_netlist_gains_no_part() {
    let mut s = Schematic::new("t");
    diode(&mut s, 0, &part("Diodes", "1N4148"));
    let (imported, _) = import(&netlist(&s)).unwrap();
    assert!(
        imported
            .components
            .iter()
            .all(|c| c.params.library_part().is_none())
    );
}
