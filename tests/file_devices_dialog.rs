//! Feature 023, US3: the popups of the netlist file and generic devices.

mod common;
#[path = "common/files.rs"]
mod files;

use common::fixture;
use egui_kittest::kittest::{NodeT, Queryable};
use files::{browse, click, open, params, place, type_in};
use rigelspice_core::schematic::{ComponentKind, ComponentParams};

#[test]
fn the_netlist_popup_takes_nodes_in_the_order_chosen() {
    let mut f = fixture();
    let id = place(&mut f, ComponentKind::SpiceNetlist);
    open(&mut f);
    browse(&mut f, "block.cir");
    click(&mut f, "out");
    click(&mut f, "in");
    click(&mut f, "OK");
    let definition = params(&f, id).external_definition().cloned().unwrap();
    assert_eq!(definition.pins(), ["out", "in"]);
}

#[test]
fn the_generic_popup_checks_its_entries() {
    let mut f = fixture();
    let id = place(&mut f, ComponentKind::SpiceGeneric);
    open(&mut f);
    type_in(&mut f, "Number of pins", "0");
    assert!(f.harness.get_by_label("OK").accesskit_node().is_disabled());
    type_in(&mut f, "Number of pins", "2");
    type_in(&mut f, "Element letter", "r");
    type_in(&mut f, "Parameters", "4.7k");
    click(&mut f, "OK");
    let ComponentParams::SpiceGeneric(device) = params(&f, id) else {
        panic!("kind");
    };
    assert_eq!((device.pins(), device.letter()), (2, 'R'));
    assert_eq!(device.params(), "4.7k");
}

#[test]
fn the_xspice_popup_checks_its_port_list() {
    let mut f = fixture();
    let id = place(&mut f, ComponentKind::XspiceGeneric);
    open(&mut f);
    type_in(&mut f, "Port list", "q");
    assert!(f.harness.get_by_label("OK").accesskit_node().is_disabled());
    type_in(&mut f, "Port list", "v,vd");
    type_in(&mut f, "Model name", "amp");
    click(&mut f, "OK");
    assert_eq!(params(&f, id).terminals().len(), 3);
}
