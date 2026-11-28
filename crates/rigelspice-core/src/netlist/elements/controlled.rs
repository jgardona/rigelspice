//! Parsing of controlled sources, behavioral sources and the op-amp subcircuit
//! (contracts/netlist-import.md and file-format.md of feature 002).

use crate::schematic::component::{
    BehavioralParams, CurrentGain, OpAmpParams, SensedParams, Transresistance, VccsParams,
    VcvsParams,
};
use crate::schematic::validate::{expression_error, is_valid_value_text};
use crate::schematic::{ComponentParams, Designator};
use crate::units::Value;

use super::{is_value, tokenize};

/// A gain token: a number, a brace expression or a parameter name.
fn gain(token: &str) -> Option<Value> {
    (is_value(token) && is_valid_value_text(token)).then(|| Value::new(token))
}

/// Parses the tokens of a linear `E` or `G` line: four nodes and a gain.
pub(super) fn parse_voltage_controlled(
    letter: char,
    tokens: &[String],
) -> Option<(Vec<String>, ComponentParams)> {
    let [_, p, n, cp, cn, value] = tokens else {
        return None;
    };
    let nodes: Vec<String> = [p, n, cp, cn]
        .into_iter()
        .map(|t| is_value(t).then(|| t.clone()))
        .collect::<Option<_>>()?;
    let gain = gain(value)?;
    let params = if letter == 'E' {
        ComponentParams::Vcvs(VcvsParams { gain })
    } else {
        ComponentParams::Vccs(VccsParams { gain })
    };
    Some((nodes, params))
}

/// Parses the tokens of a linear `F` or `H` line: two output nodes, the controlling voltage
/// source and a gain. The returned parameters hold that source as the sense source name; the
/// importer adds its nodes as the control terminals.
pub(super) fn parse_current_controlled(
    letter: char,
    tokens: &[String],
) -> Option<(Vec<String>, ComponentParams, String)> {
    let [_, p, n, control, value] = tokens else {
        return None;
    };
    let nodes: Vec<String> = [p, n]
        .into_iter()
        .map(|t| is_value(t).then(|| t.clone()))
        .collect::<Option<_>>()?;
    let sense = Some(Designator::new(control, 'V').ok()?);
    let value = gain(value)?;
    let params = if letter == 'F' {
        ComponentParams::Cccs(SensedParams {
            gain: CurrentGain { gain: value },
            sense,
        })
    } else {
        ComponentParams::Ccvs(SensedParams {
            gain: Transresistance { gain: value },
            sense,
        })
    };
    Some((nodes, params, control.clone()))
}

/// Instance options of a behavioral source, which a component cannot hold.
const BEHAVIORAL_OPTIONS: [&str; 7] = [
    "tc1",
    "tc2",
    "temp",
    "dtemp",
    "reciproctc",
    "reciprocm",
    "m",
];

/// Whether an option such as `tc1=…` follows the expression.
fn has_option(expression: &str) -> bool {
    let words: Vec<&str> = expression.split_whitespace().collect();
    words.iter().enumerate().skip(1).any(|(i, word)| {
        let (key, assigned) = match word.split_once('=') {
            Some((key, rest)) => (key, !rest.starts_with('=')),
            None => (
                *word,
                words
                    .get(i + 1)
                    .is_some_and(|next| next.starts_with('=') && !next.starts_with("==")),
            ),
        };
        assigned
            && BEHAVIORAL_OPTIONS
                .iter()
                .any(|option| key.eq_ignore_ascii_case(option))
    })
}

/// The text of a line after its first `n` words.
fn after_words(text: &str, n: usize) -> Option<&str> {
    let mut rest = text.trim_start();
    for _ in 0..n {
        let end = rest.find(char::is_whitespace)?;
        rest = rest[end..].trim_start();
    }
    Some(rest)
}

/// Parses a `B` line with a single `V=` or `I=` expression. The expression is taken from the
/// line as written.
pub(super) fn parse_behavioral(
    text: &str,
    tokens: &[String],
) -> Option<(Vec<String>, ComponentParams)> {
    let nodes: Vec<String> = tokens
        .get(1..3)?
        .iter()
        .map(|t| is_value(t).then(|| t.clone()))
        .collect::<Option<_>>()?;
    let rest = after_words(text, 3)?;
    let quantity = rest.chars().next()?.to_ascii_uppercase();
    let expression = rest[1..].trim_start().strip_prefix('=')?.trim();
    if expression_error(expression).is_some() || has_option(expression) {
        return None;
    }
    let behavior = BehavioralParams {
        expr: Value::new(expression),
    };
    let params = match quantity {
        'V' => ComponentParams::BehavioralVoltageSource(behavior),
        'I' => ComponentParams::BehavioralCurrentSource(behavior),
        _ => return None,
    };
    Some((nodes, params))
}

/// Reads a `.subckt … .ends` block in the exact five-line form RigelSpice writes for an op-amp,
/// returning the subcircuit name and the op-amp values.
pub(crate) fn parse_opamp_subcircuit(block: &str) -> Option<(String, OpAmpParams)> {
    let lines: Vec<Vec<String>> = block
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(tokenize)
        .collect();
    let [first, rin, source, rout, last] = lines.as_slice() else {
        return None;
    };
    // Each line must match its pattern, `?` standing for a value.
    let values = |tokens: &[String], pattern: &str| -> Option<String> {
        let pattern: Vec<&str> = pattern.split_whitespace().collect();
        if tokens.len() != pattern.len() {
            return None;
        }
        let mut value = None;
        for (token, expected) in tokens.iter().zip(pattern) {
            if expected == "?" {
                value = Some(gain(token)?.as_str().to_owned());
            } else if !token.eq_ignore_ascii_case(expected) {
                return None;
            }
        }
        value.or_else(|| Some(String::new()))
    };
    let name = first.get(1)?.clone();
    values(first, &format!(".subckt {name} inp inn out"))?;
    let params = OpAmpParams {
        input_resistance: Value::new(values(rin, "Rin inp inn r = ?")?),
        gain: Value::new(values(source, "E1 int 0 inp inn ?")?),
        output_resistance: Value::new(values(rout, "Rout int out r = ?")?),
    };
    if values(last, ".ends").is_none() {
        values(last, &format!(".ends {name}"))?;
    }
    Some((name, params))
}

#[cfg(test)]
mod tests {
    use super::super::tests::parse;
    use super::*;
    use crate::schematic::ComponentKind;

    #[test]
    fn linear_controlled_sources() {
        let e = parse("E1 out 0 a b {2*k}").unwrap();
        assert_eq!(e.params.kind(), ComponentKind::Vcvs);
        assert_eq!(e.nodes, ["out", "0", "a", "b"]);
        assert_eq!(
            parse("G1 out 0 a b 2m").unwrap().params.kind(),
            ComponentKind::Vccs
        );
        let f = parse("F1 out 0 Vs 2").unwrap();
        assert_eq!(f.params.kind(), ComponentKind::Cccs);
        assert_eq!(f.control.as_deref(), Some("Vs"));
        assert_eq!(
            parse("H1 out 0 Vs 1k").unwrap().params.kind(),
            ComponentKind::Ccvs
        );
        for text in [
            "E1 out 0 value={v(a)}",
            "E1 out 0 vol='v(a)'",
            "E1 out 0 POLY(2) a 0 b 0 0 1 1",
            "E1 out 0 table {v(a)} = (0,0) (1,1)",
            "G1 out 0 a b 2m m=2",
            "F1 out 0 POLY(1) Vs 0 1",
            "F1 out 0 R1 2",
            "H1 out 0 Vs 1k m=2",
        ] {
            assert!(parse(text).is_none(), "{text}");
        }
    }

    #[test]
    fn behavioral_sources() {
        let b = parse("B1 a 0 V = v(x) * v( y , z ) > 1 ? {k} : 0").unwrap();
        assert_eq!(b.params.kind(), ComponentKind::BehavioralVoltageSource);
        assert_eq!(
            b.params.expression().unwrap().as_str(),
            "v(x) * v( y , z ) > 1 ? {k} : 0"
        );
        let b = parse("b2 a 0 i=v(m)==1").unwrap();
        assert_eq!(b.params.kind(), ComponentKind::BehavioralCurrentSource);
        for text in [
            "B1 a 0 V=1 tc1=1e-3",
            "B1 a 0 V=1 m = 2",
            "B1 a 0 I=1 temp =27",
            "B1 a 0 Q=1",
            "B1 a 0 V=",
            "B1 a 0 V=v(a",
            "B1 a 0",
        ] {
            assert!(parse(text).is_none(), "{text}");
        }
    }

    #[test]
    fn only_the_canonical_op_amp_block_is_read() {
        let block = ".subckt opamp_X1 inp inn out\nRin inp inn r=10meg\n\
                     E1 int 0 inp inn {a}\nRout int out r=10\n.ends opamp_X1";
        let (name, p) = parse_opamp_subcircuit(block).unwrap();
        assert_eq!(name, "opamp_X1");
        assert_eq!(p.gain.as_str(), "{a}");
        assert_eq!(p.input_resistance.as_str(), "10meg");
        for changed in [
            block.replace("Rout int out r=10", "Rout int out 10"),
            block.replace("E1 int 0 inp inn", "E1 int 0 inn inp"),
            block.replace(".ends opamp_X1", "C1 out 0 1p\n.ends opamp_X1"),
            block.replace(".ends opamp_X1", ".ends other"),
        ] {
            assert!(parse_opamp_subcircuit(&changed).is_none(), "{changed}");
        }
    }
}
