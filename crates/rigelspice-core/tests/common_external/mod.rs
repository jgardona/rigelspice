//! The project's own test models for the file components (feature 023).

#![allow(dead_code)] // Each test program uses a part of the helpers.

use std::path::PathBuf;
use std::sync::Arc;

use rigelspice_core::external::{DiskReader, ExternalDefinition, ModelFile};
use rigelspice_core::geometry::{GridPoint, Orientation};
use rigelspice_core::schematic::edit::{add_label, add_text_block, place_component};
use rigelspice_core::schematic::{
    ComponentId, ComponentKind, ComponentParams, LibraryDevice, NodeName, Schematic, TextOrigin,
};

pub fn data(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/data/external")
        .join(name)
}

pub fn read(name: &str) -> ModelFile {
    ModelFile::read(&DiskReader, &data(name), name, None).expect(name)
}

pub fn definition(file: &str, part: &str) -> Arc<ExternalDefinition> {
    Arc::new(read(file).definition(part).expect(part))
}

pub fn library(file: &str, part: &str) -> LibraryDevice {
    let mut device = LibraryDevice::default();
    device.set_definition(definition(file, part));
    device
}

/// Places a component with `params` at `x` and labels its terminals with `nodes`; `0` places a
/// ground symbol.
pub fn place(s: &mut Schematic, x: i32, params: ComponentParams, nodes: &[&str]) -> ComponentId {
    let kind = params.kind();
    let id = place_component(s, kind, GridPoint::new(x, 0), Orientation::default());
    s.component_mut(id).expect("placed").params = params;
    let points = s.component(id).expect("placed").terminal_points();
    assert_eq!(points.len(), nodes.len(), "{kind:?}");
    for (at, node) in points.into_iter().zip(nodes) {
        if *node == "0" {
            let ground = place_component(s, ComponentKind::Ground, at, Orientation::default());
            assert!(s.component(ground).is_some());
        } else {
            add_label(s, at, NodeName::new(node).expect("node"));
        }
    }
    id
}

pub fn text(s: &mut Schematic, content: &str) {
    add_text_block(
        s,
        GridPoint::new(0, 200),
        content.to_owned(),
        TextOrigin::User,
    );
}
