//! The top-level `.model`, `.param` and `.func` lines of a model file (feature 036, research R2).
//!
//! They are read through the public `ModelFile::block`, which hands back the whole file as RigelSpice
//! parsed it: includes expanded, continuation lines joined, comments and commands left out. A file
//! that holds refused content has no block, so its text is read here instead. The tests include
//! this file too, so the core library needs no code for the maintainer tool.

use rigelspice_core::external::{DefinitionError, ModelFile};

/// XSPICE model types that the SPICE library device refuses (feature 023, research R5).
pub const REFUSED_TYPES: [&str; 7] = [
    "d_process",
    "d_cosim",
    "d_source",
    "d_state",
    "filesource",
    "table2d",
    "table3d",
];

/// A top-level `.model`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TopModel {
    /// The model name.
    pub name: String,
    /// The device type, lower-cased: `d`, `npn`, `vdmos`, …
    pub device_type: String,
    /// The whole `.model` line, continuations joined.
    pub line: String,
    /// Why the model may not be copied, when it may not.
    pub refused: Option<String>,
}

/// The top-level lines that are not sub-circuits.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TopLevel {
    /// The `.model` lines, in file order.
    pub models: Vec<TopModel>,
    /// The `.param` and `.func` lines, in file order; the SPICE library device copies them with
    /// every part.
    pub globals: Vec<String>,
}

fn first_word(line: &str) -> String {
    line.split_whitespace()
        .next()
        .unwrap_or("")
        .to_ascii_lowercase()
}

/// The name and device type of a `.model` line.
fn model_head(line: &str) -> Option<(String, String)> {
    let mut w = line.split_whitespace().skip(1);
    let name_word = w.next()?;
    let name = name_word.split('(').next().unwrap_or(name_word).to_owned();
    let rest: Vec<&str> = w.collect();
    let device_type = rest
        .join(" ")
        .split(|c: char| c.is_whitespace() || c == '(')
        .find(|t| !t.is_empty())
        .unwrap_or("")
        .to_ascii_lowercase();
    Some((name, device_type))
}

/// The top-level lines of logical lines in which sub-circuits stand as `.subckt` … `.ends`.
fn from_lines<'a>(lines: impl IntoIterator<Item = &'a String>) -> TopLevel {
    let mut out = TopLevel::default();
    let mut depth = 0usize;
    let mut control = false;
    for line in lines {
        let first = first_word(line);
        if control {
            control = first != ".endc";
            continue;
        }
        match first.as_str() {
            ".control" => control = true,
            ".subckt" => depth += 1,
            ".ends" => depth = depth.saturating_sub(1),
            ".model" if depth == 0 => {
                if let Some((name, device_type)) = model_head(line) {
                    let refused = REFUSED_TYPES.contains(&device_type.as_str()).then(|| {
                        format!(
                            "it uses a '{device_type}' model, which runs programs or reads further files"
                        )
                    });
                    out.models.push(TopModel {
                        name,
                        device_type,
                        line: line.clone(),
                        refused,
                    });
                }
            }
            ".param" | ".func" if depth == 0 => out.globals.push(line.clone()),
            _ => {}
        }
    }
    out
}

/// Logical lines of a file's text: `+` lines joined to the line before, comment lines and inline
/// `;` and `$ ` comments left out.
fn logical(text: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for raw in text.lines() {
        let mut line = raw;
        for mark in [";", "$ "] {
            if let Some(at) = line.find(mark) {
                line = &line[..at];
            }
        }
        let line = line.trim_end();
        let t = line.trim_start();
        if t.is_empty() || t.starts_with('*') {
            continue;
        }
        match (t.strip_prefix('+'), out.last_mut()) {
            (Some(more), Some(last)) => {
                last.push(' ');
                last.push_str(more.trim());
            }
            _ => out.push(t.to_owned()),
        }
    }
    out
}

/// The top-level `.model`, `.param` and `.func` lines of `file`, whose text is `text`.
pub fn top_level(file: &ModelFile, text: &str) -> TopLevel {
    match file.block(&["rsn_probe".to_owned()]) {
        // The block wraps the file in one `.subckt` … `.ends`; what stands between is the file.
        Ok(block) => {
            let lines = block.lines();
            from_lines(lines.iter().skip(1).take(lines.len().saturating_sub(2)))
        }
        Err(DefinitionError::Refused { .. }) => from_lines(&logical(text)),
        Err(_) => TopLevel::default(),
    }
}

#[cfg(test)]
mod tests {
    use std::io;
    use std::path::Path;

    use rigelspice_core::external::FileReader;

    use super::*;

    struct One(&'static str);

    impl FileReader for One {
        fn read(&self, _: &Path) -> io::Result<Vec<u8>> {
            Ok(self.0.as_bytes().to_vec())
        }
    }

    fn read(text: &'static str) -> TopLevel {
        let file = ModelFile::read(&One(text), Path::new("a.lib"), "a.lib", None).unwrap();
        top_level(&file, text)
    }

    #[test]
    fn top_level_models_come_with_their_type_and_joined_line() {
        let t = read("* diodes\n.model 1N4148 D(Is=2.52n\n+ Rs=.568)\n.MODEL Q1 NPN (BF=100)\n");
        let found: Vec<_> = t
            .models
            .iter()
            .map(|m| (m.name.as_str(), m.device_type.as_str()))
            .collect();
        assert_eq!(found, [("1N4148", "d"), ("Q1", "npn")]);
        assert!(t.models[0].line.contains("Is=2.52n") && t.models[0].line.contains("Rs=.568"));
        assert!(t.models.iter().all(|m| m.refused.is_none()));
    }

    #[test]
    fn models_and_params_inside_a_subcircuit_are_not_top_level() {
        let t = read(
            ".param k=2\n.subckt p a b\n.param inner=1\nD1 a b dm\n.model dm D\n.ends\n\
             .model top PNP\n.func f(x) {x*k}\n",
        );
        assert_eq!(t.models.len(), 1);
        assert_eq!(t.models[0].name, "top");
        assert_eq!(t.globals, [".param k=2", ".func f(x) {x*k}"]);
    }

    #[test]
    fn a_file_with_refused_content_is_read_from_its_text() {
        let t = read(
            "* x\n.model ok D(Is=1n\n+ N=1) ; note\n.model src d_source(input_file=\"x\")\n\
             .control\n.model hidden D\n.endc\n",
        );
        let names: Vec<_> = t.models.iter().map(|m| m.name.as_str()).collect();
        assert_eq!(names, ["ok", "src"]);
        assert_eq!(t.models[0].line, ".model ok D(Is=1n N=1)");
        assert!(t.models[0].refused.is_none());
        assert!(t.models[1].refused.is_some());
    }

    #[test]
    fn a_file_without_models_has_none() {
        assert_eq!(read("* nothing\n"), TopLevel::default());
    }
}
