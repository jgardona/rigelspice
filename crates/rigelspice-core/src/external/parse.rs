//! The top-level items of a model file.

use std::path::Path;

use super::safety::{allowed_in_block, refusal};
use super::source::{ModelFileError, words};

/// What a top-level item is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum ItemKind {
    /// `.subckt` … `.ends`.
    Subcircuit {
        /// Its pins in order.
        pins: Vec<String>,
        /// Its parameters and their defaults.
        params: Vec<(String, String)>,
    },
    /// `.model`.
    Model,
    /// `.param` or `.func`.
    Global,
}

/// A top-level item and its lines.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Item {
    pub(super) kind: ItemKind,
    /// The name of a sub-circuit or model; empty for `.param` and `.func`.
    pub(super) name: String,
    pub(super) lines: Vec<String>,
    /// Why the item may not be copied.
    pub(super) refused: Option<String>,
}

/// The content of a model file.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Parsed {
    pub(super) items: Vec<Item>,
    /// Top-level element lines, which only a netlist block uses.
    pub(super) elements: Vec<String>,
    /// Lines that are never copied.
    pub(super) dropped: Vec<String>,
}

/// The pins and parameter defaults of a `.subckt` head line.
fn head(words: &[&str]) -> (Vec<String>, Vec<(String, String)>) {
    // `a = 1` and `a=1` mean the same.
    let mut text = words.join(" ");
    for (from, to) in [(" =", "="), ("= ", "=")] {
        while text.contains(from) {
            text = text.replace(from, to);
        }
    }
    let mut pins = Vec::new();
    let mut params = Vec::new();
    let mut in_params = false;
    for word in super::source::words(&text) {
        if word.eq_ignore_ascii_case("params:") {
            in_params = true;
        } else if let Some((name, value)) = word.split_once('=') {
            in_params = true;
            params.push((name.to_owned(), value.to_owned()));
        } else if !in_params {
            pins.push(word.to_owned());
        }
    }
    (pins, params)
}

fn directive(line: &str) -> String {
    words(line)
        .first()
        .map(|w| w.to_ascii_lowercase())
        .unwrap_or_default()
}

/// Splits logical lines into items. `.control` sections are always dropped.
pub(super) fn parse(file: &Path, lines: &[String]) -> Result<Parsed, ModelFileError> {
    let mut parsed = Parsed::default();
    let mut block: Option<(Item, usize)> = None;
    let mut control = false;
    for line in lines {
        let first = directive(line);
        if control {
            parsed.dropped.push(line.clone());
            control = first != ".endc";
            continue;
        }
        if first == ".control" {
            parsed.dropped.push(line.clone());
            control = true;
            continue;
        }
        if let Some((item, depth)) = block.as_mut() {
            if !allowed_in_block(line) {
                parsed.dropped.push(line.clone());
                continue;
            }
            item.refused = item.refused.take().or_else(|| refusal(line));
            item.lines.push(line.clone());
            match first.as_str() {
                ".subckt" => *depth += 1,
                ".ends" => *depth -= 1,
                _ => {}
            }
            if *depth == 0 {
                parsed.items.extend(block.take().map(|(item, _)| item));
            }
            continue;
        }
        let w = words(line);
        let single = |kind, name: &str| Item {
            kind,
            name: name.to_owned(),
            lines: vec![line.clone()],
            refused: refusal(line),
        };
        match (first.as_str(), w.get(1)) {
            (".subckt", Some(name)) => {
                let (pins, params) = head(&w[2..]);
                let item = single(ItemKind::Subcircuit { pins, params }, name);
                block = Some((item, 1));
            }
            (".model", Some(name)) => {
                let name = name.split('(').next().unwrap_or(name);
                parsed.items.push(single(ItemKind::Model, name));
            }
            (".param" | ".func", Some(_)) => {
                parsed.items.push(single(ItemKind::Global, ""));
            }
            _ if first.starts_with('.') => parsed.dropped.push(line.clone()),
            _ => parsed.elements.push(line.clone()),
        }
    }
    if let Some((item, _)) = block {
        return Err(ModelFileError::NotClosed {
            file: file.to_path_buf(),
            start: item.lines.first().cloned().unwrap_or_default(),
        });
    }
    Ok(parsed)
}
