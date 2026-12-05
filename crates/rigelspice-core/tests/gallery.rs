//! Feature 023, US4: the symbol gallery and pin assignment (research R9).

mod common_external;

use std::collections::HashSet;

use common_external::{library, place};
use rigelspice_core::document::format::{from_text, to_text};
use rigelspice_core::gallery::{self, SYMBOLS};
use rigelspice_core::netlist::generate;
use rigelspice_core::schematic::{ComponentParams, Schematic};

#[test]
fn the_gallery_holds_the_28_symbols_with_the_pin_counts_of_qucs() {
    assert_eq!(SYMBOLS.len(), 28);
    // Pin counts of `qucs_s/library/symbols/*.sym` (research R9).
    let counts = [(2, 8), (3, 12), (4, 4), (5, 2), (6, 1), (7, 1)];
    for (pins, symbols) in counts {
        assert_eq!(gallery::fitting(pins).count(), symbols, "{pins} pins");
    }
    let mut ids = HashSet::new();
    for symbol in &SYMBOLS {
        assert!(ids.insert(symbol.id), "{}", symbol.id);
        let places: HashSet<_> = symbol.terminals.iter().collect();
        assert_eq!(places.len(), symbol.terminals.len(), "{}", symbol.id);
        assert!(!symbol.shapes.is_empty());
    }
}

#[test]
fn every_pin_is_assigned_exactly_once() {
    let mut device = library("two_parts.lib", "divider");
    let triac = gallery::find("triac").unwrap();
    assert!(device.set_symbol(triac, vec![0, 0, 1]).is_err());
    assert!(device.set_symbol(triac, vec![0, 1]).is_err());
    assert!(
        device
            .set_symbol(gallery::find("diode").unwrap(), vec![0, 1])
            .is_err()
    );
    assert_eq!(device.symbol(), None);
    device.set_symbol(triac, vec![2, 0, 1]).unwrap();
    assert_eq!(device.symbol(), Some(triac));
}

#[test]
fn a_symbol_moves_terminals_without_changing_the_netlist_and_is_saved() {
    let netlist = |symbol: bool| {
        let mut device = library("two_parts.lib", "divider");
        if symbol {
            device
                .set_symbol(gallery::find("triac").unwrap(), vec![2, 0, 1])
                .unwrap();
        }
        let mut s = Schematic::new("t");
        place(
            &mut s,
            0,
            ComponentParams::SpiceLibrary(device),
            &["a", "b", "c"],
        );
        s
    };
    let (boxed, drawn) = (netlist(false), netlist(true));
    assert_eq!(
        generate(&boxed).unwrap().text(),
        generate(&drawn).unwrap().text()
    );
    assert_ne!(
        boxed.components[0].terminal_points(),
        drawn.components[0].terminal_points()
    );
    let parsed = from_text(&to_text(&drawn)).unwrap();
    assert!(parsed.warnings.is_empty(), "{:?}", parsed.warnings);
    assert_eq!(
        parsed.schematic.components[0].params,
        drawn.components[0].params
    );
}

#[test]
fn a_part_with_another_pin_count_returns_to_the_box() {
    let mut device = library("two_parts.lib", "divider");
    device
        .set_symbol(gallery::find("triac").unwrap(), vec![0, 1, 2])
        .unwrap();
    let series = common_external::definition("two_parts.lib", "series");
    device.set_definition(series);
    assert_eq!(device.symbol(), None);
}
