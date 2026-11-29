//! The library parts of a circuit file (feature 010, contracts/circuit-file.md): each used
//! definition once, between two annotation lines, and its users named on their placement lines.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use serde_json::{Value as Json, json};

use crate::netlist::PartSection;
use crate::schematic::{
    ComponentKind, ComponentParams, Designator, LibraryPart, PartFields, PartForm, PartSymbol,
};

/// The annotations and definition lines of one part section.
pub(super) fn encode(section: &PartSection) -> (Json, Json) {
    let part = &section.part;
    let nodes: Vec<&str> = part.nodes().iter().map(|n| n.as_str()).collect();
    let mut begin = json!({
        "part_begin": section.name,
        "library": part.library(),
        "name": part.name(),
        "symbol": part.symbol().as_str(),
        "form": part.form().as_str(),
        "nodes": nodes,
        "instance": part.instance(),
    });
    if section.name != part.model().as_str() {
        begin["model"] = json!(part.model().as_str());
    }
    (begin, json!({ "part_end": section.name }))
}

/// A part section as it stands in a file.
#[derive(Debug)]
pub(super) struct Section {
    /// The definition name in this file.
    name: String,
    header: Json,
    /// The definition lines.
    lines: Vec<String>,
    /// Whether its end annotation was found.
    closed: bool,
}

impl Section {
    /// The part the section describes, under its own name again.
    fn part(&self) -> Option<LibraryPart> {
        if !self.closed {
            return None;
        }
        let text = |key: &str| Some(self.header.get(key)?.as_str()?.to_owned());
        let nodes = self
            .header
            .get("nodes")?
            .as_array()?
            .iter()
            .map(|n| Some(n.as_str()?.to_owned()))
            .collect::<Option<Vec<_>>>()?;
        let fields = PartFields {
            library: text("library")?,
            name: text("name")?,
            symbol: PartSymbol::parse(&text("symbol")?)?,
            form: PartForm::parse(&text("form")?)?,
            model: self.name.clone(),
            nodes,
            instance: text("instance")?,
            definition: self.lines.clone(),
        };
        let part = LibraryPart::new(fields.clone()).ok()?;
        match text("model") {
            Some(model) if model != self.name => LibraryPart::new(PartFields {
                definition: part.definition_as(&model),
                model,
                ..fields
            })
            .ok(),
            _ => Some(part),
        }
    }
}

/// Collects the part sections while the lines of a file are read.
#[derive(Debug, Default)]
pub(super) struct PartReader {
    open: Option<Section>,
    sections: Vec<Section>,
}

impl PartReader {
    /// Takes `line` when it belongs to a part section. `annotation` is its annotation, if it
    /// is one.
    pub(super) fn accept(&mut self, line: &str, annotation: Option<&Json>) -> bool {
        if let Some(section) = self.open.as_mut() {
            let end = annotation
                .and_then(|v| v.get("part_end"))
                .and_then(Json::as_str);
            if end == Some(section.name.as_str()) {
                section.closed = true;
                self.sections.extend(self.open.take());
                return true;
            }
            // A section holds netlist lines only, so anything else shows that its end is lost.
            if annotation.is_none() && !line.trim().eq_ignore_ascii_case(".end") {
                section.lines.push(line.to_owned());
                return true;
            }
            self.sections.extend(self.open.take());
        }
        let Some(v) = annotation else {
            return false;
        };
        let Some(name) = v.get("part_begin").and_then(Json::as_str) else {
            // A stray end annotation is dropped like any unknown one.
            return v.get("part_end").is_some();
        };
        self.open = Some(Section {
            name: name.to_owned(),
            header: v.clone(),
            lines: Vec::new(),
            closed: false,
        });
        true
    }

    /// Every section read.
    pub(super) fn finish(mut self) -> Vec<Section> {
        self.sections.extend(self.open.take());
        self.sections
    }
}

/// What a placement line says about a component that uses a part.
#[derive(Debug)]
pub(super) struct PartPlacement {
    /// The designator.
    pub(super) designator: String,
    /// The definition name in this file.
    pub(super) part: String,
    /// The element name, when it differs from the designator.
    pub(super) element: Option<String>,
    /// The recorded kind.
    pub(super) kind: Option<String>,
}

/// A component made from a placement and its section.
#[derive(Debug)]
pub(super) struct Restored {
    pub(super) designator: Designator,
    pub(super) params: ComponentParams,
}

/// What the sections and the placements of a file give.
#[derive(Debug, Default)]
pub(super) struct Resolution {
    /// For each placement, in order, its component, or `None` when the part is damaged.
    pub(super) components: Vec<Option<Restored>>,
    /// Lines that give no component and must stay as text.
    pub(super) kept: Vec<String>,
}

/// Whether `line` is the element line of `section`'s part under the element name `element`.
fn is_element_line(line: &str, element: &str, section: &str, part: &LibraryPart) -> bool {
    let words: Vec<&str> = line.split_whitespace().collect();
    let at = 1 + part.nodes().len();
    words
        .first()
        .is_some_and(|w| w.eq_ignore_ascii_case(element))
        && words.get(at).is_some_and(|w| *w == section)
        && words[at + 1..]
            .iter()
            .copied()
            .eq(part.instance().split_whitespace())
}

fn component(placement: &PartPlacement, part: &Arc<LibraryPart>) -> Option<Restored> {
    let symbol = part.symbol();
    if placement
        .kind
        .as_deref()
        .is_some_and(|kind| kind != symbol.as_str())
    {
        return None;
    }
    let kind = ComponentKind::ALL
        .into_iter()
        .find(|k| k.part_symbol() == Some(symbol))?;
    let designator = Designator::new(&placement.designator, kind.letter()?).ok()?;
    let mut params = ComponentParams::defaults(kind);
    params.set_library_part(Arc::clone(part)).ok()?;
    Some(Restored { designator, params })
}

/// Builds the components of `placements` and removes their element lines from `body`, the
/// netlist lines of the file with its title first.
pub(super) fn resolve(
    sections: &[Section],
    placements: &[PartPlacement],
    body: &mut Vec<&str>,
) -> Resolution {
    let parts: HashMap<&str, Arc<LibraryPart>> = sections
        .iter()
        .filter_map(|s| Some((s.name.as_str(), Arc::new(s.part()?))))
        .collect();
    let mut used = HashSet::new();
    let mut taken = HashSet::new();
    let mut kept = Vec::new();
    let components = placements
        .iter()
        .map(|placement| {
            let element = placement
                .element
                .as_deref()
                .unwrap_or(&placement.designator);
            // The title line is never an element.
            let line = body
                .iter()
                .enumerate()
                .skip(1)
                .find(|(_, l)| {
                    l.split_whitespace()
                        .next()
                        .is_some_and(|w| w.eq_ignore_ascii_case(element))
                })
                .map(|(i, _)| i);
            let made = line.and_then(|i| {
                let part = parts.get(placement.part.as_str())?;
                let continued = body.get(i + 1).is_some_and(|l| l.starts_with('+'));
                let fits = is_element_line(body[i], element, &placement.part, part);
                (fits && !continued)
                    .then(|| component(placement, part))
                    .flatten()
            });
            let made = made.filter(|m| taken.insert(m.designator.as_str().to_ascii_lowercase()));
            if let Some(i) = line {
                let text = body.remove(i);
                if made.is_none() {
                    kept.push(text.to_owned());
                    while body.get(i).is_some_and(|l| l.starts_with('+')) {
                        kept.push(body.remove(i).to_owned());
                    }
                }
            }
            if made.is_some() {
                used.insert(placement.part.as_str());
            }
            made
        })
        .collect();
    for section in sections {
        if !used.contains(section.name.as_str()) {
            kept.extend(section.lines.iter().cloned());
        }
    }
    Resolution { components, kept }
}
