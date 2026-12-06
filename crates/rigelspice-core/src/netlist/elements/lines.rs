//! Parsing of the lines of the ideal transformer and of the transmission lines (feature 024).
//! The shapes are the ones [`crate::netlist::magnetic::lines`] writes.

use crate::schematic::{ComponentKind, ComponentParams};
use crate::units::Value;

use super::{PlacementHint, is_value};
use crate::netlist::magnetic::{LIGHT_SPEED, XFMR_NAME};

/// The value after `key =` in `tokens`.
fn after<'a>(tokens: &'a [String], key: &str) -> Option<&'a String> {
    let at = tokens.iter().position(|t| t.eq_ignore_ascii_case(key))?;
    (tokens.get(at + 1).map(String::as_str) == Some("=")).then_some(())?;
    tokens.get(at + 2).filter(|v| is_value(v))
}

/// The value of a `key=` written by the netlist writer: braces around a bare name are removed.
fn unbraced(text: &str) -> Value {
    match text.strip_prefix('{').and_then(|t| t.strip_suffix('}')) {
        Some(inner) if Value::new(inner).is_name() => Value::new(inner),
        _ => Value::new(text),
    }
}

/// `X<name> p1 p2 s1 s2 rigel_xfmr RATIO=r`.
pub(super) fn parse_transformer(tokens: &[String]) -> Option<(Vec<String>, ComponentParams)> {
    if tokens.len() != 9
        || !tokens[5].eq_ignore_ascii_case(XFMR_NAME)
        || !tokens[6].eq_ignore_ascii_case("ratio")
    {
        return None;
    }
    let nodes = tokens[1..5]
        .iter()
        .map(|t| is_value(t).then(|| t.clone()))
        .collect::<Option<Vec<_>>>()?;
    let mut params = ComponentParams::defaults(ComponentKind::Transformer);
    params.set("ratio", unbraced(after(tokens, "ratio")?));
    Some((nodes, params))
}

/// `T<name> in 0 out 0 Z0=z TD={(length)/299792458}`, or the four-terminal form.
pub(super) fn parse_line(
    tokens: &[String],
    hint: Option<&PlacementHint>,
) -> Option<(Vec<String>, ComponentParams)> {
    if tokens.len() != 11 {
        return None;
    }
    let nodes = tokens[1..5]
        .iter()
        .map(|t| is_value(t).then(|| t.clone()))
        .collect::<Option<Vec<_>>>()?;
    let z = after(tokens, "z0")?;
    let td = after(tokens, "td")?;
    let suffix = format!(")/{LIGHT_SPEED}}}");
    let length = td.strip_prefix("{(")?.strip_suffix(suffix.as_str())?;
    let kind = match hint.and_then(|h| h.kind.as_deref()) {
        Some("tline") => ComponentKind::TransmissionLine,
        Some("tline4") => ComponentKind::TransmissionLine4,
        _ if nodes[1] == "0" && nodes[3] == "0" => ComponentKind::TransmissionLine,
        _ => ComponentKind::TransmissionLine4,
    };
    let mut params = ComponentParams::defaults(kind);
    params.set("z", unbraced(z));
    params.set("length", Value::new(length));
    if let Some(hint) = hint {
        for (key, value) in [("alpha", &hint.alpha), ("temp", &hint.temp)] {
            if let Some(value) = value {
                params.set(key, Value::new(value.as_str()));
            }
        }
    }
    let nodes = if kind == ComponentKind::TransmissionLine {
        vec![nodes[0].clone(), nodes[2].clone()]
    } else {
        nodes
    };
    Some((nodes, params))
}
