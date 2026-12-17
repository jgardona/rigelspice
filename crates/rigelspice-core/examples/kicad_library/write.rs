//! Writing the bundled library (contracts/bundled-library.md).

use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::fmt::Write as _;

use crate::category::{Category, Rule};
use crate::correct::correct;
use crate::scan::SourcePart;

/// A part that passed.
#[derive(Clone, Debug)]
pub struct Bundled {
    pub part: SourcePart,
    pub category: Category,
    pub rule: Rule,
    pub mode: Option<&'static str>,
    /// The corrections the part itself needed.
    pub corrections: Vec<String>,
}

/// One row of `REPORT.csv`.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Row {
    pub source: String,
    pub part: String,
    pub kind: String,
    pub outcome: &'static str,
    pub category: String,
    pub mode: String,
    pub corrections: String,
    pub rule: String,
    pub reason: String,
}

impl Row {
    /// The row of a bundled part.
    pub fn bundled(b: &Bundled) -> Self {
        Row {
            source: b.part.source.clone(),
            part: b.part.name.clone(),
            kind: b.part.shape.kind().to_owned(),
            outcome: "bundled",
            category: b.category.folder().to_owned(),
            mode: b.mode.unwrap_or("").to_owned(),
            corrections: b.corrections.join("; "),
            rule: b.rule.name().to_owned(),
            reason: String::new(),
        }
    }

    /// The row of an excluded part or file.
    pub fn excluded(source: &str, part: &str, kind: &str, reason: &str) -> Self {
        Row {
            source: source.to_owned(),
            part: part.to_owned(),
            kind: kind.to_owned(),
            outcome: "excluded",
            category: String::new(),
            mode: String::new(),
            corrections: String::new(),
            rule: String::new(),
            reason: reason.to_owned(),
        }
    }
}

/// The header line of `REPORT.csv`.
pub const REPORT_HEADER: &str = "source,part,kind,outcome,category,mode,corrections,rule,reason";

fn csv_field(text: &str) -> String {
    if text.contains([',', '"', '\n', '\r']) {
        format!("\"{}\"", text.replace('"', "\"\""))
    } else {
        text.to_owned()
    }
}

/// `REPORT.csv`, rows sorted by source then part.
pub fn report(rows: &[Row]) -> String {
    let mut rows = rows.to_vec();
    rows.sort();
    let mut out = format!("{REPORT_HEADER}\n");
    for r in &rows {
        let fields = [
            &r.source,
            &r.part,
            &r.kind,
            r.outcome,
            &r.category,
            &r.mode,
            &r.corrections,
            &r.rule,
            &r.reason.replace(['\n', '\r'], " "),
        ];
        let line: Vec<String> = fields.iter().map(|f| csv_field(f)).collect();
        out.push_str(&line.join(","));
        out.push('\n');
    }
    out
}

/// What all bundled files share.
pub struct Stamp<'a> {
    pub revision: &'a str,
    pub ngspice: &'a str,
}

/// The parts of one bundled file.
#[derive(Debug)]
pub struct Group<'a> {
    pub source: &'a str,
    pub mode: Option<&'static str>,
    pub parts: Vec<&'a Bundled>,
}

/// The file name of a bundled file: the source stem, the mode, and a disambiguation when needed.
fn name_for(stem: &str, mode: Option<&str>, extra: Option<&str>) -> String {
    let mut name = stem.to_owned();
    if let Some(extra) = extra {
        write!(name, " ({extra})").ok();
    }
    if let Some(mode) = mode {
        write!(name, " ({mode})").ok();
    }
    name.push_str(".lib");
    name
}

/// The bundled files, as (category folder, file name) → group. Two sources with the same stem in
/// one category are told apart by the name of their parent folder, then by a number.
pub fn plan(bundled: &[Bundled]) -> BTreeMap<(Category, String), Group<'_>> {
    let mut groups: BTreeMap<(Category, &str, Option<&'static str>), Vec<&Bundled>> =
        BTreeMap::new();
    for b in bundled {
        groups
            .entry((b.category, b.part.source.as_str(), b.mode))
            .or_default()
            .push(b);
    }
    let mut out = BTreeMap::new();
    let mut owner: BTreeMap<(Category, String), &str> = BTreeMap::new();
    for ((category, source, mode), mut parts) in groups {
        parts.sort_by_key(|b| b.part.order);
        let file = source.rsplit('/').next().unwrap_or(source);
        let stem = file.rsplit_once('.').map_or(file, |(s, _)| s);
        let parent = source.rsplit('/').nth(1);
        let mut candidates = vec![name_for(stem, mode, None)];
        if let Some(parent) = parent {
            candidates.push(name_for(stem, mode, Some(parent)));
        }
        let mut name = candidates.into_iter().find(|n| {
            owner
                .get(&(category, n.clone()))
                .is_none_or(|s| *s == source)
        });
        let mut n = 2;
        while name.is_none() {
            let candidate = name_for(stem, mode, Some(&n.to_string()));
            if !owner.contains_key(&(category, candidate.clone())) {
                name = Some(candidate);
            }
            n += 1;
        }
        let name = name.unwrap_or_default();
        owner.insert((category, name.clone()), source);
        out.insert(
            (category, name),
            Group {
                source,
                mode,
                parts,
            },
        );
    }
    out
}

/// Splits lines into top-level items: a whole `.subckt` block, or one line.
fn items(lines: &[String]) -> Vec<String> {
    let mut out = Vec::new();
    let mut block: Vec<&str> = Vec::new();
    let mut depth = 0usize;
    for line in lines {
        let first = line
            .split_whitespace()
            .next()
            .unwrap_or("")
            .to_ascii_lowercase();
        if first == ".subckt" {
            depth += 1;
        }
        if depth > 0 {
            block.push(line);
            if first == ".ends" {
                depth -= 1;
                if depth == 0 {
                    out.push(block.join("\n"));
                    block.clear();
                }
            }
        } else {
            out.push(line.clone());
        }
    }
    if !block.is_empty() {
        out.push(block.join("\n"));
    }
    out
}

fn comment(line: &str) -> String {
    let t = line.trim_end();
    if t.trim_start().starts_with('*') {
        t.to_owned()
    } else if t.is_empty() {
        "*".to_owned()
    } else {
        format!("* {}", t.trim_start().trim_start_matches(';').trim_start())
    }
}

/// The text of a bundled file.
pub fn render(group: &Group, notice: &[String], stamp: &Stamp) -> String {
    let fix = group.parts.iter().any(|b| !b.corrections.is_empty());
    let mut corrections: BTreeSet<String> = BTreeSet::new();
    let mut seen: HashSet<String> = HashSet::new();
    let mut body: Vec<String> = Vec::new();
    for b in &group.parts {
        let lines = if fix {
            let (lines, changes) = correct(&b.part.lines);
            corrections.extend(changes.iter().map(ToString::to_string));
            lines
        } else {
            b.part.lines.clone()
        };
        for item in items(&lines) {
            if seen.insert(item.clone()) {
                body.push(item);
            }
        }
    }
    let mut out = String::new();
    out.push_str("* RigelSpice model library (feature 036): generated, do not edit.\n");
    writeln!(
        out,
        "* Source: KiCad SPICE Library, Models/{}",
        group.source
    )
    .ok();
    writeln!(out, "* Source revision: {}", stamp.revision).ok();
    writeln!(out, "* Verified: {}", stamp.ngspice).ok();
    writeln!(
        out,
        "* Compatibility mode: {}",
        group.mode.unwrap_or("none")
    )
    .ok();
    if corrections.is_empty() {
        out.push_str("* Corrections: none\n");
    } else {
        out.push_str("* Corrections:\n");
        for c in &corrections {
            writeln!(out, "*   {c}").ok();
        }
    }
    out.push_str("*\n* ---- notice of the source file, unchanged ----\n");
    for line in notice {
        out.push_str(&comment(line));
        out.push('\n');
    }
    out.push_str("* ----\n\n");
    for item in body {
        out.push_str(&item);
        out.push('\n');
    }
    out
}

/// Counts, for the README.
#[derive(Default)]
pub struct Totals {
    pub parts: usize,
    pub bundled: usize,
    pub files: usize,
    pub by_category: BTreeMap<String, usize>,
    pub by_mode: BTreeMap<String, usize>,
    pub by_reason: BTreeMap<String, usize>,
}

impl Totals {
    /// Counts the rows of the report; file rows are not parts.
    pub fn from_rows(rows: &[Row], files: usize) -> Self {
        let mut t = Totals {
            files,
            ..Totals::default()
        };
        for r in rows.iter().filter(|r| r.kind != "file") {
            t.parts += 1;
            if r.outcome == "bundled" {
                t.bundled += 1;
                *t.by_category.entry(r.category.clone()).or_default() += 1;
                let mode = if r.mode.is_empty() { "none" } else { &r.mode };
                *t.by_mode.entry(mode.to_owned()).or_default() += 1;
            } else {
                let kind = r.reason.split(':').next().unwrap_or("").trim().to_owned();
                *t.by_reason.entry(kind).or_default() += 1;
            }
        }
        t
    }
}

/// `README.md` of the bundled library.
pub fn readme(t: &Totals, stamp: &Stamp, date: &str) -> String {
    let mut out = String::from(
        "# RigelSpice Model Library\n\n\
         Models of real parts, taken from the [KiCad SPICE Library]\
         (https://github.com/kicad-spice-library/KiCad-Spice-Library) and checked one by one in\n\
         ngspice (feature 036 of RigelSpice). Generated by the maintainer tool\n\
         `crates/rigelspice-core/examples/kicad_library`; do not edit the files by hand.\n\n\
         ## License\n\n\
         The KiCad SPICE Library states no license of its own for its models: each keeps the\n\
         license of its author. The RigelSpice maintainer approved including them on 2026-12-17,\n\
         as open-source models. Every file keeps the notice of the file it came from and names it.\n\
         If an owner objects, the part is excluded and the library generated again.\n\n",
    );
    writeln!(out, "## This generation\n").ok();
    writeln!(out, "- Source revision: `{}`", stamp.revision).ok();
    writeln!(out, "- Checked with: {}", stamp.ngspice).ok();
    writeln!(out, "- Date: {date}").ok();
    writeln!(
        out,
        "- Parts: {} in {} files; bundled {} ({:.1} %)\n",
        t.parts,
        t.files,
        t.bundled,
        if t.parts == 0 {
            0.0
        } else {
            100.0 * t.bundled as f64 / t.parts as f64
        }
    )
    .ok();
    writeln!(
        out,
        "Every part is listed in [REPORT.csv](REPORT.csv) with its category and \
         compatibility mode, or the reason it was left out.\n"
    )
    .ok();
    out.push_str("## Bundled parts by category\n\n| Category | Parts |\n|----------|------:|\n");
    for c in Category::ALL {
        if let Some(n) = t.by_category.get(c.folder()) {
            writeln!(out, "| {} | {n} |", c.folder()).ok();
        }
    }
    out.push_str(
        "\n## Compatibility modes\n\n\
         A file whose name ends in a mode, such as `(ltps)`, holds parts that need that mode:\n\
         choose it in **Simulation → Settings…** before simulating.\n\n\
         | Mode | Parts |\n|------|------:|\n",
    );
    for (mode, n) in &t.by_mode {
        writeln!(out, "| {mode} | {n} |").ok();
    }
    out.push_str("\n## Parts left out, by reason\n\n| Reason | Parts |\n|--------|------:|\n");
    for (reason, n) in &t.by_reason {
        writeln!(out, "| {reason} | {n} |").ok();
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scan::Shape;

    fn part(source: &str, name: &str, order: usize, lines: &[&str]) -> SourcePart {
        SourcePart {
            source: source.to_owned(),
            name: name.to_owned(),
            shape: Shape::Subcircuit {
                pins: vec!["a".to_owned()],
            },
            lines: lines.iter().map(|l| (*l).to_owned()).collect(),
            comments: String::new(),
            order,
        }
    }

    fn bundled(p: SourcePart, mode: Option<&'static str>, corrections: &[&str]) -> Bundled {
        Bundled {
            part: p,
            category: Category::OpAmps,
            rule: Rule::FileName,
            mode,
            corrections: corrections.iter().map(|c| (*c).to_owned()).collect(),
        }
    }

    const STAMP: Stamp = Stamp {
        revision: "3d7c89f",
        ngspice: "ngspice-47",
    };

    #[test]
    fn files_are_named_by_stem_mode_and_parent_on_a_clash() {
        let parts = vec![
            bundled(part("u/A/OpAmp_TI.lib", "A1", 1, &[]), None, &[]),
            bundled(part("u/A/OpAmp_TI.lib", "A2", 2, &[]), Some("ltps"), &[]),
            bundled(part("u/TI/OpAmp_TI.lib", "B1", 1, &[]), None, &[]),
        ];
        let names: Vec<String> = plan(&parts).keys().map(|(_, n)| n.clone()).collect();
        assert_eq!(
            names,
            ["OpAmp_TI (TI).lib", "OpAmp_TI (ltps).lib", "OpAmp_TI.lib"]
        );
    }

    #[test]
    fn a_file_has_the_header_the_notice_and_shared_definitions_once() {
        let shared = ".model dm D(Is=1n mfg=X)";
        let parts = vec![
            bundled(
                part(
                    "u/a.lib",
                    "P1",
                    1,
                    &[".subckt P1 a", "D1 a 0 dm", ".ends", shared],
                ),
                None,
                &[],
            ),
            bundled(
                part(
                    "u/a.lib",
                    "P2",
                    2,
                    &[".subckt P2 a", "D1 0 a dm", ".ends", shared],
                ),
                None,
                &["model dm: label mfg removed"],
            ),
        ];
        let files = plan(&parts);
        let group = files.values().next().unwrap();
        let text = render(
            group,
            &["* (C) Maker".to_owned(), String::new(), "; note".to_owned()],
            &STAMP,
        );
        let expected_head = "* RigelSpice model library (feature 036): generated, do not edit.\n\
            * Source: KiCad SPICE Library, Models/u/a.lib\n\
            * Source revision: 3d7c89f\n\
            * Verified: ngspice-47\n\
            * Compatibility mode: none\n\
            * Corrections:\n\
            *   model dm: label mfg removed\n\
            *\n\
            * ---- notice of the source file, unchanged ----\n\
            * (C) Maker\n*\n* note\n* ----\n\n";
        assert!(text.starts_with(expected_head), "{text}");
        assert_eq!(text.matches(".model dm D(Is=1n)").count(), 1);
        assert!(!text.contains("mfg="));
        assert!(text.find(".subckt P1").unwrap() < text.find(".subckt P2").unwrap());
        assert!(!text.contains('\r'));
        assert_eq!(
            text,
            render(
                group,
                &["* (C) Maker".to_owned(), String::new(), "; note".to_owned()],
                &STAMP
            )
        );
    }

    #[test]
    fn the_report_is_sorted_and_quoted() {
        let rows = vec![
            Row::excluded("b.lib", "x", "subckt", "fails in ngspice: Error, \"bad\""),
            Row::bundled(&bundled(
                part("a.lib", "LM358/NS", 1, &[]),
                Some("ltps"),
                &["c1", "c2"],
            )),
        ];
        let text = report(&rows);
        let lines: Vec<&str> = text.lines().collect();
        assert_eq!(lines[0], REPORT_HEADER);
        assert_eq!(
            lines[1],
            "a.lib,LM358/NS,subckt,bundled,Op-Amps,ltps,c1; c2,file name,"
        );
        assert_eq!(
            lines[2],
            "b.lib,x,subckt,excluded,,,,,\"fails in ngspice: Error, \"\"bad\"\"\""
        );
    }

    #[test]
    fn the_readme_counts_parts_not_files() {
        let rows = vec![
            Row::bundled(&bundled(part("a.lib", "P", 1, &[]), None, &[])),
            Row::bundled(&bundled(part("a.lib", "Q", 2, &[]), Some("ltps"), &[])),
            Row::excluded("b.lib", "R", "subckt", "time limit"),
            Row::excluded("c.txt", "", "file", "no part"),
        ];
        let t = Totals::from_rows(&rows, 3);
        assert_eq!((t.parts, t.bundled), (3, 2));
        let text = readme(&t, &STAMP, "2026-12-17");
        assert!(text.contains("| Op-Amps | 2 |"));
        assert!(text.contains("| none | 1 |") && text.contains("| ltps | 1 |"));
        assert!(text.contains("| time limit | 1 |"));
        assert!(text.contains("KiCad SPICE Library") && text.contains("2026-12-17"));
    }
}
