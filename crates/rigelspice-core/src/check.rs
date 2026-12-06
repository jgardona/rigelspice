//! Pre-simulation checks (FR-030). Warnings never block a run; the user may proceed anyway.

use std::collections::HashSet;
use std::fmt;

use crate::connectivity::Connectivity;
use crate::netlist::names::model_names;
use crate::netlist::writer::default_sense_name;
use crate::schematic::designator::is_ground_name;
use crate::schematic::{ComponentKind, ComponentParams, Schematic};

/// A problem found before simulation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CheckWarning {
    /// The circuit has no ground symbol; ngspice needs node `0`.
    NoGround,
    /// A terminal is not connected to anything else.
    UnconnectedTerminal {
        /// Component designator.
        designator: String,
        /// Terminal name (`p`, `n`, `cp`, `cn`).
        terminal: String,
    },
    /// No analysis command (`.tran`, `.ac`, `.dc`, `.op`, … or a `.control` command) was found.
    NoAnalysis,
    /// Both control pins of a current-controlled source are on one node.
    ShortedControl {
        /// Component designator.
        designator: String,
    },
    /// A behavioral expression reads a node that does not exist.
    MissingNode {
        /// Component designator.
        designator: String,
        /// The node it reads.
        node: String,
    },
    /// A semiconductor refers to a model that nothing in the drawing defines.
    UndefinedModel {
        /// Component designator.
        designator: String,
        /// The model it names.
        model: String,
    },
    /// A value of a transformer, mutual inductor or transmission line cannot work.
    BadValue {
        /// Component designator.
        designator: String,
        /// The parameter, as the popup names it.
        parameter: String,
        /// What the value must be.
        rule: &'static str,
    },
    /// A transmission line has a loss value, which ngspice's line does not simulate.
    LossIgnored {
        /// Component designator.
        designator: String,
    },
    /// A current-controlled switch refers to a voltage source that does not exist.
    MissingSwitchControl {
        /// Switch designator.
        switch: String,
        /// The control source it names.
        control: String,
    },
}

impl fmt::Display for CheckWarning {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CheckWarning::NoGround => {
                write!(
                    f,
                    "The circuit has no ground; ngspice needs a reference node (0)."
                )
            }
            CheckWarning::UnconnectedTerminal {
                designator,
                terminal,
            } => write!(f, "Terminal '{terminal}' of {designator} is not connected."),
            CheckWarning::ShortedControl { designator } => write!(
                f,
                "Control pins of {designator} are on the same node; ngspice cannot simulate this."
            ),
            CheckWarning::MissingNode { designator, node } => {
                write!(f, "{designator} reads node '{node}', which does not exist.")
            }
            CheckWarning::UndefinedModel { designator, model } => write!(
                f,
                "{designator} uses model '{model}', which is not defined; add a .model line or an .include."
            ),
            CheckWarning::BadValue {
                designator,
                parameter,
                rule,
            } => write!(f, "{parameter} of {designator} must be {rule}."),
            CheckWarning::LossIgnored { designator } => write!(
                f,
                "{designator} has a loss value, but the simulator treats the line as lossless."
            ),
            CheckWarning::NoAnalysis => write!(
                f,
                "No analysis is defined; add .tran, .ac, .dc or .op in a text block."
            ),
            CheckWarning::MissingSwitchControl { switch, control } => write!(
                f,
                "{switch} is controlled by '{control}', which is not a voltage source in the circuit."
            ),
        }
    }
}

const ANALYSIS_DIRECTIVES: [&str; 9] = [
    ".tran", ".ac", ".dc", ".op", ".noise", ".tf", ".sens", ".pz", ".disto",
];
const CONTROL_COMMANDS: [&str; 10] = [
    "tran", "ac", "dc", "op", "noise", "tf", "sens", "pz", "disto", "run",
];

/// Returns `true` when the text defines at least one analysis, either as a directive or as a
/// command inside a `.control` section.
pub fn has_analysis(text: &str) -> bool {
    let mut in_control = false;
    for line in text.lines() {
        let line = line.trim();
        let first = line
            .split_whitespace()
            .next()
            .unwrap_or("")
            .to_ascii_lowercase();
        if first == ".control" {
            in_control = true;
            continue;
        }
        if first == ".endc" {
            in_control = false;
            continue;
        }
        if in_control {
            if CONTROL_COMMANDS.contains(&first.as_str()) {
                return true;
            }
        } else if ANALYSIS_DIRECTIVES.contains(&first.as_str()) {
            return true;
        }
    }
    false
}

/// Returns `true` when some text line starts with `name` as its first word (an element defined
/// in a text block), ignoring case.
fn defined_in_text(s: &Schematic, name: &str) -> bool {
    s.text_blocks.iter().any(|t| {
        t.text.lines().any(|l| {
            l.split_whitespace()
                .next()
                .is_some_and(|w| w.eq_ignore_ascii_case(name))
        })
    })
}

/// Whether `name` is the sense source of a current-controlled source in the drawing.
fn is_sense_source(s: &Schematic, name: &str) -> bool {
    s.components.iter().any(|c| {
        matches!(
            c.params,
            ComponentParams::Cccs(_) | ComponentParams::Ccvs(_)
        ) && match (c.params.sense_name(), &c.designator) {
            (Some(kept), _) => kept.eq_ignore_case(name),
            (None, Some(designator)) => {
                default_sense_name(designator.as_str()).eq_ignore_ascii_case(name)
            }
            (None, None) => false,
        }
    })
}

/// The node names that an expression reads as `v(name)` or `v(name1,name2)`. Names given by
/// brace expressions are left to ngspice.
fn node_references(expression: &str) -> Vec<&str> {
    let bytes = expression.as_bytes();
    let part_of_word = |b: u8| b.is_ascii_alphanumeric() || b == b'_';
    let mut names = Vec::new();
    for (i, &b) in bytes.iter().enumerate() {
        if !b.eq_ignore_ascii_case(&b'v') || (i > 0 && part_of_word(bytes[i - 1])) {
            continue;
        }
        let Some(inside) = expression[i + 1..]
            .trim_start()
            .strip_prefix('(')
            .and_then(|rest| rest.split_once(')'))
            .map(|(inside, _)| inside)
        else {
            continue;
        };
        names.extend(
            inside
                .split(',')
                .map(str::trim)
                .filter(|n| !n.is_empty() && !n.contains(['{', '}', '('])),
        );
    }
    names
}

/// Whether the node `name` exists: ground, a label on a net with a terminal, or a word of a text
/// block, whose element lines may define it.
fn node_exists(s: &Schematic, conn: &Connectivity, all_text: &str, name: &str) -> bool {
    is_ground_name(name)
        || s.labels.iter().any(|l| {
            l.name.as_str().eq_ignore_ascii_case(name)
                && conn
                    .net_of_point(l.anchor)
                    .is_some_and(|net| !conn.nets[net].terminals.is_empty())
        })
        || all_text
            .split(|c: char| c.is_whitespace() || "(),={}".contains(c))
            .any(|word| word.eq_ignore_ascii_case(name))
}

/// Whether a text block pulls in a file that may define models.
fn includes_files(text: &str) -> bool {
    text.lines().any(|line| {
        line.split_whitespace().next().is_some_and(|word| {
            [".include", ".inc", ".lib"]
                .iter()
                .any(|d| word.eq_ignore_ascii_case(d))
        })
    })
}

/// Whether `models` (lower case) defines `name`, possibly as binned models `name.<number>`.
fn defines_model(models: &HashSet<String>, name: &str) -> bool {
    let name = name.to_ascii_lowercase();
    models.iter().any(|model| {
        model.strip_prefix(&name).is_some_and(|rest| {
            rest.is_empty()
                || rest
                    .strip_prefix('.')
                    .is_some_and(|n| !n.is_empty() && n.chars().all(|c| c.is_ascii_digit()))
        })
    })
}

/// The values of the new magnetic parts and lines that cannot work (feature 024, FR-009). A name
/// or an expression is not judged: only a plain number is.
fn value_warnings(designator: &str, params: &ComponentParams) -> Vec<CheckWarning> {
    // (parameter key, rule): `true` is "greater than zero", `false` is "from 0 to 1".
    let rules: &[(&str, bool)] = match params {
        ComponentParams::Transformer(_) => &[("ratio", true)],
        ComponentParams::SymmetricTransformer(_) => &[("ratio1", true), ("ratio2", true)],
        ComponentParams::MutualInductors(_) => &[("l1", true), ("l2", true), ("k", false)],
        ComponentParams::MutualInductors3(_) => &[
            ("l1", true),
            ("l2", true),
            ("l3", true),
            ("k12", false),
            ("k13", false),
            ("k23", false),
        ],
        ComponentParams::TransmissionLine(_) | ComponentParams::TransmissionLine4(_) => {
            &[("z", true), ("length", true)]
        }
        _ => &[],
    };
    let mut out = Vec::new();
    for &(key, positive) in rules {
        let Some(value) = params.get(key) else {
            continue;
        };
        let bad = match value.numeric() {
            Some(x) if positive => x <= 0.0,
            Some(x) => !(0.0..=1.0).contains(&x),
            None => value.is_empty(),
        };
        if bad {
            let label = params
                .meta()
                .into_iter()
                .find(|m| m.key == key)
                .map_or(key, |m| m.label);
            out.push(CheckWarning::BadValue {
                designator: designator.to_owned(),
                parameter: label.to_owned(),
                rule: if positive {
                    "greater than zero"
                } else {
                    "from 0 to 1"
                },
            });
        }
    }
    if matches!(
        params,
        ComponentParams::TransmissionLine(_) | ComponentParams::TransmissionLine4(_)
    ) && params
        .get("alpha")
        .and_then(|v| v.numeric())
        .is_some_and(|x| x != 0.0)
    {
        out.push(CheckWarning::LossIgnored {
            designator: designator.to_owned(),
        });
    }
    out
}

/// Runs every check.
pub fn check(s: &Schematic, conn: &Connectivity) -> Vec<CheckWarning> {
    let mut warnings = Vec::new();
    if !s
        .components
        .iter()
        .any(|c| c.kind() == ComponentKind::Ground)
    {
        warnings.push(CheckWarning::NoGround);
    }
    for c in &s.components {
        let Some(designator) = &c.designator else {
            continue;
        };
        warnings.extend(value_warnings(&designator.to_string(), &c.params));
        for (i, terminal) in c.params.terminals().iter().enumerate() {
            let alone = conn
                .terminal_net(c.id, i)
                .is_none_or(|net| net.terminals.len() < 2);
            if alone {
                warnings.push(CheckWarning::UnconnectedTerminal {
                    designator: designator.to_string(),
                    terminal: terminal.name.to_string(),
                });
            }
        }
    }
    let all_text: String = s
        .text_blocks
        .iter()
        .map(|t| t.text.as_str())
        .collect::<Vec<_>>()
        .join("\n");
    if !has_analysis(&all_text) {
        warnings.push(CheckWarning::NoAnalysis);
    }
    for c in &s.components {
        if let ComponentParams::CurrentSwitch(p, _) = &c.params {
            let control = p.control.as_str();
            let is_source = s
                .component_by_designator(control)
                .is_some_and(|src| src.kind().letter() == Some('V'))
                || is_sense_source(s, control);
            if !is_source && !defined_in_text(s, control) {
                warnings.push(CheckWarning::MissingSwitchControl {
                    switch: c
                        .designator
                        .as_ref()
                        .map_or_else(String::new, ToString::to_string),
                    control: control.to_owned(),
                });
            }
        }
    }
    for c in &s.components {
        let Some(designator) = &c.designator else {
            continue;
        };
        if matches!(
            c.params,
            ComponentParams::Cccs(_) | ComponentParams::Ccvs(_)
        ) && conn.terminal_net.get(&(c.id, 2)) == conn.terminal_net.get(&(c.id, 3))
        {
            warnings.push(CheckWarning::ShortedControl {
                designator: designator.to_string(),
            });
        }
        if let Some(expression) = c.params.expression() {
            let mut missing: Vec<&str> = Vec::new();
            for node in node_references(expression.as_str()) {
                if !node_exists(s, conn, &all_text, node)
                    && !missing.iter().any(|m| m.eq_ignore_ascii_case(node))
                {
                    missing.push(node);
                }
            }
            warnings.extend(missing.into_iter().map(|node| CheckWarning::MissingNode {
                designator: designator.to_string(),
                node: node.to_owned(),
            }));
        }
    }
    if !includes_files(&all_text) {
        let models = model_names(&all_text);
        for c in &s.components {
            if let (Some(designator), Some(model)) = (&c.designator, c.params.external_model())
                && !defines_model(&models, model.as_str())
            {
                warnings.push(CheckWarning::UndefinedModel {
                    designator: designator.to_string(),
                    model: model.to_string(),
                });
            }
        }
    }
    if !includes_files(&all_text) {
        let models = model_names(&all_text);
        for c in &s.components {
            if let (Some(designator), ComponentParams::XspiceGeneric(d)) =
                (&c.designator, &c.params)
                && !defines_model(&models, d.model())
            {
                warnings.push(CheckWarning::UndefinedModel {
                    designator: designator.to_string(),
                    model: d.model().to_owned(),
                });
            }
        }
    }
    warnings
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geometry::{GridPoint, Orientation};
    use crate::schematic::ModelName;
    use crate::schematic::TextOrigin;
    use crate::schematic::edit::add_label;
    use crate::schematic::edit::{add_text_block, place_component, set_param};
    use crate::schematic::{ComponentId, NodeName};
    use crate::units::Value;

    fn p(x: i32, y: i32) -> GridPoint {
        GridPoint::new(x, y)
    }

    fn run(s: &Schematic) -> Vec<CheckWarning> {
        check(s, &Connectivity::build(s, &Default::default()))
    }

    #[test]
    fn empty_circuit_warns_no_ground_and_no_analysis() {
        let w = run(&Schematic::default());
        assert_eq!(w, vec![CheckWarning::NoGround, CheckWarning::NoAnalysis]);
    }

    #[test]
    fn a_circuit_of_paintings_only_is_an_empty_circuit() {
        use crate::painting::{PaintPoint, Shape, Stroke};
        let mut s = Schematic::default();
        crate::schematic::edit::add_painting(
            &mut s,
            Shape::Line {
                a: PaintPoint::new(0, 0),
                b: PaintPoint::new(100, 0),
                stroke: Stroke::default(),
            },
        )
        .unwrap();
        assert_eq!(run(&s), run(&Schematic::default()));
    }

    #[test]
    fn unconnected_terminal_is_named() {
        let mut s = Schematic::default();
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
        add_text_block(&mut s, p(0, 9), ".op", TextOrigin::User);
        let w = run(&s);
        assert_eq!(
            w,
            vec![CheckWarning::UnconnectedTerminal {
                designator: "R1".into(),
                terminal: "p".into()
            }]
        );
    }

    #[test]
    fn complete_circuit_has_no_warnings() {
        let mut s = Schematic::default();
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
        place_component(
            &mut s,
            ComponentKind::Ground,
            p(-2, 0),
            Orientation::default(),
        );
        add_text_block(&mut s, p(0, 9), "* sim\n.TRAN 1u 1m", TextOrigin::User);
        assert!(run(&s).is_empty());
    }

    #[test]
    fn undefined_external_models_are_reported() {
        let mut s = Schematic::default();
        let d = place_component(
            &mut s,
            ComponentKind::Diode,
            p(0, 0),
            Orientation::default(),
        );
        let undefined = |s: &Schematic| {
            run(s)
                .iter()
                .any(|w| matches!(w, CheckWarning::UndefinedModel { .. }))
        };
        assert!(!undefined(&s), "built-in");
        s.component_mut(d)
            .unwrap()
            .params
            .set_external_model(Some(ModelName::new("Dx").unwrap()));
        assert!(undefined(&s));
        assert!(run(&s).iter().any(|w| w.to_string()
            == "D1 uses model 'Dx', which is not defined; add a .model line or an .include."));
        for text in [
            ".model dX D",
            ".model dx.1 D",
            ".include parts.lib",
            ".LIB a.lib tt",
        ] {
            let mut with = s.clone();
            add_text_block(&mut with, p(0, 9), text, TextOrigin::User);
            assert!(!undefined(&with), "{text}");
        }
        add_text_block(&mut s, p(0, 9), ".model dxx D", TextOrigin::User);
        assert!(undefined(&s));
    }

    #[test]
    fn every_voltage_source_kind_can_control_a_switch() {
        let missing = |source: ComponentKind| {
            let mut s = Schematic::default();
            place_component(&mut s, source, p(9, 0), Orientation::default());
            let w = place_component(
                &mut s,
                ComponentKind::CurrentSwitch,
                p(0, 0),
                Orientation::default(),
            );
            s.component_mut(w)
                .unwrap()
                .params
                .set("control", Value::new("V1"));
            run(&s)
                .iter()
                .any(|w| matches!(w, CheckWarning::MissingSwitchControl { .. }))
        };
        assert!(!missing(ComponentKind::PulseVoltageSource));
        assert!(!missing(ComponentKind::PwlVoltageSource));
        assert!(missing(ComponentKind::DcCurrentSource));
    }

    /// A component with each terminal on the node given, labeled or grounded.
    fn wired(s: &mut Schematic, kind: ComponentKind, x: i32, nodes: &[&str]) -> ComponentId {
        let id = place_component(s, kind, p(x, 0), Orientation::default());
        let points = s.component(id).unwrap().terminal_points();
        for (point, node) in points.into_iter().zip(nodes) {
            if *node == "0" {
                place_component(s, ComponentKind::Ground, point, Orientation::default());
            } else {
                add_label(s, point, NodeName::new(node).unwrap());
            }
        }
        id
    }

    #[test]
    fn shorted_control_pins_are_reported() {
        let mut s = Schematic::default();
        wired(&mut s, ComponentKind::Cccs, 0, &["a", "0", "c", "d"]);
        wired(&mut s, ComponentKind::Ccvs, 20, &["a", "0", "c", "C"]);
        wired(&mut s, ComponentKind::Vcvs, 40, &["a", "0", "c", "c"]);
        let shorted: Vec<String> = run(&s)
            .iter()
            .filter(|w| matches!(w, CheckWarning::ShortedControl { .. }))
            .map(ToString::to_string)
            .collect();
        assert_eq!(
            shorted,
            ["Control pins of H1 are on the same node; ngspice cannot simulate this."]
        );
    }

    #[test]
    fn missing_expression_nodes_are_reported() {
        let mut s = Schematic::default();
        let b = wired(
            &mut s,
            ComponentKind::BehavioralVoltageSource,
            0,
            &["out", "0"],
        );
        add_label(&mut s, p(50, 50), NodeName::new("lonely").unwrap());
        add_text_block(&mut s, p(0, 9), "R9 intext 0 1k", TextOrigin::User);
        s.component_mut(b).unwrap().params.set(
            "expr",
            Value::new(
                "V(OUT) + v(0) + v(gnd, intext) + v( lost , out) + v(lost) + v(lonely) \
                 + rv(nope) + i(v1) + v({x})",
            ),
        );
        let missing: Vec<String> = run(&s)
            .iter()
            .filter_map(|w| match w {
                CheckWarning::MissingNode { node, .. } => Some(node.clone()),
                _ => None,
            })
            .collect();
        assert_eq!(missing, ["lost", "lonely"]);
        assert!(
            run(&s)
                .iter()
                .any(|w| w.to_string() == "B1 reads node 'lost', which does not exist.")
        );
    }

    #[test]
    fn sense_sources_can_control_a_switch() {
        let mut s = Schematic::default();
        place_component(
            &mut s,
            ComponentKind::Cccs,
            p(20, 0),
            Orientation::default(),
        );
        let w = place_component(
            &mut s,
            ComponentKind::CurrentSwitch,
            p(0, 0),
            Orientation::default(),
        );
        s.component_mut(w)
            .unwrap()
            .params
            .set("control", Value::new("v_f1"));
        assert!(
            !run(&s)
                .iter()
                .any(|w| matches!(w, CheckWarning::MissingSwitchControl { .. }))
        );
    }

    #[test]
    fn analysis_detection() {
        assert!(has_analysis(".ac dec 10 1 1meg"));
        assert!(has_analysis(".control\nrun\n.endc"));
        assert!(has_analysis(".control\n  tran 1u 1m\n.endc"));
        assert!(!has_analysis(".param r=1k\n.include x.lib"));
        assert!(!has_analysis("tran 1u 1m"));
    }

    /// Regression: a script that only ran one of these analyses was reported as having none.
    #[test]
    fn every_analysis_command_of_a_control_section_counts() {
        let script = |command: &str| format!(".control\n  {command}\n.endc");
        assert!(has_analysis(&script("noise v(out) v1 dec 5 1 1meg")));
        assert!(has_analysis(&script("sens v(out)")));
        assert!(has_analysis(&script("disto dec 100 1 1g")));
        assert!(has_analysis(&script("tf v(out) v1")));
        assert!(has_analysis(&script("pz 1 0 3 0 cur pz")));
        assert!(!has_analysis(&script("let k = 1\n  print k")));
    }

    #[test]
    fn missing_switch_control() {
        let mut s = Schematic::default();
        let w = place_component(
            &mut s,
            ComponentKind::CurrentSwitch,
            p(0, 0),
            Orientation::default(),
        );
        set_param(&mut s, w, "control", Value::new("Vsense"));
        let warnings = run(&s);
        assert!(warnings.contains(&CheckWarning::MissingSwitchControl {
            switch: "W1".into(),
            control: "Vsense".into()
        }));
        add_text_block(&mut s, p(0, 9), "Vsense a b 0", TextOrigin::User);
        assert!(
            !run(&s)
                .iter()
                .any(|w| matches!(w, CheckWarning::MissingSwitchControl { .. }))
        );
    }
}
