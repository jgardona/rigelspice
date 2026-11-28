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
use rigelspice_core::schematic::{
    ComponentKind, Designator, ModelName, NodeName, PwlPoint, Schematic, TextOrigin,
};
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

    // Feature 002 (T087): the other model choice, an exposed bulk, edited points, an expression
    // and a kept sense name.
    let y = 60;
    let d = place_component(
        &mut s,
        ComponentKind::Diode,
        p(0, y),
        Orientation::default(),
    );
    s.component_mut(d)
        .unwrap()
        .params
        .set_external_model(Some(ModelName::new("dpart").unwrap()));
    let m = place_component(
        &mut s,
        ComponentKind::Pmos,
        p(10, y),
        Orientation::default(),
    );
    s.component_mut(m).unwrap().params.set_bulk_exposed(true);
    let w = place_component(
        &mut s,
        ComponentKind::PwlCurrentSource,
        p(20, y),
        Orientation::default(),
    );
    if let Some(points) = s.component_mut(w).unwrap().params.points_mut() {
        points.push(PwlPoint::new("{t3}", "-2m"));
    }
    let b = place_component(
        &mut s,
        ComponentKind::BehavioralVoltageSource,
        p(30, y),
        Orientation::default(),
    );
    set_param(&mut s, b, "expr", Value::new("v(top) > 1 ? {k} : 0"));
    let f = place_component(
        &mut s,
        ComponentKind::Ccvs,
        p(40, y),
        Orientation::default(),
    );
    s.component_mut(f)
        .unwrap()
        .params
        .set_sense(Some(Designator::new("Vprobe", 'V').unwrap()));
    s
}

/// The schematic saved in `tests/data/files/v1_all_kinds.cir`, written by version 0.1.0. It is
/// frozen: it lists the kinds that version had.
fn version_1_schematic() -> Schematic {
    let mut s = Schematic::new("every kind");
    let mut x = 0;
    for kind in [
        ComponentKind::Resistor,
        ComponentKind::Capacitor,
        ComponentKind::Inductor,
        ComponentKind::DcVoltageSource,
        ComponentKind::AcVoltageSource,
        ComponentKind::VoltageSwitch,
        ComponentKind::CurrentSwitch,
        ComponentKind::Ground,
    ] {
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
fn version_1_files_load_unchanged() {
    let outcome = load(&common::data("files/v1_all_kinds.cir")).unwrap();
    assert!(outcome.warnings.is_empty(), "{:?}", outcome.warnings);
    assert!(
        version_1_schematic().content_eq(&outcome.document.schematic),
        "{:#?}",
        outcome.document.schematic
    );
}

#[test]
fn saving_writes_version_2() {
    let dir = TempDir::new("v2");
    let path = saved(&dir, "v2.cir", full_schematic());
    let text = std::fs::read_to_string(path).unwrap();
    assert!(
        text.contains("*@rigel {\"format\":\"rigelspice\",\"version\":2}"),
        "{text}"
    );
}

#[test]
fn newer_version_is_rejected_naming_it() {
    let dir = TempDir::new("version");
    let path = dir.path().join("v3.cir");
    std::fs::write(
        &path,
        "t\n*@rigel {\"format\":\"rigelspice\",\"version\":3}\n.end\n",
    )
    .unwrap();
    let err = load(&path).unwrap_err();
    assert_eq!(
        err,
        DocumentIoError::Format {
            path: path.clone(),
            source: FormatError::UnsupportedVersion { found: 3 }
        }
    );
    assert!(err.to_string().contains("version 3"));
    assert!(err.to_string().contains("v3.cir"));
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

/// A schematic exercising every semiconductor form (feature 002, US2).
fn semiconductor_schematic() -> Schematic {
    use ComponentKind::*;
    let mut s = Schematic::new("semiconductors");
    let kinds = [Diode, ZenerDiode, SchottkyDiode, Led, Npn, Pnp, Nmos, Pmos];
    let name = |text: &str| Some(ModelName::new(text).unwrap());
    for (i, kind) in kinds.into_iter().enumerate() {
        let y = 10 * i as i32;
        // Built-in defaults, an external model, and an empty built-in model.
        place_component(&mut s, kind, p(0, y), Orientation::default());
        let ext = place_component(&mut s, kind, p(10, y), Orientation::default());
        let params = &mut s.component_mut(ext).unwrap().params;
        params.set_external_model(name(if matches!(kind, Npn | Nmos) {
            "extn"
        } else {
            "extp"
        }));
        let empty = place_component(&mut s, kind, p(20, y), Orientation::default());
        for value in s.component_mut(empty).unwrap().params.values_mut() {
            *value = Value::new("");
        }
    }
    // A MOSFET with changed geometry and an exposed bulk wired to its source net.
    let m = place_component(&mut s, Nmos, p(40, 0), Orientation::default());
    s.component_mut(m).unwrap().params.set_bulk_exposed(true);
    set_param(&mut s, m, "w", Value::new("{2*10u}"));
    set_param(&mut s, m, "l", Value::new("0.5u"));
    add_wire(&mut s, &[p(40, 2), p(42, 2), p(42, 0)]).unwrap();
    add_text_block(
        &mut s,
        p(0, 100),
        ".model extn NPN\n.model extp PNP\n.op",
        TextOrigin::User,
    );
    s
}

#[test]
fn semiconductors_round_trip() {
    let dir = TempDir::new("semi");
    let original = semiconductor_schematic();
    let path = saved(&dir, "semi.cir", original.clone());
    let outcome = load(&path).unwrap();
    assert!(outcome.warnings.is_empty(), "{:?}", outcome.warnings);
    assert!(
        original.content_eq(&outcome.document.schematic),
        "{}",
        std::fs::read_to_string(&path).unwrap()
    );
}

#[test]
fn hand_edited_device_models() {
    let dir = TempDir::new("semiedit");
    let mut s = Schematic::new("edit");
    place_component(
        &mut s,
        ComponentKind::Diode,
        p(0, 0),
        Orientation::default(),
    );
    place_component(&mut s, ComponentKind::Led, p(10, 0), Orientation::default());
    let path = saved(&dir, "e.cir", s);
    edit_file(&path, |text| {
        text.replace(".model d_D1 D is=10f", ".model d_D1 D is=2f")
            .replace(".model d_D2 D is=1e-20", ".model d_D2 D eg=2 is=1e-20")
    });
    let outcome = load(&path).unwrap();
    let s = &outcome.document.schematic;
    let d1 = s.component_by_designator("D1").unwrap();
    assert_eq!(d1.params.get("is").unwrap().as_str(), "2f");
    // A parameter the popup does not offer keeps the line, which the device now refers to.
    let d2 = s.component_by_designator("D2").unwrap();
    assert_eq!(d2.kind(), ComponentKind::Led);
    assert_eq!(
        d2.params.external_model().map(ModelName::as_str),
        Some("d_D2")
    );
    let text = &s.text_blocks[0].text;
    assert!(text.contains("eg=2"), "{text}");
}

#[test]
fn a_kind_that_does_not_fit_the_element_is_ignored_with_a_warning() {
    let text = "t\n*@rigel {\"format\":\"rigelspice\",\"version\":2}\n\
                *@rigel {\"c\":\"D1\",\"at\":[0,0],\"k\":\"npn\"}\nD1 a 0 d1\n.end\n";
    let parsed = rigelspice_core::document::format::from_text(text).unwrap();
    let d1 = parsed.schematic.component_by_designator("D1").unwrap();
    assert_eq!(d1.kind(), ComponentKind::Diode);
    assert!(
        parsed.warnings.iter().any(|w| w.message.contains("'npn'")),
        "{:?}",
        parsed.warnings
    );
}

/// Feature 002, US3 (T054): every new source, with and without its optional fields.
#[test]
fn new_sources_round_trip() {
    use ComponentKind::*;
    let mut s = Schematic::new("sources");
    let kinds = [
        PulseVoltageSource,
        PwlVoltageSource,
        DcCurrentSource,
        AcCurrentSource,
        PulseCurrentSource,
        PwlCurrentSource,
    ];
    for (i, kind) in kinds.into_iter().enumerate() {
        let x = 10 * i as i32;
        place_component(&mut s, kind, p(x, 0), Orientation::default());
        let full = place_component(&mut s, kind, p(x, 10), Orientation::default());
        set_param(&mut s, full, "dc", Value::new("{bias}"));
        set_param(&mut s, full, "ac_mag", Value::new("mag"));
        set_param(&mut s, full, "ac_phase", Value::new("45"));
        let params = &mut s.component_mut(full).unwrap().params;
        if let Some(points) = params.points_mut() {
            points.push(PwlPoint::new("{t3}", "-1.5"));
            points.push(PwlPoint::new("5m", "{level}"));
        }
        let short = place_component(&mut s, kind, p(x, 20), Orientation::default());
        for key in ["td", "tr", "tf", "pw", "per"] {
            set_param(&mut s, short, key, Value::new(""));
        }
    }
    add_text_block(&mut s, p(0, 40), ".param mag=1", TextOrigin::User);
    let dir = TempDir::new("sources");
    let path = saved(&dir, "s.cir", s.clone());
    let outcome = load(&path).unwrap();
    assert!(outcome.warnings.is_empty(), "{:?}", outcome.warnings);
    assert!(
        s.content_eq(&outcome.document.schematic),
        "{}",
        std::fs::read_to_string(&path).unwrap()
    );
}

/// Feature 002, US4 (T069): the controlled sources, behavioral sources and op-amp.
fn controlled_schematic() -> Schematic {
    use ComponentKind::*;
    let mut s = Schematic::new("controlled");
    let kinds = [
        Vcvs,
        Vccs,
        Cccs,
        Ccvs,
        OpAmp,
        BehavioralVoltageSource,
        BehavioralCurrentSource,
    ];
    for (i, kind) in kinds.into_iter().enumerate() {
        let y = 10 * i as i32;
        place_component(&mut s, kind, p(0, y), Orientation::default());
        let changed = place_component(&mut s, kind, p(10, y), Orientation::default());
        set_param(&mut s, changed, "gain", Value::new("{g}"));
        set_param(&mut s, changed, "rout", Value::new("75"));
        set_param(&mut s, changed, "expr", Value::new("v(x) * { g } + 1"));
    }
    // A preserved sense name.
    let f = place_component(&mut s, Cccs, p(30, 0), Orientation::default());
    s.component_mut(f)
        .unwrap()
        .params
        .set_sense(Some(Designator::new("Vsense", 'V').unwrap()));
    add_text_block(&mut s, p(0, 100), ".param g=2\n.op", TextOrigin::User);
    s
}

#[test]
fn controlled_sources_round_trip() {
    let dir = TempDir::new("controlled");
    let original = controlled_schematic();
    let path = saved(&dir, "c.cir", original.clone());
    let outcome = load(&path).unwrap();
    assert!(outcome.warnings.is_empty(), "{:?}", outcome.warnings);
    assert!(
        original.content_eq(&outcome.document.schematic),
        "{}",
        std::fs::read_to_string(&path).unwrap()
    );
}

#[test]
fn automatic_sense_names_follow_renaming_and_suffixes() {
    let dir = TempDir::new("sense");
    let mut s = Schematic::new("sense");
    let f = place_component(&mut s, ComponentKind::Cccs, p(0, 0), Orientation::default());
    s.component_mut(f).unwrap().designator = Some(Designator::new("Fload", 'F').unwrap());
    // The user's text takes the default name, so a suffix is used.
    add_text_block(&mut s, p(0, 9), ".save i(v_fload)", TextOrigin::User);
    let path = saved(&dir, "s.cir", s.clone());
    let text = std::fs::read_to_string(&path).unwrap();
    assert!(text.contains("V_Fload_2 "), "{text}");
    let outcome = load(&path).unwrap();
    assert!(s.content_eq(&outcome.document.schematic), "{text}");
}

#[test]
fn hand_edited_generated_lines_stay_as_text() {
    let dir = TempDir::new("editx");
    let mut s = Schematic::new("edit");
    place_component(
        &mut s,
        ComponentKind::OpAmp,
        p(0, 0),
        Orientation::default(),
    );
    place_component(
        &mut s,
        ComponentKind::Cccs,
        p(20, 0),
        Orientation::default(),
    );
    let path = saved(&dir, "x.cir", s);
    edit_file(&path, |text| {
        text.replace("Rout int out r=10", "Rout int out r=10\nCout out 0 1p")
            .replace("V_F1 n", "V_F1 n001 0 DC 5\n*was n")
    });
    let outcome = load(&path).unwrap();
    let s = &outcome.document.schematic;
    assert!(s.component_by_designator("X1").is_none());
    assert!(s.component_by_designator("F1").is_none());
    let text: String = s.text_blocks.iter().map(|t| t.text.as_str()).collect();
    for needle in ["X1 ", ".subckt opamp_X1", "Cout out 0 1p", "F1 "] {
        assert!(text.contains(needle), "{needle} in {text}");
    }
    for name in ["'x1'", "'f1'"] {
        assert!(
            outcome.warnings.iter().any(|w| w.message.contains(name)),
            "{name}: {:?}",
            outcome.warnings
        );
    }
}
