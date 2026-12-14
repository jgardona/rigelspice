//! Symbols from files inside a circuit file (contracts/circuit-file.md of feature 034): each
//! distinct symbol once, as an annotation line, and its name and the pin assignment on the
//! placement of each component that uses it.
//!
//! A circuit file may come from anyone, so an embedded symbol is validated like a symbol file.

use std::collections::HashMap;
use std::sync::Arc;

use serde_json::{Value as Json, json};

use crate::schematic::{Component, ComponentParams, LibraryDevice};
use crate::symbol::{Symbol, format};

/// The distinct symbols of the components to be written, each with its name in the file.
#[derive(Debug, Default)]
pub(super) struct Written<'a> {
    symbols: Vec<&'a Arc<Symbol>>,
}

fn file_symbol(component: &Component) -> Option<(&LibraryDevice, &Arc<Symbol>)> {
    match &component.params {
        ComponentParams::SpiceLibrary(d) => d.file_symbol().map(|s| (d, s)),
        _ => None,
    }
}

fn name(index: usize) -> String {
    format!("sym{}", index + 1)
}

impl<'a> Written<'a> {
    /// Collects the symbols of `components`, in their order.
    pub(super) fn of(components: &[&'a Component]) -> Self {
        let mut symbols: Vec<&Arc<Symbol>> = Vec::new();
        for (_, symbol) in components.iter().copied().filter_map(file_symbol) {
            if !symbols.contains(&symbol) {
                symbols.push(symbol);
            }
        }
        Self { symbols }
    }

    /// The definition annotations.
    pub(super) fn definitions(&self) -> impl Iterator<Item = Json> + '_ {
        self.symbols
            .iter()
            .enumerate()
            .map(|(i, s)| json!({ "symdef": name(i), "symbol": format::to_value(s) }))
    }

    /// The placement keys of `component`.
    pub(super) fn placement_extras(&self, component: &Component) -> Vec<(&'static str, Json)> {
        let Some((device, symbol)) = file_symbol(component) else {
            return Vec::new();
        };
        let Some(index) = self.symbols.iter().position(|s| *s == symbol) else {
            return Vec::new();
        };
        vec![
            ("symfile", json!(name(index))),
            ("assign", json!(device.assignment())),
        ]
    }
}

/// The definitions read so far, by name.
#[derive(Debug, Default)]
pub(super) struct SymbolReader {
    symbols: HashMap<String, Result<Arc<Symbol>, String>>,
}

impl SymbolReader {
    /// Takes `annotation` when it defines a symbol.
    pub(super) fn accept(&mut self, annotation: &Json) -> bool {
        let Some(name) = annotation.get("symdef").and_then(Json::as_str) else {
            return false;
        };
        let symbol = annotation
            .get("symbol")
            .cloned()
            .ok_or_else(|| "it has no content".to_owned())
            .and_then(|v| format::from_value(v).map_err(|e| e.to_string()))
            .map(Arc::new);
        self.symbols.insert(name.to_owned(), symbol);
        true
    }

    /// Gives `device` the symbol that its placement `v` names, or says why it cannot.
    pub(super) fn apply(&self, v: &Json, device: &mut LibraryDevice) -> Result<(), String> {
        let Some(name) = v.get("symfile").and_then(Json::as_str) else {
            return Ok(());
        };
        let assignment = v
            .get("assign")
            .and_then(|a| serde_json::from_value(a.clone()).ok())
            .unwrap_or_default();
        match self.symbols.get(name) {
            Some(Ok(symbol)) => device
                .set_file_symbol(Arc::clone(symbol), assignment)
                .map_err(|e| e.to_string()),
            Some(Err(reason)) => Err(format!("its symbol cannot be used: {reason}")),
            None => Err("the definition of its symbol is missing".to_owned()),
        }
    }
}
