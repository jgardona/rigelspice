//! Netlist generation (contracts/netlist-generation.md).

use std::collections::HashSet;

use thiserror::Error;

use crate::connectivity::Connectivity;
use crate::geometry::GridPoint;
use crate::schematic::component::OpAmpModel;
use crate::schematic::{
    Component, ComponentId, ComponentKind, ComponentParams, Designator, Schematic, TextBlockId,
    TextOrigin,
};
use crate::units::Value;

use super::elements::{part_element_line, part_element_name};
use super::external::{self, ExternalSection};
use super::magnetic;
use super::names::{DefinedNames, NameAllocator};
use super::parts::{self, PartSection, PartUse};
use crate::external::{EXTERNAL_BEGIN, EXTERNAL_END};

/// Errors of strict netlist generation.
#[derive(Clone, Debug, PartialEq, Eq, Error)]
pub enum GenerateError {
    /// One net carries two different node labels (or a label and ground).
    #[error("node labels {} are on the same net (near grid point {}, {})", .names.join(", "), .at.x, .at.y)]
    ConflictingLabels {
        /// The conflicting names; `0` stands for ground.
        names: Vec<String>,
        /// Smallest grid point of the net.
        at: GridPoint,
    },
    /// A voltmeter has the name of a node label, so that two signals would be `v(name)`.
    #[error("the voltmeter {0} has the same name as a node label; rename one of them")]
    MeterNamedAsNode(String),
    /// A required parameter is empty.
    #[error("{designator}: parameter '{param}' is empty")]
    InvalidValue {
        /// Component designator.
        designator: String,
        /// Parameter key.
        param: String,
    },
    /// A file component without a part or file.
    #[error("{0} has no part yet; open it and choose a file")]
    NoDefinition(String),
}

/// An element line together with its designator.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ElementLine {
    /// Designator of the component.
    pub designator: String,
    /// The full ngspice line.
    pub line: String,
    /// How the line refers to a library part, for a component that uses one.
    pub part: Option<PartUse>,
}

/// How a meter of a netlist is read from the results.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MeterReading {
    /// The meter.
    pub component: ComponentId,
    /// Its designator.
    pub designator: String,
    /// The vector as ngspice names it, in lower case.
    pub raw_vector: String,
    /// The name under which the reading is shown, in lower case.
    pub signal: String,
    /// The names of the element lines of the meter.
    pub elements: Vec<String>,
}

impl MeterReading {
    /// Whether `vector` belongs to the inside of the meter and is no signal of the circuit: the
    /// current of the source of a voltmeter.
    pub fn is_internal(&self, vector: &str) -> bool {
        // Only a voltmeter has more than one element; its first is the source.
        self.elements.len() > 1 && vector.eq_ignore_ascii_case(&format!("i({})", self.elements[0]))
    }
}

/// The lines contributed by one text block.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TextSection {
    /// The text block.
    pub id: TextBlockId,
    /// Its position.
    pub position: GridPoint,
    /// Its origin.
    pub origin: TextOrigin,
    /// Its lines, verbatim, with any `.end` and following lines removed.
    pub lines: Vec<String>,
}

/// A generated netlist, kept in parts so the file writer can add annotations.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Netlist {
    /// Title line.
    pub title: String,
    /// Element lines in output order.
    pub elements: Vec<ElementLine>,
    /// Definitions that components need: switch models, then device models, then subcircuits.
    pub definitions: Vec<String>,
    /// The definitions of the library parts in use, once each, in the order of their names.
    pub parts: Vec<PartSection>,
    /// The wrappers of the file components, once each.
    pub externals: Vec<ExternalSection>,
    /// Text block sections in reading order.
    pub text_sections: Vec<TextSection>,
    /// The names of the generated nets: those without a label.
    pub generated_nodes: Vec<String>,
    /// The names of the labeled nets; ground is not among them.
    pub labeled_nodes: Vec<String>,
    /// The meters and the vectors that hold their readings.
    pub meters: Vec<MeterReading>,
    /// Non-fatal remarks (for example text dropped after `.end`).
    pub warnings: Vec<String>,
}

impl Netlist {
    /// Returns the netlist text sent to ngspice and shown by Show Netlist.
    pub fn text(&self) -> String {
        let mut out = String::new();
        out.push_str(&self.title);
        out.push('\n');
        for e in &self.elements {
            out.push_str(&e.line);
            out.push('\n');
        }
        let parts = self.parts.iter().flat_map(|section| &section.lines);
        for definition in self.definitions.iter().chain(parts) {
            out.push_str(definition);
            out.push('\n');
        }
        if !self.externals.is_empty() {
            // The simulator adapter moves these lines into an included file.
            out.push_str(EXTERNAL_BEGIN);
            out.push('\n');
            for line in self.externals.iter().flat_map(ExternalSection::lines) {
                out.push_str(&line);
                out.push('\n');
            }
            out.push_str(EXTERNAL_END);
            out.push('\n');
        }
        for section in &self.text_sections {
            for line in &section.lines {
                out.push_str(line);
                out.push('\n');
            }
        }
        out.push_str(".end\n");
        out
    }
}

/// Returns every identifier-like token used in text blocks and behavioral expressions.
/// Generated names avoid them, so that a name written by the user never refers to a node or
/// definition that RigelSpice happened to name.
pub fn text_tokens(s: &Schematic) -> HashSet<String> {
    let texts = s.text_blocks.iter().map(|t| t.text.as_str());
    let expressions = s
        .components
        .iter()
        .filter_map(|c| c.params.expression().map(Value::as_str));
    texts
        .chain(expressions)
        .flat_map(|text| {
            text.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
                .filter(|w| !w.is_empty())
                .map(str::to_ascii_lowercase)
        })
        .collect()
}

/// Generates the netlist, failing on label conflicts and empty required values.
///
/// # Errors
///
/// Returns [`GenerateError::ConflictingLabels`] or [`GenerateError::InvalidValue`].
pub fn generate(s: &Schematic) -> Result<Netlist, GenerateError> {
    let conn = Connectivity::build(s, &text_tokens(s));
    if let Some(conflict) = conn.conflicts.first() {
        return Err(GenerateError::ConflictingLabels {
            names: conflict.names.clone(),
            at: conflict.at,
        });
    }
    for c in &s.components {
        if c.kind() == ComponentKind::Voltmeter
            && let Some(name) = &c.designator
            && s.labels
                .iter()
                .any(|l| name.eq_ignore_case(l.name.as_str()))
        {
            return Err(GenerateError::MeterNamedAsNode(name.to_string()));
        }
        if matches!(
            c.kind(),
            ComponentKind::SpiceLibrary | ComponentKind::SpiceNetlist
        ) && c.params.external_definition().is_none()
        {
            return Err(GenerateError::NoDefinition(
                c.designator
                    .as_ref()
                    .map_or_else(String::new, ToString::to_string),
            ));
        }
        let missing = c
            .params
            .meta()
            .into_iter()
            .zip(c.params.values())
            .find(|(meta, value)| meta.required && value.is_empty())
            .map(|(meta, _)| meta.key);
        let short_waveform = c.params.points().is_some_and(|points| {
            points.len() < 2
                || points
                    .iter()
                    .any(|p| p.time.is_empty() || p.value.is_empty())
        });
        if let Some(param) = missing.or(short_waveform.then_some("points")) {
            return Err(GenerateError::InvalidValue {
                designator: c
                    .designator
                    .as_ref()
                    .map_or_else(String::new, ToString::to_string),
                param: param.to_owned(),
            });
        }
    }
    Ok(build(s, &conn))
}

/// Generates the netlist without failing: conflicting nets take their first label name and
/// empty values are written as they are. Used for saving files and for previews.
pub fn generate_lenient(s: &Schematic) -> Netlist {
    let conn = Connectivity::build(s, &text_tokens(s));
    build(s, &conn)
}

/// The order of element letters in a netlist.
const LETTER_ORDER: &str = "RCLVSWIBEFGHDQMX";

fn prefix_rank(letter: char) -> usize {
    LETTER_ORDER.find(letter).unwrap_or(LETTER_ORDER.len())
}

fn build(s: &Schematic, conn: &Connectivity) -> Netlist {
    let mut components: Vec<&Component> = s
        .components
        .iter()
        .filter(|c| c.designator.is_some())
        .collect();
    components.sort_by(|a, b| {
        let (da, db) = (a.designator.as_ref(), b.designator.as_ref());
        let key = |d: Option<&crate::schematic::Designator>| {
            d.map(|d| {
                (
                    prefix_rank(d.prefix()),
                    d.number().unwrap_or(u32::MAX),
                    d.as_str().to_ascii_lowercase(),
                )
            })
        };
        key(da).cmp(&key(db))
    });

    let defined = DefinedNames::of(s);
    let mut names = NameAllocator::new(s);
    let (sections, mut part_uses) = parts::assign(s, &components, &defined);
    for section in &sections {
        names.reserve(&section.name);
    }
    for part_use in part_uses.values() {
        names.reserve(&part_use.element);
    }
    let mut taken: HashSet<String> = defined
        .models
        .iter()
        .chain(&defined.subcircuits)
        .cloned()
        .chain(sections.iter().map(|s| s.name.to_ascii_lowercase()))
        .collect();
    let (externals, wrappers) = external::assign(&components, &mut taken);
    for section in &externals {
        names.reserve(&section.name);
    }
    let mut elements = Vec::new();
    let mut meters = Vec::new();
    // Names of nodes that exist, which the output node of a voltmeter must not join.
    let mut node_names_taken = text_tokens(s);
    node_names_taken.extend(conn.nets.iter().map(|net| net.name.to_ascii_lowercase()));
    let mut switch_models = Vec::new();
    let mut device_models = Vec::new();
    let mut subcircuits = Vec::new();
    // The ideal transformers share one definition, written once.
    if components
        .iter()
        .any(|c| magnetic::uses_transformer(&c.params))
    {
        subcircuits.extend(magnetic::XFMR_DEFINITION.map(str::to_owned));
    }
    for c in components {
        let designator = c
            .designator
            .as_ref()
            .map_or_else(String::new, ToString::to_string);
        let nodes: Vec<String> = (0..c.params.terminals().len())
            .map(|i| {
                conn.terminal_name(c.id, i)
                    .map_or_else(|| format!("_unconnected_{designator}_{i}"), str::to_owned)
            })
            .collect();
        if let (Some(part), Some(part_use)) = (c.params.library_part(), part_uses.remove(&c.id)) {
            let line = part_element_line(
                &part_use.element,
                |terminal| node_of(&c.params, &nodes, terminal),
                part,
                &part_use.definition,
            );
            elements.push(ElementLine {
                designator,
                line,
                part: Some(part_use),
            });
            continue;
        }
        if c.kind().is_file_component() {
            let wrapper = wrappers.get(&c.id).map(String::as_str);
            if let Some(line) = external::element_line(&c.params, &designator, &nodes, wrapper) {
                elements.push(ElementLine {
                    designator,
                    line,
                    part: None,
                });
            }
            continue;
        }
        if c.kind().is_meter() {
            let (lines, reading) =
                meter_lines(c, &designator, &nodes, &mut names, &mut node_names_taken);
            elements.extend(lines.into_iter().map(|line| ElementLine {
                designator: designator.clone(),
                line,
                part: None,
            }));
            meters.push(reading);
            continue;
        }
        let lines = component_lines(&designator, &nodes, &c.params, &defined, &mut names);
        elements.extend(lines.elements.into_iter().map(|line| ElementLine {
            designator: designator.clone(),
            line,
            part: None,
        }));
        switch_models.extend(lines.switch_model);
        device_models.extend(lines.device_model);
        subcircuits.extend(lines.subcircuit);
    }
    let mut definitions = switch_models;
    definitions.extend(device_models);
    definitions.extend(subcircuits);

    let mut blocks: Vec<_> = s.text_blocks.iter().collect();
    blocks.sort_by_key(|t| (t.position.y, t.position.x));
    let mut warnings = Vec::new();
    let text_sections = blocks
        .into_iter()
        .map(|t| {
            let mut lines = Vec::new();
            let mut iter = t.text.lines();
            for line in iter.by_ref() {
                if line.trim().eq_ignore_ascii_case(".end") {
                    break;
                }
                lines.push(line.to_owned());
            }
            if iter.any(|rest| !rest.trim().is_empty()) {
                warnings.push(format!(
                    "text after .end in the text block at ({}, {}) was ignored",
                    t.position.x, t.position.y
                ));
            }
            TextSection {
                id: t.id,
                position: t.position,
                origin: t.origin,
                lines,
            }
        })
        .collect();

    let node_names = |generated: bool| -> Vec<String> {
        conn.nets
            .iter()
            .filter(|net| !net.is_ground && net.generated == generated)
            .map(|net| net.name.clone())
            .collect()
    };

    Netlist {
        generated_nodes: node_names(true),
        labeled_nodes: node_names(false),
        title: if s.title.trim().is_empty() {
            "untitled".to_owned()
        } else {
            s.title.clone()
        },
        elements,
        definitions,
        parts: sections,
        externals,
        text_sections,
        meters,
        warnings,
    }
}

/// The names of the element lines that a meter designated `designator` has by default.
pub fn meter_element_names(kind: ComponentKind, designator: &str) -> Vec<String> {
    match kind {
        ComponentKind::Voltmeter => vec![format!("E{designator}"), format!("R{designator}")],
        ComponentKind::Ammeter => vec![format!("V{designator}")],
        _ => Vec::new(),
    }
}

/// The lines of a meter and how it is read, as the probes of Qucs-S
/// (`qucs/components/iprobe.cpp`, `vprobe.cpp`): an ammeter is a zero-volt source, and a
/// voltmeter a source of gain 1 that follows the voltage across its pins, with 100 MΩ between
/// them.
fn meter_lines(
    c: &Component,
    designator: &str,
    nodes: &[String],
    names: &mut NameAllocator,
    nodes_taken: &mut HashSet<String>,
) -> (Vec<String>, MeterReading) {
    let elements: Vec<String> = meter_element_names(c.kind(), designator)
        .iter()
        .map(|name| names.allocate_element(name))
        .collect();
    let n = nodes.join(" ");
    let lower = designator.to_ascii_lowercase();
    let (lines, raw_vector, signal) = if c.kind() == ComponentKind::Voltmeter {
        let mut node = designator.to_owned();
        let mut suffix = 1u32;
        while !nodes_taken.insert(node.to_ascii_lowercase()) {
            suffix += 1;
            node = format!("{designator}_{suffix}");
        }
        let lines = vec![
            format!("{} {node} 0 {n} 1", elements[0]),
            format!("{} {n} 100meg", elements[1]),
        ];
        let raw = format!("v({})", node.to_ascii_lowercase());
        (lines, raw, format!("v({lower})"))
    } else {
        let lines = vec![format!("{} {n} DC 0", elements[0])];
        let raw = format!("i({})", elements[0].to_ascii_lowercase());
        (lines, raw, format!("i({lower})"))
    };
    let reading = MeterReading {
        component: c.id,
        designator: designator.to_owned(),
        raw_vector,
        signal,
        elements,
    };
    (lines, reading)
}

fn opt(key: &str, v: &Value) -> String {
    if v.is_empty() {
        String::new()
    } else {
        format!(" {key}={v}")
    }
}

/// The value of a resistor, capacitor or inductor. A parameter name needs the `key=` form, since
/// ngspice reads a bare name in this position as a model reference.
fn passive_value(key: &str, v: &Value, defined: &DefinedNames) -> String {
    if defined.is_parameter(v) {
        format!("{key}={v}")
    } else {
        v.to_string()
    }
}

/// The small-signal specification of a source. ngspice accepts a parameter name as magnitude
/// only in the `acmag=` form.
fn ac_spec(mag: &Value, phase: &Value) -> String {
    if mag.is_name() {
        format!(" acmag={mag}{}", opt("acphase", phase))
    } else if phase.is_empty() {
        format!(" AC {mag}")
    } else {
        format!(" AC {mag} {phase}")
    }
}

/// The DC and AC specification before a waveform, where both are optional.
fn optional_spec(dc: &Value, mag: &Value, phase: &Value) -> String {
    let dc = if dc.is_empty() {
        String::new()
    } else {
        format!(" DC {dc}")
    };
    if mag.is_empty() {
        dc
    } else {
        format!("{dc}{}", ac_spec(mag, phase))
    }
}

/// A transient function call. ngspice needs a space before a first argument that is a parameter
/// name.
fn function(name: &str, args: &[&Value]) -> String {
    let space = if args.first().is_some_and(|v| v.is_name()) {
        " "
    } else {
        ""
    };
    let args: Vec<&str> = args.iter().map(|v| v.as_str()).collect();
    format!(" {name}({space}{})", args.join(" "))
}

/// The node connected to the terminal `terminal` of a component whose terminal nodes are
/// `nodes`.
fn node_of(params: &ComponentParams, nodes: &[String], terminal: &str) -> String {
    params
        .terminals()
        .iter()
        .zip(nodes)
        .find(|(t, _)| t.name == terminal)
        .map_or_else(|| "0".to_owned(), |(_, node)| node.clone())
}

/// The netlist lines of one component.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ComponentLines {
    /// Element lines in order; none for ground.
    pub elements: Vec<String>,
    /// The `.model` line of a switch.
    pub switch_model: Option<String>,
    /// The `.model` line of a semiconductor.
    pub device_model: Option<String>,
    /// The lines of a subcircuit definition.
    pub subcircuit: Vec<String>,
}

impl ComponentLines {
    fn element(line: String) -> Self {
        Self {
            elements: vec![line],
            ..Self::default()
        }
    }
}

/// Builds the netlist lines of one component. `defined` holds the names of the text blocks,
/// which decide how a parameter name is written, and `names` allocates the names of generated
/// definitions. A library part appears under its own name; [`generate`] gives it another one
/// where a drawing needs that.
pub fn component_lines(
    designator: &str,
    nodes: &[String],
    params: &ComponentParams,
    defined: &DefinedNames,
    names: &mut NameAllocator,
) -> ComponentLines {
    let n = nodes.join(" ");
    if let Some(part) = params.library_part() {
        let element = part_element_name(designator, part);
        let line = part_element_line(
            &element,
            |terminal| node_of(params, nodes, terminal),
            part,
            part.model().as_str(),
        );
        return ComponentLines {
            subcircuit: part.definition().to_vec(),
            ..ComponentLines::element(line)
        };
    }
    match params {
        ComponentParams::Resistor(p) => ComponentLines::element(format!(
            "{designator} {n} {}{}{}",
            passive_value("r", &p.r, defined),
            opt("tc1", &p.tc1),
            opt("tc2", &p.tc2)
        )),
        ComponentParams::Capacitor(p) | ComponentParams::PolarizedCapacitor(p) => {
            ComponentLines::element(format!(
                "{designator} {n} {}{}",
                passive_value("c", &p.c, defined),
                opt("ic", &p.ic)
            ))
        }
        ComponentParams::Inductor(p) => ComponentLines::element(format!(
            "{designator} {n} {}{}",
            passive_value("l", &p.l, defined),
            opt("ic", &p.ic)
        )),
        ComponentParams::DcVoltageSource(p) | ComponentParams::DcCurrentSource(p) => {
            ComponentLines::element(format!("{designator} {n} DC {}", p.dc))
        }
        ComponentParams::AcVoltageSource(p) | ComponentParams::AcCurrentSource(p) => {
            ComponentLines::element(format!(
                "{designator} {n} DC {}{}{}",
                p.dc,
                ac_spec(&p.ac_mag, &p.ac_phase),
                function(
                    "SIN",
                    &[
                        &p.sin_offset,
                        &p.sin_ampl,
                        &p.sin_freq,
                        &p.sin_delay,
                        &p.sin_damping,
                        &p.sin_phase,
                    ]
                )
            ))
        }
        ComponentParams::PulseVoltageSource(p) | ComponentParams::PulseCurrentSource(p) => {
            // The trailing times that are not set are left to ngspice.
            let mut args = vec![&p.initial, &p.pulsed];
            args.extend(
                [&p.delay, &p.rise, &p.fall, &p.width, &p.period]
                    .into_iter()
                    .take_while(|v| !v.is_empty()),
            );
            ComponentLines::element(format!(
                "{designator} {n}{}{}",
                optional_spec(&p.dc, &p.ac_mag, &p.ac_phase),
                function("PULSE", &args)
            ))
        }
        ComponentParams::PwlVoltageSource(p) | ComponentParams::PwlCurrentSource(p) => {
            let args: Vec<&Value> = p
                .points
                .iter()
                .flat_map(|point| [&point.time, &point.value])
                .collect();
            ComponentLines::element(format!(
                "{designator} {n}{}{}",
                optional_spec(&p.spec.dc, &p.spec.ac_mag, &p.spec.ac_phase),
                function("PWL", &args)
            ))
        }
        ComponentParams::VoltageSwitch(p, state) => {
            let model = names.allocate(&format!("sw_{designator}"));
            ComponentLines {
                switch_model: Some(format!(
                    ".model {model} SW VT={} VH={} RON={} ROFF={}",
                    p.vt, p.vh, p.ron, p.roff
                )),
                ..ComponentLines::element(format!("{designator} {n} {model} {}", state.keyword()))
            }
        }
        ComponentParams::CurrentSwitch(p, state) => {
            let model = names.allocate(&format!("csw_{designator}"));
            ComponentLines {
                switch_model: Some(format!(
                    ".model {model} CSW IT={} IH={} RON={} ROFF={}",
                    p.it, p.ih, p.ron, p.roff
                )),
                ..ComponentLines::element(format!(
                    "{designator} {n} {} {model} {}",
                    p.control,
                    state.keyword()
                ))
            }
        }
        ComponentParams::Ground
        | ComponentParams::ChassisGround
        | ComponentParams::DigitalGround => ComponentLines::default(),
        ComponentParams::Diode(_)
        | ComponentParams::ZenerDiode(_)
        | ComponentParams::SchottkyDiode(_)
        | ComponentParams::Led(_)
        | ComponentParams::Npn(_)
        | ComponentParams::Pnp(_)
        | ComponentParams::Nmos(_)
        | ComponentParams::Pmos(_)
        | ComponentParams::Njfet(_)
        | ComponentParams::Pjfet(_) => device_lines(designator, nodes, params, names),
        ComponentParams::Transformer(_)
        | ComponentParams::SymmetricTransformer(_)
        | ComponentParams::MutualInductors(_)
        | ComponentParams::MutualInductors3(_)
        | ComponentParams::TransmissionLine(_)
        | ComponentParams::TransmissionLine4(_) => ComponentLines {
            elements: magnetic::lines(designator, nodes, params).unwrap_or_default(),
            ..ComponentLines::default()
        },
        ComponentParams::Vcvs(p) => ComponentLines::element(format!("{designator} {n} {}", p.gain)),
        ComponentParams::Vccs(p) => ComponentLines::element(format!("{designator} {n} {}", p.gain)),
        ComponentParams::Cccs(p) => {
            sensed_lines(designator, nodes, &p.gain.gain, params.sense_name(), names)
        }
        ComponentParams::Ccvs(p) => {
            sensed_lines(designator, nodes, &p.gain.gain, params.sense_name(), names)
        }
        // Written above, with every other library part.
        ComponentParams::OpAmp(OpAmpModel::Library(_)) => ComponentLines::default(),
        ComponentParams::OpAmp(OpAmpModel::Ideal(p)) => {
            let subcircuit = names.allocate(&format!("opamp_{designator}"));
            ComponentLines {
                subcircuit: vec![
                    format!(".subckt {subcircuit} inp inn out"),
                    format!("Rin inp inn r={}", p.input_resistance),
                    format!("E1 int 0 inp inn {}", p.gain),
                    format!("Rout int out r={}", p.output_resistance),
                    format!(".ends {subcircuit}"),
                ],
                ..ComponentLines::element(format!("{designator} {n} {subcircuit}"))
            }
        }
        ComponentParams::BehavioralVoltageSource(p) => {
            ComponentLines::element(format!("{designator} {n} V={}", p.expr))
        }
        ComponentParams::BehavioralCurrentSource(p) => {
            ComponentLines::element(format!("{designator} {n} I={}", p.expr))
        }
        // Written by `meter_lines`, which also names their readings.
        ComponentParams::Voltmeter
        | ComponentParams::Ammeter
        // Written by `external`, which knows the wrappers.
        | ComponentParams::SpiceLibrary(_)
        | ComponentParams::SpiceNetlist(_)
        | ComponentParams::SpiceGeneric(_)
        | ComponentParams::XspiceGeneric(_) => ComponentLines::default(),
    }
}

/// The default name of the sense source of the current-controlled source `designator`.
pub fn default_sense_name(designator: &str) -> String {
    format!("V_{designator}")
}

/// A current-controlled source: its element line, naming the sense source, followed by that
/// zero-volt source between the control pins.
fn sensed_lines(
    designator: &str,
    nodes: &[String],
    gain: &Value,
    kept: Option<&Designator>,
    names: &mut NameAllocator,
) -> ComponentLines {
    let sense = kept.map_or_else(
        || names.allocate(&default_sense_name(designator)),
        ToString::to_string,
    );
    let (output, control) = nodes.split_at(nodes.len().min(2));
    ComponentLines {
        elements: vec![
            format!("{designator} {} {sense} {gain}", output.join(" ")),
            format!("{sense} {} DC 0", control.join(" ")),
        ],
        ..ComponentLines::default()
    }
}

/// The lines of a diode or transistor: its element line and, for a built-in model, the `.model`
/// definition.
fn device_lines(
    designator: &str,
    nodes: &[String],
    params: &ComponentParams,
    names: &mut NameAllocator,
) -> ComponentLines {
    let mut nodes = nodes.to_vec();
    // A MOS transistor without a bulk terminal has its bulk on the source.
    if params.bulk_exposed() == Some(false)
        && let Some(source) = nodes.last().cloned()
    {
        nodes.push(source);
    }
    let external = params.external_model();
    let model = external.map_or_else(
        || {
            let letter = params.kind().letter().unwrap_or('D');
            names.allocate(&format!("{}_{designator}", letter.to_ascii_lowercase()))
        },
        ToString::to_string,
    );
    let meta = params.meta();
    let values = params.values();
    let instance_fields = meta.len() - params.model_field_count();
    let pairs = |range: std::ops::Range<usize>| -> String {
        meta[range.clone()]
            .iter()
            .zip(&values[range])
            .map(|(m, v)| opt(m.key, v))
            .collect()
    };
    let element = format!(
        "{designator} {} {model}{}",
        nodes.join(" "),
        pairs(0..instance_fields)
    );
    let device_model = external.is_none().then(|| {
        format!(
            ".model {model} {}{}",
            params.model_type().unwrap_or("D"),
            pairs(instance_fields..meta.len())
        )
    });
    ComponentLines {
        device_model,
        ..ComponentLines::element(element)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geometry::Orientation;
    use crate::schematic::edit::{add_label, add_text_block, place_component, set_param};
    use crate::schematic::{ComponentKind, Designator, ModelName, NodeName, PwlPoint};

    fn p(x: i32, y: i32) -> GridPoint {
        GridPoint::new(x, y)
    }

    /// One component of `kind` at the origin with its first terminal labeled `a` and every other
    /// terminal grounded.
    fn single(kind: ComponentKind) -> Schematic {
        let mut s = Schematic::new("golden");
        let id = place_component(&mut s, kind, p(0, 0), Orientation::default());
        let points = s.component(id).unwrap().terminal_points();
        add_label(&mut s, points[0], NodeName::new("a").unwrap());
        for &t in &points[1..] {
            place_component(&mut s, ComponentKind::Ground, t, Orientation::default());
        }
        s
    }

    fn body(s: &Schematic) -> Vec<String> {
        let n = generate(s).unwrap();
        let mut v: Vec<String> = n.elements.iter().map(|e| e.line.clone()).collect();
        v.extend(n.definitions.iter().cloned());
        v
    }

    #[test]
    fn meters_are_written_as_the_probes_of_qucs_s() {
        // Source: qucs/components/vprobe.cpp and iprobe.cpp.
        let voltmeter = single(ComponentKind::Voltmeter);
        assert_eq!(body(&voltmeter), ["EVM1 VM1 0 a 0 1", "RVM1 a 0 100meg"]);
        let reading = &generate(&voltmeter).unwrap().meters[0];
        assert_eq!(
            (reading.raw_vector.as_str(), reading.signal.as_str()),
            ("v(vm1)", "v(vm1)")
        );
        let ammeter = single(ComponentKind::Ammeter);
        assert_eq!(body(&ammeter), ["VAM1 a 0 DC 0"]);
        let reading = &generate(&ammeter).unwrap().meters[0];
        assert_eq!(
            (reading.raw_vector.as_str(), reading.signal.as_str()),
            ("i(vam1)", "i(am1)")
        );
    }

    #[test]
    fn golden_lines_per_kind() {
        assert_eq!(body(&single(ComponentKind::Resistor)), ["R1 a 0 1k"]);
        assert_eq!(body(&single(ComponentKind::Capacitor)), ["C1 a 0 1u"]);
        assert_eq!(body(&single(ComponentKind::Inductor)), ["L1 a 0 1m"]);
        assert_eq!(
            body(&single(ComponentKind::DcVoltageSource)),
            ["V1 a 0 DC 1"]
        );
        assert_eq!(
            body(&single(ComponentKind::AcVoltageSource)),
            ["V1 a 0 DC 0 AC 1 0 SIN(0 1 1k 0 0 0)"]
        );
        assert_eq!(
            body(&single(ComponentKind::VoltageSwitch)),
            [
                "S1 a 0 0 0 sw_S1 OFF",
                ".model sw_S1 SW VT=0.5 VH=0 RON=1 ROFF=1meg"
            ]
        );
        let mut w = single(ComponentKind::CurrentSwitch);
        let id = w.components[0].id;
        set_param(&mut w, id, "control", Value::new("V9"));
        assert_eq!(
            body(&w),
            [
                "W1 a 0 V9 csw_W1 OFF",
                ".model csw_W1 CSW IT=1m IH=0 RON=1 ROFF=1meg"
            ]
        );
    }

    #[test]
    fn optional_values_are_written_only_when_set() {
        let mut s = single(ComponentKind::Resistor);
        let id = s.components[0].id;
        set_param(&mut s, id, "tc2", Value::new("1e-6"));
        assert_eq!(body(&s), ["R1 a 0 1k tc2=1e-6"]);
        let mut c = single(ComponentKind::Capacitor);
        let id = c.components[0].id;
        set_param(&mut c, id, "ic", Value::new("0"));
        assert_eq!(body(&c), ["C1 a 0 1u ic=0"]);
    }

    #[test]
    fn values_are_written_as_typed() {
        let mut s = single(ComponentKind::Resistor);
        let id = s.components[0].id;
        set_param(&mut s, id, "r", Value::new("{2 * rval}"));
        assert_eq!(body(&s), ["R1 a 0 {2 * rval}"]);
    }

    /// `single(kind)` with `key` set to `value` and `directives` in a text block.
    fn with_value(kind: ComponentKind, key: &str, value: &str, directives: &str) -> Vec<String> {
        let mut s = single(kind);
        let id = s.components[0].id;
        assert!(set_param(&mut s, id, key, Value::new(value)), "{key}");
        add_text_block(&mut s, p(0, 9), directives, TextOrigin::User);
        body(&s)
    }

    #[test]
    fn defined_parameter_names_use_the_keyword_form() {
        use ComponentKind::*;
        let mut s = single(Resistor);
        let id = s.components[0].id;
        set_param(&mut s, id, "r", Value::new("rval"));
        set_param(&mut s, id, "tc1", Value::new("1e-3"));
        add_text_block(&mut s, p(0, 9), ".PARAM RVal=2k", TextOrigin::User);
        assert_eq!(body(&s), ["R1 a 0 r=rval tc1=1e-3"]);
        assert_eq!(
            with_value(Capacitor, "c", "cval", ".param x=1\n+ cval=1u"),
            ["C1 a 0 c=cval"]
        );
        assert_eq!(
            with_value(Inductor, "l", "lval", ".param lval = {2*1m}"),
            ["L1 a 0 l=lval"]
        );
    }

    #[test]
    fn model_references_and_undefined_names_stay_positional() {
        use ComponentKind::Resistor;
        for directives in [
            ".param rmod=1\n.model rmod R(rsh=1)",
            ".model rmod R(rsh=1)",
            ".op",
        ] {
            assert_eq!(
                with_value(Resistor, "r", "rmod", directives),
                ["R1 a 0 rmod"],
                "{directives}"
            );
        }
    }

    #[test]
    fn parameter_names_in_source_fields() {
        use ComponentKind::AcVoltageSource;
        assert_eq!(
            with_value(AcVoltageSource, "ac_mag", "mag", ".param mag=1"),
            ["V1 a 0 DC 0 acmag=mag acphase=0 SIN(0 1 1k 0 0 0)"]
        );
        assert_eq!(
            with_value(AcVoltageSource, "sin_offset", "off", ".param off=1"),
            ["V1 a 0 DC 0 AC 1 0 SIN( off 1 1k 0 0 0)"]
        );
    }

    fn external(name: &str) -> ModelName {
        ModelName::new(name).unwrap()
    }

    /// `single(kind)` after changing its parameters.
    fn changed(kind: ComponentKind, change: impl FnOnce(&mut ComponentParams)) -> Vec<String> {
        let mut s = single(kind);
        change(&mut s.components[0].params);
        body(&s)
    }

    #[test]
    fn golden_semiconductor_lines() {
        use ComponentKind::*;
        for (kind, element, model) in [
            (
                Diode,
                "D1 a 0 d_D1",
                ".model d_D1 D is=10f rs=0 n=1 cjo=0 tt=0",
            ),
            (
                ZenerDiode,
                "D1 a 0 d_D1",
                ".model d_D1 D is=10f rs=0 n=1 cjo=0 tt=0 bv=5.1 ibv=1m",
            ),
            (
                SchottkyDiode,
                "D1 a 0 d_D1",
                ".model d_D1 D is=1u rs=0.5 n=1.05 cjo=0 tt=0",
            ),
            (
                Led,
                "D1 a 0 d_D1",
                ".model d_D1 D is=1e-20 rs=2 n=2 cjo=0 tt=0",
            ),
            (Npn, "Q1 a 0 0 q_Q1", ".model q_Q1 NPN is=10f bf=100 br=1"),
            (Pnp, "Q1 a 0 0 q_Q1", ".model q_Q1 PNP is=10f bf=100 br=1"),
            (
                Nmos,
                "M1 a 0 0 0 m_M1 w=10u l=1u",
                ".model m_M1 NMOS vto=1 kp=200u lambda=0",
            ),
            (
                Pmos,
                "M1 a 0 0 0 m_M1 w=10u l=1u",
                ".model m_M1 PMOS vto=-1 kp=100u lambda=0",
            ),
        ] {
            assert_eq!(body(&single(kind)), [element, model], "{kind:?}");
        }
    }

    #[test]
    fn external_models_have_no_definition() {
        let lines = changed(ComponentKind::Diode, |p| {
            p.set_external_model(Some(external("1N4148")));
        });
        assert_eq!(lines, ["D1 a 0 1N4148"]);
        let lines = changed(ComponentKind::Nmos, |p| {
            p.set_external_model(Some(external("bsim")));
        });
        assert_eq!(lines, ["M1 a 0 0 0 bsim w=10u l=1u"]);
    }

    #[test]
    fn empty_model_parameters_are_omitted() {
        let lines = changed(ComponentKind::Diode, |p| {
            for value in p.values_mut() {
                *value = Value::new("");
            }
        });
        assert_eq!(lines, ["D1 a 0 d_D1", ".model d_D1 D"]);
        let lines = changed(ComponentKind::Nmos, |p| {
            p.set("w", Value::new(""));
            p.set("vto", Value::new(""));
        });
        assert_eq!(
            lines,
            ["M1 a 0 0 0 m_M1 l=1u", ".model m_M1 NMOS kp=200u lambda=0"]
        );
    }

    #[test]
    fn mosfet_bulk_follows_the_source_unless_exposed() {
        let mut s = Schematic::new("bulk");
        let id = place_component(&mut s, ComponentKind::Nmos, p(0, 0), Orientation::default());
        for (name, at) in [("d", p(0, -2)), ("g", p(-2, 0)), ("s", p(0, 2))] {
            add_label(&mut s, at, NodeName::new(name).unwrap());
        }
        assert_eq!(body(&s)[0], "M1 d g s s m_M1 w=10u l=1u");
        s.component_mut(id).unwrap().params.set_bulk_exposed(true);
        add_label(&mut s, p(2, 0), NodeName::new("sub").unwrap());
        assert_eq!(body(&s)[0], "M1 d g s sub m_M1 w=10u l=1u");
    }

    #[test]
    fn devices_keep_their_own_values_and_order() {
        let mut s = Schematic::new("two");
        let a = place_component(
            &mut s,
            ComponentKind::Diode,
            p(0, 0),
            Orientation::default(),
        );
        place_component(
            &mut s,
            ComponentKind::Diode,
            p(9, 0),
            Orientation::default(),
        );
        set_param(&mut s, a, "is", Value::new("2f"));
        let n = generate(&s).unwrap();
        assert_eq!(
            n.definitions,
            [
                ".model d_D1 D is=2f rs=0 n=1 cjo=0 tt=0",
                ".model d_D2 D is=10f rs=0 n=1 cjo=0 tt=0"
            ]
        );
    }

    #[test]
    fn external_names_are_never_generated_names() {
        let mut s = Schematic::new("clash");
        place_component(
            &mut s,
            ComponentKind::Diode,
            p(0, 0),
            Orientation::default(),
        );
        let b = place_component(
            &mut s,
            ComponentKind::Diode,
            p(9, 0),
            Orientation::default(),
        );
        s.component_mut(b)
            .unwrap()
            .params
            .set_external_model(Some(external("d_D1")));
        let n = generate(&s).unwrap();
        assert!(n.definitions[0].starts_with(".model d_D1_2 D "), "{n:?}");
    }

    #[test]
    fn golden_new_source_lines() {
        use ComponentKind::*;
        for (kind, line) in [
            (DcCurrentSource, "I1 a 0 DC 1m"),
            (AcCurrentSource, "I1 a 0 DC 0 AC 1 0 SIN(0 1m 1k 0 0 0)"),
            (PulseVoltageSource, "V1 a 0 PULSE(0 5 0 1n 1n 500u 1m)"),
            (PulseCurrentSource, "I1 a 0 PULSE(0 1m 0 1n 1n 500u 1m)"),
            (PwlVoltageSource, "V1 a 0 PWL(0 0 1m 5)"),
            (PwlCurrentSource, "I1 a 0 PWL(0 0 1m 1m)"),
        ] {
            assert_eq!(body(&single(kind)), [line], "{kind:?}");
        }
    }

    #[test]
    fn optional_waveform_fields() {
        let lines = changed(ComponentKind::PulseVoltageSource, |p| {
            for key in ["td", "tr", "tf", "pw", "per"] {
                p.set(key, Value::new(""));
            }
            p.set("dc", Value::new("1"));
            p.set("ac_mag", Value::new("2"));
        });
        assert_eq!(lines, ["V1 a 0 DC 1 AC 2 PULSE(0 5)"]);
        let lines = changed(ComponentKind::PwlCurrentSource, |p| {
            p.set("dc", Value::new("0"));
            p.set("ac_mag", Value::new("1"));
            p.set("ac_phase", Value::new("90"));
        });
        assert_eq!(lines, ["I1 a 0 DC 0 AC 1 90 PWL(0 0 1m 1m)"]);
    }

    #[test]
    fn parameter_names_in_waveforms() {
        let lines = changed(ComponentKind::PulseVoltageSource, |p| {
            p.set("v1", Value::new("low"));
            p.set("ac_mag", Value::new("mag"));
        });
        assert_eq!(lines, ["V1 a 0 acmag=mag PULSE( low 5 0 1n 1n 500u 1m)"]);
        let lines = changed(ComponentKind::PwlVoltageSource, |p| {
            if let Some(points) = p.points_mut() {
                points[0] = PwlPoint::new("start", "0");
            }
        });
        assert_eq!(lines, ["V1 a 0 PWL( start 0 1m 5)"]);
    }

    #[test]
    fn piecewise_linear_sources_need_two_complete_points() {
        for points in [
            vec![PwlPoint::new("0", "0")],
            vec![PwlPoint::new("0", "0"), PwlPoint::new("1m", "")],
        ] {
            let mut s = single(ComponentKind::PwlVoltageSource);
            if let Some(list) = s.components[0].params.points_mut() {
                *list = points;
            }
            assert_eq!(
                generate(&s),
                Err(GenerateError::InvalidValue {
                    designator: "V1".into(),
                    param: "points".into()
                })
            );
        }
    }

    /// `kind` at the origin with each terminal labeled by its own name.
    fn labeled(kind: ComponentKind) -> Schematic {
        let mut s = Schematic::new("labeled");
        let id = place_component(&mut s, kind, p(0, 0), Orientation::default());
        let c = s.component(id).unwrap().clone();
        for (terminal, point) in c.params.terminals().iter().zip(c.terminal_points()) {
            add_label(&mut s, point, NodeName::new(&terminal.name).unwrap());
        }
        s
    }

    #[test]
    fn golden_controlled_lines() {
        use ComponentKind::*;
        assert_eq!(body(&labeled(Vcvs)), ["E1 p n cp cn 1"]);
        assert_eq!(body(&labeled(Vccs)), ["G1 p n cp cn 1m"]);
        assert_eq!(body(&labeled(Cccs)), ["F1 p n V_F1 1", "V_F1 cp cn DC 0"]);
        assert_eq!(body(&labeled(Ccvs)), ["H1 p n V_H1 1k", "V_H1 cp cn DC 0"]);
        assert_eq!(
            body(&labeled(OpAmp)),
            [
                "X1 inp inn out opamp_X1",
                ".subckt opamp_X1 inp inn out",
                "Rin inp inn r=10meg",
                "E1 int 0 inp inn 100k",
                "Rout int out r=10",
                ".ends opamp_X1"
            ]
        );
        assert_eq!(body(&single(BehavioralVoltageSource)), ["B1 a 0 V=0"]);
        let mut b = single(BehavioralCurrentSource);
        let id = b.components[0].id;
        set_param(&mut b, id, "expr", Value::new("v(a) * 2m"));
        assert_eq!(body(&b), ["B1 a 0 I=v(a) * 2m"]);
    }

    #[test]
    fn preserved_and_colliding_sense_names() {
        let mut s = labeled(ComponentKind::Cccs);
        s.components[0]
            .params
            .set_sense(Some(Designator::new("Vsense", 'V').unwrap()));
        assert_eq!(body(&s), ["F1 p n Vsense 1", "Vsense cp cn DC 0"]);
        let mut s = labeled(ComponentKind::Cccs);
        add_text_block(&mut s, p(0, 9), ".save i(v_f1)", TextOrigin::User);
        assert_eq!(body(&s), ["F1 p n V_F1_2 1", "V_F1_2 cp cn DC 0"]);
    }

    #[test]
    fn automatic_node_names_skip_expression_words() {
        let mut s = Schematic::new("t");
        let b = place_component(
            &mut s,
            ComponentKind::BehavioralVoltageSource,
            p(0, 0),
            Orientation::default(),
        );
        set_param(&mut s, b, "expr", Value::new("v(n001)+V(N003)"));
        let line = generate(&s).unwrap().elements[0].line.clone();
        assert!(line.starts_with("B1 n002 n004 V="), "{line}");
    }

    #[test]
    fn generated_model_names_never_shadow_user_models() {
        let mut s = single(ComponentKind::VoltageSwitch);
        add_text_block(&mut s, p(0, 9), ".model sw_S1 SW VT=2", TextOrigin::User);
        assert_eq!(
            body(&s),
            [
                "S1 a 0 0 0 sw_S1_2 OFF",
                ".model sw_S1_2 SW VT=0.5 VH=0 RON=1 ROFF=1meg"
            ]
        );
    }

    #[test]
    fn title_first_end_last_and_element_order() {
        let mut s = Schematic::new("order");
        for (kind, x) in [
            (ComponentKind::VoltageSwitch, 0),
            (ComponentKind::Capacitor, 10),
            (ComponentKind::Resistor, 20),
            (ComponentKind::Resistor, 30),
            (ComponentKind::DcVoltageSource, 40),
        ] {
            place_component(&mut s, kind, p(x, 0), Orientation::default());
        }
        let text = generate(&s).unwrap().text();
        let firsts: Vec<&str> = text
            .lines()
            .map(|l| l.split_whitespace().next().unwrap_or(""))
            .collect();
        assert_eq!(
            firsts,
            ["order", "R1", "R2", "C1", "V1", "S1", ".model", ".end"]
        );
    }

    #[test]
    fn empty_required_value_is_an_error() {
        let mut s = single(ComponentKind::Resistor);
        let id = s.components[0].id;
        set_param(&mut s, id, "r", Value::new(""));
        assert_eq!(
            generate(&s),
            Err(GenerateError::InvalidValue {
                designator: "R1".into(),
                param: "r".into()
            })
        );
    }

    #[test]
    fn conflicting_labels_are_an_error() {
        let mut s = single(ComponentKind::Resistor);
        add_label(&mut s, p(-2, 0), NodeName::new("b").unwrap());
        assert!(matches!(
            generate(&s),
            Err(GenerateError::ConflictingLabels { .. })
        ));
        // Lenient generation still produces a netlist.
        assert_eq!(generate_lenient(&s).elements.len(), 1);
    }

    #[test]
    fn text_blocks_in_reading_order_verbatim() {
        let mut s = single(ComponentKind::Resistor);
        add_text_block(&mut s, p(10, 20), ".tran 1u 1m", TextOrigin::User);
        add_text_block(&mut s, p(0, 20), ".param r=1k", TextOrigin::User);
        add_text_block(&mut s, p(50, 5), ".control\nrun\n.endc", TextOrigin::User);
        let text = generate(&s).unwrap().text();
        let tail: Vec<&str> = text.lines().skip(2).collect();
        assert_eq!(
            tail,
            [
                ".control",
                "run",
                ".endc",
                ".param r=1k",
                ".tran 1u 1m",
                ".end"
            ]
        );
    }

    #[test]
    fn end_inside_text_block_is_not_duplicated() {
        let mut s = single(ComponentKind::Resistor);
        add_text_block(&mut s, p(0, 9), ".op\n.END\n.tran 1u 1m", TextOrigin::User);
        let n = generate(&s).unwrap();
        let text = n.text();
        assert_eq!(
            text.matches(".end").count() + text.matches(".END").count(),
            1
        );
        assert!(!text.contains(".tran"));
        assert_eq!(n.warnings.len(), 1);
    }

    #[test]
    fn a_script_that_names_an_ammeter_leaves_its_element_name() {
        let mut s = labeled(ComponentKind::Ammeter);
        let script = ".control\n  let x = i(vam1)\n.endc";
        add_text_block(&mut s, p(0, 9), script, TextOrigin::User);
        let n = generate(&s).unwrap();
        assert_eq!(n.elements[0].designator, "AM1");
        assert!(n.elements[0].line.starts_with("VAM1 "), "{n:?}");
        assert_eq!(n.meters[0].raw_vector, "i(vam1)");
    }

    #[test]
    fn an_ammeter_avoids_an_element_that_a_text_block_defines() {
        let mut s = labeled(ComponentKind::Ammeter);
        add_text_block(&mut s, p(0, 9), "vam1 x 0 DC 1", TextOrigin::User);
        let n = generate(&s).unwrap();
        assert!(n.elements[0].line.starts_with("VAM1_2 "), "{n:?}");
    }

    #[test]
    fn generated_names_skip_text_tokens() {
        let mut s = Schematic::new("t");
        place_component(
            &mut s,
            ComponentKind::Resistor,
            p(0, 0),
            Orientation::default(),
        );
        place_component(
            &mut s,
            ComponentKind::Ground,
            p(2, 0),
            Orientation::default(),
        );
        add_text_block(&mut s, p(0, 9), ".ic v(n001)=0", TextOrigin::User);
        let n = generate(&s).unwrap();
        assert_eq!(n.elements[0].line, "R1 n002 0 1k");
    }

    #[test]
    fn the_netlist_tells_generated_from_labeled_nodes() {
        let mut s = Schematic::new("nodes");
        let kind = ComponentKind::Resistor;
        let r1 = place_component(&mut s, kind, p(0, 0), Orientation::default());
        let points = s.component(r1).unwrap().terminal_points();
        add_label(&mut s, points[0], NodeName::new("Vin").unwrap());
        let r2 = place_component(&mut s, kind, p(10, 0), Orientation::default());
        let ground = s.component(r2).unwrap().terminal_points()[1];
        place_component(
            &mut s,
            ComponentKind::Ground,
            ground,
            Orientation::default(),
        );
        let netlist = generate(&s).unwrap();
        assert_eq!(netlist.labeled_nodes, ["Vin"]);
        assert_eq!(netlist.generated_nodes, ["n001", "n002"]);
        assert_eq!(
            netlist.text(),
            "nodes\nR1 Vin n001 1k\nR2 n002 0 1k\n.end\n"
        );
    }
}
