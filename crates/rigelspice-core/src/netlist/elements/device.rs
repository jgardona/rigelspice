//! Parsing of diode and transistor lines (contracts/netlist-import.md of feature 002).
//!
//! A parsed device refers to its model by name. The importer later replaces that reference with
//! a built-in model when the `.model` line can be absorbed.

use std::collections::HashMap;

use crate::schematic::{ComponentKind, ComponentParams, ModelName};
use crate::units::Value;

use super::{Model, PlacementHint, is_value, key_values};

/// A parsed device line.
pub(super) struct Device {
    /// Node names in terminal order.
    pub nodes: Vec<String>,
    /// Parameters referring to the model by name.
    pub params: ComponentParams,
    /// The model name.
    pub model: String,
}

/// The kind a device line stands for. The element letter fixes a diode, whose variant comes from
/// the hint. A transistor takes its polarity from its model line, else from the hint.
fn device_kind(letter: char, model: Option<&Model>, hint: Option<&str>) -> Option<ComponentKind> {
    use ComponentKind::*;
    match letter {
        'D' => Some(match hint {
            Some("zener") => ZenerDiode,
            Some("schottky") => SchottkyDiode,
            Some("led") => Led,
            _ => Diode,
        }),
        'Q' => match model.map(|m| m.kind.as_str()) {
            Some("NPN") => Some(Npn),
            Some("PNP") => Some(Pnp),
            Some(_) => None,
            None => match hint {
                Some("npn") => Some(Npn),
                Some("pnp") => Some(Pnp),
                _ => None,
            },
        },
        'M' => match model.map(|m| m.kind.as_str()) {
            Some("NMOS") => Some(Nmos),
            Some("PMOS") => Some(Pmos),
            Some(_) => None,
            None => match hint {
                Some("nmos") => Some(Nmos),
                Some("pmos") => Some(Pmos),
                _ => None,
            },
        },
        'J' => match model.map(|m| m.kind.as_str()) {
            Some("NJF") => Some(Njfet),
            Some("PJF") => Some(Pjfet),
            Some(_) => None,
            None => match hint {
                Some("njfet") => Some(Njfet),
                Some("pjfet") => Some(Pjfet),
                _ => None,
            },
        },
        _ => None,
    }
}

/// Parses the tokens of a `D`, `Q` or `M` line. Returns `None` for forms that a component cannot
/// represent, such as an area factor or a substrate node.
pub(super) fn parse_device(
    letter: char,
    tokens: &[String],
    models: &HashMap<String, Model>,
    hint: Option<&PlacementHint>,
) -> Option<Device> {
    let node_count = match letter {
        'D' => 2,
        'Q' | 'J' => 3,
        _ => 4,
    };
    let mut nodes = tokens
        .get(1..=node_count)?
        .iter()
        .map(|t| is_value(t).then(|| t.clone()))
        .collect::<Option<Vec<_>>>()?;
    let model = tokens.get(node_count + 1).filter(|t| is_value(t))?;
    let rest = &tokens[node_count + 2..];
    let instance = if letter == 'M' {
        key_values(rest, &["w", "l"])?
    } else if rest.is_empty() {
        HashMap::new()
    } else {
        return None;
    };
    let kind = device_kind(
        letter,
        models.get(&model.to_ascii_lowercase()),
        hint.and_then(|h| h.kind.as_deref()),
    )?;
    let mut params = ComponentParams::defaults(kind);
    params.set_external_model(Some(ModelName::new(model).ok()?));
    if letter == 'M' {
        for key in ["w", "l"] {
            let value = instance.get(key).cloned().unwrap_or_default();
            params.set(key, Value::new(value));
        }
        let separate = hint
            .and_then(|h| h.bulk)
            .unwrap_or_else(|| !nodes[3].eq_ignore_ascii_case(&nodes[2]));
        params.set_bulk_exposed(separate);
        if !separate {
            nodes.truncate(3);
        }
    }
    Some(Device {
        nodes,
        params,
        model: model.clone(),
    })
}

/// Returns `params` with a built-in model holding the values of `model`, or `None` when the
/// model's type does not fit or it has a parameter the built-in model does not offer.
/// Parameters absent from the line are left empty, so ngspice's own defaults apply.
pub fn absorb_model(params: &ComponentParams, model: &Model) -> Option<ComponentParams> {
    let model_type = params.model_type()?;
    if model.kind != model_type {
        return None;
    }
    let mut out = params.clone();
    out.set_external_model(None);
    let keys: Vec<&str> = {
        let meta = out.meta();
        meta[meta.len() - out.model_field_count()..]
            .iter()
            .map(|m| m.key)
            .collect()
    };
    for key in &keys {
        out.set(key, Value::new(""));
    }
    for (key, value) in &model.params {
        let level_1 = matches!(model_type, "NMOS" | "PMOS")
            && key == "level"
            && Value::new(value.as_str()).numeric() == Some(1.0);
        if level_1 {
            continue;
        }
        if !keys.contains(&key.as_str()) {
            return None;
        }
        out.set(key, Value::new(value.as_str()));
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::super::tests::parse;
    use super::super::{ConvertOptions, parse_element, parse_model};
    use super::*;

    fn models(lines: &[&str]) -> HashMap<String, Model> {
        lines
            .iter()
            .filter_map(|l| parse_model(l))
            .map(|m| (m.name.to_ascii_lowercase(), m))
            .collect()
    }

    #[test]
    fn diodes_are_parsed_with_or_without_a_model_line() {
        let d = parse("D1 a 0 dmod").unwrap();
        assert_eq!(d.params.kind(), ComponentKind::Diode);
        assert_eq!(d.nodes, ["a", "0"]);
        assert_eq!(d.model.as_deref(), Some("dmod"));
        assert_eq!(d.params.external_model().unwrap().as_str(), "dmod");
        for text in ["D1 a 0 dmod 2", "D1 a 0 dmod ic=0", "D1 a 0"] {
            assert!(parse(text).is_none(), "{text}");
        }
    }

    #[test]
    fn transistors_need_a_polarity() {
        let m = models(&[".model qn NPN", ".model mp PMOS(vto=-1)", ".model dd D"]);
        let go = |text: &str| parse_element(text, &m, &ConvertOptions::default());
        let q = go("Q1 c b e QN").unwrap();
        assert_eq!(q.params.kind(), ComponentKind::Npn);
        assert!(go("Q1 c b e missing").is_none());
        assert!(go("Q1 c b e dd").is_none(), "wrong model type");
        assert!(go("Q1 c b e s qn").is_none(), "substrate node");
        let p = go("M1 d g s s mp W=20u").unwrap();
        assert_eq!(p.params.kind(), ComponentKind::Pmos);
        assert_eq!(p.nodes, ["d", "g", "s"]);
        assert_eq!(p.params.get("w").unwrap().as_str(), "20u");
        assert_eq!(p.params.get("l").unwrap().as_str(), "");
        let p = go("M1 d g s sub mp").unwrap();
        assert_eq!(p.nodes, ["d", "g", "s", "sub"]);
        assert_eq!(p.params.bulk_exposed(), Some(true));
        assert!(go("M1 d g s s mp m=2").is_none());
    }

    #[test]
    fn absorption() {
        let external = parse("D1 a 0 dm").unwrap().params;
        let model = parse_model(".model dm D(IS=2f N=1.5)").unwrap();
        let builtin = absorb_model(&external, &model).unwrap();
        assert_eq!(builtin.external_model(), None);
        assert_eq!(builtin.get("is").unwrap().as_str(), "2f");
        assert_eq!(builtin.get("rs").unwrap().as_str(), "", "absent");
        for line in [".model dm D(bv=5)", ".model dm NPN", ".model dm D(eg=1)"] {
            assert!(
                absorb_model(&external, &parse_model(line).unwrap()).is_none(),
                "{line}"
            );
        }
        let m = models(&[".model nm NMOS(level=1 vto=2)", ".model n8 NMOS(level=8)"]);
        let go = |text: &str| parse_element(text, &m, &ConvertOptions::default()).unwrap();
        let level_1 = absorb_model(&go("M1 d g s s nm").params, &m["nm"]).unwrap();
        assert_eq!(level_1.get("vto").unwrap().as_str(), "2");
        assert!(absorb_model(&go("M1 d g s s n8").params, &m["n8"]).is_none());
    }
}
