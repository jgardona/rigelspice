//! A model file as the user chooses from it, and the definition copied into a circuit
//! (research R4 and R6).

use std::collections::{HashMap, HashSet};
use std::path::Path;

use thiserror::Error;

use super::parse::{Item, ItemKind, Parsed, parse};
use super::source::{FileReader, ModelFileError, expand, words};

/// Why lines or a choice do not make a usable definition.
#[derive(Clone, Debug, PartialEq, Eq, Error)]
pub enum DefinitionError {
    /// The file cannot be used.
    #[error(transparent)]
    File(#[from] ModelFileError),
    /// The part may not be copied.
    #[error("part '{part}' cannot be used: {reason}")]
    Refused {
        /// The part.
        part: String,
        /// Why.
        reason: String,
    },
    /// The part is not in the file.
    #[error("there is no part '{0}'")]
    UnknownPart(String),
    /// The part has no pins or two of one name.
    #[error("part '{0}' needs at least one pin, and each pin name once")]
    BadPins(String),
    /// A netlist block needs terminals.
    #[error("choose at least one node of the file as a terminal; ground is not one")]
    NoTerminals,
    /// Saved lines are not what RigelSpice writes.
    #[error("the saved definition of '{0}' is damaged")]
    Damaged(String),
}

/// A part of a model file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PartSummary {
    /// The sub-circuit name.
    pub name: String,
    /// Its pins in order.
    pub pins: Vec<String>,
    /// Its parameters and their defaults.
    pub params: Vec<(String, String)>,
}

/// The definition a circuit holds for a file component.
///
/// Invariants: `lines` hold only `.subckt`, `.model`, `.param` and `.func` items that may be
/// copied; one top-level sub-circuit is named `part`, and `pins` are its pins, at least one and
/// each once.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExternalDefinition {
    source: String,
    section: Option<String>,
    part: String,
    pins: Vec<String>,
    params: Vec<(String, String)>,
    lines: Vec<String>,
}

fn unique(names: &[String]) -> bool {
    let mut seen = HashSet::new();
    names.iter().all(|n| seen.insert(n.to_ascii_lowercase()))
}

fn subcircuit<'a>(items: &'a [Item], name: &str) -> Option<&'a Item> {
    items.iter().find(|i| {
        matches!(i.kind, ItemKind::Subcircuit { .. }) && i.name.eq_ignore_ascii_case(name)
    })
}

impl ExternalDefinition {
    /// Validates the lines of a definition.
    ///
    /// # Errors
    ///
    /// Returns [`DefinitionError`] when the lines break an invariant of the type.
    pub fn new(
        source: &str,
        section: Option<&str>,
        part: &str,
        lines: Vec<String>,
    ) -> Result<Self, DefinitionError> {
        let damaged = || DefinitionError::Damaged(part.to_owned());
        if source.contains(['\n', '\r']) || lines.iter().any(|l| l.contains(['\n', '\r'])) {
            return Err(damaged());
        }
        let parsed = parse(Path::new(source), &lines).map_err(|_| damaged())?;
        if !parsed.dropped.is_empty() || !parsed.elements.is_empty() {
            return Err(damaged());
        }
        if let Some(reason) = parsed.items.iter().find_map(|i| i.refused.clone()) {
            return Err(DefinitionError::Refused {
                part: part.to_owned(),
                reason,
            });
        }
        let item = subcircuit(&parsed.items, part).ok_or_else(damaged)?;
        let ItemKind::Subcircuit { pins, params } = &item.kind else {
            return Err(damaged());
        };
        if pins.is_empty() || !unique(pins) {
            return Err(DefinitionError::BadPins(part.to_owned()));
        }
        Ok(Self {
            source: source.to_owned(),
            section: section.map(str::to_owned),
            part: item.name.clone(),
            pins: pins.clone(),
            params: params.clone(),
            lines,
        })
    }

    /// The path of the model file, as chosen.
    pub fn source(&self) -> &str {
        &self.source
    }

    /// The same definition with another path to its file.
    #[must_use]
    pub fn with_source(&self, source: &str) -> Self {
        Self {
            source: source.replace(['\n', '\r'], " "),
            ..self.clone()
        }
    }

    /// The `.lib` section, if one was chosen.
    pub fn section(&self) -> Option<&str> {
        self.section.as_deref()
    }

    /// The name of the part.
    pub fn part(&self) -> &str {
        &self.part
    }

    /// The pins in netlist order.
    pub fn pins(&self) -> &[String] {
        &self.pins
    }

    /// The parameters and their defaults.
    pub fn params(&self) -> &[(String, String)] {
        &self.params
    }

    /// The SPICE lines.
    pub fn lines(&self) -> &[String] {
        &self.lines
    }

    /// Whether `other` copies the same thing, wherever it was read from.
    pub fn same_content(&self, other: &Self) -> bool {
        self.part == other.part && self.lines == other.lines
    }
}

/// A model file that has been read.
#[derive(Clone, Debug)]
pub struct ModelFile {
    source: String,
    section: Option<String>,
    stem: String,
    parsed: Parsed,
}

/// The number of nodes at the start of an element line, from its element letter.
fn element_nodes<'a>(line: &'a str, models: &HashSet<String>) -> Vec<&'a str> {
    let w = words(line);
    let letter = w
        .first()
        .and_then(|n| n.chars().next())
        .map(|c| c.to_ascii_lowercase());
    let args = w.get(1..).unwrap_or_default();
    let model_at = args
        .iter()
        .position(|a| models.contains(&a.to_ascii_lowercase()));
    let count = match letter {
        Some('r' | 'c' | 'l' | 'v' | 'i' | 'f' | 'h' | 'b' | 'w') => 2,
        Some('d') => 2,
        Some('q') => model_at.unwrap_or(3),
        Some('j' | 'z' | 'u') => 3,
        Some('m' | 's' | 't' | 'o') => 4,
        // `E` and `G` have two nodes when an expression follows them.
        Some('e' | 'g') => {
            let behavioral = args.iter().skip(2).any(|a| a.contains(['=', '{']));
            if behavioral { 2 } else { 4 }
        }
        // The sub-circuit name is the last word before the parameters.
        Some('x') => args
            .iter()
            .position(|a| a.contains('=') || a.eq_ignore_ascii_case("params:"))
            .unwrap_or(args.len())
            .saturating_sub(1),
        _ => 0,
    };
    args.iter().take(count).copied().collect()
}

fn is_ground(node: &str) -> bool {
    node == "0" || node.eq_ignore_ascii_case("gnd")
}

impl ModelFile {
    /// Reads the file at `path`. `source` is the path as the circuit will hold it.
    ///
    /// # Errors
    ///
    /// Returns [`ModelFileError`] when the file or a file it includes cannot be used.
    pub fn read(
        reader: &dyn FileReader,
        path: &Path,
        source: &str,
        section: Option<&str>,
    ) -> Result<Self, ModelFileError> {
        let lines = expand(reader, path, section)?;
        let parsed = parse(path, &lines)?;
        let stem: String = path
            .file_stem()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_default()
            .chars()
            .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
            .collect();
        let stem = if stem.starts_with(|c: char| c.is_ascii_alphabetic()) {
            stem
        } else {
            format!("block_{stem}")
        };
        Ok(Self {
            source: source.to_owned(),
            section: section.map(str::to_owned),
            stem,
            parsed,
        })
    }

    /// The sub-circuits of the file, in file order.
    ///
    /// # Errors
    ///
    /// Returns [`ModelFileError::NoParts`] when there is none.
    pub fn parts(&self) -> Result<Vec<PartSummary>, ModelFileError> {
        let parts: Vec<PartSummary> = self
            .parsed
            .items
            .iter()
            .filter_map(|i| match &i.kind {
                ItemKind::Subcircuit { pins, params } => Some(PartSummary {
                    name: i.name.clone(),
                    pins: pins.clone(),
                    params: params.clone(),
                }),
                _ => None,
            })
            .collect();
        if parts.is_empty() {
            let models = self.parsed.items.iter().any(|i| i.kind == ItemKind::Model);
            return Err(ModelFileError::NoParts {
                file: self.source.clone().into(),
                hint: if models {
                    "; include its .model lines in a text block and set the component to External"
                } else {
                    ""
                },
            });
        }
        Ok(parts)
    }

    /// Lines of the file that are never copied.
    pub fn dropped(&self) -> &[String] {
        &self.parsed.dropped
    }

    /// The definition of `part`: the part, every definition it names, and all `.param` and
    /// `.func` lines.
    ///
    /// # Errors
    ///
    /// Returns [`DefinitionError`] when the part is unknown, refused or has unusable pins.
    pub fn definition(&self, part: &str) -> Result<ExternalDefinition, DefinitionError> {
        let items = &self.parsed.items;
        let mut named: HashMap<String, Vec<usize>> = HashMap::new();
        for (i, item) in items.iter().enumerate() {
            let name = item.name.to_ascii_lowercase();
            if name.is_empty() {
                continue;
            }
            // A binned model `name.1` is asked for as `name`.
            if let Some((base, bin)) = name.rsplit_once('.')
                && item.kind == ItemKind::Model
                && bin.chars().all(|c| c.is_ascii_digit())
            {
                named.entry(base.to_owned()).or_default().push(i);
            }
            named.entry(name).or_default().push(i);
        }
        let start = items
            .iter()
            .position(|i| {
                matches!(i.kind, ItemKind::Subcircuit { .. }) && i.name.eq_ignore_ascii_case(part)
            })
            .ok_or_else(|| DefinitionError::UnknownPart(part.to_owned()))?;
        let mut wanted: HashSet<usize> = items
            .iter()
            .enumerate()
            .filter(|(_, i)| i.kind == ItemKind::Global)
            .map(|(i, _)| i)
            .collect();
        let mut queue: Vec<usize> = wanted.iter().copied().collect();
        queue.push(start);
        wanted.insert(start);
        while let Some(i) = queue.pop() {
            let words = items[i]
                .lines
                .iter()
                .flat_map(|l| l.split(|c: char| c.is_whitespace() || "(),={}".contains(c)));
            for word in words {
                for &j in named.get(&word.to_ascii_lowercase()).into_iter().flatten() {
                    if wanted.insert(j) {
                        queue.push(j);
                    }
                }
            }
        }
        let mut order: Vec<usize> = wanted.into_iter().collect();
        order.sort_unstable();
        if let Some(reason) = order.iter().find_map(|&i| items[i].refused.clone()) {
            return Err(DefinitionError::Refused {
                part: part.to_owned(),
                reason,
            });
        }
        let lines = order
            .iter()
            .flat_map(|&i| items[i].lines.iter().cloned())
            .collect();
        ExternalDefinition::new(&self.source, self.section.as_deref(), part, lines)
    }

    /// The nodes of the top-level elements, in the order of their first use, without ground.
    pub fn nodes(&self) -> Vec<String> {
        let models: HashSet<String> = self
            .parsed
            .items
            .iter()
            .filter(|i| i.kind == ItemKind::Model)
            .map(|i| i.name.to_ascii_lowercase())
            .collect();
        let mut seen = HashSet::new();
        self.parsed
            .elements
            .iter()
            .flat_map(|line| element_nodes(line, &models))
            .filter(|n| !is_ground(n) && seen.insert(n.to_ascii_lowercase()))
            .map(str::to_owned)
            .collect()
    }

    /// The whole file as one sub-circuit whose pins are `nodes` (research R6).
    ///
    /// # Errors
    ///
    /// Returns [`DefinitionError::NoTerminals`] without a node, and [`DefinitionError::Refused`]
    /// when the file holds content that may not be copied.
    pub fn block(&self, nodes: &[String]) -> Result<ExternalDefinition, DefinitionError> {
        if nodes.is_empty() || nodes.iter().any(|n| is_ground(n)) {
            return Err(DefinitionError::NoTerminals);
        }
        if let Some(reason) = self.parsed.items.iter().find_map(|i| i.refused.clone()) {
            return Err(DefinitionError::Refused {
                part: self.stem.clone(),
                reason,
            });
        }
        let mut lines = vec![format!(".subckt {} {}", self.stem, nodes.join(" "))];
        lines.extend(
            self.parsed
                .items
                .iter()
                .flat_map(|i| i.lines.iter().cloned()),
        );
        lines.extend(self.parsed.elements.iter().cloned());
        lines.push(format!(".ends {}", self.stem));
        ExternalDefinition::new(&self.source, self.section.as_deref(), &self.stem, lines)
    }
}
