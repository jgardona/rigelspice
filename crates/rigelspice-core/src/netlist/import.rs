//! Import of hand-written ngspice netlists (FR-031a, contracts/netlist-import.md).

use std::collections::{HashMap, HashSet};

use thiserror::Error;

use crate::geometry::GridPoint;
use crate::schematic::designator::is_ground_name;
use crate::schematic::edit::add_text_block;
use crate::schematic::{ComponentParams, NodeName, Schematic, TextOrigin};

pub use super::elements::{ConvertOptions, PlacementHint};
use super::elements::{
    Model, ParsedElement, absorb_model, parse_element, parse_model, parse_opamp_subcircuit,
    tokenize,
};
use super::layout;
use super::magnetic;
use super::names;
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

/// Why an element line did not become a symbol.
fn verbatim_reason(text: &str, models: &HashMap<String, Model>) -> &'static str {
    let transistor = text.starts_with(['q', 'Q', 'm', 'M']);
    let names_a_model = text
        .split_whitespace()
        .any(|word| models.contains_key(&word.to_ascii_lowercase()));
    if transistor && !names_a_model {
        "its model is not in the netlist, kept as text"
    } else {
        "not supported as a symbol, kept as text"
    }
}

/// The model types that components can refer to.
const MODEL_TYPES: [&str; 9] = ["SW", "CSW", "D", "NPN", "PNP", "NMOS", "PMOS", "NJF", "PJF"];

/// Whether `text` mentions the name `name` as a word.
fn mentions(text: &str, name: &str) -> bool {
    let identifiers = text.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_'));
    // Model names may also hold characters such as `-` or `.`.
    let words = text.split(|c: char| c.is_whitespace() || "(),={}@[]".contains(c));
    identifiers
        .chain(words)
        .any(|word| word.eq_ignore_ascii_case(name))
}

/// The words of a controlled element line after its output nodes, where it names the sources
/// that control it.
fn control_words(text: &str) -> impl Iterator<Item = &str> {
    text.split(|c: char| c.is_whitespace() || "(),={}".contains(c))
        .filter(|w| !w.is_empty())
        .skip(3)
}

/// Whether the element line `text`, of one of the `letters`, names `source` as a control.
fn controlled_by(text: &str, letters: &str, source: &str) -> bool {
    text.chars()
        .next()
        .is_some_and(|c| letters.contains(c.to_ascii_lowercase()))
        && control_words(text).any(|w| w.eq_ignore_ascii_case(source))
}

/// Turns the zero-volt source that controls a current-controlled source into the control
/// terminals of that component. A current-controlled source without such a source stays text.
///
/// A source qualifies when it is a zero DC value only, exactly one `F` or `H` line names it, and
/// in a foreign netlist no `W` line does. In a RigelSpice file it must also have no placement.
fn merge_sense_sources(
    lines: &[Line],
    options: &ConvertOptions,
    parsed: &mut [Option<ParsedElement>],
    absorbed: &mut HashSet<usize>,
    notes: &mut Vec<String>,
) {
    let element_text = |line: &Line| match line {
        Line::Element { text, .. } => Some(text.clone()),
        _ => None,
    };
    let texts: Vec<String> = lines.iter().filter_map(element_text).collect();
    let controlled: Vec<(usize, String)> = parsed
        .iter()
        .enumerate()
        .filter_map(|(i, p)| Some((i, p.as_ref()?.control.clone()?)))
        .collect();
    for (i, control) in controlled {
        let source = parsed.iter().position(|p| {
            p.as_ref().is_some_and(|p| {
                p.designator.eq_ignore_case(&control)
                    && matches!(&p.params, ComponentParams::DcVoltageSource(v)
                        if v.dc.numeric() == Some(0.0))
            })
        });
        let users = texts
            .iter()
            .filter(|t| controlled_by(t, "fh", &control))
            .count();
        let shared = options.foreign && texts.iter().any(|t| controlled_by(t, "w", &control));
        let placed = !options.foreign && options.hints.contains_key(&control.to_ascii_lowercase());
        match source.filter(|_| users == 1 && !shared && !placed) {
            Some(j) => {
                if let Some(source) = parsed[j].take() {
                    absorbed.insert(j);
                    if let Some(element) = parsed[i].as_mut() {
                        element.nodes.extend(source.nodes);
                        element.params.set_sense(Some(source.designator));
                    }
                }
            }
            None => {
                if let Some(element) = parsed[i].take() {
                    notes.push(format!(
                        "{}: its control source is not a dedicated zero-volt source, kept as text",
                        element.designator
                    ));
                }
            }
        }
    }
}

/// Consumes the subcircuit of each op-amp that nothing else mentions; an op-amp whose
/// subcircuit is also used elsewhere stays text.
fn absorb_op_amps(
    lines: &[Line],
    parsed: &mut [Option<ParsedElement>],
    absorbed: &mut HashSet<usize>,
    notes: &mut Vec<String>,
) {
    let op_amps: Vec<(usize, String)> = parsed
        .iter()
        .enumerate()
        .filter_map(|(i, p)| {
            let p = p.as_ref()?;
            matches!(p.params, ComponentParams::OpAmp(_)).then_some((i, p.model.clone()?))
        })
        .collect();
    for (i, name) in op_amps {
        let mut block = None;
        let mut used_elsewhere = false;
        for (j, line) in lines.iter().enumerate() {
            match line {
                _ if j == i => {}
                Line::Block { raw, .. }
                    if parse_opamp_subcircuit(raw)
                        .is_some_and(|(n, _)| n.eq_ignore_ascii_case(&name)) =>
                {
                    used_elsewhere |= block.replace(j).is_some();
                }
                Line::Element { text, .. } | Line::Directive { text, .. } => {
                    used_elsewhere |= mentions(text, &name);
                }
                Line::Block { raw, .. } => used_elsewhere |= mentions(raw, &name),
                _ => {}
            }
        }
        match block.filter(|_| !used_elsewhere) {
            Some(j) => {
                absorbed.insert(j);
            }
            None => {
                if let Some(element) = parsed[i].take() {
                    notes.push(format!(
                        "{}: its subcircuit is used elsewhere, kept as text",
                        element.designator
                    ));
                }
            }
        }
    }
}

/// Joins the lines that one drawn part wrote: the two calls of a symmetric transformer, the
/// inductors and `K` lines of mutual inductors, and removes the definition that transformers
/// share once nothing else needs it. Only parts that the drawing data names are joined.
fn merge_windings(
    lines: &[Line],
    options: &ConvertOptions,
    parsed: &mut [Option<ParsedElement>],
    absorbed: &mut HashSet<usize>,
) {
    let find = |parsed: &[Option<ParsedElement>], name: &str| {
        parsed.iter().position(|p| {
            p.as_ref()
                .is_some_and(|p| p.designator.as_str().eq_ignore_ascii_case(name))
        })
    };
    for (key, hint) in &options.hints {
        match hint.kind.as_deref() {
            Some("symtransformer") => {
                let (Some(i), Some(j)) = (
                    find(parsed, &format!("{key}_1")),
                    find(parsed, &format!("{key}_2")),
                ) else {
                    continue;
                };
                if let Some(merged) =
                    magnetic::merge_symmetric(parsed[i].as_ref(), parsed[j].as_ref())
                {
                    parsed[i] = Some(merged);
                    parsed[j] = None;
                    absorbed.insert(j);
                }
            }
            Some(kind @ ("mutual2" | "mutual3")) => {
                let count = if kind == "mutual2" { 2 } else { 3 };
                let inductors: Vec<usize> = (1..=count)
                    .filter_map(|n| find(parsed, &format!("l{key}_{n}")))
                    .collect();
                if inductors.len() != count {
                    continue;
                }
                let couplings: Vec<(usize, String, String)> = lines
                    .iter()
                    .enumerate()
                    .filter_map(|(at, line)| {
                        let Line::Element { text, .. } = line else {
                            return None;
                        };
                        let tokens = tokenize(text);
                        let tag = tokens.first()?.to_ascii_lowercase();
                        let tag = tag.strip_prefix(&format!("k{key}_"))?.to_owned();
                        (tokens.len() == 4).then(|| (at, tag, tokens[3].clone()))
                    })
                    .collect();
                let elements: Vec<&ParsedElement> = inductors
                    .iter()
                    .filter_map(|&i| parsed[i].as_ref())
                    .collect();
                if let Some(merged) = magnetic::merge_mutual(&elements, &couplings) {
                    for &i in &inductors[1..] {
                        parsed[i] = None;
                        absorbed.insert(i);
                    }
                    parsed[inductors[0]] = Some(merged);
                    absorbed.extend(couplings.iter().map(|(at, ..)| *at));
                }
            }
            _ => {}
        }
    }
    if parsed.iter().flatten().any(|p| {
        matches!(
            p.params,
            ComponentParams::Transformer(_) | ComponentParams::SymmetricTransformer(_)
        )
    }) {
        for (at, line) in lines.iter().enumerate() {
            if let Line::Block { raw, .. } = line
                && magnetic::is_transformer_definition(raw)
            {
                absorbed.insert(at);
            }
        }
    }
}

/// Splits logical lines into placeable elements and verbatim text.
///
/// Annotation lines are ignored here. A `.model` line is consumed only when every element using
/// it can hold its values and no other line mentions it. Otherwise the model line is kept; the
/// switches using it are then kept verbatim too, while diodes and transistors stay symbols that
/// refer to the model by name.
pub fn convert(
    lines: &[Line],
    taken_designators: &HashSet<String>,
    options: &ConvertOptions,
) -> Converted {
    // Models, and how often each name is defined.
    let mut models: HashMap<String, Model> = HashMap::new();
    let mut definitions: HashMap<String, usize> = HashMap::new();
    for line in lines {
        if let Line::Directive { text, .. } = line
            && let Some(m) = parse_model(text)
            && MODEL_TYPES.contains(&m.kind.as_str())
        {
            let key = m.name.to_ascii_lowercase();
            *definitions.entry(key.clone()).or_default() += 1;
            models.insert(key, m);
        }
    }

    // Subcircuits that hold an op-amp.
    let mut options = options.clone();
    for line in lines {
        if let Line::Block { raw, .. } = line
            && let Some((name, params)) = parse_opamp_subcircuit(raw)
        {
            options.op_amps.insert(name.to_ascii_lowercase(), params);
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
                let p = parse_element(text, &models, &options).filter(|p| nodes_ok(&p.nodes));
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

    // Lines whose content became part of a component: sense sources and op-amp subcircuits.
    let mut absorbed_lines: HashSet<usize> = HashSet::new();
    merge_sense_sources(
        lines,
        &options,
        &mut parsed,
        &mut absorbed_lines,
        &mut notes,
    );
    absorb_op_amps(lines, &mut parsed, &mut absorbed_lines, &mut notes);
    merge_windings(lines, &options, &mut parsed, &mut absorbed_lines);

    // Which models can be consumed?
    let mut users: HashMap<String, Vec<usize>> = HashMap::new();
    for (i, p) in parsed.iter().enumerate() {
        if let Some(model) = p
            .as_ref()
            .filter(|p| !matches!(p.params, ComponentParams::OpAmp(_)))
            .and_then(|p| p.model.as_ref())
        {
            users.entry(model.to_ascii_lowercase()).or_default().push(i);
        }
    }
    let mut consumed: HashSet<String> = HashSet::new();
    for (name, user_indices) in &users {
        let Some(model) = models.get(name) else {
            continue;
        };
        let referenced_elsewhere = lines.iter().enumerate().any(|(i, line)| {
            if user_indices.contains(&i) {
                return false;
            }
            match line {
                Line::Directive { text, .. }
                    if parse_model(text).is_some_and(|m| m.name.eq_ignore_ascii_case(name)) =>
                {
                    false
                }
                Line::Element { text, .. } | Line::Directive { text, .. } => mentions(text, name),
                Line::Block { raw, .. } => mentions(raw, name),
                _ => false,
            }
        });
        if referenced_elsewhere {
            continue;
        }
        // Every user must be able to hold the model's values.
        let mut absorbed = Vec::new();
        let all_fit = user_indices.iter().all(|&i| {
            let Some(element) = parsed[i].as_ref() else {
                return false;
            };
            if element.params.model_type().is_none() {
                // A switch was only parsed because its model fits it.
                return true;
            }
            if definitions.get(name) != Some(&1) {
                return false;
            }
            match absorb_model(&element.params, model) {
                Some(params) => {
                    absorbed.push((i, params));
                    true
                }
                None => false,
            }
        });
        if all_fit {
            consumed.insert(name.clone());
            for (i, params) in absorbed {
                if let Some(element) = parsed[i].as_mut() {
                    element.params = params;
                }
            }
        }
    }
    for p in parsed.iter_mut() {
        let keep = p.as_ref().is_none_or(|p| {
            p.params.switch_state().is_none()
                || p.model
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
    for (i, (line, p)) in lines.iter().zip(parsed).enumerate() {
        if p.is_none() && absorbed_lines.contains(&i) {
            continue;
        }
        match (line, p) {
            (_, Some(el)) => {
                converted.report.placed_elements += 1;
                converted.elements.push(el);
            }
            (Line::Element { text, raw, .. }, None) => {
                let first = text.split_whitespace().next().unwrap_or("?");
                if !notes.iter().any(|n| n.starts_with(&format!("{first}:"))) {
                    notes.push(format!("{first}: {}", verbatim_reason(text, &models)));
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

/// The options for a hand-written netlist, with the parameters it defines.
fn foreign_options(lines: &[Line]) -> ConvertOptions {
    let params = lines
        .iter()
        .filter_map(|line| match line {
            Line::Directive { text, .. } => Some(names::param_names(text)),
            _ => None,
        })
        .flatten()
        .collect();
    ConvertOptions {
        foreign: true,
        params,
        ..ConvertOptions::default()
    }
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
    let mut converted = convert(
        &netlist.lines,
        &HashSet::new(),
        &foreign_options(&netlist.lines),
    );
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
    names::normalize_sense_names(&mut schematic);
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
