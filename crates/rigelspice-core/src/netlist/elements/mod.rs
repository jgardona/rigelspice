//! Parsing of element lines and switch `.model` lines into component parameters
//! (contracts/netlist-import.md, "Element mapping").

use std::collections::{HashMap, HashSet};

use crate::schematic::component::{
    CapacitorParams, CurrentSwitchParams, InductorParams, OpAmpModel, OpAmpParams, ResistorParams,
    VoltageSwitchParams,
};
use crate::schematic::{ComponentParams, Designator, SwitchState};
use crate::units::Value;

mod controlled;
mod device;
mod lines;
mod model;
mod part;
mod source;

pub(crate) use controlled::parse_opamp_subcircuit;
pub use device::absorb_model;
pub use model::{Model, parse_model};
pub use part::{part_element_line, part_element_name};

use controlled::{parse_behavioral, parse_current_controlled, parse_voltage_controlled};
use device::parse_device;
use model::model_params;
use source::parse_source;

/// Splits a netlist line into tokens. Whitespace and commas separate tokens; `(`, `)` and `=`
/// are tokens of their own; a `{…}` expression is one token even when it contains spaces.
pub fn tokenize(text: &str) -> Vec<String> {
    let mut tokens = Vec::new();
    let mut current = String::new();
    let mut depth = 0usize;
    let flush = |current: &mut String, tokens: &mut Vec<String>| {
        if !current.is_empty() {
            tokens.push(std::mem::take(current));
        }
    };
    for ch in text.chars() {
        if depth > 0 {
            current.push(ch);
            match ch {
                '{' => depth += 1,
                '}' => depth -= 1,
                _ => {}
            }
            continue;
        }
        match ch {
            '{' => {
                depth = 1;
                current.push(ch);
            }
            c if c.is_whitespace() || c == ',' => flush(&mut current, &mut tokens),
            '(' | ')' | '=' => {
                flush(&mut current, &mut tokens);
                tokens.push(ch.to_string());
            }
            _ => current.push(ch),
        }
    }
    flush(&mut current, &mut tokens);
    tokens
}

/// How element lines are interpreted.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ConvertOptions {
    /// `true` for a hand-written netlist, `false` for the netlist part of a RigelSpice file.
    pub foreign: bool,
    /// Lower-case `.param` names defined by a foreign netlist.
    pub params: HashSet<String>,
    /// What the drawing records about elements, keyed by lower-case designator.
    pub hints: HashMap<String, PlacementHint>,
    /// Subcircuits that hold an op-amp, keyed by lower-case name.
    pub op_amps: HashMap<String, OpAmpParams>,
}

/// Facts about an element that its netlist line does not carry, taken from the placement
/// annotation of a RigelSpice file.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PlacementHint {
    /// The `k` annotation key: which component kind to build.
    pub kind: Option<String>,
    /// The `bulk` annotation key: whether a MOSFET shows its bulk terminal.
    pub bulk: Option<bool>,
    /// The `alpha` annotation key: the loss of a transmission line, kept but not simulated.
    pub alpha: Option<String>,
    /// The `temp` annotation key: the temperature of a transmission line, kept but not simulated.
    pub temp: Option<String>,
}

impl ConvertOptions {
    /// Whether the value of a keyword form (`r=`, `c=`, `l=`) can be held by a component. A
    /// foreign netlist must define a parameter name, and must not use an expression that reads
    /// the circuit; both would be written differently by RigelSpice.
    fn accepts_keyword_value(&self, value: &str) -> bool {
        if !self.foreign {
            return true;
        }
        let v = Value::new(value);
        if v.is_name() {
            return self.params.contains(&value.to_ascii_lowercase());
        }
        !reads_circuit(value)
    }
}

/// Whether an expression calls `v(…)` or `i(…)`.
fn reads_circuit(expression: &str) -> bool {
    let compact: Vec<char> = expression
        .to_ascii_lowercase()
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect();
    compact.windows(2).enumerate().any(|(i, w)| {
        matches!(w[0], 'v' | 'i')
            && w[1] == '('
            && (i == 0 || !(compact[i - 1].is_ascii_alphanumeric() || compact[i - 1] == '_'))
    })
}

/// An element line mapped to a supported component.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParsedElement {
    /// Designator from the line.
    pub designator: Designator,
    /// Node names in terminal order, as written.
    pub nodes: Vec<String>,
    /// Mapped parameters.
    pub params: ComponentParams,
    /// Name of the `.model` line a switch or semiconductor refers to.
    pub model: Option<String>,
    /// Name of the voltage source that controls a current-controlled source. Its nodes become
    /// the control terminals.
    pub control: Option<String>,
}

impl ParsedElement {
    fn new(designator: Designator, nodes: Vec<String>, params: ComponentParams) -> Self {
        Self {
            designator,
            nodes,
            params,
            model: None,
            control: None,
        }
    }
}

fn is_keyword(token: &str) -> bool {
    matches!(
        token.to_ascii_lowercase().as_str(),
        "dc" | "ac"
            | "sin"
            | "pulse"
            | "pwl"
            | "exp"
            | "sffm"
            | "am"
            | "trnoise"
            | "trrandom"
            | "distof1"
            | "distof2"
            | "on"
            | "off"
    )
}

fn is_value(token: &str) -> bool {
    !is_keyword(token) && !is_punctuation(token)
}

/// In a position that can only hold a value, any word is one, even a keyword.
fn is_punctuation(token: &str) -> bool {
    matches!(token, "(" | ")" | "=")
}

/// Parses `key = value` pairs from `tokens`, accepting only keys in `allowed`.
fn key_values(tokens: &[String], allowed: &[&str]) -> Option<HashMap<String, String>> {
    let mut out = HashMap::new();
    let mut i = 0;
    while i < tokens.len() {
        let key = tokens[i].to_ascii_lowercase();
        if tokens.get(i + 1).map(String::as_str) != Some("=") || !allowed.contains(&key.as_str()) {
            return None;
        }
        let value = tokens.get(i + 2)?;
        if !is_value(value) {
            return None;
        }
        out.insert(key, value.clone());
        i += 3;
    }
    Some(out)
}

/// Parses an element line. Returns `None` for unsupported elements or forms; such lines are
/// kept verbatim by the importer. Switch lines need their model in `models` (keyed by lower-case
/// name); a transistor needs its model there or a kind in the hints of `options`. A parsed
/// semiconductor refers to its model by name.
pub fn parse_element(
    text: &str,
    models: &HashMap<String, Model>,
    options: &ConvertOptions,
) -> Option<ParsedElement> {
    let tokens = tokenize(text);
    let name = tokens.first()?;
    let letter = name.chars().next()?.to_ascii_uppercase();
    let designator = Designator::new(name, letter).ok()?;
    let node = |i: usize| -> Option<String> {
        let t = tokens.get(i)?;
        is_value(t).then(|| t.clone())
    };
    match letter {
        'R' | 'C' | 'L' => {
            let nodes = vec![node(1)?, node(2)?];
            let follows = |i: usize| tokens.get(i).map(String::as_str) == Some("=");
            let keyword = tokens
                .get(3)
                .is_some_and(|t| t.eq_ignore_ascii_case(&letter.to_string()))
                && follows(4);
            let (value, rest) = if keyword {
                let value = tokens.get(5).filter(|v| !is_punctuation(v))?;
                if !options.accepts_keyword_value(value) {
                    return None;
                }
                (value, &tokens[6..])
            } else {
                let value = tokens.get(3).filter(|v| is_value(v))?;
                if follows(4) {
                    return None;
                }
                (value, &tokens[4..])
            };
            let value = Value::new(value.as_str());
            let params = match letter {
                'R' => {
                    let kv = key_values(rest, &["tc1", "tc2"])?;
                    ComponentParams::Resistor(ResistorParams {
                        r: value,
                        tc1: Value::new(kv.get("tc1").cloned().unwrap_or_default()),
                        tc2: Value::new(kv.get("tc2").cloned().unwrap_or_default()),
                    })
                }
                'C' => {
                    let kv = key_values(rest, &["ic"])?;
                    let params = CapacitorParams {
                        c: value,
                        ic: Value::new(kv.get("ic").cloned().unwrap_or_default()),
                    };
                    // Only the file's own hint makes a capacitor polarized.
                    let polarized = options
                        .hints
                        .get(&name.to_ascii_lowercase())
                        .is_some_and(|h| h.kind.as_deref() == Some("polcap"));
                    if polarized {
                        ComponentParams::PolarizedCapacitor(params)
                    } else {
                        ComponentParams::Capacitor(params)
                    }
                }
                _ => {
                    let kv = key_values(rest, &["ic"])?;
                    ComponentParams::Inductor(InductorParams {
                        l: value,
                        ic: Value::new(kv.get("ic").cloned().unwrap_or_default()),
                    })
                }
            };
            Some(ParsedElement::new(designator, nodes, params))
        }
        'V' | 'I' => {
            let nodes = vec![node(1)?, node(2)?];
            let params = parse_source(letter, &tokens[3..])?;
            Some(ParsedElement::new(designator, nodes, params))
        }
        'S' => {
            let nodes = vec![node(1)?, node(2)?, node(3)?, node(4)?];
            let model_name = node(5)?;
            let state = parse_state(&tokens[6..])?;
            let model = models.get(&model_name.to_ascii_lowercase())?;
            if model.kind != "SW" {
                return None;
            }
            let kv = model_params(model, &["vt", "vh", "ron", "roff"])?;
            let get = |k: &str, d: &str| Value::new(kv.get(k).map_or(d, String::as_str));
            let params = ComponentParams::VoltageSwitch(
                VoltageSwitchParams {
                    ron: get("ron", "1"),
                    roff: get("roff", "1e12"),
                    vt: get("vt", "0"),
                    vh: get("vh", "0"),
                },
                state,
            );
            Some(ParsedElement {
                model: Some(model_name),
                ..ParsedElement::new(designator, nodes, params)
            })
        }
        'W' => {
            let nodes = vec![node(1)?, node(2)?];
            let control = node(3)?;
            Designator::new(&control, 'V').ok()?;
            let model_name = node(4)?;
            let state = parse_state(&tokens[5..])?;
            let model = models.get(&model_name.to_ascii_lowercase())?;
            if model.kind != "CSW" {
                return None;
            }
            let kv = model_params(model, &["it", "ih", "ron", "roff"])?;
            let get = |k: &str, d: &str| Value::new(kv.get(k).map_or(d, String::as_str));
            let params = ComponentParams::CurrentSwitch(
                CurrentSwitchParams {
                    control: Value::new(control),
                    ron: get("ron", "1"),
                    roff: get("roff", "1e12"),
                    it: get("it", "0"),
                    ih: get("ih", "0"),
                },
                state,
            );
            Some(ParsedElement {
                model: Some(model_name),
                ..ParsedElement::new(designator, nodes, params)
            })
        }
        'D' | 'Q' | 'M' | 'J' => {
            let hint = options.hints.get(&name.to_ascii_lowercase());
            let device = parse_device(letter, &tokens, models, hint)?;
            Some(ParsedElement {
                model: Some(device.model),
                ..ParsedElement::new(designator, device.nodes, device.params)
            })
        }
        'E' | 'G' => {
            let (nodes, params) = parse_voltage_controlled(letter, &tokens)?;
            Some(ParsedElement::new(designator, nodes, params))
        }
        'F' | 'H' => {
            let (nodes, params, control) = parse_current_controlled(letter, &tokens)?;
            Some(ParsedElement {
                control: Some(control),
                ..ParsedElement::new(designator, nodes, params)
            })
        }
        'B' => {
            let (nodes, params) = parse_behavioral(text, &tokens)?;
            Some(ParsedElement::new(designator, nodes, params))
        }
        'T' => {
            let hint = options.hints.get(&name.to_ascii_lowercase());
            let (nodes, params) = lines::parse_line(&tokens, hint)?;
            Some(ParsedElement::new(designator, nodes, params))
        }
        'X' if tokens
            .get(5)
            .is_some_and(|t| t.eq_ignore_ascii_case(super::magnetic::XFMR_NAME)) =>
        {
            let (nodes, params) = lines::parse_transformer(&tokens)?;
            Some(ParsedElement::new(designator, nodes, params))
        }
        'X' => {
            // Only an op-amp that RigelSpice drew: other subcircuit calls stay text.
            let hint = options.hints.get(&name.to_ascii_lowercase())?;
            if hint.kind.as_deref() != Some("opamp") || tokens.len() != 5 {
                return None;
            }
            let nodes = vec![node(1)?, node(2)?, node(3)?];
            let params = options.op_amps.get(&tokens[4].to_ascii_lowercase())?;
            Some(ParsedElement {
                model: Some(tokens[4].clone()),
                ..ParsedElement::new(
                    designator,
                    nodes,
                    ComponentParams::OpAmp(OpAmpModel::Ideal(params.clone())),
                )
            })
        }
        _ => None,
    }
}

fn parse_state(rest: &[String]) -> Option<SwitchState> {
    match rest {
        [] => Some(SwitchState::Off),
        [s] if s.eq_ignore_ascii_case("on") => Some(SwitchState::On),
        [s] if s.eq_ignore_ascii_case("off") => Some(SwitchState::Off),
        _ => None,
    }
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    use crate::schematic::ComponentKind;

    fn no_models() -> HashMap<String, Model> {
        HashMap::new()
    }

    pub(in super::super) fn parse(text: &str) -> Option<ParsedElement> {
        parse_element(text, &no_models(), &ConvertOptions::default())
    }

    #[test]
    fn tokenizer() {
        assert_eq!(
            tokenize("V1 a 0 SIN(0, 1 1k) R={2 * x}"),
            [
                "V1", "a", "0", "SIN", "(", "0", "1", "1k", ")", "R", "=", "{2 * x}"
            ]
        );
    }

    #[test]
    fn passive_elements() {
        let r = parse("R1 a b 10k tc1=1e-3").unwrap();
        assert_eq!(r.nodes, ["a", "b"]);
        assert_eq!(r.params.get("r").unwrap().as_str(), "10k");
        assert_eq!(r.params.get("tc1").unwrap().as_str(), "1e-3");
        let c = parse("c2 x 0 4.7u IC = 0.5").unwrap();
        assert_eq!(c.params.kind(), ComponentKind::Capacitor);
        assert_eq!(c.params.get("ic").unwrap().as_str(), "0.5");
        assert_eq!(
            parse("L1 a b 1m").unwrap().params.kind(),
            ComponentKind::Inductor
        );
        assert!(parse("R1 a b 1k m=2").is_none());
        assert!(parse("R1 a b").is_none());
    }

    #[test]
    fn unsupported_sources() {
        for text in [
            "V1 a 0 EXP(0 1 0 1 1 1)",
            "V1 a 0 SFFM(0 1 1k 2 10)",
            "V1 a 0 AM(1 0 1k 10 0)",
            "V1 a 0 SIN(0 1)",
            // Feature 002 made PULSE and PWL supported, except in these forms.
            "V1 a 0 PULSE(0 1 0 1u 1u 1m 2m 3)",
            "V1 a 0 PULSE(0)",
            "V1 a 0 PWL(0 0)",
            "V1 a 0 PWL(0 0 1 1 2)",
            "V1 a 0 PWL(0 0 1 1) r=0",
            "V1 a 0 PWL(0 0 1 1) td=1m",
            "V1 a 0 SIN(0 1 1k) PULSE(0 1)",
            "I1 a 0 PULSE 0 1",
        ] {
            assert!(parse(text).is_none(), "{text}");
        }
        assert!(parse("X1 a b sub").is_none(), "a foreign subcircuit call");
    }

    #[test]
    fn pulse_and_piecewise_linear_sources() {
        let p = parse("I2 a 0 DC 1 AC 2 PULSE(0, 1m, 1u)").unwrap();
        assert_eq!(p.params.kind(), ComponentKind::PulseCurrentSource);
        assert_eq!(p.params.get("td").unwrap().as_str(), "1u");
        assert_eq!(p.params.get("tr").unwrap().as_str(), "");
        assert_eq!(p.params.get("dc").unwrap().as_str(), "1");
        assert_eq!(p.params.get("ac_mag").unwrap().as_str(), "2");
        assert_eq!(p.params.get("ac_phase").unwrap().as_str(), "");
        let w = parse("V3 a 0 pwl( start 0 1m {v} )").unwrap();
        assert_eq!(w.params.kind(), ComponentKind::PwlVoltageSource);
        let points = w.params.points().unwrap();
        assert_eq!(points[0].time.as_str(), "start");
        assert_eq!(points[1].value.as_str(), "{v}");
        assert_eq!(
            parse("I1 a 0 5").unwrap().params.kind(),
            ComponentKind::DcCurrentSource
        );
        assert_eq!(
            parse("I1 a 0 AC 1").unwrap().params.kind(),
            ComponentKind::AcCurrentSource
        );
    }

    fn parse_with(text: &str, options: &ConvertOptions) -> Option<ParsedElement> {
        parse_element(text, &no_models(), options)
    }

    fn foreign(names: &[&str]) -> ConvertOptions {
        ConvertOptions {
            foreign: true,
            params: names.iter().map(|n| (*n).to_owned()).collect(),
            ..ConvertOptions::default()
        }
    }

    #[test]
    fn keyword_value_forms() {
        let r = parse("R1 a b r=2k tc1=1e-3").unwrap();
        assert_eq!(r.params.get("r").unwrap().as_str(), "2k");
        assert_eq!(r.params.get("tc1").unwrap().as_str(), "1e-3");
        let c = parse("C1 a b c=1u ic=0").unwrap();
        assert_eq!(c.params.get("c").unwrap().as_str(), "1u");
        assert_eq!(c.params.get("ic").unwrap().as_str(), "0");
        let l = parse("L1 a b L = 1m").unwrap();
        assert_eq!(l.params.get("l").unwrap().as_str(), "1m");
        // The keyword must match the element.
        assert!(parse("R1 a b c=1u").is_none());
    }

    #[test]
    fn foreign_keyword_names_must_be_defined() {
        let text = "R1 a b r=rval";
        assert!(parse_with(text, &foreign(&[])).is_none());
        assert!(parse_with(text, &foreign(&["rval"])).is_some());
        // A RigelSpice file wrote the line itself.
        assert!(parse_with(text, &ConvertOptions::default()).is_some());
        assert!(parse_with("R1 a b r={2*rval}", &foreign(&[])).is_some());
        for behavioral in ["R1 a b r={v(a)*2}", "R1 a b r={ I(V1) }"] {
            assert!(
                parse_with(behavioral, &foreign(&[])).is_none(),
                "{behavioral}"
            );
        }
    }

    #[test]
    fn switches_need_their_models() {
        let mut models = HashMap::new();
        let sw = parse_model(".model smod SW(VT=1 VH=0.1 RON=2 ROFF=1meg)").unwrap();
        let csw = parse_model(".model wmod csw it=1m ih=0.2m").unwrap();
        assert_eq!(sw.kind, "SW");
        models.insert("smod".to_owned(), sw);
        models.insert("wmod".to_owned(), csw);
        let s = parse_element("S1 a 0 c 0 SMOD on", &models, &ConvertOptions::default()).unwrap();
        assert_eq!(s.params.kind(), ComponentKind::VoltageSwitch);
        assert_eq!(s.params.get("vt").unwrap().as_str(), "1");
        assert_eq!(s.params.switch_state(), Some(SwitchState::On));
        assert_eq!(s.model.as_deref(), Some("SMOD"));
        let w = parse_element("W1 a 0 Vsense wmod", &models, &ConvertOptions::default()).unwrap();
        assert_eq!(w.params.get("control").unwrap().as_str(), "Vsense");
        assert_eq!(w.params.get("it").unwrap().as_str(), "1m");
        assert_eq!(w.params.get("roff").unwrap().as_str(), "1e12");
        assert!(parse_element("S2 a 0 c 0 missing", &models, &ConvertOptions::default()).is_none());
        assert!(parse_element("S3 a 0 c 0 wmod", &models, &ConvertOptions::default()).is_none());
    }
}
