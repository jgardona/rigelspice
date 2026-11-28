//! Parsing of element lines and switch `.model` lines into component parameters
//! (contracts/netlist-import.md, "Element mapping").

use std::collections::HashMap;

use crate::schematic::component::{
    AcSourceParams, CapacitorParams, CurrentSwitchParams, DcSourceParams, InductorParams,
    ResistorParams, VoltageSwitchParams,
};
use crate::schematic::{ComponentParams, Designator, SwitchState};
use crate::units::Value;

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

/// A parsed `.model` line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Model {
    /// Model name, as written.
    pub name: String,
    /// Model type, upper case (`SW`, `CSW`, `D`, …).
    pub kind: String,
    /// Parameters with lower-case keys, values as written.
    pub params: Vec<(String, String)>,
}

/// Parses a `.model name type(params)` line. Returns `None` when it is not a well-formed model.
pub fn parse_model(text: &str) -> Option<Model> {
    let tokens = tokenize(text);
    if !tokens.first()?.eq_ignore_ascii_case(".model") {
        return None;
    }
    let name = tokens.get(1)?.clone();
    let kind = tokens.get(2)?.to_ascii_uppercase();
    let rest: Vec<&String> = tokens[3..]
        .iter()
        .filter(|t| *t != "(" && *t != ")")
        .collect();
    let mut params = Vec::new();
    let mut i = 0;
    while i < rest.len() {
        if rest.get(i + 1).is_some_and(|t| *t == "=") {
            params.push((rest[i].to_ascii_lowercase(), rest.get(i + 2)?.to_string()));
            i += 3;
        } else {
            return None;
        }
    }
    Some(Model { name, kind, params })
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
    /// Model name for switches (consumed by the importer).
    pub model: Option<String>,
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
    !is_keyword(token) && token != "(" && token != ")" && token != "="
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
/// name).
pub fn parse_element(text: &str, models: &HashMap<String, Model>) -> Option<ParsedElement> {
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
            let value = tokens.get(3)?;
            if !is_value(value) || tokens.get(4).map(String::as_str) == Some("=") {
                return None;
            }
            let value = Value::new(value.as_str());
            let params = match letter {
                'R' => {
                    let kv = key_values(&tokens[4..], &["tc1", "tc2"])?;
                    ComponentParams::Resistor(ResistorParams {
                        r: value,
                        tc1: Value::new(kv.get("tc1").cloned().unwrap_or_default()),
                        tc2: Value::new(kv.get("tc2").cloned().unwrap_or_default()),
                    })
                }
                'C' => {
                    let kv = key_values(&tokens[4..], &["ic"])?;
                    ComponentParams::Capacitor(CapacitorParams {
                        c: value,
                        ic: Value::new(kv.get("ic").cloned().unwrap_or_default()),
                    })
                }
                _ => {
                    let kv = key_values(&tokens[4..], &["ic"])?;
                    ComponentParams::Inductor(InductorParams {
                        l: value,
                        ic: Value::new(kv.get("ic").cloned().unwrap_or_default()),
                    })
                }
            };
            Some(ParsedElement {
                designator,
                nodes,
                params,
                model: None,
            })
        }
        'V' => {
            let nodes = vec![node(1)?, node(2)?];
            let params = parse_source(&tokens[3..])?;
            Some(ParsedElement {
                designator,
                nodes,
                params,
                model: None,
            })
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
            Some(ParsedElement {
                designator,
                nodes,
                params: ComponentParams::VoltageSwitch(
                    VoltageSwitchParams {
                        ron: get("ron", "1"),
                        roff: get("roff", "1e12"),
                        vt: get("vt", "0"),
                        vh: get("vh", "0"),
                    },
                    state,
                ),
                model: Some(model_name),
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
            Some(ParsedElement {
                designator,
                nodes,
                params: ComponentParams::CurrentSwitch(
                    CurrentSwitchParams {
                        control: Value::new(control),
                        ron: get("ron", "1"),
                        roff: get("roff", "1e12"),
                        it: get("it", "0"),
                        ih: get("ih", "0"),
                    },
                    state,
                ),
                model: Some(model_name),
            })
        }
        _ => None,
    }
}

fn model_params(model: &Model, allowed: &[&str]) -> Option<HashMap<String, String>> {
    let mut out = HashMap::new();
    for (k, v) in &model.params {
        if !allowed.contains(&k.as_str()) {
            return None;
        }
        out.insert(k.clone(), v.clone());
    }
    Some(out)
}

fn parse_state(rest: &[String]) -> Option<SwitchState> {
    match rest {
        [] => Some(SwitchState::Off),
        [s] if s.eq_ignore_ascii_case("on") => Some(SwitchState::On),
        [s] if s.eq_ignore_ascii_case("off") => Some(SwitchState::Off),
        _ => None,
    }
}

/// Parses the source specification of a `V` line (everything after the nodes).
fn parse_source(rest: &[String]) -> Option<ComponentParams> {
    let mut dc: Option<String> = None;
    let mut ac: Option<(String, Option<String>)> = None;
    let mut sin: Option<Vec<String>> = None;
    let mut i = 0;
    while i < rest.len() {
        let t = rest[i].to_ascii_lowercase();
        match t.as_str() {
            "dc" => {
                let v = rest.get(i + 1).filter(|v| is_value(v))?;
                dc = Some(v.clone());
                i += 2;
            }
            "ac" => {
                let mag = rest.get(i + 1).filter(|v| is_value(v)).cloned();
                let Some(mag) = mag else {
                    ac = Some(("1".to_owned(), None));
                    i += 1;
                    continue;
                };
                let phase = rest.get(i + 2).filter(|v| is_value(v)).cloned();
                i += if phase.is_some() { 3 } else { 2 };
                ac = Some((mag, phase));
            }
            "sin" => {
                if rest.get(i + 1).map(String::as_str) != Some("(") {
                    return None;
                }
                let mut values = Vec::new();
                let mut j = i + 2;
                loop {
                    let v = rest.get(j)?;
                    if v == ")" {
                        break;
                    }
                    if !is_value(v) {
                        return None;
                    }
                    values.push(v.clone());
                    j += 1;
                }
                if values.len() < 3 || values.len() > 6 {
                    return None;
                }
                sin = Some(values);
                i = j + 1;
            }
            _ if i == 0 && is_value(&rest[i]) => {
                dc = Some(rest[i].clone());
                i += 1;
            }
            _ => return None,
        }
    }
    let dc_value = dc.unwrap_or_else(|| "0".to_owned());
    if ac.is_none() && sin.is_none() {
        return Some(ComponentParams::DcVoltageSource(DcSourceParams {
            dc: Value::new(dc_value),
        }));
    }
    let (ac_mag, ac_phase) = match ac {
        Some((m, p)) => (m, p.unwrap_or_else(|| "0".to_owned())),
        // No AC specification means a magnitude of zero in ngspice.
        None => ("0".to_owned(), "0".to_owned()),
    };
    let sin = sin.unwrap_or_else(|| {
        // No transient function: the transient value is the DC value.
        vec![dc_value.clone(), "0".to_owned(), "1k".to_owned()]
    });
    let at = |k: usize, d: &str| sin.get(k).cloned().unwrap_or_else(|| d.to_owned());
    Some(ComponentParams::AcVoltageSource(AcSourceParams {
        dc: Value::new(dc_value.clone()),
        ac_mag: Value::new(ac_mag),
        ac_phase: Value::new(ac_phase),
        sin_offset: Value::new(at(0, "0")),
        sin_ampl: Value::new(at(1, "0")),
        sin_freq: Value::new(at(2, "1k")),
        sin_delay: Value::new(at(3, "0")),
        sin_damping: Value::new(at(4, "0")),
        sin_phase: Value::new(at(5, "0")),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::schematic::ComponentKind;

    fn no_models() -> HashMap<String, Model> {
        HashMap::new()
    }

    fn parse(text: &str) -> Option<ParsedElement> {
        parse_element(text, &no_models())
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
    fn dc_sources() {
        for text in ["V1 a 0 5", "V1 a 0 DC 5", "V1 a 0 dc 5"] {
            let v = parse(text).unwrap();
            assert_eq!(v.params.kind(), ComponentKind::DcVoltageSource, "{text}");
            assert_eq!(v.params.get("dc").unwrap().as_str(), "5");
        }
        assert_eq!(
            parse("V1 a 0").unwrap().params.get("dc").unwrap().as_str(),
            "0"
        );
    }

    #[test]
    fn ac_sources_with_defaults() {
        let v = parse("V1 a 0 AC 1").unwrap();
        assert_eq!(v.params.kind(), ComponentKind::AcVoltageSource);
        assert_eq!(v.params.get("ac_mag").unwrap().as_str(), "1");
        assert_eq!(v.params.get("ac_phase").unwrap().as_str(), "0");
        assert_eq!(v.params.get("sin_ampl").unwrap().as_str(), "0");
        let v = parse("V2 a 0 DC 1 SIN(0 2 50)").unwrap();
        assert_eq!(v.params.get("ac_mag").unwrap().as_str(), "0");
        assert_eq!(v.params.get("sin_ampl").unwrap().as_str(), "2");
        assert_eq!(v.params.get("sin_freq").unwrap().as_str(), "50");
        assert_eq!(v.params.get("sin_phase").unwrap().as_str(), "0");
        let full = parse("V3 a 0 DC 0 AC 1 90 SIN(0 1 1k 1m 10 45)").unwrap();
        assert_eq!(full.params.get("ac_phase").unwrap().as_str(), "90");
        assert_eq!(full.params.get("sin_phase").unwrap().as_str(), "45");
    }

    #[test]
    fn unsupported_sources() {
        for text in [
            "V1 a 0 PULSE(0 1 0 1u 1u 1m 2m)",
            "V1 a 0 PWL(0 0 1 1)",
            "V1 a 0 EXP(0 1 0 1 1 1)",
            "V1 a 0 SFFM(0 1 1k 2 10)",
            "V1 a 0 AM(1 0 1k 10 0)",
            "V1 a 0 SIN(0 1)",
        ] {
            assert!(parse(text).is_none(), "{text}");
        }
        assert!(parse("D1 a 0 dmod").is_none());
        assert!(parse("X1 a b sub").is_none());
    }

    #[test]
    fn switches_need_their_models() {
        let mut models = HashMap::new();
        let sw = parse_model(".model smod SW(VT=1 VH=0.1 RON=2 ROFF=1meg)").unwrap();
        let csw = parse_model(".model wmod csw it=1m ih=0.2m").unwrap();
        assert_eq!(sw.kind, "SW");
        models.insert("smod".to_owned(), sw);
        models.insert("wmod".to_owned(), csw);
        let s = parse_element("S1 a 0 c 0 SMOD on", &models).unwrap();
        assert_eq!(s.params.kind(), ComponentKind::VoltageSwitch);
        assert_eq!(s.params.get("vt").unwrap().as_str(), "1");
        assert_eq!(s.params.switch_state(), Some(SwitchState::On));
        assert_eq!(s.model.as_deref(), Some("SMOD"));
        let w = parse_element("W1 a 0 Vsense wmod", &models).unwrap();
        assert_eq!(w.params.get("control").unwrap().as_str(), "Vsense");
        assert_eq!(w.params.get("it").unwrap().as_str(), "1m");
        assert_eq!(w.params.get("roff").unwrap().as_str(), "1e12");
        assert!(parse_element("S2 a 0 c 0 missing", &models).is_none());
        assert!(parse_element("S3 a 0 c 0 wmod", &models).is_none());
    }
}
