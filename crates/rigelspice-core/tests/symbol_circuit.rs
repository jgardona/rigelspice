//! Feature 034, US2: a part drawn with a symbol from a file, and the circuit file that keeps a
//! copy of it (contracts/circuit-file.md).

mod common_external;

use std::sync::Arc;

use common_external::{library, place};
use rigelspice_core::document::format::{from_text, to_text};
use rigelspice_core::gallery;
use rigelspice_core::geometry::GridPoint;
use rigelspice_core::netlist::generate;
use rigelspice_core::schematic::{ComponentParams, LibraryDevice, Schematic, default_assignment};
use rigelspice_core::symbol::{Item, Pin, Point, Symbol};

/// A symbol with one pin per name, four grid steps apart along the top.
fn symbol(names: &[&str]) -> Symbol {
    let mut s = Symbol::new("test symbol");
    s.pins = names
        .iter()
        .enumerate()
        .map(|(i, &name)| Pin {
            name: name.to_owned(),
            at: Point::new(400 * i as i32, -300),
            ..Pin::default()
        })
        .collect();
    s.items = vec![Item::Line {
        a: Point::new(0, 0),
        b: Point::new(800, 0),
    }];
    s
}

fn divider() -> LibraryDevice {
    library("two_parts.lib", "divider")
}

fn pins(device: &LibraryDevice) -> Vec<String> {
    device.definition().expect("a part").pins().to_vec()
}

fn circuit(device: LibraryDevice) -> Schematic {
    let mut s = Schematic::new("symbols");
    let nodes: Vec<&str> = ["a", "b", "0"]
        .into_iter()
        .take(pins(&device).len())
        .collect();
    place(&mut s, 0, ComponentParams::SpiceLibrary(device), &nodes);
    s
}

fn reloaded(s: &Schematic) -> (LibraryDevice, Vec<String>) {
    let parsed = from_text(&to_text(s)).expect("opens");
    let warnings = parsed.warnings.iter().map(|w| w.message.clone()).collect();
    let device = parsed
        .schematic
        .components
        .into_iter()
        .find_map(|c| match c.params {
            ComponentParams::SpiceLibrary(d) => Some(d),
            _ => None,
        })
        .expect("the device");
    (device, warnings)
}

fn with_symbol() -> LibraryDevice {
    let mut device = divider();
    let s = symbol(&["x", "y", "z"]);
    let assignment = default_assignment(&s, &pins(&device));
    device
        .set_file_symbol(Arc::new(s), assignment)
        .expect("fits");
    device
}

#[test]
fn pins_are_assigned_by_name_and_else_by_position() {
    let part: Vec<String> = ["in", "out", "gnd"].map(String::from).to_vec();
    assert_eq!(
        default_assignment(&symbol(&["GND", "IN", "OUT"]), &part),
        [2, 0, 1]
    );
    for names in [["a", "b", "c"], ["in", "in", "out"], ["", "out", "gnd"]] {
        assert_eq!(default_assignment(&symbol(&names), &part), [0, 1, 2]);
    }
}

#[test]
fn terminals_follow_the_pins_of_the_symbol() {
    let mut device = divider();
    device
        .set_file_symbol(Arc::new(symbol(&["", "", ""])), vec![2, 0, 1])
        .expect("fits");
    let offsets: Vec<GridPoint> = circuit(device).components[0]
        .params
        .terminals()
        .iter()
        .map(|t| t.offset)
        .collect();
    // Terminals are in pin order: pin 2 sits on the first symbol pin.
    assert_eq!(
        offsets,
        [
            GridPoint::new(4, -3),
            GridPoint::new(8, -3),
            GridPoint::new(0, -3)
        ]
    );
}

#[test]
fn another_pin_count_or_a_bad_assignment_is_refused() {
    let mut device = divider();
    assert!(
        device
            .set_file_symbol(Arc::new(symbol(&["a", "b"])), vec![0, 1])
            .is_err()
    );
    assert!(
        device
            .set_file_symbol(Arc::new(symbol(&["a", "b", "c"])), vec![0, 0, 1])
            .is_err()
    );
    assert!(device.file_symbol().is_none());
}

#[test]
fn a_part_with_another_pin_count_returns_to_the_box() {
    let mut device = with_symbol();
    let other = library("two_parts.lib", "divider")
        .definition()
        .cloned()
        .expect("a part");
    device.set_definition(other);
    assert!(device.file_symbol().is_some(), "same pin count");
    let parts = common_external::read("two_parts.lib")
        .parts()
        .expect("parts");
    if let Some(p) = parts.iter().find(|p| p.pins.len() != 3) {
        device.set_definition(common_external::definition("two_parts.lib", &p.name));
        assert!(device.file_symbol().is_none());
    }
}

#[test]
fn the_circuit_keeps_its_own_copy_and_the_netlist_does_not_change() {
    let boxed = circuit(divider());
    let drawn = circuit(with_symbol());
    assert_eq!(
        generate(&boxed).expect("netlist").text(),
        generate(&drawn).expect("netlist").text()
    );
    let text = to_text(&drawn);
    assert!(text.contains("\"version\":9"));
    assert_eq!(text.matches("\"symdef\"").count(), 1);
    let (device, warnings) = reloaded(&drawn);
    assert_eq!(warnings, Vec::<String>::new());
    let original = with_symbol();
    assert_eq!(device.file_symbol(), original.file_symbol());
    assert_eq!(device.assignment(), original.assignment());
}

#[test]
fn version_9_is_written_only_for_file_symbols() {
    let mut device = divider();
    assert!(!to_text(&circuit(device.clone())).contains("\"version\":9"));
    let triac = gallery::find("triac").expect("in the gallery");
    device.set_symbol(triac, vec![0, 1, 2]).expect("fits");
    let text = to_text(&circuit(device));
    assert!(!text.contains("\"version\":9") && !text.contains("symdef"));
}

#[test]
fn a_missing_or_bad_definition_gives_the_box_and_a_warning() {
    let text = to_text(&circuit(with_symbol()));
    let without: String = text
        .lines()
        .filter(|l| !l.contains("\"symdef\""))
        .map(|l| format!("{l}\n"))
        .collect();
    let damaged = text.replacen("rigelspice-symbol", "something else", 1);
    for bad in [without, damaged] {
        let parsed = from_text(&bad).expect("still opens");
        assert!(
            parsed.warnings.iter().any(|w| w.message.contains("symbol")),
            "{:?}",
            parsed.warnings
        );
        let device = parsed
            .schematic
            .components
            .iter()
            .find_map(|c| match &c.params {
                ComponentParams::SpiceLibrary(d) => Some(d),
                _ => None,
            })
            .expect("the device");
        assert!(device.definition().is_some() && device.file_symbol().is_none());
    }
}
