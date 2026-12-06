//! Netlist lines of the transformers, mutual inductors and transmission lines (feature 024).
//!
//! The shapes follow the Qucs-S parts `transformer`, `symtrafo`, `mutual`, `mutual2`, `tline`
//! and `tline_4port` (`../qucs_s/qucs/components/`); see `specs/024-missing-parts/contracts/`.

use crate::netlist::elements::ParsedElement;
use crate::schematic::{ComponentKind, ComponentParams, Designator};
use crate::units::Value;

/// The name of the subcircuit that every ideal transformer calls.
pub const XFMR_NAME: &str = "rigel_xfmr";

/// The speed of light in meters per second, as `tline.cpp` uses it.
pub const LIGHT_SPEED: &str = "299792458";

/// The definition of the ideal transformer, written once per netlist. Translated from the
/// Qucs-S library file `library/spicelibrary/xfmr.cir` (GPL-2.0-or-later).
pub const XFMR_DEFINITION: [&str; 7] = [
    ".subckt rigel_xfmr p1 p2 s1 s2 RATIO=1",
    "R1 0 net0 1e9",
    "GSRC3 s2 s1 net0 0 1",
    "GSRC4 net0 0 s1 s2 1",
    "GSRC1 0 net0 p1 p2 {1.0/RATIO}",
    "GSRC2 p1 p2 net0 0 {1.0/RATIO}",
    ".ends rigel_xfmr",
];

/// Whether a component calls [`XFMR_DEFINITION`].
pub fn uses_transformer(params: &ComponentParams) -> bool {
    matches!(
        params,
        ComponentParams::Transformer(_) | ComponentParams::SymmetricTransformer(_)
    )
}

/// A value where ngspice reads a number: a parameter name needs braces.
fn number(v: &Value) -> String {
    if v.is_name() {
        format!("{{{v}}}")
    } else {
        v.to_string()
    }
}

/// The value after `key=`: a name or an expression is wrapped in braces.
fn keyed(v: &Value) -> String {
    let text = v.to_string();
    if text.starts_with('{') {
        text
    } else if v.is_name() {
        format!("{{{text}}}")
    } else {
        text
    }
}

/// The element lines of a magnetic part or a transmission line, or `None` for another kind.
pub fn lines(designator: &str, nodes: &[String], params: &ComponentParams) -> Option<Vec<String>> {
    let node = |i: usize| nodes.get(i).map_or("0", String::as_str);
    Some(match params {
        ComponentParams::Transformer(p) => vec![format!(
            "{designator} {} {} {} {} {XFMR_NAME} RATIO={}",
            node(0),
            node(1),
            node(2),
            node(3),
            keyed(&p.ratio)
        )],
        ComponentParams::SymmetricTransformer(p) => vec![
            format!(
                "{designator}_1 {} {} {} {} {XFMR_NAME} RATIO={}",
                node(0),
                node(1),
                node(2),
                node(3),
                keyed(&p.ratio1)
            ),
            format!(
                "{designator}_2 {} {} {} {} {XFMR_NAME} RATIO={}",
                node(0),
                node(1),
                node(4),
                node(5),
                keyed(&p.ratio2)
            ),
        ],
        ComponentParams::MutualInductors(p) => {
            let mut out = vec![
                format!("L{designator}_1 {} {} {}", node(0), node(1), number(&p.l1)),
                format!("L{designator}_2 {} {} {}", node(2), node(3), number(&p.l2)),
            ];
            push_coupling(&mut out, designator, "12", 1, 2, &p.k);
            out
        }
        ComponentParams::MutualInductors3(p) => {
            let mut out = vec![
                format!("L{designator}_1 {} {} {}", node(0), node(1), number(&p.l1)),
                format!("L{designator}_2 {} {} {}", node(2), node(3), number(&p.l2)),
                format!("L{designator}_3 {} {} {}", node(4), node(5), number(&p.l3)),
            ];
            push_coupling(&mut out, designator, "12", 1, 2, &p.k12);
            push_coupling(&mut out, designator, "13", 1, 3, &p.k13);
            push_coupling(&mut out, designator, "23", 2, 3, &p.k23);
            out
        }
        ComponentParams::TransmissionLine(p) => vec![format!(
            "{designator} {} 0 {} 0 {}",
            node(0),
            node(1),
            line_values(&p.z, &p.length)
        )],
        ComponentParams::TransmissionLine4(p) => vec![format!(
            "{designator} {} {} {} {} {}",
            node(0),
            node(1),
            node(2),
            node(3),
            line_values(&p.z, &p.length)
        )],
        _ => return None,
    })
}

/// `Z0=… TD={…}` with the delay of the length at the speed of light.
fn line_values(z: &Value, length: &Value) -> String {
    format!("Z0={} TD={{({length})/{LIGHT_SPEED}}}", keyed(z))
}

/// Adds the `K` line that couples two of the inductors, unless the coupling is zero.
fn push_coupling(out: &mut Vec<String>, designator: &str, tag: &str, a: u8, b: u8, k: &Value) {
    if is_zero(k) {
        return;
    }
    out.push(format!(
        "K{designator}_{tag} L{designator}_{a} L{designator}_{b} {}",
        number(k)
    ));
}

/// Whether a value is the number zero (a name or an expression is never taken for zero).
fn is_zero(v: &Value) -> bool {
    v.numeric().is_some_and(|x| x == 0.0)
}

/// The two-call form of a symmetric transformer read back as one part.
pub fn merge_symmetric(
    first: Option<&ParsedElement>,
    second: Option<&ParsedElement>,
) -> Option<ParsedElement> {
    let (first, second) = (first?, second?);
    let (ComponentParams::Transformer(a), ComponentParams::Transformer(b)) =
        (&first.params, &second.params)
    else {
        return None;
    };
    if first.nodes[..2] != second.nodes[..2] {
        return None;
    }
    let base = first.designator.as_str().strip_suffix("_1")?;
    let mut params = ComponentParams::defaults(ComponentKind::SymmetricTransformer);
    params.set("ratio1", a.ratio.clone());
    params.set("ratio2", b.ratio.clone());
    let nodes = [&first.nodes[..], &second.nodes[2..]].concat();
    Some(ParsedElement {
        designator: Designator::new(base, 'X').ok()?,
        nodes,
        params,
        model: None,
        control: None,
    })
}

/// The inductors and `K` lines of mutual inductors read back as one part. `couplings` holds the
/// line number, the tag (`12`, `13`, `23`) and the value of each `K` line; a missing one is zero.
pub fn merge_mutual(
    inductors: &[&ParsedElement],
    couplings: &[(usize, String, String)],
) -> Option<ParsedElement> {
    let count = inductors.len();
    let kind = match count {
        2 => ComponentKind::MutualInductors,
        3 => ComponentKind::MutualInductors3,
        _ => return None,
    };
    let mut params = ComponentParams::defaults(kind);
    let mut nodes = Vec::new();
    for (n, element) in inductors.iter().enumerate() {
        let ComponentParams::Inductor(l) = &element.params else {
            return None;
        };
        if !l.ic.is_empty() {
            return None;
        }
        params.set(&format!("l{}", n + 1), l.l.clone());
        nodes.extend(element.nodes.iter().cloned());
    }
    let tags: &[&str] = if count == 2 {
        &["12"]
    } else {
        &["12", "13", "23"]
    };
    for tag in tags {
        let value = couplings
            .iter()
            .find(|(_, t, _)| t == tag)
            .map_or_else(|| Value::new("0"), |(_, _, v)| Value::new(v.as_str()));
        params.set(&format!("k{tag}"), value.clone());
        if count == 2 {
            params.set("k", value);
        }
    }
    let first = inductors[0].designator.as_str();
    let base = first.get(1..)?.strip_suffix("_1")?;
    Some(ParsedElement {
        designator: Designator::new(base, 'K').ok()?,
        nodes,
        params,
        model: None,
        control: None,
    })
}

/// Whether a block of text is the shared definition of the ideal transformer.
pub fn is_transformer_definition(block: &str) -> bool {
    block
        .trim_start()
        .to_ascii_lowercase()
        .starts_with(&format!(".subckt {XFMR_NAME}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::schematic::{ComponentKind, ComponentParams};

    fn nodes(n: usize) -> Vec<String> {
        (1..=n).map(|i| format!("n{i}")).collect()
    }

    fn lines_of(kind: ComponentKind, d: &str) -> Vec<String> {
        lines(
            d,
            &nodes(ComponentParams::defaults(kind).terminals().len()),
            &ComponentParams::defaults(kind),
        )
        .unwrap()
    }

    #[test]
    fn transformer_calls_the_subcircuit() {
        assert_eq!(
            lines_of(ComponentKind::Transformer, "X1"),
            ["X1 n1 n2 n3 n4 rigel_xfmr RATIO=1"]
        );
    }

    #[test]
    fn symmetric_transformer_shares_the_primary() {
        assert_eq!(
            lines_of(ComponentKind::SymmetricTransformer, "X2"),
            [
                "X2_1 n1 n2 n3 n4 rigel_xfmr RATIO=1",
                "X2_2 n1 n2 n5 n6 rigel_xfmr RATIO=1"
            ]
        );
    }

    #[test]
    fn mutual_inductors_have_two_inductors_and_a_coupling() {
        assert_eq!(
            lines_of(ComponentKind::MutualInductors, "K1"),
            ["LK1_1 n1 n2 1m", "LK1_2 n3 n4 1m", "KK1_12 LK1_1 LK1_2 0.9"]
        );
    }

    #[test]
    fn zero_coupling_leaves_out_the_k_line() {
        let mut params = ComponentParams::defaults(ComponentKind::MutualInductors);
        assert!(params.set("k", Value::new("0")));
        let out = lines("K1", &nodes(4), &params).unwrap();
        assert_eq!(out.len(), 2);
    }

    #[test]
    fn three_mutual_inductors_couple_in_pairs() {
        let out = lines_of(ComponentKind::MutualInductors3, "K2");
        assert_eq!(out.len(), 6);
        assert_eq!(out[5], "KK2_23 LK2_2 LK2_3 0.9");
    }

    #[test]
    fn lines_use_the_delay_of_the_length() {
        assert_eq!(
            lines_of(ComponentKind::TransmissionLine, "T1"),
            ["T1 n1 0 n2 0 Z0=50 TD={(1)/299792458}"]
        );
        assert_eq!(
            lines_of(ComponentKind::TransmissionLine4, "T2"),
            ["T2 n1 n2 n3 n4 Z0=50 TD={(1)/299792458}"]
        );
    }

    #[test]
    fn parameter_names_are_braced() {
        let mut params = ComponentParams::defaults(ComponentKind::Transformer);
        assert!(params.set("ratio", Value::new("n_turns")));
        let out = lines("X1", &nodes(4), &params).unwrap();
        assert_eq!(out[0], "X1 n1 n2 n3 n4 rigel_xfmr RATIO={n_turns}");
    }
}
