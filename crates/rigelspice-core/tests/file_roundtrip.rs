//! File format reader and writer through the filesystem (contracts/file-format.md, SC-003).

mod common;

use common::TempDir;
use rigelspice_core::document::Document;
use rigelspice_core::document::format::FormatError;
use rigelspice_core::document::io::{DocumentIoError, load, save};
use rigelspice_core::geometry::{GridPoint, Orientation, Rotation};
use rigelspice_core::schematic::edit::{
    add_junction, add_label, add_text_block, add_wire, place_component, set_param,
};
use rigelspice_core::schematic::{ComponentKind, NodeName, Schematic, TextOrigin};
use rigelspice_core::units::Value;

fn p(x: i32, y: i32) -> GridPoint {
    GridPoint::new(x, y)
}

/// A schematic with every kind, wires, junctions, labels and two text blocks.
fn full_schematic() -> Schematic {
    let mut s = Schematic::new("every kind");
    let mut x = 0;
    for kind in ComponentKind::ALL {
        let id = place_component(
            &mut s,
            kind,
            p(x, 0),
            Orientation {
                rotation: if x % 20 == 0 {
                    Rotation::R0
                } else {
                    Rotation::R270
                },
                mirrored: x % 30 == 0,
            },
        );
        if kind == ComponentKind::CurrentSwitch {
            set_param(&mut s, id, "control", Value::new("V1"));
        }
        if kind == ComponentKind::Capacitor {
            set_param(&mut s, id, "ic", Value::new("0.5"));
        }
        x += 10;
    }
    add_wire(&mut s, &[p(-2, 0), p(-2, -5), p(8, -5), p(8, 0)]).unwrap();
    add_junction(&mut s, p(3, -5));
    add_label(&mut s, p(8, -5), NodeName::new("top").unwrap());
    add_text_block(
        &mut s,
        p(0, 15),
        ".param rval=2k\n.tran 10u 1m",
        TextOrigin::User,
    );
    add_text_block(
        &mut s,
        p(0, 25),
        "* kept\n.options reltol=1e-4",
        TextOrigin::Imported,
    );
    s
}

fn saved(dir: &TempDir, name: &str, s: Schematic) -> std::path::PathBuf {
    let path = dir.path().join(name);
    let mut doc = Document::from_loaded(s, None);
    save(&mut doc, &path).unwrap();
    assert!(!doc.is_dirty());
    path
}

#[test]
fn save_then_load_restores_the_schematic() {
    let dir = TempDir::new("roundtrip");
    let original = full_schematic();
    let path = saved(&dir, "full.cir", original.clone());
    let outcome = load(&path).unwrap();
    assert!(outcome.warnings.is_empty(), "{:?}", outcome.warnings);
    assert!(outcome.import_report.is_none());
    assert!(original.content_eq(&outcome.document.schematic));
    assert_eq!(outcome.document.path(), Some(path.as_path()));
    assert!(!outcome.document.is_dirty());
}

fn edit_file(path: &std::path::Path, f: impl FnOnce(String) -> String) {
    let text = std::fs::read_to_string(path).unwrap();
    std::fs::write(path, f(text)).unwrap();
}

#[test]
fn hand_edited_values_and_unannotated_elements() {
    let dir = TempDir::new("handedit");
    let path = saved(&dir, "edit.cir", full_schematic());
    edit_file(&path, |text| {
        let mut out: Vec<String> = text
            .lines()
            .map(|l| {
                if l.starts_with("R1 ") {
                    let mut parts: Vec<&str> = l.split_whitespace().collect();
                    parts[3] = "2k";
                    parts.join(" ")
                } else {
                    l.to_owned()
                }
            })
            .collect();
        let end = out.len() - 1;
        out.insert(end, "R7 x y 3k".to_owned());
        out.join("\n")
    });
    let outcome = load(&path).unwrap();
    let s = &outcome.document.schematic;
    assert_eq!(
        s.component_by_designator("R1")
            .unwrap()
            .params
            .get("r")
            .unwrap()
            .as_str(),
        "2k"
    );
    let r7 = s.component_by_designator("R7").unwrap();
    assert_eq!(r7.params.get("r").unwrap().as_str(), "3k");
    assert!(
        outcome
            .warnings
            .iter()
            .any(|w| w.message.contains("arranged automatically"))
    );
}

#[test]
fn placement_without_element_is_dropped_with_warning() {
    let dir = TempDir::new("drop");
    let path = saved(&dir, "drop.cir", full_schematic());
    edit_file(&path, |text| {
        text.lines()
            .filter(|l| !l.starts_with("L1 "))
            .collect::<Vec<_>>()
            .join("\n")
    });
    let outcome = load(&path).unwrap();
    assert!(
        outcome
            .document
            .schematic
            .component_by_designator("L1")
            .is_none()
    );
    let w = outcome
        .warnings
        .iter()
        .find(|w| w.message.contains("'l1'"))
        .expect("warning");
    assert!(w.line_no.is_some());
}

#[test]
fn newer_version_is_rejected_naming_it() {
    let dir = TempDir::new("version");
    let path = dir.path().join("v99.cir");
    std::fs::write(
        &path,
        "t\n*@rigel {\"format\":\"rigelspice\",\"version\":99}\n.end\n",
    )
    .unwrap();
    let err = load(&path).unwrap_err();
    assert_eq!(
        err,
        DocumentIoError::Format {
            path: path.clone(),
            source: FormatError::UnsupportedVersion { found: 99 }
        }
    );
    assert!(err.to_string().contains("99"));
    assert!(err.to_string().contains("v99.cir"));
}

#[test]
fn malformed_and_unknown_annotations() {
    let dir = TempDir::new("malformed");
    let path = saved(&dir, "m.cir", full_schematic());
    edit_file(&path, |text| {
        let mut lines: Vec<String> = text.lines().map(str::to_owned).collect();
        lines.insert(2, "*@rigel {\"c\": broken".to_owned());
        lines.insert(3, "*@rigel {\"hologram\":[1,2,3]}".to_owned());
        lines.join("\n")
    });
    let outcome = load(&path).unwrap();
    assert_eq!(outcome.warnings.len(), 1, "{:?}", outcome.warnings);
    assert_eq!(outcome.warnings[0].line_no, Some(3));
    assert!(full_schematic().content_eq(&outcome.document.schematic));
}

#[cfg(unix)]
#[test]
fn failed_save_keeps_original_and_dirty_flag() {
    use std::os::unix::fs::PermissionsExt;
    let dir = TempDir::new("readonly");
    let sub = dir.path().join("locked");
    std::fs::create_dir(&sub).unwrap();
    let source_dir = TempDir::new("source");
    let path = saved(&source_dir, "x.cir", Schematic::new("x"));
    let target = sub.join("x.cir");
    std::fs::copy(&path, &target).unwrap();
    let before = std::fs::read_to_string(&target).unwrap();
    std::fs::set_permissions(&sub, std::fs::Permissions::from_mode(0o555)).unwrap();

    let mut doc = Document::from_loaded(full_schematic(), Some(target.clone()));
    doc.apply(|s| s.title = "changed".to_owned());
    let result = save(&mut doc, &target);
    std::fs::set_permissions(&sub, std::fs::Permissions::from_mode(0o755)).unwrap();

    let err = result.expect_err("saving into a read-only directory must fail");
    assert!(err.to_string().contains("x.cir"));
    assert!(doc.is_dirty());
    assert_eq!(std::fs::read_to_string(&target).unwrap(), before);
}

#[test]
fn paths_with_spaces_and_non_ascii() {
    let dir = TempDir::new("ação dir");
    let path = saved(&dir, "circuito teste.cir", full_schematic());
    let outcome = load(&path).unwrap();
    assert!(full_schematic().content_eq(&outcome.document.schematic));
}

#[test]
fn not_utf8_and_missing_files() {
    let dir = TempDir::new("bad");
    let path = dir.path().join("bin.cir");
    std::fs::write(&path, [0xff, 0xfe, 0x00]).unwrap();
    assert!(matches!(load(&path), Err(DocumentIoError::NotUtf8 { .. })));
    assert!(matches!(
        load(&dir.path().join("missing.cir")),
        Err(DocumentIoError::Io { .. })
    ));
}
