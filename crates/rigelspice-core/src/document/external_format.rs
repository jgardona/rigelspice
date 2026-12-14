//! The file components of a circuit file (feature 023, contracts/circuit-file.md): their facts
//! on the placement line, and each wrapper definition once between two annotation lines.
//!
//! A circuit file may come from anyone, so a definition is validated again when it is read.

use std::collections::HashMap;
use std::sync::Arc;

use serde_json::{Value as Json, json};

use super::symbol_format::SymbolReader;

use crate::external::{EXTERNAL_BEGIN, ExternalDefinition};
use crate::netlist::ExternalSection;
use crate::schematic::{
    ComponentKind, ComponentParams, Designator, GenericDevice, LibraryDevice, NetlistBlock,
    XspiceDevice,
};

/// The `k` value of each file component.
const KINDS: [(&str, ComponentKind); 4] = [
    ("splib", ComponentKind::SpiceLibrary),
    ("spnet", ComponentKind::SpiceNetlist),
    ("spgen", ComponentKind::SpiceGeneric),
    ("xspice", ComponentKind::XspiceGeneric),
];

/// The file component kind that a `k` value names.
pub(super) fn kind_of(k: &str) -> Option<ComponentKind> {
    KINDS
        .iter()
        .find(|(name, _)| *name == k)
        .map(|(_, kind)| *kind)
}

/// The placement keys of a file component. `wrapper` is the name of its definition in this file.
pub(super) fn placement_extras(
    params: &ComponentParams,
    designator: &str,
    wrapper: Option<&str>,
) -> Vec<(&'static str, Json)> {
    let Some(k) = KINDS.iter().find(|(_, kind)| *kind == params.kind()) else {
        return Vec::new();
    };
    let mut extras = vec![("k", json!(k.0))];
    if let (Some(definition), Some(wrapper)) = (params.external_definition(), wrapper) {
        extras.push(("ext", json!(wrapper)));
        extras.push(("file", json!(definition.source())));
        extras.push(("part", json!(definition.part())));
        if let Some(section) = definition.section() {
            extras.push(("section", json!(section)));
        }
    }
    match params {
        ComponentParams::SpiceLibrary(d) => {
            if !d.params().is_empty() {
                extras.push(("params", json!(d.params())));
            }
            if let Some(symbol) = d.symbol() {
                extras.push(("symbol", json!(symbol.id)));
                extras.push(("assign", json!(d.assignment())));
            }
        }
        ComponentParams::SpiceGeneric(d) => {
            extras.push(("el", json!(format!("{}{designator}", d.letter()))));
            extras.push(("pins", json!(d.pins())));
            extras.push(("letter", json!(d.letter().to_string())));
            extras.push(("model", json!(d.model())));
            extras.push(("params", json!(d.params())));
        }
        ComponentParams::XspiceGeneric(d) => {
            extras.push(("ports", json!(d.ports().text())));
            extras.push(("model", json!(d.model())));
        }
        _ => {}
    }
    extras
}

/// The annotations around a definition section.
pub(super) fn encode(section: &ExternalSection) -> (Json, Json) {
    (
        json!({ "ext_begin": section.name }),
        json!({ "ext_end": section.name }),
    )
}

/// Collects the definition sections while the lines of a file are read.
#[derive(Debug, Default)]
pub(super) struct ExternalReader {
    open: Option<(String, Vec<String>)>,
    /// The closed sections by name.
    sections: HashMap<String, Vec<String>>,
    /// The embedded symbols.
    symbols: SymbolReader,
}

impl ExternalReader {
    /// Takes `line` when it belongs to a definition section.
    pub(super) fn accept(&mut self, line: &str, annotation: Option<&Json>) -> bool {
        if line == EXTERNAL_BEGIN || line == crate::external::EXTERNAL_END {
            return true;
        }
        if let Some((name, lines)) = self.open.as_mut() {
            let end = annotation
                .and_then(|v| v.get("ext_end"))
                .and_then(Json::as_str);
            if end == Some(name.as_str()) {
                if let Some((name, lines)) = self.open.take() {
                    self.sections.insert(name, lines);
                }
                return true;
            }
            // Anything else than a netlist line shows that the end is lost. The lines of a
            // damaged section are dropped: they must not reach the simulator.
            if annotation.is_none() && !line.trim().eq_ignore_ascii_case(".end") {
                lines.push(line.to_owned());
                return true;
            }
            self.open = None;
        }
        let Some(v) = annotation else {
            return false;
        };
        if self.symbols.accept(v) {
            return true;
        }
        let Some(name) = v.get("ext_begin").and_then(Json::as_str) else {
            return v.get("ext_end").is_some();
        };
        self.open = Some((name.to_owned(), Vec::new()));
        true
    }

    /// The definition that the placement `v` names, validated.
    fn definition(&self, v: &Json) -> Option<Result<ExternalDefinition, String>> {
        let wrapper = v.get("ext")?.as_str()?;
        let text = |key: &str| v.get(key).and_then(Json::as_str);
        Some(
            self.sections
                .get(wrapper)
                // The wrapper's head, its call and its end surround the copied lines.
                .and_then(|lines| lines.get(2..lines.len().checked_sub(1)?))
                .ok_or_else(|| "its definition is missing or not closed".to_owned())
                .and_then(|lines| {
                    ExternalDefinition::new(
                        text("file").unwrap_or_default(),
                        text("section"),
                        text("part").unwrap_or_default(),
                        lines.to_vec(),
                    )
                    .map_err(|e| e.to_string())
                }),
        )
    }

    /// The component of the placement `v`, and what is wrong with it if it had to be opened
    /// empty. `None` when the designator does not fit.
    pub(super) fn component(
        &self,
        kind: ComponentKind,
        designator: &str,
        v: &Json,
    ) -> Option<(Designator, ComponentParams, Option<String>)> {
        let designator = Designator::new(designator, kind.letter()?).ok()?;
        let text = |key: &str| v.get(key).and_then(Json::as_str).unwrap_or_default();
        let mut problem = None;
        let definition = match self.definition(v) {
            Some(Ok(definition)) => Some(Arc::new(definition)),
            Some(Err(reason)) => {
                problem = Some(reason);
                None
            }
            None => None,
        };
        let params = match kind {
            ComponentKind::SpiceLibrary => {
                let mut device = LibraryDevice::default();
                if let Some(definition) = definition {
                    device.set_definition(definition);
                }
                if let Some(params) = v.get("params") {
                    let params = serde_json::from_value(params.clone()).unwrap_or_default();
                    if let Err(e) = device.set_params(params) {
                        problem.get_or_insert(e.to_string());
                    }
                }
                if let Some(symbol) = v.get("symbol").and_then(Json::as_str) {
                    let assignment = v
                        .get("assign")
                        .and_then(|a| serde_json::from_value(a.clone()).ok())
                        .unwrap_or_default();
                    let set = crate::gallery::find(symbol)
                        .and_then(|s| device.set_symbol(s, assignment).ok());
                    if set.is_none() && device.definition().is_some() {
                        problem.get_or_insert(format!("the symbol '{symbol}' does not fit"));
                    }
                }
                if let Err(e) = self.symbols.apply(v, &mut device) {
                    problem.get_or_insert(e);
                }
                ComponentParams::SpiceLibrary(device)
            }
            ComponentKind::SpiceNetlist => {
                let mut block = NetlistBlock::default();
                if let Some(definition) = definition {
                    block.set_definition(definition);
                }
                ComponentParams::SpiceNetlist(block)
            }
            ComponentKind::SpiceGeneric => {
                let pins = v
                    .get("pins")
                    .and_then(Json::as_u64)
                    .and_then(|n| u8::try_from(n).ok())
                    .unwrap_or(0);
                let letter = text("letter").chars().next().unwrap_or(' ');
                match GenericDevice::new(pins, letter, text("model"), text("params")) {
                    Ok(device) => ComponentParams::SpiceGeneric(device),
                    Err(e) => {
                        problem = Some(e.to_string());
                        ComponentParams::defaults(kind)
                    }
                }
            }
            ComponentKind::XspiceGeneric => match XspiceDevice::new(text("ports"), text("model")) {
                Ok(device) => ComponentParams::XspiceGeneric(device),
                Err(e) => {
                    problem = Some(e.to_string());
                    ComponentParams::defaults(kind)
                }
            },
            _ => return None,
        };
        Some((designator, params, problem))
    }
}
