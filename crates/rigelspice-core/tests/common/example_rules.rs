//! The rules of the examples folder (specs/009-qucs-ngspice-examples/contracts/examples.md, as
//! changed by specs/014-prometheuscs-examples/contracts/examples.md).
//!
//! The checks take the folder as a parameter, so that tests can also run them on damaged copies.

#![allow(dead_code)] // reason: each test binary uses a different subset of these checks.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use rigelspice_core::check::check;
use rigelspice_core::connectivity::Connectivity;
use rigelspice_core::document::format::to_text;
use rigelspice_core::document::io::load;
use rigelspice_core::netlist::{generate, writer::text_tokens};
use rigelspice_core::painting::Shape;
use rigelspice_core::schematic::Schematic;
use serde_json::Value as Json;

/// The longest line a text block may have, so that it does not dwarf the drawing.
pub const MAX_TEXT_LINE: usize = 90;

/// Names of other programs that no example may hold: credits belong in the index.
pub const OTHER_PROGRAMS: [&str; 3] = ["qucs", "circuitjs", "prometheuscs"];

/// The index file of the examples folder.
pub const INDEX: &str = "README.md";

/// The examples folder of the repository.
pub fn repository_examples() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples")
}

/// Every file below `root`, as paths relative to it with `/` separators, sorted.
pub fn files(root: &Path) -> Vec<String> {
    fn walk(root: &Path, folder: &Path, out: &mut Vec<String>) {
        let Ok(entries) = fs::read_dir(folder) else {
            return;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                walk(root, &path, out);
            } else if let Ok(relative) = path.strip_prefix(root) {
                out.push(relative.to_string_lossy().replace('\\', "/"));
            }
        }
    }
    let mut out = Vec::new();
    walk(root, root, &mut out);
    out.sort();
    out
}

/// The example files below `root`.
pub fn examples(root: &Path) -> Vec<String> {
    files(root)
        .into_iter()
        .filter(|f| f.ends_with(".cir"))
        .collect()
}

/// Checks the file rules E1 to E10 for every example below `root`. Returns one message
/// `<file>: <rule>: <what>` for each broken rule.
pub fn check_examples(root: &Path) -> Vec<String> {
    let mut failures = Vec::new();
    for file in files(root) {
        if file.ends_with(".cir") {
            failures.extend(
                check_example(&root.join(&file))
                    .into_iter()
                    .map(|f| format!("{file}: {f}")),
            );
        } else if file != INDEX {
            failures.push(format!("{file}: only circuits and the index belong here"));
        }
    }
    failures
}

/// The broken file rules of one example, as `<rule>: <what>`.
pub fn check_example(path: &Path) -> Vec<String> {
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(e) => return vec![format!("E1: cannot be read: {e}")],
    };
    let loaded = match load(path) {
        Ok(loaded) => loaded,
        Err(e) => return vec![format!("E1: does not load: {e}")],
    };
    let s = &loaded.document.schematic;
    let mut failures = Vec::new();
    let mut fail = |rule: &str, what: String| failures.push(format!("{rule}: {what}"));

    for warning in &loaded.warnings {
        fail("E1", format!("load warning: {warning}"));
    }
    if loaded.import_report.is_some() {
        fail("E1", "is not a RigelSpice file".to_owned());
    }
    if s.components.is_empty() || s.wires.is_empty() {
        fail("E1", "has no components or no wires".to_owned());
    }

    if to_text(s) != text {
        fail("E2", "saving the circuit gives another file".to_owned());
    }

    if let Err(e) = generate(s) {
        fail("E3", format!("no netlist: {e}"));
    }
    let connectivity = Connectivity::build(s, &text_tokens(s));
    for warning in check(s, &connectivity) {
        fail("E3", format!("pre-run warning: {warning}"));
    }

    // a drawing escapes `_` as `_{_}`
    let plain = text.to_lowercase().replace("_{_}", "_");
    for name in OTHER_PROGRAMS {
        if plain.contains(name) {
            fail("E4", format!("names {name}"));
        }
    }

    let title = s.title.trim();
    if title.is_empty() || title.eq_ignore_ascii_case("untitled") {
        fail("E5", "has no title".to_owned());
    }
    let described = s.paintings.iter().any(|p| match &p.shape {
        Shape::Text { text, .. } => !text.trim().is_empty(),
        _ => false,
    });
    if !described {
        fail("E5", "has no title and description text".to_owned());
    }

    for (rule, what) in check_script(s) {
        fail(rule, what);
    }

    for block in &s.text_blocks {
        for line in block.text.lines() {
            let first = line.split_whitespace().next().unwrap_or("");
            if first.eq_ignore_ascii_case(".include") || first.eq_ignore_ascii_case(".lib") {
                fail("E8", format!("refers to another file: {line}"));
            }
            if line.chars().count() > MAX_TEXT_LINE {
                fail(
                    "E9",
                    format!("text line over {MAX_TEXT_LINE} characters: {line}"),
                );
            }
        }
    }
    for (index, line) in text.lines().enumerate() {
        if line.contains("/home/") || line.contains("C:\\") {
            fail("E8", format!("line {}: a path of one machine", index + 1));
        }
        if !is_painting(line) && line.chars().any(|c| c != '\t' && !(' '..='~').contains(&c)) {
            fail("E10", format!("line {}: not printable ASCII", index + 1));
        }
    }
    failures
}

/// Whether a file line holds a painting or its picture data.
fn is_painting(line: &str) -> bool {
    line.strip_prefix("*@rigel ")
        .and_then(|json| serde_json::from_str::<serde_json::Value>(json).ok())
        .is_some_and(|v| v.get("p").is_some() || v.get("pd").is_some())
}

/// Rules E6 and E7: one `.control` section that only analyzes.
fn check_script(s: &Schematic) -> Vec<(&'static str, String)> {
    let mut failures = Vec::new();
    let first = |line: &str| {
        line.split_whitespace()
            .next()
            .unwrap_or("")
            .to_ascii_lowercase()
    };
    let count = |word: &str| {
        s.text_blocks
            .iter()
            .flat_map(|t| t.text.lines())
            .filter(|l| first(l) == word)
            .count()
    };
    let (controls, ends) = (count(".control"), count(".endc"));
    let section: Option<Vec<&str>> = s.text_blocks.iter().find_map(|t| {
        let lines: Vec<&str> = t.text.lines().map(str::trim).collect();
        let begin = lines.iter().position(|l| first(l) == ".control")?;
        let end = lines.iter().position(|l| first(l) == ".endc")?;
        (begin < end).then(|| lines[begin + 1..end].to_vec())
    });
    let Some(section) = section.filter(|_| controls == 1 && ends == 1) else {
        failures.push((
            "E6",
            format!(
                "needs one .control and one .endc in one text block, found {controls} and {ends}"
            ),
        ));
        return failures;
    };
    let commands: Vec<&str> = section
        .into_iter()
        .filter(|l| !l.is_empty() && !l.starts_with('*'))
        .collect();
    if commands.last().is_none_or(|l| first(l) != "quit") {
        failures.push(("E6", "the script does not end with quit".to_owned()));
    }
    for line in commands {
        let words: Vec<String> = line
            .split_whitespace()
            .map(str::to_ascii_lowercase)
            .collect();
        let forbidden = matches!(first(line).as_str(), "write" | "wrdata" | "reset" | "shell")
            || words == ["destroy", "all"]
            || line.contains('>');
        if forbidden {
            failures.push(("E7", format!("not allowed in a script: {line}")));
        }
    }
    failures
}

// ---------------------------------------------------------------- the index

/// The number of Qucs-S ngspice schematics that the index accounts for.
pub const SCHEMATICS: usize = 109;

/// Where each example comes from, and which sources have no example.
#[derive(Clone, Debug, Default)]
pub struct Pins {
    /// The source of every example, by its path relative to the examples folder.
    pub ported: BTreeMap<String, String>,
    /// The sources without an example.
    pub not_ported: Vec<String>,
}

impl Pins {
    /// Reads the form of `tests/data/examples/sources.json`.
    pub fn parse(text: &str) -> Result<Pins, String> {
        let json: Json = serde_json::from_str(text).map_err(|e| e.to_string())?;
        let source = |v: &Json| {
            v.as_str()
                .map(str::to_owned)
                .ok_or_else(|| format!("a source is not a text: {v}"))
        };
        let ported = json["ported"]
            .as_object()
            .ok_or("`ported` is not an object")?
            .iter()
            .map(|(file, v)| Ok((file.clone(), source(v)?)))
            .collect::<Result<_, String>>()?;
        let not_ported = json["not_ported"]
            .as_array()
            .ok_or("`not_ported` is not a list")?
            .iter()
            .map(source)
            .collect::<Result<_, String>>()?;
        Ok(Pins { ported, not_ported })
    }
}

/// Whether `source` has one of the three forms: a Qucs-S schematic `<path>.sch`, a prometheuscs
/// circuit `circuits/<name>.txt`, or a circuit written for RigelSpice, `rigelspice:<name>`
/// (feature 024).
fn has_a_source_form(source: &str) -> bool {
    let named = |name: &str| !name.is_empty() && !name.contains('/');
    source
        .strip_suffix(".sch")
        .is_some_and(|path| !path.is_empty())
        || source
            .strip_prefix("circuits/")
            .and_then(|rest| rest.strip_suffix(".txt"))
            .is_some_and(named)
        || source.strip_prefix("rigelspice:").is_some_and(named)
}

/// The prefixes a reason for not porting may begin with.
pub const REASONS: [&str; 4] = [
    "Missing part:",
    "No simulation:",
    "Does not simulate:",
    "License:",
];

/// The cells of the rows of the table under the heading `## <name>`, without its header.
fn table(index: &str, name: &str) -> Vec<Vec<String>> {
    let heading = format!("## {name}");
    index
        .lines()
        .skip_while(|l| l.trim() != heading)
        .skip(1)
        .take_while(|l| !l.starts_with("## "))
        .filter(|l| l.starts_with('|'))
        .skip(2)
        .map(|l| {
            l.trim()
                .trim_matches('|')
                .split('|')
                .map(|cell| cell.trim().to_owned())
                .collect()
        })
        .collect()
}

/// The file a `[name](path)` cell links to.
fn link(cell: &str) -> Option<&str> {
    cell.split_once("](")?.1.strip_suffix(')')
}

/// Checks the index rules I1 to I4 of `<root>/README.md` against the pinned sources. Returns one
/// message for each broken rule, naming the file or source.
pub fn check_index(root: &Path, pins: &Pins) -> Vec<String> {
    let index = match fs::read_to_string(root.join(INDEX)) {
        Ok(index) => index,
        Err(e) => return vec![format!("{INDEX}: I1: cannot be read: {e}")],
    };
    let ported = table(&index, "Ported");
    let omitted = table(&index, "Not ported");
    let files = examples(root);
    let mut failures = Vec::new();
    let mut sources: Vec<String> = Vec::new();
    let mut listed: Vec<&str> = Vec::new();

    for row in &ported {
        let [category, file, description, analysis, source, differences] = row.as_slice() else {
            failures.push(format!(
                "{INDEX}: I1: a Ported row needs six cells: {row:?}"
            ));
            continue;
        };
        let source = source.trim_matches('`').to_owned();
        sources.push(source.clone());
        if [category, description, analysis, differences]
            .iter()
            .any(|cell| cell.is_empty())
        {
            failures.push(format!("{INDEX}: I1: an empty cell in the row of {source}"));
        }
        let Some(file) = link(file) else {
            failures.push(format!("{INDEX}: I1: the row of {source} links no file"));
            continue;
        };
        listed.push(file);
        if !files.iter().any(|f| f == file) {
            failures.push(format!("{file}: I1: listed, but there is no such file"));
            continue;
        }
        let pinned = pins.ported.get(file);
        if pinned != Some(&source) {
            failures.push(format!(
                "{file}: I3: the row names {source}, the pinned source is {pinned:?}"
            ));
        }
    }
    for file in &files {
        let rows = listed.iter().filter(|l| *l == file).count();
        if rows != 1 {
            failures.push(format!("{file}: I1: has {rows} Ported rows instead of one"));
        }
    }

    for row in &omitted {
        let [source, reason] = row.as_slice() else {
            failures.push(format!(
                "{INDEX}: I4: a Not ported row needs two cells: {row:?}"
            ));
            continue;
        };
        let source = source.trim_matches('`');
        sources.push(source.to_owned());
        let explained = REASONS.iter().any(|prefix| {
            reason
                .strip_prefix(prefix)
                .is_some_and(|rest| !rest.trim().is_empty())
        });
        if !explained {
            failures.push(format!("{INDEX}: I4: no accepted reason for {source}"));
        }
    }

    failures.extend(check_sources(sources, pins));
    failures
}

/// Rule I2: the rows hold exactly the pinned sources, each once, and every Qucs-S schematic.
fn check_sources(mut listed: Vec<String>, pins: &Pins) -> Vec<String> {
    let fail = |what: String| format!("{INDEX}: I2: {what}");
    let mut failures = Vec::new();
    let mut pinned: Vec<&String> = pins.ported.values().chain(&pins.not_ported).collect();
    pinned.sort();
    for pair in pinned.windows(2) {
        if pair[0] == pair[1] {
            failures.push(fail(format!("{} is pinned twice", pair[0])));
        }
    }
    pinned.dedup();
    listed.sort();
    for pair in listed.windows(2) {
        if pair[0] == pair[1] {
            failures.push(fail(format!("{} has two rows", pair[0])));
        }
    }
    listed.dedup();
    for source in &listed {
        if !has_a_source_form(source) {
            failures.push(fail(format!("{source} is not a source")));
        }
        if !pinned.contains(&source) {
            failures.push(fail(format!("{source} is not pinned")));
        }
    }
    for source in &pinned {
        if !listed.contains(source) {
            failures.push(fail(format!("{source} is pinned but has no row")));
        }
    }
    let schematics = listed.iter().filter(|s| s.ends_with(".sch")).count();
    if schematics != SCHEMATICS {
        failures.push(fail(format!(
            "{schematics} Qucs-S schematics instead of {SCHEMATICS}"
        )));
    }
    failures
}
