//! Feature 036, US2: the bundled model library as files, without ngspice
//! (contracts/bundled-library.md).

#[path = "common/kicad.rs"]
mod kicad;
// The reader of the maintainer tool; each test file uses only a part of it.
#[allow(dead_code)]
#[path = "../examples/kicad_library/toplevel.rs"]
mod toplevel;

use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::fs;

use kicad::{files, header, models, report};
use rigelspice_core::external::{DiskReader, ModelFile};

const CATEGORIES: [&str; 12] = [
    "Diodes",
    "Bipolar Transistors",
    "MOSFETs",
    "JFETs",
    "Op-Amps",
    "Comparators",
    "Timers",
    "Voltage Regulators",
    "Optocouplers",
    "Digital Logic",
    "Thyristors and Switches",
    "Other",
];

/// (category, source, mode) of a bundled file, from its folder and header.
type Key = (String, String, String);

#[test]
fn every_bundled_file_reads_and_holds_its_bundled_parts() {
    let mut in_files: BTreeMap<Key, BTreeSet<String>> = BTreeMap::new();
    for path in files() {
        let shown = path.display().to_string();
        let text = fs::read_to_string(&path).expect("UTF-8");
        assert!(
            text.starts_with("* RigelSpice model library (feature 036): generated, do not edit.\n"),
            "{shown}"
        );
        for label in ["Source revision", "Verified", "Corrections"] {
            assert!(
                text.lines().any(|l| l.starts_with(&format!("* {label}:"))),
                "{shown}: no {label}"
            );
        }
        assert!(
            text.contains("* ---- notice of the source file, unchanged ----\n"),
            "{shown}"
        );
        assert!(!text.contains('\r'), "{shown}");
        let source = header(&text, "Source")
            .and_then(|s| {
                s.strip_prefix("KiCad SPICE Library, Models/")
                    .map(str::to_owned)
            })
            .unwrap_or_else(|| panic!("{shown}: no source"));
        let mode = header(&text, "Compatibility mode").expect("mode line");
        let mode = if mode == "none" { String::new() } else { mode };
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        assert_eq!(
            name.ends_with(&format!(" ({mode}).lib")),
            !mode.is_empty(),
            "{shown}: the file name states the mode"
        );
        let category = path
            .parent()
            .and_then(|p| p.file_name())
            .unwrap()
            .to_string_lossy()
            .into_owned();
        assert!(CATEGORIES.contains(&category.as_str()), "{shown}");
        let file = ModelFile::read(&DiskReader, &path, &shown, None)
            .unwrap_or_else(|e| panic!("{shown}: {e}"));
        let mut names: BTreeSet<String> = file
            .parts()
            .unwrap_or_default()
            .into_iter()
            .map(|p| p.name.to_ascii_lowercase())
            .collect();
        names.extend(
            toplevel::top_level(&file, &text)
                .models
                .into_iter()
                .map(|m| m.name.to_ascii_lowercase()),
        );
        assert!(!names.is_empty(), "{shown}: no part");
        let previous = in_files.insert((category, source, mode), names);
        assert!(
            previous.is_none(),
            "{shown}: two files for one source, category and mode"
        );
    }
    let mut bundled: BTreeMap<Key, BTreeSet<String>> = BTreeMap::new();
    for r in report().into_iter().filter(|r| r.outcome == "bundled") {
        bundled
            .entry((r.category, r.source, r.mode))
            .or_default()
            .insert(r.part.to_ascii_lowercase());
    }
    assert_eq!(
        in_files.keys().collect::<Vec<_>>(),
        bundled.keys().collect::<Vec<_>>(),
        "one file per (category, source, mode) of the report"
    );
    for (key, parts) in &bundled {
        let missing: Vec<_> = parts.difference(&in_files[key]).collect();
        assert!(missing.is_empty(), "{key:?}: {missing:?} not in the file");
    }
}

#[test]
fn bundled_files_hold_only_definitions() {
    let forbidden = [
        ".control", ".endc", ".include", ".inc", ".lib", ".tran", ".ac", ".dc", ".op", ".noise",
        ".end", ".exec",
    ];
    for path in files() {
        let text = fs::read_to_string(&path).unwrap();
        for line in text.lines() {
            let first = line
                .split_whitespace()
                .next()
                .unwrap_or("")
                .to_ascii_lowercase();
            assert!(
                !forbidden.contains(&first.as_str()),
                "{}: {line}",
                path.display()
            );
        }
    }
}

#[test]
fn the_report_lists_each_part_once_with_an_outcome() {
    let rows = report();
    assert!(rows.len() > 1000, "the whole source library is listed");
    let mut seen = HashSet::new();
    // A name defined again in the same file has a row of its own, with that reason.
    for r in rows.iter().filter(|r| r.reason != "duplicate within file") {
        assert!(
            seen.insert((r.source.clone(), r.part.clone(), r.kind.clone())),
            "twice: {r:?}"
        );
        assert!(
            ["subckt", "model", "file"].contains(&r.kind.as_str()),
            "{r:?}"
        );
        match r.outcome.as_str() {
            "bundled" => {
                assert!(CATEGORIES.contains(&r.category.as_str()), "{r:?}");
                assert!(models().join(&r.category).is_dir(), "{r:?}");
                assert!(r.reason.is_empty(), "{r:?}");
            }
            "excluded" => assert!(!r.reason.is_empty(), "{r:?}"),
            other => panic!("outcome {other}"),
        }
    }
}

#[test]
fn the_readme_names_the_origin_and_the_approval() {
    let text = fs::read_to_string(models().join("README.md")).unwrap();
    assert!(text.contains("KiCad SPICE Library"));
    assert!(text.contains("maintainer approved"));
    assert!(text.contains("ngspice-47"));
    assert!(text.contains("REPORT.csv"));
}
