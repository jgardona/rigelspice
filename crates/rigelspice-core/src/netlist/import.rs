//! Import of hand-written ngspice netlists (FR-031a, contracts/netlist-import.md).

use std::collections::{HashMap, HashSet};

use thiserror::Error;

use crate::geometry::GridPoint;
use crate::schematic::designator::is_ground_name;
use crate::schematic::edit::add_text_block;
use crate::schematic::{NodeName, Schematic, TextOrigin};

use super::elements::{Model, ParsedElement, parse_element, parse_model};
use super::layout;
use super::reader::{Line, read};

/// Summary of an import, shown to the user.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ImportReport {
    /// Elements placed as symbols.
    pub placed_elements: usize,
    /// Logical lines kept verbatim in a text block (comments not counted).
    pub verbatim_lines: usize,
    /// Explanations, for example why a line was kept as text.
    pub notes: Vec<String>,
}

/// Errors of netlist import.
#[derive(Clone, Debug, PartialEq, Eq, Error)]
pub enum ImportError {
    /// The text is empty (no title line).
    #[error("the netlist is empty")]
    Empty,
    /// Reading failed.
    #[error("I/O error: {0}")]
    Io(String),
}

/// The result of splitting logical lines into placeable elements and verbatim text.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Converted {
    /// Elements that become symbols, in netlist order.
    pub elements: Vec<ParsedElement>,
    /// Verbatim text lines (physical lines, including comments).
    pub verbatim: Vec<String>,
    /// Counts and notes.
    pub report: ImportReport,
}

fn nodes_ok(nodes: &[String]) -> bool {
    nodes
        .iter()
        .all(|n| is_ground_name(n) || NodeName::new(n).is_ok())
}

/// Splits logical lines into placeable elements and verbatim text.
///
/// Annotation lines are ignored here. A switch model is consumed only when every switch using
/// it maps cleanly and no other line refers to it; otherwise the model and all its users are
/// kept verbatim.
pub fn convert(lines: &[Line], taken_designators: &HashSet<String>) -> Converted {
    // Models.
    let mut models: HashMap<String, Model> = HashMap::new();
    for line in lines {
        if let Line::Directive { text, .. } = line
            && let Some(m) = parse_model(text)
            && (m.kind == "SW" || m.kind == "CSW")
        {
            models.insert(m.name.to_ascii_lowercase(), m);
        }
    }

    // First pass: parse elements.
    let mut parsed: Vec<Option<ParsedElement>> = Vec::with_capacity(lines.len());
    let mut seen: HashSet<String> = taken_designators
        .iter()
        .map(|d| d.to_ascii_lowercase())
        .collect();
    let mut notes = Vec::new();
    for line in lines {
        let result = match line {
            Line::Element { text, .. } => {
                let p = parse_element(text, &models).filter(|p| nodes_ok(&p.nodes));
                match p {
                    Some(p) if !seen.insert(p.designator.as_str().to_ascii_lowercase()) => {
                        notes.push(format!(
                            "{}: duplicate designator, kept as text",
                            p.designator
                        ));
                        None
                    }
                    other => other,
                }
            }
            _ => None,
        };
        parsed.push(result);
    }

    // Which models can be consumed?
    let mut users: HashMap<String, Vec<usize>> = HashMap::new();
    for (i, p) in parsed.iter().enumerate() {
        if let Some(model) = p.as_ref().and_then(|p| p.model.as_ref()) {
            users.entry(model.to_ascii_lowercase()).or_default().push(i);
        }
    }
    let mut consumed: HashSet<String> = HashSet::new();
    for (name, user_indices) in &users {
        let mut referenced_elsewhere = false;
        for (i, line) in lines.iter().enumerate() {
            if user_indices.contains(&i) {
                continue;
            }
            let text = match line {
                Line::Element { text, .. } | Line::Directive { text, .. } => text.as_str(),
                Line::Block { raw, .. } => raw.as_str(),
                _ => continue,
            };
            if let Line::Directive { text: t, .. } = line
                && parse_model(t).is_some_and(|m| m.name.eq_ignore_ascii_case(name))
            {
                continue;
            }
            let mentions = text
                .split(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
                .any(|word| word.eq_ignore_ascii_case(name));
            if mentions {
                referenced_elsewhere = true;
                break;
            }
        }
        if !referenced_elsewhere {
            consumed.insert(name.clone());
        }
    }
    for p in parsed.iter_mut() {
        let keep = p.as_ref().is_none_or(|p| {
            p.model
                .as_ref()
                .is_none_or(|m| consumed.contains(&m.to_ascii_lowercase()))
        });
        if !keep && let Some(el) = p.take() {
            notes.push(format!(
                "{}: its switch model is shared with other lines, kept as text",
                el.designator
            ));
        }
    }

    // Second pass: build the output.
    let mut converted = Converted::default();
    for (line, p) in lines.iter().zip(parsed) {
        match (line, p) {
            (_, Some(el)) => {
                converted.report.placed_elements += 1;
                converted.elements.push(el);
            }
            (Line::Element { text, raw, .. }, None) => {
                let first = text.split_whitespace().next().unwrap_or("?");
                if !notes.iter().any(|n| n.starts_with(&format!("{first}:"))) {
                    notes.push(format!("{first}: not supported as a symbol, kept as text"));
                }
                converted.report.verbatim_lines += 1;
                converted.verbatim.push(raw.clone());
            }
            (Line::Directive { text, raw, .. }, None) => {
                let model_consumed = parse_model(text)
                    .is_some_and(|m| consumed.contains(&m.name.to_ascii_lowercase()));
                if !model_consumed {
                    converted.report.verbatim_lines += 1;
                    converted.verbatim.push(raw.clone());
                }
            }
            (Line::Block { raw, .. }, None) => {
                converted.report.verbatim_lines += 1;
                converted.verbatim.push(raw.clone());
            }
            (Line::Comment { raw }, None) => converted.verbatim.push(raw.clone()),
            (Line::Annotation { .. }, None) => {}
        }
    }
    converted.report.notes = notes;
    converted
}

/// Imports a netlist without RigelSpice drawing data.
///
/// # Errors
///
/// Returns [`ImportError::Empty`] when the text is empty.
pub fn import(text: &str) -> Result<(Schematic, ImportReport), ImportError> {
    if text.trim().is_empty() {
        return Err(ImportError::Empty);
    }
    let netlist = read(text);
    let mut schematic = Schematic::new(netlist.title.clone());
    let mut converted = convert(&netlist.lines, &HashSet::new());
    if netlist.after_end > 0 {
        converted.report.notes.push(format!(
            "{} line(s) after .end were ignored",
            netlist.after_end
        ));
    }
    let origin = GridPoint::new(0, 0);
    let n = converted.elements.len();
    layout::place(&mut schematic, converted.elements, origin);
    if !converted.verbatim.is_empty() {
        let y = if n == 0 { 0 } else { layout::bottom(origin, n) };
        add_text_block(
            &mut schematic,
            GridPoint::new(0, y),
            converted.verbatim.join("\n"),
            TextOrigin::Imported,
        );
    }
    Ok((schematic, converted.report))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::netlist::writer::generate;

    #[test]
    fn simple_import_round_trips_through_generation() {
        let text = "rc\nV1 in 0 DC 1\nR1 in out 1k\nC1 out 0 1u\n.tran 1u 1m\n.end\n";
        let (s, report) = import(text).unwrap();
        assert_eq!(report.placed_elements, 3);
        assert_eq!(report.verbatim_lines, 1);
        let generated = generate(&s).unwrap().text();
        assert!(generated.contains("R1 in out 1k"), "{generated}");
        assert!(generated.contains("C1 out 0 1u"));
        assert!(generated.contains("V1 in 0 DC 1"));
        assert!(generated.contains(".tran 1u 1m"));
    }

    #[test]
    fn empty_is_an_error() {
        assert_eq!(import("  \n"), Err(ImportError::Empty));
    }

    #[test]
    fn invalid_node_names_keep_the_line_verbatim() {
        let (s, report) = import("t\nR1 a(b) 0 1k\n").unwrap();
        assert_eq!(report.placed_elements, 0);
        assert_eq!(report.verbatim_lines, 1);
        assert_eq!(s.text_blocks.len(), 1);
    }
}
