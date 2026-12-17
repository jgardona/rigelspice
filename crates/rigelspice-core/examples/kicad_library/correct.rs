//! The only changes the tool may make to a part (FR-004, research R4).

use std::fmt;

/// Labels that describe a part and carry no model value.
const LABELS: [&str; 7] = ["mfg", "type", "iave", "vpk", "ipk", "vceo", "icrating"];
/// Datasheet labels of LTspice `VDMOS` models.
const VDMOS_LABELS: [&str; 3] = ["vds", "ron", "qg"];

/// One change made to a line.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Correction {
    /// `name=value` removed from the model `model`.
    RemovedLabel { model: String, label: String },
    /// A device type written as its ngspice equivalent.
    RenamedDevice {
        model: String,
        from: String,
        to: String,
    },
}

impl fmt::Display for Correction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Correction::RemovedLabel { model, label } => {
                write!(f, "model {model}: label {label} removed")
            }
            Correction::RenamedDevice { model, from, to } => {
                write!(f, "model {model}: {from} written as {to}")
            }
        }
    }
}

/// The byte range of the label `name=value` starting at `at`, or `None`. Spaces around `=` are
/// allowed; a value is a quoted text or runs to a space, `)` or `,`.
fn label_end(line: &str, at: usize, name: &str) -> Option<usize> {
    let rest = &line[at..];
    if rest.len() < name.len() || !rest[..name.len()].eq_ignore_ascii_case(name) {
        return None;
    }
    let mut i = at + name.len();
    let bytes = line.as_bytes();
    while i < bytes.len() && bytes[i] == b' ' {
        i += 1;
    }
    if bytes.get(i) != Some(&b'=') {
        return None;
    }
    i += 1;
    while i < bytes.len() && bytes[i] == b' ' {
        i += 1;
    }
    if bytes.get(i) == Some(&b'"') {
        let close = line[i + 1..].find('"')?;
        return Some(i + 1 + close + 1);
    }
    let start = i;
    while i < bytes.len() && !matches!(bytes[i], b' ' | b'\t' | b')' | b',') {
        i += 1;
    }
    (i > start).then_some(i)
}

/// `line` without the labels `names`, and the labels removed.
fn remove_labels(line: &str, names: &[&str]) -> (String, Vec<String>) {
    let mut out = String::with_capacity(line.len());
    let mut removed = Vec::new();
    let mut i = 0;
    let bytes = line.as_bytes();
    while i < line.len() {
        let boundary = i == 0 || matches!(bytes[i - 1], b' ' | b'\t' | b'(' | b',');
        let hit = boundary
            .then(|| {
                names
                    .iter()
                    .find_map(|n| label_end(line, i, n).map(|end| (n, end)))
            })
            .flatten();
        match hit {
            Some((name, end)) => {
                removed.push((*name).to_owned());
                // Drop the blank before the label, or the one after it when the label opens the
                // parameter list.
                if out.ends_with([' ', '\t']) {
                    out.truncate(out.trim_end_matches([' ', '\t']).len());
                    i = end;
                } else {
                    i = end;
                    while i < bytes.len() && matches!(bytes[i], b' ' | b'\t') {
                        i += 1;
                    }
                }
            }
            None => {
                let c = line[i..].chars().next().unwrap_or(' ');
                out.push(c);
                i += c.len_utf8();
            }
        }
    }
    (out, removed)
}

/// The model name and device type of a `.model` line.
fn model_head(line: &str) -> Option<(String, String)> {
    let mut w = line.split_whitespace();
    if !w.next()?.eq_ignore_ascii_case(".model") {
        return None;
    }
    let name = w.next()?.split('(').next()?.to_owned();
    let rest: Vec<&str> = w.collect();
    let rest = rest.join(" ");
    let device = rest
        .split(|c: char| c.is_whitespace() || c == '(')
        .find(|s| !s.is_empty())?
        .to_owned();
    Some((name, device))
}

/// One line corrected, and what was changed.
fn correct_line(line: &str) -> (String, Vec<Correction>) {
    let Some((model, device)) = model_head(line) else {
        return (line.to_owned(), Vec::new());
    };
    let mut names: Vec<&str> = LABELS.to_vec();
    if device.eq_ignore_ascii_case("vdmos") {
        names.extend(VDMOS_LABELS);
    }
    // Labels are looked for only after the device type, never in the name.
    let lower = line.to_ascii_lowercase();
    let after_name = lower
        .find(&model.to_ascii_lowercase())
        .map_or(0, |p| p + model.len());
    let Some(head_end) = lower[after_name..]
        .find(&device.to_ascii_lowercase())
        .map(|p| after_name + p + device.len())
    else {
        return (line.to_owned(), Vec::new());
    };
    let (tail, removed) = remove_labels(&line[head_end..], &names);
    let mut fixed = format!("{}{tail}", &line[..head_end]);
    let mut changes: Vec<Correction> = removed
        .into_iter()
        .map(|label| Correction::RemovedLabel {
            model: model.clone(),
            label,
        })
        .collect();
    if device.eq_ignore_ascii_case("lpnp") {
        let at = head_end - device.len();
        fixed.replace_range(at..head_end, "PNP");
        changes.push(Correction::RenamedDevice {
            model,
            from: device,
            to: "PNP".to_owned(),
        });
    }
    (fixed, changes)
}

/// The lines corrected, and every change made.
pub fn correct(lines: &[String]) -> (Vec<String>, Vec<Correction>) {
    let mut all = Vec::new();
    let fixed = lines
        .iter()
        .map(|l| {
            let (line, changes) = correct_line(l);
            all.extend(changes);
            line
        })
        .collect();
    (fixed, all)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn one(line: &str) -> (String, Vec<Correction>) {
        let (lines, changes) = correct(&[line.to_owned()]);
        (lines[0].clone(), changes)
    }

    fn labels(changes: &[Correction]) -> Vec<&str> {
        changes
            .iter()
            .filter_map(|c| match c {
                Correction::RemovedLabel { label, .. } => Some(label.as_str()),
                Correction::RenamedDevice { .. } => None,
            })
            .collect()
    }

    #[test]
    fn descriptive_labels_are_removed_and_nothing_else_changes() {
        let (line, changes) = one(
            ".model 1N4148 D(Is=2.52n Rs=.568 N=1.752 Iave=200m Vpk=75 mfg=OnSemi type=silicon)",
        );
        assert_eq!(line, ".model 1N4148 D(Is=2.52n Rs=.568 N=1.752)");
        assert_eq!(labels(&changes), ["iave", "vpk", "mfg", "type"]);
        assert!(changes[0].to_string().starts_with("model 1N4148: label"));
    }

    #[test]
    fn quoted_values_case_and_a_label_first_in_the_list() {
        let (line, _) = one(".MODEL X D(MFG=\"On Semi\" Is=1n IPK=2 VCEO=3 ICRATING=4)");
        assert_eq!(line, ".MODEL X D(Is=1n)");
        let (line, _) = one(".model Y D (mfg = Vishay Is=1n)");
        assert_eq!(line, ".model Y D (Is=1n)");
    }

    #[test]
    fn vdmos_labels_only_in_vdmos_models() {
        let (line, changes) = one(".model M VDMOS(Rd=1m Vds=60 Ron=10m Qg=5n)");
        assert_eq!(line, ".model M VDMOS(Rd=1m)");
        assert_eq!(labels(&changes), ["vds", "ron", "qg"]);
        let (line, changes) = one(".model DR D(Ron=150K Roff=1T)");
        assert_eq!(line, ".model DR D(Ron=150K Roff=1T)");
        assert!(changes.is_empty());
    }

    #[test]
    fn lateral_pnp_is_written_as_pnp() {
        let (line, changes) = one(".MODEL PN LPNP(BF=25 Cje=.3p)");
        assert_eq!(line, ".MODEL PN PNP(BF=25 Cje=.3p)");
        assert_eq!(
            changes,
            [Correction::RenamedDevice {
                model: "PN".to_owned(),
                from: "LPNP".to_owned(),
                to: "PNP".to_owned()
            }]
        );
    }

    #[test]
    fn lines_needing_nothing_are_unchanged() {
        for line in [
            ".model Q2N2222 NPN(Is=14f Bf=200)",
            "R1 a b 1k",
            ".subckt typeA a b",
            ".model mfgx D(Is=1n)",
        ] {
            assert_eq!(one(line), (line.to_owned(), Vec::new()));
        }
    }
}
