//! Netlist generation (contracts/netlist-generation.md).

use std::collections::HashSet;

use thiserror::Error;

use crate::connectivity::Connectivity;
use crate::geometry::GridPoint;
use crate::schematic::{Component, ComponentParams, Schematic, TextBlockId, TextOrigin};
use crate::units::Value;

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
    /// A required parameter is empty.
    #[error("{designator}: parameter '{param}' is empty")]
    InvalidValue {
        /// Component designator.
        designator: String,
        /// Parameter key.
        param: String,
    },
}

/// An element line together with its designator.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ElementLine {
    /// Designator of the component.
    pub designator: String,
    /// The full ngspice line.
    pub line: String,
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
    /// `.model` lines required by switches.
    pub models: Vec<String>,
    /// Text block sections in reading order.
    pub text_sections: Vec<TextSection>,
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
        for m in &self.models {
            out.push_str(m);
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

/// Returns every identifier-like token used in text blocks. Generated node names avoid them.
pub fn text_tokens(s: &Schematic) -> HashSet<String> {
    s.text_blocks
        .iter()
        .flat_map(|t| {
            t.text
                .split(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
                .filter(|w| !w.is_empty())
                .map(str::to_ascii_lowercase)
                .collect::<Vec<_>>()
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
        for (meta, value) in c.params.meta().iter().zip(c.params.values()) {
            if meta.required && value.is_empty() {
                return Err(GenerateError::InvalidValue {
                    designator: c
                        .designator
                        .as_ref()
                        .map_or_else(String::new, ToString::to_string),
                    param: meta.key.to_owned(),
                });
            }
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

fn prefix_rank(letter: char) -> usize {
    "RCLVSW".find(letter).unwrap_or(6)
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

    let mut elements = Vec::new();
    let mut models = Vec::new();
    for c in components {
        let designator = c
            .designator
            .as_ref()
            .map_or_else(String::new, ToString::to_string);
        let nodes: Vec<String> = (0..c.kind().terminals().len())
            .map(|i| {
                conn.terminal_name(c.id, i)
                    .map_or_else(|| format!("_unconnected_{designator}_{i}"), str::to_owned)
            })
            .collect();
        let (line, model) = element_line(&designator, &nodes, &c.params);
        elements.push(ElementLine { designator, line });
        if let Some(model) = model {
            models.push(model);
        }
    }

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

    Netlist {
        title: if s.title.trim().is_empty() {
            "untitled".to_owned()
        } else {
            s.title.clone()
        },
        elements,
        models,
        text_sections,
        warnings,
    }
}

fn opt(key: &str, v: &Value) -> String {
    if v.is_empty() {
        String::new()
    } else {
        format!(" {key}={v}")
    }
}

/// Builds the element line (and the model line for switches) of one component.
pub fn element_line(
    designator: &str,
    nodes: &[String],
    params: &ComponentParams,
) -> (String, Option<String>) {
    let n = nodes.join(" ");
    match params {
        ComponentParams::Resistor(p) => (
            format!(
                "{designator} {n} {}{}{}",
                p.r,
                opt("tc1", &p.tc1),
                opt("tc2", &p.tc2)
            ),
            None,
        ),
        ComponentParams::Capacitor(p) => (
            format!("{designator} {n} {}{}", p.c, opt("ic", &p.ic)),
            None,
        ),
        ComponentParams::Inductor(p) => (
            format!("{designator} {n} {}{}", p.l, opt("ic", &p.ic)),
            None,
        ),
        ComponentParams::DcVoltageSource(p) => (format!("{designator} {n} DC {}", p.dc), None),
        ComponentParams::AcVoltageSource(p) => (
            format!(
                "{designator} {n} DC {} AC {} {} SIN({} {} {} {} {} {})",
                p.dc,
                p.ac_mag,
                p.ac_phase,
                p.sin_offset,
                p.sin_ampl,
                p.sin_freq,
                p.sin_delay,
                p.sin_damping,
                p.sin_phase
            ),
            None,
        ),
        ComponentParams::VoltageSwitch(p, state) => {
            let model = format!("sw_{designator}");
            (
                format!("{designator} {n} {model} {}", state.keyword()),
                Some(format!(
                    ".model {model} SW(VT={} VH={} RON={} ROFF={})",
                    p.vt, p.vh, p.ron, p.roff
                )),
            )
        }
        ComponentParams::CurrentSwitch(p, state) => {
            let model = format!("csw_{designator}");
            (
                format!("{designator} {n} {} {model} {}", p.control, state.keyword()),
                Some(format!(
                    ".model {model} CSW(IT={} IH={} RON={} ROFF={})",
                    p.it, p.ih, p.ron, p.roff
                )),
            )
        }
        ComponentParams::Ground => (String::new(), None),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geometry::Orientation;
    use crate::schematic::edit::{add_label, add_text_block, place_component, set_param};
    use crate::schematic::{ComponentKind, NodeName};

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
        v.extend(n.models.iter().cloned());
        v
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
                ".model sw_S1 SW(VT=0.5 VH=0 RON=1 ROFF=1meg)"
            ]
        );
        let mut w = single(ComponentKind::CurrentSwitch);
        let id = w.components[0].id;
        set_param(&mut w, id, "control", Value::new("V9"));
        assert_eq!(
            body(&w),
            [
                "W1 a 0 V9 csw_W1 OFF",
                ".model csw_W1 CSW(IT=1m IH=0 RON=1 ROFF=1meg)"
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
}
