//! File format reader and writer through the filesystem (contracts/file-format.md, SC-003).

mod common;

use common::TempDir;
use rigelspice_core::document::Document;
use rigelspice_core::document::format::{FormatError, from_text, to_text};
use rigelspice_core::document::io::{DocumentIoError, load, save};
use rigelspice_core::geometry::{GridPoint, Orientation, Rotation};
use rigelspice_core::netlist::{GenerateError, generate};
use rigelspice_core::painting::{
    Alpha, Angle, ArcSpan, ArcStart, Area, Fill, FillPattern, HeadSize, HeadStyle, Ink, InkColor,
    LineStyle, LineWidth, PaintPoint, Picture, Shape, Stroke, TextSize,
};
use rigelspice_core::schematic::edit::{
    add_junction, add_label, add_painting, add_text_block, add_wire, place_component, set_param,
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
    // The meters raise the file version, so they have their own tests.
    for kind in ComponentKind::ALL.into_iter().filter(|k| {
        // The other ground kinds raise it too.
        !k.is_meter()
            && !k.is_file_component()
            && !k.needs_format_7()
            && !k.needs_format_8()
            && (!k.is_ground() || *k == ComponentKind::Ground)
    }) {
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
    assert!(err.to_string().contains("version 99"));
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

// ------------------------------------------------- feature 007: paintings

fn pp(x: i32, y: i32) -> PaintPoint {
    PaintPoint::new(x, y)
}

fn alpha(percent: i64) -> Alpha {
    Alpha::new(percent).unwrap()
}

/// Bytes that are no picture, longer than one 4096-character chunk. The reader does not decode
/// pictures.
fn picture_bytes() -> Vec<u8> {
    (0..10_000_u32).map(|i| (i * 31 % 251) as u8).collect()
}

/// Every shape kind and every property at values other than the defaults, and one of each with
/// the defaults.
fn painting_shapes() -> Vec<Shape> {
    let area = Area::new(pp(-100, 20), pp(300, 200));
    let mut shapes = Vec::new();
    for (i, style) in LineStyle::ALL.into_iter().enumerate() {
        shapes.push(Shape::Line {
            a: pp(0, 10 * i as i32),
            b: pp(200, -50),
            stroke: Stroke {
                ink: Ink {
                    color: InkColor::Rgb(255, 0, 10 * i as u8),
                    alpha: alpha([0, 50, 100, 1, 99][i]),
                },
                width: LineWidth::new(25 * i as i64).unwrap(),
                style,
            },
        });
    }
    for (i, pattern) in FillPattern::ALL.into_iter().enumerate() {
        let fill = Fill {
            enabled: i % 2 == 0,
            ink: Ink {
                color: match i % 3 {
                    0 => InkColor::Theme,
                    1 => Fill::LIGHT_GRAY,
                    _ => InkColor::Rgb(1, 2, 3),
                },
                alpha: alpha(i as i64 * 7),
            },
            pattern,
        };
        let stroke = Stroke::default();
        shapes.push(if i % 3 == 0 {
            Shape::Ellipse { area, stroke, fill }
        } else {
            Shape::Rectangle { area, stroke, fill }
        });
    }
    for filled in [false, true] {
        shapes.push(Shape::Rectangle {
            area,
            stroke: Stroke::default(),
            fill: Fill {
                enabled: filled,
                ..Fill::default()
            },
        });
    }
    for (length, width, head_style) in [(20, 8, HeadStyle::TwoLines), (0, 100, HeadStyle::Filled)] {
        shapes.push(Shape::Arrow {
            a: pp(0, 0),
            b: pp(10, 10),
            stroke: Stroke::default(),
            head_length: HeadSize::new(length).unwrap(),
            head_width: HeadSize::new(width).unwrap(),
            head_style,
        });
    }
    for span in [-5760, 1] {
        shapes.push(Shape::Arc {
            area,
            stroke: Stroke::default(),
            start: ArcStart::new(5759).unwrap(),
            span: ArcSpan::new(span).unwrap(),
        });
    }
    shapes.push(Shape::Text {
        at: pp(1, 2),
        text: "Gain stage\n\\tau = \"R C\"\n*@rigel {\"p\":\"line\"}\n.end".to_owned(),
        ink: Ink {
            color: InkColor::Rgb(9, 8, 7),
            alpha: alpha(70),
        },
        size: TextSize::new(50).unwrap(),
        angle: Angle::new(359).unwrap(),
    });
    shapes.push(Shape::Text {
        at: pp(0, 0),
        text: "τ".to_owned(),
        ink: Ink::default(),
        size: TextSize::default(),
        angle: Angle::default(),
    });
    shapes.push(Shape::Image {
        area: Area::new(pp(0, 0), pp(321, 123)),
        picture: Picture::new(picture_bytes()).unwrap(),
        opacity: alpha(35),
        keep_aspect: false,
        orientation: Orientation {
            rotation: Rotation::R270,
            mirrored: true,
        },
    });
    shapes.push(Shape::Image {
        area: Area::new(pp(0, 0), pp(10, 10)),
        picture: Picture::new(vec![1, 2, 3, 4, 5]).unwrap(),
        opacity: Alpha::default(),
        keep_aspect: true,
        orientation: Orientation::default(),
    });
    shapes
}

fn painted_schematic() -> Schematic {
    let mut s = full_schematic();
    for shape in painting_shapes() {
        add_painting(&mut s, shape).unwrap();
    }
    s
}

fn text_of(s: Schematic) -> String {
    rigelspice_core::document::format::to_text(&s)
}

/// The JSON of an annotation line.
fn annotation(line: &str) -> Option<serde_json::Value> {
    serde_json::from_str(line.strip_prefix("*@rigel ")?).ok()
}

fn is_painting(v: &serde_json::Value) -> bool {
    v.get("p").is_some() || v.get("pd").is_some()
}

#[test]
fn paintings_round_trip_with_every_property() {
    let dir = TempDir::new("paintings");
    let path = saved(&dir, "p.cir", painted_schematic());
    let outcome = load(&path).unwrap();
    assert!(outcome.warnings.is_empty(), "{:?}", outcome.warnings);
    let loaded = outcome.document.schematic;
    let shapes: Vec<Shape> = loaded.paintings.iter().map(|p| p.shape.clone()).collect();
    assert_eq!(shapes, painting_shapes(), "in drawing order");
    assert!(painted_schematic().content_eq(&loaded));
    let ids: std::collections::HashSet<_> = loaded.paintings.iter().map(|p| p.id).collect();
    assert_eq!(ids.len(), loaded.paintings.len());
}

#[test]
fn paintings_are_annotations_that_leave_the_netlist_alone() {
    let plain = text_of(full_schematic());
    let painted = text_of(painted_schematic());
    assert!(painted.contains("*@rigel {\"format\":\"rigelspice\",\"version\":3}"));
    let netlist = |text: &str| -> Vec<String> {
        text.lines()
            .filter(|l| annotation(l).is_none_or(|v| !is_painting(&v) && v.get("format").is_none()))
            .map(str::to_owned)
            .collect()
    };
    assert_eq!(netlist(&painted), netlist(&plain));
    let chunks: Vec<serde_json::Value> = painted
        .lines()
        .filter_map(annotation)
        .filter(|v| v.get("pd").is_some())
        .collect();
    assert!(chunks.len() > 2, "the first picture needs several lines");
    for chunk in &chunks {
        assert!(chunk["b64"].as_str().unwrap().len() <= 4096);
    }
    let mut numbers: Vec<u64> = chunks.iter().map(|c| c["pd"].as_u64().unwrap()).collect();
    numbers.dedup();
    assert_eq!(numbers, [1, 2], "numbered in drawing order");
    assert!(painted.ends_with(".end\n"));
}

#[test]
fn default_values_are_not_written() {
    let mut s = Schematic::new("defaults");
    add_painting(
        &mut s,
        Shape::Rectangle {
            area: Area::new(pp(0, 0), pp(10, 20)),
            stroke: Stroke::default(),
            fill: Fill::default(),
        },
    )
    .unwrap();
    add_painting(
        &mut s,
        Shape::Arrow {
            a: pp(0, 0),
            b: pp(10, 0),
            stroke: Stroke::default(),
            head_length: HeadSize::DEFAULT_LENGTH,
            head_width: HeadSize::DEFAULT_WIDTH,
            head_style: HeadStyle::TwoLines,
        },
    )
    .unwrap();
    let text = text_of(s);
    let painting: Vec<&str> = text
        .lines()
        .filter(|l| annotation(l).is_some_and(|v| is_painting(&v)))
        .collect();
    assert_eq!(painting.len(), 2);
    for key in [
        "pen", "fill", "head", "filled", "rgb", "alpha", "width", "style",
    ] {
        assert!(
            !painting.iter().any(|l| l.contains(&format!("\"{key}\""))),
            "{key}: {painting:?}"
        );
    }
}

#[test]
fn damaged_painting_entries_warn_and_the_rest_loads() {
    let good = r#"{"p":"line","a":[0,0],"b":[10,0]}"#;
    let bad = [
        r#"{"p":"hologram","a":[0,0]}"#,
        r#"{"p":3}"#,
        r#"{"p":"line","a":[0,0]}"#,
        r#"{"p":"line","a":[0,0],"b":"x"}"#,
        r#"{"p":"line","a":[0,0],"b":[0,0]}"#,
        r#"{"p":"line","a":[0,0],"b":[20000000,0]}"#,
        r#"{"p":"line","a":[0,0],"b":[1,0],"pen":{"width":101}}"#,
        r#"{"p":"line","a":[0,0],"b":[1,0],"pen":{"alpha":-1}}"#,
        r#"{"p":"line","a":[0,0],"b":[1,0],"pen":{"style":"wavy"}}"#,
        r#"{"p":"line","a":[0,0],"b":[1,0],"pen":{"rgb":[0,0,256]}}"#,
        r#"{"p":"line","a":[0,0],"b":[1,0],"pen":7}"#,
        r#"{"p":"rect","area":[0,0,1]}"#,
        r#"{"p":"rect","area":[0,0,0,0]}"#,
        r#"{"p":"rect","area":[0,0,1,1],"fill":{"pattern":"stripes"}}"#,
        r#"{"p":"arrow","a":[0,0],"b":[1,0],"head":[101,0]}"#,
        r#"{"p":"arc","area":[0,0,1,1],"start":0,"span":0}"#,
        r#"{"p":"arc","area":[0,0,1,1],"span":16}"#,
        r#"{"p":"text","at":[0,0],"text":""}"#,
        r#"{"p":"text","at":[0,0],"text":"a","size":51}"#,
        r#"{"p":"text","at":[0,0],"text":"a","angle":360}"#,
        r#"{"p":"image","area":[0,0,1,1]}"#,
        r#"{"p":"image","area":[0,0,1,1],"data":9}"#,
        r#"{"p":"image","area":[0,0,1,1],"data":1}"#,
        r#"{"p":"image","area":[0,0,1,1],"data":2,"rot":45}"#,
    ];
    let mut text = "t\n*@rigel {\"format\":\"rigelspice\",\"version\":3}\n".to_owned();
    for entry in bad {
        text.push_str(&format!("*@rigel {entry}\n"));
    }
    text.push_str(&format!("*@rigel {good}\n"));
    text.push_str("*@rigel {\"pd\":1,\"b64\":\"not base64!\"}\n");
    text.push_str("*@rigel {\"pd\":2,\"b64\":\"AQID\"}\n");
    text.push_str("*@rigel {\"pd\":7,\"b64\":\"AQID\"}\n");
    text.push_str("R1 a 0 1k\n.end\n");
    let parsed = rigelspice_core::document::format::from_text(&text).unwrap();
    let warned: Vec<usize> = parsed.warnings.iter().filter_map(|w| w.line_no).collect();
    let expected: Vec<usize> = (0..bad.len()).map(|i| i + 3).collect();
    assert_eq!(warned, expected, "{:#?}", parsed.warnings);
    assert_eq!(parsed.schematic.paintings.len(), 1);
    assert!(parsed.schematic.component_by_designator("R1").is_some());
}

#[test]
fn a_picture_above_the_limit_is_skipped_with_a_warning() {
    // One byte more than 10 MiB, as base64.
    let encoded = "A".repeat((10 * 1024 * 1024 + 1_usize).div_ceil(3) * 4);
    let mut text = "t\n*@rigel {\"format\":\"rigelspice\",\"version\":3}\n\
                    *@rigel {\"p\":\"image\",\"area\":[0,0,1,1],\"data\":1}\n"
        .to_owned();
    for chunk in encoded.as_bytes().chunks(4096) {
        let chunk = std::str::from_utf8(chunk).unwrap();
        text.push_str(&format!("*@rigel {{\"pd\":1,\"b64\":\"{chunk}\"}}\n"));
    }
    text.push_str(".end\n");
    let parsed = rigelspice_core::document::format::from_text(&text).unwrap();
    assert!(parsed.schematic.paintings.is_empty());
    assert_eq!(parsed.warnings.len(), 1, "{:?}", parsed.warnings);
    assert_eq!(parsed.warnings[0].line_no, Some(3));
    assert!(parsed.warnings[0].message.contains("10 MB"));
}

/// A resistor with a voltmeter and an ammeter, both turned.
fn metered() -> Schematic {
    let mut s = Schematic::new("meters");
    let turned = Orientation {
        rotation: Rotation::R90,
        mirrored: true,
    };
    place_component(
        &mut s,
        ComponentKind::Resistor,
        p(0, 0),
        Orientation::default(),
    );
    place_component(&mut s, ComponentKind::Voltmeter, p(0, 10), turned);
    place_component(
        &mut s,
        ComponentKind::Ammeter,
        p(12, 10),
        Orientation::default(),
    );
    add_wire(&mut s, &[p(9, 12), p(2, 12), p(2, 0)]).unwrap();
    s
}

/// Saves, opens and saves again; both texts must be equal.
fn reopened(s: Schematic, name: &str) -> (String, Document) {
    let dir = TempDir::new(name);
    let path = dir.path().join("m.cir");
    let mut doc = Document::from_loaded(s, None);
    save(&mut doc, &path).expect("save");
    let first = std::fs::read_to_string(&path).unwrap();
    let mut opened = load(&path).expect("load").document;
    save(&mut opened, &path).expect("save again");
    assert_eq!(std::fs::read_to_string(&path).unwrap(), first);
    (first, opened)
}

fn kinds_and_places(s: &Schematic) -> Vec<(String, ComponentKind, GridPoint, Orientation)> {
    let mut all: Vec<_> = s
        .components
        .iter()
        .map(|c| {
            let name = c
                .designator
                .as_ref()
                .map_or_else(String::new, ToString::to_string);
            (name, c.kind(), c.position, c.orientation)
        })
        .collect();
    all.sort_by(|a, b| a.0.cmp(&b.0));
    all
}

#[test]
fn meters_are_saved_as_version_5_and_come_back() {
    let s = metered();
    let (text, doc) = reopened(s.clone(), "meters");
    assert!(text.contains(r#""version":5"#), "{text}");
    assert!(text.contains(r#""k":"voltmeter""#), "{text}");
    assert!(text.contains(r#""k":"ammeter""#), "{text}");
    assert_eq!(kinds_and_places(&doc.schematic), kinds_and_places(&s));
    assert_eq!(doc.schematic.wires.len(), s.wires.len());
    assert!(
        doc.schematic.text_blocks.is_empty(),
        "no line was kept as text"
    );
}

#[test]
fn a_clash_with_the_lines_of_a_meter_still_round_trips() {
    let mut s = metered();
    let v = place_component(
        &mut s,
        ComponentKind::DcVoltageSource,
        p(30, 0),
        Orientation::default(),
    );
    s.component_mut(v).unwrap().designator = Some(Designator::new("VAM1", 'V').unwrap());
    add_label(&mut s, p(30, -2), NodeName::new("VM1").unwrap());
    let (text, doc) = reopened(s.clone(), "clash");
    assert!(text.contains("VAM1_2 "), "{text}");
    assert!(text.contains("EVM1 VM1_2 0 "), "{text}");
    assert_eq!(kinds_and_places(&doc.schematic), kinds_and_places(&s));
}

#[test]
fn a_meter_without_its_lines_is_dropped_with_a_warning() {
    let dir = TempDir::new("meter-lines");
    let path = dir.path().join("m.cir");
    save(&mut Document::from_loaded(metered(), None), &path).expect("save");
    let text: String = std::fs::read_to_string(&path)
        .unwrap()
        .lines()
        .filter(|l| !l.starts_with("VAM1 "))
        .map(|l| format!("{l}\n"))
        .collect();
    std::fs::write(&path, text).unwrap();
    let loaded = load(&path).expect("load");
    assert!(
        loaded
            .document
            .schematic
            .component_by_designator("AM1")
            .is_none()
    );
    assert!(loaded.warnings.iter().any(|w| w.message.contains("AM1")));
}

#[test]
fn a_file_without_meters_keeps_its_version() {
    let mut s = Schematic::new("plain");
    place_component(
        &mut s,
        ComponentKind::Resistor,
        p(0, 0),
        Orientation::default(),
    );
    let (text, _) = reopened(s, "plain");
    assert!(text.contains(r#""version":2"#), "{text}");
}

#[test]
fn meters_are_named_and_pinned_as_described() {
    let s = metered();
    for (kind, name) in [
        (ComponentKind::Voltmeter, "VM1"),
        (ComponentKind::Ammeter, "AM1"),
    ] {
        let c = s.component_by_designator(name).expect("named");
        assert_eq!(c.kind(), kind);
        assert!(c.params.meta().is_empty());
        let pins: Vec<_> = c
            .params
            .terminals()
            .iter()
            .map(|t| (t.name.as_ref(), t.offset))
            .collect();
        assert_eq!(pins, [("p", p(-2, 0)), ("n", p(2, 0))]);
    }
}

#[test]
fn a_labeled_meter_round_trips_and_may_not_take_a_node_name() {
    let mut s = metered();
    for (old, new) in [("VM1", "Output"), ("AM1", "Supply_current")] {
        let id = s.component_by_designator(old).expect("named").id;
        s.component_mut(id).unwrap().designator = Some(Designator::meter(new).unwrap());
    }
    let (text, doc) = reopened(s.clone(), "labels");
    assert!(text.contains("EOutput Output 0 "), "{text}");
    assert_eq!(kinds_and_places(&doc.schematic), kinds_and_places(&s));
    add_label(&mut s, p(30, 0), NodeName::new("output").unwrap());
    assert!(matches!(
        generate(&s),
        Err(GenerateError::MeterNamedAsNode(name)) if name == "Output"
    ));
}

/// A drawing with a resistor, a meter and a node label, and no hand-placed text.
fn labeled_drawing() -> rigelspice_core::schematic::Schematic {
    use rigelspice_core::geometry::{GridPoint, Orientation};
    use rigelspice_core::schematic::edit::{add_label, add_wire, place_component};
    use rigelspice_core::schematic::{ComponentKind, NodeName, Schematic};

    let p = GridPoint::new;
    let mut s = Schematic::new("labels");
    place_component(
        &mut s,
        ComponentKind::Resistor,
        p(0, 0),
        Orientation::default(),
    );
    place_component(
        &mut s,
        ComponentKind::Ammeter,
        p(10, 0),
        Orientation::default(),
    );
    add_wire(&mut s, &[p(2, 0), p(8, 0)]).expect("wire");
    add_label(&mut s, p(5, 0), NodeName::new("out").expect("name"));
    s
}

#[test]
fn hand_placed_labels_round_trip() {
    use rigelspice_core::document::format::{from_text, to_text};
    use rigelspice_core::schematic::LabelOffset;

    let mut s = labeled_drawing();
    let plain = to_text(&s);
    assert!(!plain.contains("\"lb\""), "{plain}");
    assert!(!plain.contains("\"version\":10"), "{plain}");

    s.components[0].label_offset = Some(LabelOffset { x: 0, y: -25 });
    s.components[1].label_offset = Some(LabelOffset { x: 31, y: 4 });
    s.labels[0].text_offset = Some(LabelOffset { x: 20, y: -10 });
    let text = to_text(&s);
    assert!(text.contains("\"version\":10"), "{text}");
    for lb in ["\"lb\":[0,-25]", "\"lb\":[31,4]", "\"lb\":[20,-10]"] {
        assert!(text.contains(lb), "{lb} in {text}");
    }
    let loaded = from_text(&text).expect("readable");
    assert!(loaded.warnings.is_empty(), "{:?}", loaded.warnings);
    assert!(loaded.schematic.content_eq(&s));
    assert!(!loaded.schematic.content_eq(&labeled_drawing()));
}

#[test]
fn a_bad_label_place_is_ignored_with_a_warning() {
    use rigelspice_core::document::format::{from_text, to_text};
    use rigelspice_core::schematic::LabelOffset;

    let mut s = labeled_drawing();
    s.components[0].label_offset = Some(LabelOffset { x: 7, y: 7 });
    s.labels[0].text_offset = Some(LabelOffset { x: 9, y: 9 });
    let text = to_text(&s);
    for bad in ["[7]", "\"up\"", "[2001,0]", "[0,-2001]"] {
        let broken = text.replace("[7,7]", bad).replace("[9,9]", bad);
        let loaded = from_text(&broken).expect("readable");
        assert_eq!(loaded.warnings.len(), 2, "{bad}: {:?}", loaded.warnings);
        assert!(loaded.schematic.content_eq(&labeled_drawing()), "{bad}");
    }
}

/// Feature 038, `contracts/circuit-file.md`: one ground of each kind.
fn grounds() -> Schematic {
    use ComponentKind::{ChassisGround, DigitalGround, Ground};
    let mut s = Schematic::new("grounds");
    for (kind, x, rotation, mirrored) in [
        (Ground, 0, Rotation::R0, false),
        (ChassisGround, 10, Rotation::R90, true),
        (DigitalGround, 20, Rotation::R180, false),
    ] {
        place_component(&mut s, kind, p(x, 0), Orientation { rotation, mirrored });
    }
    s
}

/// What a reload must preserve of the grounds.
fn placed_grounds(s: &Schematic) -> Vec<(ComponentKind, GridPoint, Orientation)> {
    s.components
        .iter()
        .map(|c| (c.kind(), c.position, c.orientation))
        .collect()
}

#[test]
fn every_ground_kind_is_saved_and_read_back() {
    let s = grounds();
    let text = to_text(&s);
    assert!(text.contains("\"version\":11"), "{text}");
    assert!(text.contains("\"k\":\"chassis\""), "{text}");
    assert!(text.contains("\"k\":\"digital\""), "{text}");
    let parsed = from_text(&text).unwrap();
    assert!(parsed.warnings.is_empty(), "{:?}", parsed.warnings);
    assert_eq!(placed_grounds(&parsed.schematic), placed_grounds(&s));
}

#[test]
fn an_ordinary_ground_is_written_as_before() {
    let mut s = Schematic::new("grounds");
    place_component(
        &mut s,
        ComponentKind::Ground,
        p(0, 0),
        Orientation::default(),
    );
    let text = to_text(&s);
    assert!(text.contains("\"version\":2"), "{text}");
    assert!(!text.contains("\"k\""), "{text}");
}

#[test]
fn an_unknown_ground_kind_loads_as_ordinary_with_a_warning() {
    let text = to_text(&grounds()).replace("\"chassis\"", "\"earth\"");
    let parsed = from_text(&text).unwrap();
    assert_eq!(parsed.schematic.components[1].kind(), ComponentKind::Ground);
    assert!(
        parsed.warnings.iter().any(|w| w.message.contains("earth")),
        "{:?}",
        parsed.warnings
    );
}
