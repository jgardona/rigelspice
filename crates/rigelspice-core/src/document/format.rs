//! The RigelSpice file format (contracts/file-format.md): a plain ngspice netlist whose drawing
//! is kept in `*@rigel {json}` comment lines. Pure text ↔ schematic; no file access.

use std::collections::{HashMap, HashSet};
use std::fmt;

use serde_json::{Value as Json, json};
use thiserror::Error;

use super::external_format::{self, ExternalReader};
use super::painting_format::{self, PaintingReader};
use super::part_format::{self, PartPlacement, PartReader};
use super::symbol_format;
use crate::geometry::{GridPoint, Orientation, Rotation};
use crate::netlist::import::{
    ConvertOptions, Converted, ImportError, ImportReport, PlacementHint, convert, import,
};
use crate::netlist::layout;
use crate::netlist::names::normalize_sense_names;
use crate::netlist::reader::{ANNOTATION_PREFIX, read};
use crate::netlist::writer::{generate_lenient, meter_element_names};
use crate::painting::{Painting, Shape, UNITS_PER_GRID, geometry as painting_geometry};
use crate::schematic::edit::{add_junction, add_label, add_painting, add_text_block, add_wire};
use crate::schematic::{
    Component, ComponentId, ComponentKind, ComponentParams, Designator, LabelOffset, NodeName,
    Schematic, TextOrigin,
};

/// Highest file format version this build reads. It is written only for files with a symbol
/// from a symbol file.
pub const FORMAT_VERSION: u64 = 11;

/// The version of a file with a chassis or digital ground, which earlier versions would turn
/// into an ordinary one.
const VERSION_WITH_GROUND_KINDS: u64 = 11;

/// The version written for a file with a label placed by hand, which earlier versions would
/// lose.
const VERSION_WITH_LABEL_OFFSETS: u64 = 10;

/// The version written for a file with a symbol from a symbol file, which earlier versions would
/// draw as a box.
const VERSION_WITH_FILE_SYMBOLS: u64 = 9;

/// The version written for a file with a polarized capacitor, which earlier versions would read
/// as a plain one.
const VERSION_WITH_POLARIZED: u64 = 8;

/// The version written for a file with a transformer, mutual inductors, a JFET or a
/// transmission line, which earlier versions would read as text.
const VERSION_WITH_MAGNETICS: u64 = 7;

/// The version written for a file with file components and none of the parts of feature 024.
const VERSION_WITH_FILE_COMPONENTS: u64 = 6;

/// The version written for a file with meters and no file component.
const VERSION_WITH_METERS: u64 = 5;

/// The version written for a file that uses library parts and no meter.
const VERSION_WITH_PARTS: u64 = 4;

/// The version written for a file with paintings and no library part.
const VERSION_WITH_PAINTINGS: u64 = 3;

/// The version written for a file with neither, which earlier RigelSpice versions open.
const VERSION_WITHOUT_PAINTINGS: u64 = 2;

/// Errors that make a file unreadable.
#[derive(Clone, Debug, PartialEq, Eq, Error)]
pub enum FormatError {
    /// The file was written by a newer RigelSpice.
    #[error(
        "file format version {found} is newer than this RigelSpice supports ({FORMAT_VERSION})"
    )]
    UnsupportedVersion {
        /// Version found in the header.
        found: u64,
    },
    /// The file has no RigelSpice header and could not be imported.
    #[error(transparent)]
    Import(#[from] ImportError),
}

/// A non-fatal problem found while loading.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LoadWarning {
    /// 1-based line number, when the problem is tied to a line.
    pub line_no: Option<usize>,
    /// Description.
    pub message: String,
}

impl fmt::Display for LoadWarning {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.line_no {
            Some(n) => write!(f, "line {n}: {}", self.message),
            None => f.write_str(&self.message),
        }
    }
}

/// The result of parsing a file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParsedDocument {
    /// The schematic.
    pub schematic: Schematic,
    /// Non-fatal problems.
    pub warnings: Vec<LoadWarning>,
    /// Present when the text was a foreign netlist that went through import.
    pub import_report: Option<ImportReport>,
}

fn annotation(value: &Json) -> String {
    format!("{ANNOTATION_PREFIX}{value}")
}

fn point(p: GridPoint) -> Json {
    json!([p.x, p.y])
}

/// The placement keys of a component beyond position and orientation: facts that its netlist
/// lines do not carry.
fn placement_extras(c: &Component) -> Vec<(&'static str, Json)> {
    match &c.params {
        ComponentParams::Resistor(_)
        | ComponentParams::Capacitor(_)
        | ComponentParams::Inductor(_)
        | ComponentParams::DcVoltageSource(_)
        | ComponentParams::AcVoltageSource(_)
        | ComponentParams::VoltageSwitch(..)
        | ComponentParams::CurrentSwitch(..)
        | ComponentParams::Ground
        | ComponentParams::ChassisGround
        | ComponentParams::DigitalGround
        | ComponentParams::PulseVoltageSource(_)
        | ComponentParams::PwlVoltageSource(_)
        | ComponentParams::DcCurrentSource(_)
        | ComponentParams::AcCurrentSource(_)
        | ComponentParams::PulseCurrentSource(_)
        | ComponentParams::PwlCurrentSource(_)
        | ComponentParams::Vcvs(_)
        | ComponentParams::Vccs(_)
        | ComponentParams::Cccs(_)
        | ComponentParams::Ccvs(_)
        | ComponentParams::BehavioralVoltageSource(_)
        | ComponentParams::BehavioralCurrentSource(_) => Vec::new(),
        // Written by `external_format`, which knows the wrapper's name.
        ComponentParams::SpiceLibrary(_)
        | ComponentParams::SpiceNetlist(_)
        | ComponentParams::SpiceGeneric(_)
        | ComponentParams::XspiceGeneric(_) => Vec::new(),
        ComponentParams::Voltmeter => vec![("k", json!("voltmeter"))],
        ComponentParams::Ammeter => vec![("k", json!("ammeter"))],
        // Only a drawn op-amp is read back from its subcircuit call.
        ComponentParams::OpAmp(_) => vec![("k", json!("opamp"))],
        // A device with an external model is only a name in its element line, so the kind is
        // recorded.
        ComponentParams::Diode(_) => vec![("k", json!("diode"))],
        ComponentParams::ZenerDiode(_) => vec![("k", json!("zener"))],
        ComponentParams::SchottkyDiode(_) => vec![("k", json!("schottky"))],
        ComponentParams::Led(_) => vec![("k", json!("led"))],
        ComponentParams::Npn(_) => vec![("k", json!("npn"))],
        ComponentParams::Pnp(_) => vec![("k", json!("pnp"))],
        ComponentParams::PolarizedCapacitor(_) => vec![("k", json!("polcap"))],
        ComponentParams::Njfet(_) => vec![("k", json!("njfet"))],
        ComponentParams::Pjfet(_) => vec![("k", json!("pjfet"))],
        ComponentParams::Transformer(_) => vec![("k", json!("transformer"))],
        ComponentParams::SymmetricTransformer(_) => vec![("k", json!("symtransformer"))],
        ComponentParams::MutualInductors(_) => vec![("k", json!("mutual2"))],
        ComponentParams::MutualInductors3(_) => vec![("k", json!("mutual3"))],
        ComponentParams::TransmissionLine(p) => line_extras("tline", p),
        ComponentParams::TransmissionLine4(p) => line_extras("tline4", p),
        ComponentParams::Nmos(p) => mosfet_extras("nmos", p.bulk_exposed),
        ComponentParams::Pmos(p) => mosfet_extras("pmos", p.bulk_exposed),
    }
}

/// The kind of a transmission line and the values that have no netlist form: loss and
/// temperature are never written to the netlist (ngspice's line is lossless).
fn line_extras(
    kind: &str,
    p: &crate::schematic::component::LineParams,
) -> Vec<(&'static str, Json)> {
    vec![
        ("k", json!(kind)),
        ("alpha", json!(p.alpha.as_str())),
        ("temp", json!(p.temp.as_str())),
    ]
}

fn mosfet_extras(kind: &str, bulk_exposed: bool) -> Vec<(&'static str, Json)> {
    let mut extras = vec![("k", json!(kind))];
    if bulk_exposed {
        extras.push(("bulk", json!(true)));
    }
    extras
}

/// Whether the `k` annotation value names a kind of the element letter of `designator`.
fn kind_fits(designator: &str, kind: &str) -> bool {
    let allowed: &[&str] = match designator.chars().next().map(|c| c.to_ascii_uppercase()) {
        Some('C') => &["polcap"],
        Some('D') => &["diode", "zener", "schottky", "led"],
        Some('Q') => &["npn", "pnp"],
        Some('M') => &["nmos", "pmos"],
        Some('X') => &["opamp", "transformer", "symtransformer"],
        Some('K') => &["mutual2", "mutual3"],
        Some('J') => &["njfet", "pjfet"],
        Some('T') => &["tline", "tline4"],
        // A ground line; an unknown ground kind is reported where grounds are read.
        Some('#') => return true,
        _ => &[],
    };
    allowed.contains(&kind)
}

/// The `k` of a ground line; an ordinary ground has none.
fn ground_hint(kind: ComponentKind) -> Option<&'static str> {
    match kind {
        ComponentKind::ChassisGround => Some("chassis"),
        ComponentKind::DigitalGround => Some("digital"),
        _ => None,
    }
}

/// Serializes a schematic (rule 6 of the file format contract).
pub fn to_text(s: &Schematic) -> String {
    let netlist = generate_lenient(s);
    let mut out: Vec<String> = Vec::new();
    out.push(netlist.title.clone());
    // Earlier versions would silently drop paintings or lose the link to a library part, so
    // they must refuse a file that has either.
    let file_components = s.components.iter().any(|c| c.kind().is_file_component());
    let magnetics = s.components.iter().any(|c| c.kind().needs_format_7());
    let polarized = s.components.iter().any(|c| c.kind().needs_format_8());
    let file_symbols = s.components.iter().any(
        |c| matches!(&c.params, ComponentParams::SpiceLibrary(d) if d.file_symbol().is_some()),
    );
    let label_offsets = s.components.iter().any(|c| c.label_offset.is_some())
        || s.labels.iter().any(|l| l.text_offset.is_some());
    let ground_kinds = s.components.iter().any(|c| ground_hint(c.kind()).is_some());
    let version = if ground_kinds {
        VERSION_WITH_GROUND_KINDS
    } else if label_offsets {
        VERSION_WITH_LABEL_OFFSETS
    } else if file_symbols {
        VERSION_WITH_FILE_SYMBOLS
    } else if polarized {
        VERSION_WITH_POLARIZED
    } else if magnetics {
        VERSION_WITH_MAGNETICS
    } else if file_components {
        VERSION_WITH_FILE_COMPONENTS
    } else if !netlist.meters.is_empty() {
        VERSION_WITH_METERS
    } else if !netlist.parts.is_empty() {
        VERSION_WITH_PARTS
    } else if !s.paintings.is_empty() {
        VERSION_WITH_PAINTINGS
    } else {
        VERSION_WITHOUT_PAINTINGS
    };
    out.push(annotation(
        &json!({"format": "rigelspice", "version": version}),
    ));

    let orientation = |o: Orientation| (o.rotation.degrees(), o.mirrored);
    let mut placed: Vec<&Component> = s
        .components
        .iter()
        .filter(|c| c.designator.is_some())
        .collect();
    placed.sort_by_key(|c| {
        c.designator
            .as_ref()
            .map(|d| d.as_str().to_ascii_lowercase())
    });
    let symbols = symbol_format::Written::of(&placed);
    out.extend(symbols.definitions().map(|v| annotation(&v)));
    for c in placed {
        let (rot, mir) = orientation(c.orientation);
        let mut placement = json!({
            "c": c.designator.as_ref().map(ToString::to_string),
            "at": point(c.position), "rot": rot, "mir": mir
        });
        let name = c.designator.as_ref().map_or("", |d| d.as_str());
        let wrapper = c.params.external_definition().and_then(|definition| {
            netlist.externals.iter().find(|section| {
                section.definition.same_content(definition)
                    && matches!(&c.params, ComponentParams::SpiceLibrary(d) if d.params() == section.params
                        )
                    || section.definition.same_content(definition)
                        && !matches!(c.params, ComponentParams::SpiceLibrary(_))
            })
        });
        for (key, value) in placement_extras(c)
            .into_iter()
            .chain(external_format::placement_extras(
                &c.params,
                name,
                wrapper.map(|section| section.name.as_str()),
            ))
            .chain(symbols.placement_extras(c))
        {
            placement[key] = value;
        }
        if let Some(offset) = c.label_offset {
            placement["lb"] = json!([offset.x, offset.y]);
        }
        if let Some(reading) = netlist.meters.iter().find(|m| m.component == c.id)
            && reading.elements != meter_element_names(c.kind(), &reading.designator)
        {
            placement["el"] = json!(reading.elements);
        }
        let part_use = c.designator.as_ref().and_then(|d| {
            netlist
                .elements
                .iter()
                .filter(|e| e.designator == d.as_str())
                .find_map(|e| e.part.as_ref())
        });
        if let Some(part_use) = part_use {
            placement["part"] = json!(part_use.definition);
            if c.designator
                .as_ref()
                .is_some_and(|d| d.as_str() != part_use.element)
            {
                placement["el"] = json!(part_use.element);
            }
        }
        out.push(annotation(&placement));
    }
    let mut grounds: Vec<&Component> = s
        .components
        .iter()
        .filter(|c| c.kind().is_ground())
        .collect();
    grounds.sort_by_key(|c| (c.position.y, c.position.x));
    for (k, c) in grounds.iter().enumerate() {
        let (rot, mir) = orientation(c.orientation);
        let mut placement = json!({
            "c": format!("#gnd{}", k + 1), "at": point(c.position), "rot": rot, "mir": mir
        });
        if let Some(hint) = ground_hint(c.kind()) {
            placement["k"] = json!(hint);
        }
        out.push(annotation(&placement));
    }
    for w in &s.wires {
        let pts: Vec<Json> = w.points().iter().map(|&p| point(p)).collect();
        out.push(annotation(&json!({ "w": pts })));
    }
    for &j in &s.junctions {
        out.push(annotation(&json!({ "j": point(j) })));
    }
    for l in &s.labels {
        let mut label = json!({ "l": l.name.as_str(), "at": point(l.anchor) });
        if let Some(offset) = l.text_offset {
            label["lb"] = json!([offset.x, offset.y]);
        }
        out.push(annotation(&label));
    }
    for e in &netlist.elements {
        out.push(e.line.clone());
    }
    out.extend(netlist.definitions.iter().cloned());
    for section in &netlist.parts {
        let (begin, end) = part_format::encode(section);
        out.push(annotation(&begin));
        out.extend(section.lines.iter().cloned());
        out.push(annotation(&end));
    }
    for section in &netlist.externals {
        let (begin, end) = external_format::encode(section);
        out.push(annotation(&begin));
        out.extend(section.lines());
        out.push(annotation(&end));
    }
    for (k, section) in netlist.text_sections.iter().enumerate() {
        let mut begin = json!({ "text_begin": k + 1, "at": point(section.position) });
        if section.origin == TextOrigin::Imported {
            begin["origin"] = json!("imported");
        }
        out.push(annotation(&begin));
        out.extend(section.lines.iter().cloned());
        out.push(annotation(&json!({ "text_end": k + 1 })));
    }
    out.extend(painting_format::encode(&s.paintings).iter().map(annotation));
    out.push(".end".to_owned());
    let mut text = out.join("\n");
    text.push('\n');
    text
}

fn parse_point(v: &Json) -> Option<GridPoint> {
    let a = v.as_array()?;
    if a.len() != 2 {
        return None;
    }
    Some(GridPoint::new(
        i32::try_from(a[0].as_i64()?).ok()?,
        i32::try_from(a[1].as_i64()?).ok()?,
    ))
}

struct Placement {
    at: GridPoint,
    orientation: Orientation,
    hint: PlacementHint,
    line_no: usize,
    /// Where the label was put by hand.
    label_offset: Option<LabelOffset>,
    /// The library part of the component, when it uses one.
    part: Option<PartPlacement>,
    /// What a meter's placement holds.
    meter: Option<MeterPlacement>,
    /// The placement line of a file component.
    external: Option<(ComponentKind, Json)>,
}

/// A meter is built from its placement alone; its element lines are only recognized.
struct MeterPlacement {
    kind: ComponentKind,
    designator: String,
    /// The names of its element lines.
    elements: Vec<String>,
}

/// Where a label was put by hand: `None` when the annotation holds no place.
///
/// Returns an error when it holds one that is malformed or out of range.
fn parse_offset(obj: &Json) -> Result<Option<LabelOffset>, ()> {
    let Some(value) = obj.get("lb") else {
        return Ok(None);
    };
    let axis = |v: &Json| v.as_i64().and_then(|v| i32::try_from(v).ok());
    let offset = match value.as_array().map(Vec::as_slice) {
        Some([x, y]) => axis(x).zip(axis(y)).map(|(x, y)| LabelOffset { x, y }),
        _ => None,
    };
    match offset {
        Some(offset) if offset == offset.clamped() => Ok(Some(offset)),
        _ => Err(()),
    }
}

fn parse_meter(obj: &Json) -> Option<MeterPlacement> {
    let kind = match obj.get("k")?.as_str()? {
        "voltmeter" => ComponentKind::Voltmeter,
        "ammeter" => ComponentKind::Ammeter,
        _ => return None,
    };
    let designator = obj.get("c")?.as_str()?.to_owned();
    let elements = obj
        .get("el")
        .and_then(Json::as_array)
        .map(|names| {
            names
                .iter()
                .filter_map(|n| n.as_str().map(str::to_owned))
                .collect()
        })
        .unwrap_or_else(|| meter_element_names(kind, &designator));
    Some(MeterPlacement {
        kind,
        designator,
        elements,
    })
}

fn parse_placement(obj: &Json, line_no: usize) -> Option<Placement> {
    let at = parse_point(obj.get("at")?)?;
    let rotation = Rotation::from_degrees(obj.get("rot").and_then(Json::as_i64).unwrap_or(0))?;
    let mirrored = obj.get("mir").and_then(Json::as_bool).unwrap_or(false);
    Some(Placement {
        at,
        orientation: Orientation { rotation, mirrored },
        hint: PlacementHint {
            kind: obj.get("k").and_then(Json::as_str).map(str::to_owned),
            bulk: obj.get("bulk").and_then(Json::as_bool),
            alpha: obj.get("alpha").and_then(Json::as_str).map(str::to_owned),
            temp: obj.get("temp").and_then(Json::as_str).map(str::to_owned),
        },
        line_no,
        label_offset: parse_offset(obj).unwrap_or_default(),
        meter: parse_meter(obj),
        external: obj
            .get("k")
            .and_then(Json::as_str)
            .and_then(external_format::kind_of)
            .map(|kind| (kind, obj.clone())),
        part: obj.get("part").and_then(Json::as_str).and_then(|part| {
            Some(PartPlacement {
                designator: obj.get("c")?.as_str()?.to_owned(),
                part: part.to_owned(),
                element: obj.get("el").and_then(Json::as_str).map(str::to_owned),
                kind: obj.get("k").and_then(Json::as_str).map(str::to_owned),
            })
        }),
    })
}

/// Builds the meters from their placements and takes their element lines out of `body`, whose
/// first line is the title. Returns their designators, in lower case.
fn restore_meters(
    schematic: &mut Schematic,
    placements: &mut HashMap<String, Placement>,
    body: &mut Vec<&str>,
    warnings: &mut Vec<LoadWarning>,
) -> HashSet<String> {
    let mut keys: Vec<(usize, String)> = placements
        .iter()
        .filter(|(_, p)| p.meter.is_some())
        .map(|(key, p)| (p.line_no, key.clone()))
        .collect();
    keys.sort();
    let mut restored = HashSet::new();
    for (_, key) in keys {
        let Some(placement) = placements.remove(&key) else {
            continue;
        };
        let Some(meter) = placement.meter else {
            continue;
        };
        let line_of = |name: &str, body: &[&str]| {
            body.iter().skip(1).position(|line| {
                line.split_whitespace()
                    .next()
                    .is_some_and(|first| first.eq_ignore_ascii_case(name))
            })
        };
        let complete =
            !meter.elements.is_empty() && meter.elements.iter().all(|n| line_of(n, body).is_some());
        let designator = Designator::meter(&meter.designator).ok();
        let Some(designator) = designator.filter(|_| complete) else {
            warnings.push(LoadWarning {
                line_no: Some(placement.line_no),
                message: format!(
                    "placement of '{}' has no element line and was dropped",
                    meter.designator
                ),
            });
            continue;
        };
        for name in &meter.elements {
            if let Some(i) = line_of(name, body) {
                body.remove(i + 1);
            }
        }
        restored.insert(key);
        let id = ComponentId(schematic.allocate_id());
        schematic.components.push(Component {
            label_offset: placement.label_offset,
            id,
            designator: Some(designator),
            position: placement.at,
            orientation: placement.orientation,
            params: ComponentParams::defaults(meter.kind),
        });
    }
    restored
}

/// Builds the file components from their placements and takes their element lines out of
/// `body`, whose first line is the title. Returns their designators, in lower case.
fn restore_externals(
    schematic: &mut Schematic,
    placements: &mut HashMap<String, Placement>,
    body: &mut Vec<&str>,
    externals: &ExternalReader,
    warnings: &mut Vec<LoadWarning>,
) -> HashSet<String> {
    let mut keys: Vec<(usize, String)> = placements
        .iter()
        .filter(|(_, p)| p.external.is_some())
        .map(|(key, p)| (p.line_no, key.clone()))
        .collect();
    keys.sort();
    let mut restored = HashSet::new();
    for (_, key) in keys {
        let Some(placement) = placements.remove(&key) else {
            continue;
        };
        let Some((kind, v)) = placement.external else {
            continue;
        };
        let name = v.get("c").and_then(Json::as_str).unwrap_or_default();
        let element = v.get("el").and_then(Json::as_str).unwrap_or(name);
        let element_line = body.iter().skip(1).position(|line| {
            line.split_whitespace()
                .next()
                .is_some_and(|first| first.eq_ignore_ascii_case(element))
        });
        let Some((designator, params, problem)) = externals.component(kind, name, &v) else {
            warnings.push(LoadWarning {
                line_no: Some(placement.line_no),
                message: format!("placement of '{name}' is not valid and was dropped"),
            });
            continue;
        };
        // A component that opens empty loses its element line, whose definition is gone.
        if let Some(i) = element_line {
            body.remove(i + 1);
        }
        if let Some(problem) = problem {
            warnings.push(LoadWarning {
                line_no: Some(placement.line_no),
                message: format!("'{name}': {problem}"),
            });
        }
        restored.insert(key);
        let id = ComponentId(schematic.allocate_id());
        schematic.components.push(Component {
            label_offset: placement.label_offset,
            id,
            designator: Some(designator),
            position: placement.at,
            orientation: placement.orientation,
            params,
        });
    }
    restored
}

/// Parses file text. Text without a RigelSpice header is imported as a foreign netlist.
///
/// # Errors
///
/// Returns [`FormatError::UnsupportedVersion`] for files from a newer format version and
/// [`FormatError::Import`] when a foreign netlist cannot be imported.
pub fn from_text(text: &str) -> Result<ParsedDocument, FormatError> {
    let physical: Vec<&str> = text.lines().collect();
    let header = physical.iter().skip(1).find_map(|l| {
        let json = l.strip_prefix(ANNOTATION_PREFIX)?;
        let v: Json = serde_json::from_str(json).ok()?;
        (v.get("format").and_then(Json::as_str) == Some("rigelspice")).then_some(v)
    });
    let Some(header) = header else {
        let (schematic, report) = import(text)?;
        return Ok(ParsedDocument {
            schematic,
            warnings: Vec::new(),
            import_report: Some(report),
        });
    };
    let version = header.get("version").and_then(Json::as_u64).unwrap_or(0);
    if version > FORMAT_VERSION {
        return Err(FormatError::UnsupportedVersion { found: version });
    }

    let title = physical.first().map_or("", |t| t.trim_end());
    let mut schematic = Schematic::new(title);
    let mut warnings = Vec::new();
    let mut placements: HashMap<String, Placement> = HashMap::new();
    let mut body: Vec<&str> = vec![title];
    let mut text_block: Option<(u64, GridPoint, TextOrigin, Vec<&str>)> = None;
    let mut paintings = PaintingReader::default();
    let mut part_reader = PartReader::default();
    let mut externals = ExternalReader::default();

    for (i, line) in physical.iter().enumerate().skip(1) {
        let line_no = i + 1;
        let annotation_json = line.strip_prefix(ANNOTATION_PREFIX);
        if let Some((id, at, origin, lines)) = text_block.as_mut() {
            let end = annotation_json
                .and_then(|j| serde_json::from_str::<Json>(j).ok())
                .and_then(|v| v.get("text_end").and_then(Json::as_u64));
            if end == Some(*id) {
                add_text_block(&mut schematic, *at, lines.join("\n"), *origin);
                text_block = None;
            } else {
                lines.push(line);
            }
            continue;
        }
        let parsed = annotation_json.and_then(|j| serde_json::from_str::<Json>(j).ok());
        if part_reader.accept(line, parsed.as_ref()) || externals.accept(line, parsed.as_ref()) {
            continue;
        }
        let Some(json_text) = annotation_json else {
            body.push(line);
            continue;
        };
        let v: Json = match serde_json::from_str(json_text) {
            Ok(v) => v,
            Err(e) => {
                warnings.push(LoadWarning {
                    line_no: Some(line_no),
                    message: format!("malformed annotation ignored ({e})"),
                });
                continue;
            }
        };
        let bad = |what: &str| LoadWarning {
            line_no: Some(line_no),
            message: format!("malformed {what} annotation ignored"),
        };
        if v.get("format").is_some() || paintings.accept(line_no, &v) {
            continue;
        }
        if parse_offset(&v).is_err() {
            warnings.push(bad("label place"));
        }
        if let Some(name) = v.get("c").and_then(Json::as_str) {
            match parse_placement(&v, line_no) {
                Some(mut p) => {
                    let meter = p.meter.is_some() || p.external.is_some();
                    if let Some(kind) = p.hint.kind.take_if(|kind| !meter && !kind_fits(name, kind))
                    {
                        warnings.push(LoadWarning {
                            line_no: Some(line_no),
                            message: format!(
                                "kind '{kind}' does not fit the element '{name}' and was ignored"
                            ),
                        });
                    }
                    placements.insert(name.to_ascii_lowercase(), p);
                }
                None => warnings.push(bad("component")),
            }
        } else if let Some(points) = v.get("w").and_then(Json::as_array) {
            let pts: Option<Vec<GridPoint>> = points.iter().map(parse_point).collect();
            match pts.map(|p| add_wire(&mut schematic, &p)) {
                Some(Ok(_)) => {}
                _ => warnings.push(bad("wire")),
            }
        } else if let Some(j) = v.get("j") {
            match parse_point(j) {
                Some(p) => add_junction(&mut schematic, p),
                None => warnings.push(bad("junction")),
            }
        } else if let Some(name) = v.get("l").and_then(Json::as_str) {
            match (NodeName::new(name), v.get("at").and_then(parse_point)) {
                (Ok(name), Some(at)) => {
                    let id = add_label(&mut schematic, at, name);
                    let offset = parse_offset(&v).unwrap_or_default();
                    if let Some(l) = schematic.labels.iter_mut().find(|l| l.id == id) {
                        l.text_offset = offset;
                    }
                }
                _ => warnings.push(bad("label")),
            }
        } else if let Some(id) = v.get("text_begin").and_then(Json::as_u64) {
            let at = v.get("at").and_then(parse_point).unwrap_or_default();
            let origin = if v.get("origin").and_then(Json::as_str) == Some("imported") {
                TextOrigin::Imported
            } else {
                TextOrigin::User
            };
            text_block = Some((id, at, origin, Vec::new()));
        }
        // Unknown annotation kinds are ignored (forward compatibility).
    }
    if let Some((_, at, origin, lines)) = text_block {
        warnings.push(LoadWarning {
            line_no: None,
            message: "a text block was not closed; its text was kept".to_owned(),
        });
        add_text_block(&mut schematic, at, lines.join("\n"), origin);
    }

    for painting in paintings.finish() {
        let skipped = match painting {
            Ok(shape) => add_painting(&mut schematic, shape)
                .err()
                .map(|e| (None, e.to_string())),
            Err((line_no, e)) => Some((Some(line_no), e.to_string())),
        };
        if let Some((line_no, reason)) = skipped {
            warnings.push(LoadWarning {
                line_no,
                message: format!("painting ignored: {reason}"),
            });
        }
    }

    // Ground symbols come from annotations only.
    let mut ground_keys: Vec<&String> = placements
        .keys()
        .filter(|k| k.starts_with("#gnd"))
        .collect();
    ground_keys.sort();
    for key in ground_keys {
        let p = &placements[key];
        let kind = match p.hint.kind.as_deref() {
            None => ComponentKind::Ground,
            Some(hint) => ComponentKind::ALL
                .into_iter()
                .find(|&kind| ground_hint(kind) == Some(hint))
                .unwrap_or_else(|| {
                    warnings.push(LoadWarning {
                        line_no: Some(p.line_no),
                        message: format!("unknown ground kind `{hint}` read as an ordinary ground"),
                    });
                    ComponentKind::Ground
                }),
        };
        let id = ComponentId(schematic.allocate_id());
        schematic.components.push(Component {
            label_offset: None,
            id,
            designator: None,
            position: p.at,
            orientation: p.orientation,
            params: ComponentParams::defaults(kind),
        });
    }

    let meter_designators =
        restore_meters(&mut schematic, &mut placements, &mut body, &mut warnings);

    let external_designators = restore_externals(
        &mut schematic,
        &mut placements,
        &mut body,
        &externals,
        &mut warnings,
    );

    // Components with a library part come from their placement and part section alone.
    let mut with_part: Vec<(String, Placement)> = Vec::new();
    let keys: Vec<String> = placements
        .iter()
        .filter(|(_, p)| p.part.is_some())
        .map(|(k, _)| k.clone())
        .collect();
    for key in keys {
        if let Some(placement) = placements.remove(&key) {
            with_part.push((key, placement));
        }
    }
    with_part.sort_by_key(|(_, p)| p.line_no);
    let mut asked = Vec::new();
    let mut at = Vec::new();
    for (_, placement) in with_part {
        if let Some(part) = placement.part {
            asked.push(part);
            at.push((
                placement.at,
                placement.orientation,
                placement.label_offset,
                placement.line_no,
            ));
        }
    }
    let resolution = part_format::resolve(&part_reader.finish(), &asked, &mut body);
    let mut part_designators = meter_designators;
    part_designators.extend(external_designators);
    for ((restored, placement), (position, orientation, label_offset, line_no)) in
        resolution.components.into_iter().zip(&asked).zip(at)
    {
        let Some(restored) = restored else {
            warnings.push(LoadWarning {
                line_no: Some(line_no),
                message: format!(
                    "the library part of '{}' is incomplete or does not match; its lines are \
                     kept as text",
                    placement.designator
                ),
            });
            continue;
        };
        part_designators.insert(restored.designator.as_str().to_ascii_lowercase());
        let id = ComponentId(schematic.allocate_id());
        schematic.components.push(Component {
            label_offset,
            id,
            designator: Some(restored.designator),
            position,
            orientation,
            params: restored.params,
        });
    }

    // Electrical content from the netlist body.
    let body_text = body.join("\n");
    let read_netlist = read(&body_text);
    let options = ConvertOptions {
        hints: placements
            .iter()
            .map(|(name, p)| (name.clone(), p.hint.clone()))
            .collect(),
        ..ConvertOptions::default()
    };
    let Converted {
        elements,
        verbatim,
        report,
    } = convert(&read_netlist.lines, &part_designators, &options);
    let mut unplaced = Vec::new();
    let mut used: HashSet<String> = HashSet::new();
    for el in elements {
        let key = el.designator.as_str().to_ascii_lowercase();
        match placements.get(&key) {
            Some(p) => {
                used.insert(key);
                let id = ComponentId(schematic.allocate_id());
                schematic.components.push(Component {
                    label_offset: p.label_offset,
                    id,
                    designator: Some(el.designator),
                    position: p.at,
                    orientation: p.orientation,
                    params: el.params,
                });
            }
            None => unplaced.push(el),
        }
    }
    let mut dropped: Vec<(&String, &Placement)> = placements
        .iter()
        .filter(|(k, _)| !k.starts_with("#gnd") && !used.contains(*k))
        .collect();
    dropped.sort_by_key(|(_, p)| p.line_no);
    for (name, p) in dropped {
        warnings.push(LoadWarning {
            line_no: Some(p.line_no),
            message: format!("placement of '{name}' has no element line and was dropped"),
        });
    }
    let below = content_bottom(&schematic) + 4;
    if !unplaced.is_empty() {
        let n = unplaced.len();
        warnings.push(LoadWarning {
            line_no: None,
            message: format!("{n} element(s) without placement were arranged automatically"),
        });
        let origin = GridPoint::new(0, below);
        layout::place(&mut schematic, unplaced, origin);
    }
    let mut verbatim = verbatim;
    verbatim.extend(resolution.kept);
    let has_content = verbatim.iter().any(|l| !l.trim().is_empty());
    if has_content {
        let y = content_bottom(&schematic) + 4;
        add_text_block(
            &mut schematic,
            GridPoint::new(0, y),
            verbatim.join("\n"),
            TextOrigin::Imported,
        );
        for note in report.notes {
            warnings.push(LoadWarning {
                line_no: None,
                message: note,
            });
        }
    }
    normalize_sense_names(&mut schematic);
    Ok(ParsedDocument {
        schematic,
        warnings,
        import_report: None,
    })
}

/// The lowest drawing unit a painting reaches. Text is taken as unrotated, which is close
/// enough to place elements below the drawing.
fn painting_bottom(p: &Painting) -> i32 {
    match &p.shape {
        Shape::Text { at, text, size, .. } => {
            let lines = text.lines().count() as i32;
            // A size of n points is n × 4/3 units high.
            at.y.saturating_add(lines.saturating_mul(i32::from(size.get()) * 4 / 3))
        }
        shape => painting_geometry::handles(shape)
            .iter()
            .map(|(_, p)| p.y)
            .max()
            .unwrap_or(0),
    }
}

fn content_bottom(s: &Schematic) -> i32 {
    let ys = s
        .components
        .iter()
        .map(|c| c.position.y + 3)
        .chain(s.wires.iter().flat_map(|w| w.points().iter().map(|p| p.y)))
        .chain(s.labels.iter().map(|l| l.anchor.y))
        .chain(
            s.text_blocks
                .iter()
                .map(|t| t.position.y + t.text.lines().count() as i32 + 1),
        )
        .chain(s.paintings.iter().map(|p| {
            // Rounded up to the grid.
            painting_bottom(p)
                .saturating_add(UNITS_PER_GRID - 1)
                .div_euclid(UNITS_PER_GRID)
        }));
    ys.max().unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::schematic::edit::{place_component, set_param};
    use crate::units::Value;

    fn p(x: i32, y: i32) -> GridPoint {
        GridPoint::new(x, y)
    }

    fn sample() -> Schematic {
        let mut s = Schematic::new("sample circuit");
        let v = place_component(
            &mut s,
            ComponentKind::DcVoltageSource,
            p(0, 0),
            Orientation::default(),
        );
        let r = place_component(
            &mut s,
            ComponentKind::Resistor,
            p(6, -4),
            Orientation {
                rotation: Rotation::R90,
                mirrored: true,
            },
        );
        set_param(&mut s, r, "r", Value::new("{rval}"));
        place_component(
            &mut s,
            ComponentKind::Ground,
            p(0, 2),
            Orientation::default(),
        );
        let w = place_component(
            &mut s,
            ComponentKind::CurrentSwitch,
            p(20, 0),
            Orientation::default(),
        );
        set_param(&mut s, w, "control", Value::new("V1"));
        place_component(
            &mut s,
            ComponentKind::VoltageSwitch,
            p(30, 0),
            Orientation::default(),
        );
        place_component(
            &mut s,
            ComponentKind::AcVoltageSource,
            p(40, 0),
            Orientation::default(),
        );
        add_wire(&mut s, &[p(0, -2), p(0, -6), p(6, -6)]).unwrap();
        add_junction(&mut s, p(0, -4));
        add_label(&mut s, p(6, -2), NodeName::new("out").unwrap());
        add_text_block(
            &mut s,
            p(0, 10),
            ".param rval=2k\n.tran 1u 1m",
            TextOrigin::User,
        );
        add_text_block(
            &mut s,
            p(0, 20),
            "* imported\n.options reltol=1e-4",
            TextOrigin::Imported,
        );
        let _ = v;
        s
    }

    #[test]
    fn round_trip_in_memory() {
        let s = sample();
        let text = to_text(&s);
        let parsed = from_text(&text).unwrap();
        assert!(parsed.warnings.is_empty(), "{:?}", parsed.warnings);
        assert!(parsed.import_report.is_none());
        assert!(s.content_eq(&parsed.schematic), "{text}");
    }

    #[test]
    fn each_annotation_kind_is_written() {
        let text = to_text(&sample());
        for needle in [
            "*@rigel {\"format\":\"rigelspice\",\"version\":2}",
            "{\"at\":[6,-4],\"c\":\"R1\",\"mir\":true,\"rot\":90}",
            "\"c\":\"#gnd1\"",
            "{\"w\":[[0,-2],[0,-6],[6,-6]]}",
            "{\"j\":[0,-4]}",
            "{\"at\":[6,-2],\"l\":\"out\"}",
            "\"text_begin\":1",
            "\"origin\":\"imported\"",
            "{\"text_end\":2}",
        ] {
            assert!(text.contains(needle), "missing {needle} in\n{text}");
        }
        assert!(text.ends_with(".end\n"));
    }

    #[test]
    fn unknown_keys_ignored_malformed_lines_warned() {
        let text = "t\n*@rigel {\"format\":\"rigelspice\",\"version\":1}\n\
                    *@rigel {\"future\":true}\n*@rigel {not json\nR1 a b 1k\n.end\n";
        let parsed = from_text(text).unwrap();
        assert_eq!(parsed.warnings[0].line_no, Some(4));
        // R1 had no placement: it is auto-placed.
        assert_eq!(
            parsed
                .schematic
                .components
                .iter()
                .filter(|c| c.designator.is_some())
                .count(),
            1
        );
    }

    #[test]
    fn newer_version_is_rejected() {
        let text = "t\n*@rigel {\"format\":\"rigelspice\",\"version\":99}\n.end\n";
        assert_eq!(
            from_text(text),
            Err(FormatError::UnsupportedVersion { found: 99 })
        );
    }

    #[test]
    fn foreign_text_goes_through_import() {
        let parsed = from_text("t\nR1 a 0 1k\n.op\n").unwrap();
        let report = parsed.import_report.unwrap();
        assert_eq!(report.placed_elements, 1);
        assert_eq!(report.verbatim_lines, 1);
    }
}
