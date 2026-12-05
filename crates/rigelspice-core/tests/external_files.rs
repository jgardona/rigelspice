//! Feature 023, US1: reading model files (contracts/model-files.md).

mod common_external;

use std::collections::HashMap;
use std::io;
use std::path::{Path, PathBuf};

use common_external::{data, read};
use rigelspice_core::external::{
    DefinitionError, DiskReader, FileReader, ModelFile, ModelFileError,
};

struct Memory(HashMap<PathBuf, Vec<u8>>);

impl FileReader for Memory {
    fn read(&self, path: &Path) -> io::Result<Vec<u8>> {
        self.0
            .get(path)
            .cloned()
            .ok_or_else(|| io::Error::from(io::ErrorKind::NotFound))
    }
}

fn memory(files: &[(&str, &str)]) -> Memory {
    Memory(
        files
            .iter()
            .map(|(name, text)| (PathBuf::from(name), text.as_bytes().to_vec()))
            .collect(),
    )
}

fn from(files: &[(&str, &str)]) -> Result<ModelFile, ModelFileError> {
    ModelFile::read(&memory(files), Path::new("a.lib"), "a.lib", None)
}

#[test]
fn parts_are_listed_with_pins_and_parameters() {
    let parts = read("two_parts.lib").parts().unwrap();
    assert_eq!(parts.len(), 2);
    assert_eq!(parts[0].name, "divider");
    assert_eq!(parts[0].pins, ["in", "out", "gnd"]);
    assert_eq!(parts[0].params, [("k".to_owned(), "1".to_owned())]);
    assert_eq!(parts[1].pins, ["a", "b"]);
}

#[test]
fn a_definition_holds_what_the_part_names_and_no_more() {
    let file = read("two_parts.lib");
    let series = file.definition("SERIES").unwrap();
    assert_eq!(series.part(), "series");
    assert!(series.lines().iter().any(|l| l.starts_with(".model rsm")));
    assert!(!series.lines().iter().any(|l| l.contains("divider")));
    let divider = file.definition("divider").unwrap();
    assert!(!divider.lines().iter().any(|l| l.contains("rsm")));
}

#[test]
fn includes_and_sections_are_expanded() {
    let definition = read("includes/main.lib").definition("top").unwrap();
    let text = definition.lines().join("\n");
    assert!(text.contains(".subckt inner"));
    assert!(text.contains("R(r=2k)"), "{text}");
    assert!(!text.contains("R(r=1k)"));
    assert!(!text.to_ascii_lowercase().contains(".include"));
}

#[test]
fn a_file_with_sections_asks_for_one() {
    let path = data("sections.lib");
    let error = ModelFile::read(&DiskReader, &path, "s", None).unwrap_err();
    let ModelFileError::NeedsSection { sections, .. } = error else {
        panic!("{error}");
    };
    assert_eq!(sections, ["typ", "max"]);
    let max = ModelFile::read(&DiskReader, &path, "s", Some("MAX")).unwrap();
    let definition = max.definition("cell").unwrap();
    assert!(definition.lines().iter().any(|l| l.ends_with("4k")));
    let none = ModelFile::read(&DiskReader, &path, "s", Some("min"));
    assert!(matches!(none, Err(ModelFileError::NoSection { .. })));
}

#[test]
fn latin_1_and_windows_line_ends_are_read() {
    let definition = read("latin1.lib").definition("latin").unwrap();
    assert_eq!(definition.lines()[1], "C1 a b 1u");
}

#[test]
fn commands_are_never_copied() {
    let file = read("unsafe.lib");
    assert!(file.dropped().iter().any(|l| l.contains("shell")));
    let definition = file.definition("bad").unwrap();
    assert!(!definition.lines().iter().any(|l| l.contains("shell")));
}

#[test]
fn content_that_runs_programs_or_reads_files_is_refused() {
    for kind in ["d_process", "D_COSIM", "filesource", "table2d", "d_state"] {
        let text = format!(".subckt p a b\nA1 a b m\n.model m {kind}(x=\"y\")\n.ends\n");
        let error = from(&[("a.lib", &text)])
            .unwrap()
            .definition("p")
            .unwrap_err();
        assert!(matches!(error, DefinitionError::Refused { .. }), "{kind}");
    }
}

#[test]
fn every_error_names_the_file() {
    let cases: [(&[(&str, &str)], &str); 5] = [
        (&[], "cannot read a.lib"),
        (&[("a.lib", ".model d1 D\n")], "External"),
        (&[("a.lib", ".subckt p a b\nR1 a b 1\n")], "not closed"),
        (&[("a.lib", ".include a.lib\n")], "includes itself"),
        (&[("a.lib", "$CDNENCSTART\nxyz\n")], "encrypted"),
    ];
    for (files, expected) in cases {
        let message = match from(files) {
            Ok(file) => file.parts().unwrap_err().to_string(),
            Err(e) => e.to_string(),
        };
        assert!(message.contains("a.lib"), "{message}");
        assert!(message.contains(expected), "{message}");
    }
}

#[test]
fn deep_and_large_files_are_refused() {
    let chain: Vec<(String, String)> = (0..13)
        .map(|i| (format!("f{i}"), format!(".include f{}\n", i + 1)))
        .collect();
    let files: Vec<(&str, &str)> = chain
        .iter()
        .map(|(a, b)| (a.as_str(), b.as_str()))
        .collect();
    let deep = ModelFile::read(&memory(&files), Path::new("f0"), "f0", None);
    assert!(matches!(deep, Err(ModelFileError::TooDeep(_))));
    let large = "* x\n".repeat(5 * 1024 * 1024);
    assert!(matches!(
        from(&[("a.lib", &large)]),
        Err(ModelFileError::TooLarge(_))
    ));
}

#[test]
fn a_netlist_file_becomes_a_block_over_chosen_nodes() {
    let file = read("block.cir");
    assert_eq!(file.nodes(), ["in", "out"]);
    assert!(file.dropped().iter().any(|l| l.starts_with(".tran")));
    let block = file.block(&["out".to_owned(), "in".to_owned()]).unwrap();
    assert_eq!(block.pins(), ["out", "in"]);
    assert_eq!(block.part(), "block");
    assert!(file.block(&[]).is_err());
    assert!(file.block(&["0".to_owned()]).is_err());
}

#[test]
fn the_title_of_a_netlist_file_is_not_part_of_the_block() {
    let file = read("titled.cir");
    assert_eq!(file.nodes(), ["in", "out", "ref"]);
    let block = file.block(&file.nodes()).unwrap();
    assert!(!block.lines().iter().any(|l| l.contains("untitled")));

    // A title of several words that starts with an element letter offers no terminals.
    let file = from(&[("a.lib", "My divider of two\r\nR1 in out 1k\r\n")]).unwrap();
    assert_eq!(file.nodes(), ["in", "out"]);
}

#[test]
fn only_a_title_line_is_left_out() {
    // After a blank or comment line, an element is content.
    for first in ["\n", "* title\n"] {
        let file = from(&[("a.lib", &format!("{first}R1 in out 1k\n"))]).unwrap();
        assert_eq!(file.nodes(), ["in", "out"], "{first:?}");
    }
    // A directive on the first line is kept.
    let file = from(&[("a.lib", ".subckt cell a b\nR1 a b 1k\n.ends\n")]).unwrap();
    assert_eq!(file.parts().unwrap().len(), 1);
    // An included file has no title.
    let file = from(&[
        ("a.lib", "* top\n.include b.cir\n"),
        ("b.cir", "R1 in out 1k\n"),
    ])
    .unwrap();
    assert_eq!(file.nodes(), ["in", "out"]);
}
