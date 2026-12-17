//! The parts of the source library (data-model.md, "Source part").

use std::collections::{BTreeMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};

use rigelspice_core::external::{DefinitionError, DiskReader, ModelFile};

/// What a part is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Shape {
    /// A `.subckt` with its pins.
    Subcircuit { pins: Vec<String> },
    /// A `.model` with its device type, lower-cased.
    Model { device_type: String },
}

impl Shape {
    /// The kind written in the report.
    pub fn kind(&self) -> &'static str {
        match self {
            Shape::Subcircuit { .. } => "subckt",
            Shape::Model { .. } => "model",
        }
    }
}

/// One definition of the source library and the lines it needs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SourcePart {
    /// The file, relative to `Models/`, with `/` separators.
    pub source: String,
    pub name: String,
    pub shape: Shape,
    /// What RigelSpice copies for the part.
    pub lines: Vec<String>,
    /// The comment lines just above the part in the file.
    pub comments: String,
    /// The position of the part in its file.
    pub order: usize,
}

/// A part, or a file, that is excluded before any simulation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rejected {
    pub source: String,
    /// Empty for a whole file.
    pub name: String,
    /// `subckt`, `model` or `file`.
    pub kind: &'static str,
    pub reason: String,
}

/// What the scan found.
#[derive(Debug, Default)]
pub struct Scan {
    pub parts: Vec<SourcePart>,
    pub rejected: Vec<Rejected>,
    /// The leading comment lines of each file that has a part.
    pub notices: BTreeMap<String, Vec<String>>,
}

/// Entries of `excluded.txt`: whole files and single parts (`path:part`).
#[derive(Debug, Default)]
pub struct Exclusions {
    files: BTreeMap<String, String>,
    parts: BTreeMap<(String, String), String>,
}

impl Exclusions {
    /// Reads the text of `excluded.txt`.
    pub fn parse(text: &str) -> Self {
        let mut out = Self::default();
        for line in text.lines() {
            let (entry, reason) = line.split_once('#').unwrap_or((line, ""));
            let entry = entry.trim();
            if entry.is_empty() {
                continue;
            }
            let reason = format!("excluded by maintainer: {}", reason.trim());
            match entry.rsplit_once(':') {
                Some((file, part)) if !part.contains('/') => {
                    out.parts
                        .insert((file.to_owned(), part.to_ascii_lowercase()), reason);
                }
                _ => {
                    out.files.insert(entry.to_owned(), reason);
                }
            }
        }
        out
    }

    fn file(&self, source: &str) -> Option<&String> {
        self.files.get(source)
    }

    fn part(&self, source: &str, name: &str) -> Option<&String> {
        self.parts
            .get(&(source.to_owned(), name.to_ascii_lowercase()))
    }
}

/// Text as UTF-8, or else as Latin-1 (feature 023, research R4), with every line end written `\n`:
/// some source files end lines with `\r\n` or a lone `\r`.
pub fn decode(bytes: &[u8]) -> String {
    let text = match std::str::from_utf8(bytes) {
        Ok(text) => text.to_owned(),
        Err(_) => bytes.iter().map(|&b| char::from(b)).collect(),
    };
    text.replace("\r\n", "\n").replace('\r', "\n")
}

fn is_comment(line: &str) -> bool {
    let t = line.trim_start();
    t.starts_with('*') || t.starts_with(';')
}

/// The comment lines at the top of a file, up to its first other line; blank lines kept inside.
pub fn notice(text: &str) -> Vec<String> {
    let mut out: Vec<String> = text
        .lines()
        .take_while(|l| l.trim().is_empty() || is_comment(l))
        .map(|l| l.trim_end().to_owned())
        .collect();
    while out.last().is_some_and(|l| l.is_empty()) {
        out.pop();
    }
    while out.first().is_some_and(|l| l.is_empty()) {
        out.remove(0);
    }
    out
}

/// The comment lines just above the first `.subckt` or `.model` line of `name`.
fn comments_above(lines: &[&str], name: &str) -> String {
    let head = lines.iter().position(|l| {
        let mut w = l.split_whitespace();
        let first = w.next().unwrap_or("").to_ascii_lowercase();
        (first == ".subckt" || first == ".model")
            && w.next()
                .and_then(|n| n.split('(').next())
                .is_some_and(|n| n.eq_ignore_ascii_case(name))
    });
    let Some(head) = head else {
        return String::new();
    };
    let above: Vec<&str> = lines[..head]
        .iter()
        .rev()
        .take_while(|l| is_comment(l) || l.trim().is_empty())
        .take(16)
        .copied()
        .collect();
    above.into_iter().rev().collect::<Vec<_>>().join("\n")
}

/// Whether a name can stand on a netlist line (research R6).
pub fn usable_name(name: &str) -> bool {
    !name.is_empty() && !name.contains(|c: char| c.is_whitespace() || "=(),".contains(c))
}

/// Every file below `root`, sorted.
pub fn files(root: &Path) -> Vec<PathBuf> {
    fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
        let Ok(entries) = fs::read_dir(dir) else {
            return;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                walk(&path, out);
            } else if path.is_file() {
                out.push(path);
            }
        }
    }
    let mut out = Vec::new();
    walk(root, &mut out);
    out.sort();
    out
}

/// The path of `file` below `root`, with `/` separators.
pub fn relative(root: &Path, file: &Path) -> String {
    file.strip_prefix(root)
        .unwrap_or(file)
        .components()
        .map(|c| c.as_os_str().to_string_lossy().into_owned())
        .collect::<Vec<_>>()
        .join("/")
}

/// Lists the parts of one file.
pub fn scan_file(root: &Path, path: &Path, exclusions: &Exclusions, scan: &mut Scan) {
    let source = relative(root, path);
    let file_row = |reason: String| Rejected {
        source: source.clone(),
        name: String::new(),
        kind: "file",
        reason,
    };
    if let Some(reason) = exclusions.file(&source) {
        scan.rejected.push(file_row(reason.clone()));
        return;
    }
    let file = match ModelFile::read(&DiskReader, path, &source, None) {
        Ok(file) => file,
        Err(e) => {
            scan.rejected.push(file_row(format!("cannot be read: {e}")));
            return;
        }
    };
    let raw = fs::read(path).map(|b| decode(&b)).unwrap_or_default();
    let raw_lines: Vec<&str> = raw.lines().collect();
    let subcircuits = file.parts().unwrap_or_default();
    let top = crate::toplevel::top_level(&file, &raw);
    let models = top.models;
    if subcircuits.is_empty() && models.is_empty() {
        scan.rejected.push(file_row("no part".to_owned()));
        return;
    }
    scan.notices.insert(source.clone(), notice(&raw));
    let globals = top.globals;
    let mut seen: HashSet<(&'static str, String)> = HashSet::new();
    let mut order = 0;
    let mut add =
        |scan: &mut Scan, name: &str, shape: Shape, lines: Result<Vec<String>, String>| {
            order += 1;
            let kind = shape.kind();
            let reject = |reason: String| Rejected {
                source: source.clone(),
                name: name.to_owned(),
                kind,
                reason,
            };
            if !seen.insert((kind, name.to_ascii_lowercase())) {
                scan.rejected
                    .push(reject("duplicate within file".to_owned()));
                return;
            }
            if let Some(reason) = exclusions.part(&source, name) {
                scan.rejected.push(reject(reason.clone()));
                return;
            }
            if !usable_name(name) {
                scan.rejected.push(reject("unusable name".to_owned()));
                return;
            }
            match lines {
                Ok(lines) => scan.parts.push(SourcePart {
                    source: source.clone(),
                    name: name.to_owned(),
                    shape,
                    lines,
                    comments: comments_above(&raw_lines, name),
                    order,
                }),
                Err(reason) => scan.rejected.push(reject(reason)),
            }
        };
    for part in &subcircuits {
        let lines = match file.definition(&part.name) {
            Ok(def) => Ok(def.lines().to_vec()),
            Err(DefinitionError::Refused { reason, .. }) => {
                Err(format!("refused content: {reason}"))
            }
            Err(e) => Err(format!("cannot be copied: {e}")),
        };
        let shape = Shape::Subcircuit {
            pins: part.pins.clone(),
        };
        add(scan, &part.name, shape, lines);
    }
    for model in &models {
        let lines = match &model.refused {
            Some(reason) => Err(format!("refused content: {reason}")),
            None => Ok(globals
                .iter()
                .cloned()
                .chain([model.line.clone()])
                .collect()),
        };
        let shape = Shape::Model {
            device_type: model.device_type.clone(),
        };
        add(scan, &model.name, shape, lines);
    }
}

/// Lists the parts of every file below `root`.
pub fn scan(root: &Path, exclusions: &Exclusions) -> Scan {
    let mut out = Scan::default();
    for path in files(root) {
        scan_file(root, &path, exclusions, &mut out);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp(files: &[(&str, &str)]) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "kicad-scan-{}-{}",
            std::process::id(),
            files.len() * 1000 + files.iter().map(|f| f.1.len()).sum::<usize>()
        ));
        let _ = fs::remove_dir_all(&dir);
        for (name, text) in files {
            let path = dir.join(name);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, text).unwrap();
        }
        dir
    }

    const FILE: &str = "* (C) Maker 2001\n* all rights reserved\n\n.param k=2\n\
        * dual op amp\n.subckt AMP in out vcc\nR1 in out {k}\nD1 out vcc dm\n.ends\n\
        .model dm D(Is=1n)\n.subckt AMP a b c\n.ends\n.control\nshell rm -rf x\n.endc\n";

    #[test]
    fn parts_come_with_source_lines_comments_and_the_notice() {
        let root = temp(&[("Op/a.lib", FILE), ("Op/readme.txt", "just text\n")]);
        let scan = scan(&root, &Exclusions::default());
        let names: Vec<_> = scan
            .parts
            .iter()
            .map(|p| (p.name.as_str(), p.shape.kind()))
            .collect();
        assert_eq!(names, [("AMP", "subckt"), ("dm", "model")]);
        let amp = &scan.parts[0];
        assert_eq!(amp.source, "Op/a.lib");
        assert_eq!(
            amp.shape,
            Shape::Subcircuit {
                pins: vec!["in".into(), "out".into(), "vcc".into()]
            }
        );
        assert!(amp.lines.iter().any(|l| l == ".param k=2"));
        assert!(amp.lines.iter().any(|l| l.starts_with(".model dm")));
        assert_eq!(amp.comments, "* dual op amp");
        assert_eq!(scan.parts[1].lines, [".param k=2", ".model dm D(Is=1n)"]);
        assert_eq!(
            scan.notices["Op/a.lib"],
            ["* (C) Maker 2001", "* all rights reserved"]
        );
        assert!(
            scan.parts
                .iter()
                .flat_map(|p| &p.lines)
                .all(|l| !l.contains("shell"))
        );
        let dup = scan.rejected.iter().find(|r| r.name == "AMP").unwrap();
        assert_eq!(dup.reason, "duplicate within file");
        let text = scan
            .rejected
            .iter()
            .find(|r| r.source == "Op/readme.txt")
            .unwrap();
        assert_eq!((text.kind, text.reason.as_str()), ("file", "no part"));
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn maintainer_exclusions_apply_to_files_and_parts() {
        let root = temp(&[("Op/a.lib", FILE), ("Op/b.lib", ".model q1 NPN\n")]);
        let ex = Exclusions::parse("# header\nOp/b.lib # owner asked\nOp/a.lib:dm  # wrong\n\n");
        let scan = scan(&root, &ex);
        assert_eq!(scan.parts.len(), 1);
        let reasons: Vec<_> = scan
            .rejected
            .iter()
            .map(|r| (r.name.as_str(), r.reason.as_str()))
            .collect();
        assert!(reasons.contains(&("dm", "excluded by maintainer: wrong")));
        assert!(reasons.contains(&("", "excluded by maintainer: owner asked")));
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn names_that_break_a_netlist_line_are_unusable() {
        assert!(usable_name("LM358/NS"));
        for bad in ["", "a b", "a=b", "f(x)", "a,b"] {
            assert!(!usable_name(bad), "{bad}");
        }
    }

    #[test]
    fn latin1_text_is_decoded() {
        assert_eq!(decode(&[0x2a, 0xb5]), "*µ");
        assert_eq!(decode("µ".as_bytes()), "µ");
        assert_eq!(decode(b"* a\r\n* b\r* c\n"), "* a\n* b\n* c\n");
    }
}
