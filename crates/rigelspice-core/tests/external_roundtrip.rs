//! Feature 023, US1: the file components in a circuit file (contracts/circuit-file.md).

mod common_external;

use common_external::{library, place, read};
use rigelspice_core::document::format::{from_text, to_text};
use rigelspice_core::schematic::{
    ComponentKind, ComponentParams, GenericDevice, NetlistBlock, Schematic, XspiceDevice,
};

fn all_kinds() -> Schematic {
    let mut s = Schematic::new("file components");
    let mut divider = library("two_parts.lib", "divider");
    divider
        .set_params(vec![("k".to_owned(), "2".to_owned())])
        .unwrap();
    place(
        &mut s,
        0,
        ComponentParams::SpiceLibrary(divider),
        &["a", "b", "0"],
    );
    let mut block = NetlistBlock::default();
    block.set_definition(std::sync::Arc::new(
        read("block.cir").block(&["in".to_owned()]).unwrap(),
    ));
    place(&mut s, 40, ComponentParams::SpiceNetlist(block), &["c"]);
    let generic = GenericDevice::new(2, 'R', "m", "1k tc=1").unwrap();
    place(
        &mut s,
        80,
        ComponentParams::SpiceGeneric(generic),
        &["a", "b"],
    );
    let xspice = XspiceDevice::new("v,vd", "amp").unwrap();
    place(
        &mut s,
        120,
        ComponentParams::XspiceGeneric(xspice),
        &["a", "b", "c"],
    );
    place(
        &mut s,
        160,
        ComponentParams::defaults(ComponentKind::SpiceLibrary),
        &[],
    );
    s
}

fn parameters(s: &Schematic) -> Vec<(String, ComponentParams)> {
    let mut all: Vec<_> = s
        .components
        .iter()
        .filter_map(|c| Some((c.designator.as_ref()?.to_string(), c.params.clone())))
        .collect();
    all.sort_by(|a, b| a.0.cmp(&b.0));
    all
}

#[test]
fn every_file_component_reopens_as_it_was() {
    let s = all_kinds();
    let text = to_text(&s);
    assert!(text.contains("\"version\":6"), "{text}");
    let parsed = from_text(&text).unwrap();
    assert!(parsed.warnings.is_empty(), "{:?}", parsed.warnings);
    assert_eq!(parameters(&parsed.schematic), parameters(&s));
    assert_eq!(parsed.schematic.text_blocks.len(), 0, "{text}");
    assert_eq!(to_text(&parsed.schematic), text);
}

#[test]
fn other_circuits_keep_their_earlier_version() {
    let mut s = Schematic::new("plain");
    place(
        &mut s,
        0,
        ComponentParams::defaults(ComponentKind::Resistor),
        &["a", "b"],
    );
    assert!(!to_text(&s).contains("\"version\":6"));
}

#[test]
fn a_tampered_definition_opens_the_component_empty() {
    let mut s = Schematic::new("t");
    let device = ComponentParams::SpiceLibrary(library("two_parts.lib", "series"));
    place(&mut s, 0, device, &["a", "b"]);
    let text = to_text(&s);
    for (from, to) in [
        // Commands, a refused model, a file reference and a lost end.
        (".ends divider", ".ends divider"),
        (".model rsm R(r=500)", ".control\nshell echo no\n.endc"),
        (".model rsm R(r=500)", ".model rsm filesource(file=\"x\")"),
        (".model rsm R(r=500)", ".include other.lib"),
        ("*@rigel {\"ext_end\":\"rsx_series\"}\n", ""),
    ] {
        if from == to {
            continue;
        }
        let tampered = text.replace(from, to);
        assert_ne!(tampered, text, "{from}");
        let parsed = from_text(&tampered).unwrap();
        let component = &parsed.schematic.components[0];
        assert_eq!(component.kind(), ComponentKind::SpiceLibrary);
        assert!(component.params.external_definition().is_none(), "{to}");
        assert!(
            parsed.warnings.iter().any(|w| w.message.contains("X1")),
            "{:?}",
            parsed.warnings
        );
        let kept: String = parsed
            .schematic
            .text_blocks
            .iter()
            .map(|t| t.text.clone())
            .collect();
        assert!(
            !kept.contains("shell") && !kept.contains("filesource"),
            "{kept}"
        );
    }
}
