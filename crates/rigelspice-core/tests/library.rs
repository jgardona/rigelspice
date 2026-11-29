//! The rules of the built-in model library (feature 010, contracts/library-data.md, L1–L8) and
//! its content (SC-005).

use std::collections::{BTreeSet, HashMap, HashSet};
use std::path::{Path, PathBuf};

use rigelspice_core::library::{LibraryEntry, ModelLibrary};
use rigelspice_core::schematic::{PartNode, PartSymbol};

/// The names of the `.lib` files of Qucs-S, revision `f2964897`.
const QUCS_LIBRARIES: [&str; 63] = [
    "555_timer",
    "Analog",
    "AudioIC",
    "BF998",
    "BJT_Darlington",
    "BJT_Extended",
    "Bridges",
    "Cores",
    "Crystal",
    "Digital_AUX",
    "Digital_CD",
    "Digital_HC",
    "Digital_LV",
    "Digital_XSPICE",
    "Diodes",
    "DiodesSchottky",
    "Diodes_Extended",
    "DualGateMOSFET",
    "FerritesAmidon",
    "FerritesEpcos",
    "FerritesFerroxcube",
    "GeDiodes",
    "Ideal",
    "JFETs",
    "LEDs",
    "LaserDiodes",
    "Loudspeaker",
    "MOSFETs",
    "MixerIC",
    "NMOSFETs",
    "Neon",
    "OpAmp_140",
    "OpAmp_544",
    "OpAmps",
    "Optocoupler",
    "OutputDevices",
    "PIN_Diodes",
    "PMOSFETs",
    "PWM_Controller",
    "PhotovoltaicRelay",
    "RC",
    "Regulators",
    "SPICE_TLine",
    "SpiceOpamp",
    "Substrates",
    "Thermistor",
    "Thyristor",
    "Transformers",
    "Transistors",
    "Tubes",
    "TubesExtended",
    "VDMOS",
    "VDMOS_IR",
    "Varactor",
    "Varactor_RF",
    "Varistors",
    "VoltageComparators",
    "VoltageReferences",
    "VoltageRegulators",
    "Xanalogue",
    "XyceDigital",
    "Xyce_Digital_TTL_Technology",
    "Z-Diodes",
];

/// The parts the maintainer approved although their terms are not stated (plan.md), each with a
/// comment its source carries and the part must keep.
const APPROVED: [(&str, &str, &str); 11] = [
    ("SpiceOpamp", "TL071", "Author: Nazar Shtybel"),
    ("SpiceOpamp", "MAX495", "INPUT STAGE"),
    ("SpiceOpamp", "ad822", "INPUT STAGE"),
    ("SpiceOpamp", "OP491", "OP491"),
    ("SpiceOpamp", "LF356", "LF356"),
    ("BJT_Darlington", "TIP140", "From file TIP140.LIB"),
    ("BJT_Darlington", "TIP141", "From file TIP141.LIB"),
    ("BJT_Darlington", "TIP142", "From file TIP140_141_142.lib"),
    ("BJT_Darlington", "TIP145", "From file TIP145.LIB"),
    ("BJT_Darlington", "TIP146", "From file"),
    ("BJT_Darlington", "TIP147", "From file"),
];

fn library() -> ModelLibrary {
    ModelLibrary::bundled().expect("the built-in library loads")
}

fn entries(library: &ModelLibrary) -> impl Iterator<Item = &LibraryEntry> {
    library.groups().iter().flat_map(|g| &g.parts)
}

fn folder() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("library")
}

fn entry<'a>(library: &'a ModelLibrary, group: &str, name: &str) -> &'a LibraryEntry {
    library
        .entry(group, name)
        .unwrap_or_else(|| panic!("{group}/{name}"))
}

#[test]
fn l1_every_data_file_is_read() {
    let on_disk: BTreeSet<String> = std::fs::read_dir(folder())
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|e| e == "json"))
        .map(|p| p.file_stem().unwrap().to_string_lossy().into_owned())
        .collect();
    let library = library();
    let built_in: BTreeSet<String> = library.groups().iter().map(|g| g.name.clone()).collect();
    assert_eq!(on_disk, built_in);
    for group in library.groups() {
        assert_eq!(group.source, format!("library/{}.lib", group.name));
        assert!(!group.parts.is_empty(), "{}", group.name);
    }
}

#[test]
fn l2_model_names_are_unique_ignoring_case() {
    let library = library();
    let mut names = HashMap::new();
    for e in entries(&library) {
        let key = e.part.model().as_str().to_ascii_lowercase();
        if let Some(other) = names.insert(key, e.part.name()) {
            panic!("{} and {other} share {}", e.part.name(), e.part.model());
        }
    }
}

/// L3 and L4 are invariants that reading a part enforces; these checks state them again on the
/// data.
#[test]
fn l3_l4_definitions_are_single_blocks_and_nodes_fit_the_symbol() {
    for e in entries(&library()) {
        let part = &e.part;
        let at = format!("{}/{}", part.library(), part.name());
        assert!(
            !part
                .definition()
                .iter()
                .any(|l| l.trim().eq_ignore_ascii_case(".end")),
            "{at}"
        );
        let used: HashSet<&str> = part
            .nodes()
            .iter()
            .filter_map(|n| match n {
                PartNode::Terminal(name) => Some(*name),
                PartNode::Ground => None,
            })
            .collect();
        let expected: HashSet<&str> = part.symbol().terminals().iter().copied().collect();
        assert_eq!(used, expected, "{at}");
    }
}

#[test]
fn l5_no_definition_refers_to_a_file() {
    for e in entries(&library()) {
        for line in e.part.definition() {
            let lower = line.trim_start().to_ascii_lowercase();
            let directive = [".include", ".inc ", ".lib "]
                .iter()
                .any(|d| lower.starts_with(d));
            let path = ["/home/", "/tmp/", ":\\"].iter().any(|p| line.contains(p));
            assert!(!directive && !path, "{}: {line}", e.part.name());
        }
    }
}

#[test]
fn l6_every_qucs_library_is_offered_or_listed() {
    let excluded = std::fs::read_to_string(folder().join("EXCLUDED.md")).unwrap();
    let section = excluded
        .split("## Libraries not offered")
        .nth(1)
        .and_then(|s| s.split("## Parts not offered").next())
        .expect("the two sections");
    let listed: Vec<String> = section
        .lines()
        .filter_map(|l| l.strip_prefix("| "))
        .filter_map(|l| l.split(" |").next())
        .filter(|name| *name != "Library")
        .map(str::to_owned)
        .collect();
    let mut all: Vec<String> = library().groups().iter().map(|g| g.name.clone()).collect();
    all.extend(listed);
    all.sort();
    let mut expected: Vec<String> = QUCS_LIBRARIES.map(str::to_owned).to_vec();
    expected.sort();
    assert_eq!(all, expected);
}

#[test]
fn l7_approved_parts_keep_their_source_comments() {
    let library = library();
    for (group, name, comment) in APPROVED {
        let e = entry(&library, group, name);
        let found = e
            .part
            .definition()
            .iter()
            .any(|l| l.trim_start().starts_with('*') && l.contains(comment));
        assert!(found, "{group}/{name} lacks '{comment}'");
    }
    let notice = std::fs::read_to_string(folder().join("NOTICE.md")).unwrap();
    for (_, name, _) in APPROVED {
        assert!(notice.contains(&format!("`{name}`")), "{name}");
    }
    assert!(notice.contains("GPL-3.0-or-later"));
}

#[test]
fn l8_corrected_parts_carry_their_note_and_values() {
    let library = library();
    const MEGA: [&str; 3] = ["IRF740", "IRFP462", "IRLML6401_AB"];
    for e in entries(&library) {
        let (group, name) = (e.part.library(), e.part.name());
        let corrected = group == "Diodes" || (group == "VDMOS_IR" && MEGA.contains(&name));
        assert_eq!(e.correction.is_some(), corrected, "{group}/{name}");
    }
    let text = |group, name| entry(&library, group, name).part.definition().join(" ");
    let diode = text("Diodes", "1N4148");
    assert!(
        diode.contains("Bv=75 ") && diode.contains("Ibv=1U "),
        "{diode}"
    );
    assert!(!diode.contains("Ikf="), "{diode}");
    assert!(text("VDMOS_IR", "IRF740").contains("Rds=1MEG "));
    assert!(text("VDMOS_IR", "IRFP462").contains("Rds=5MEG "));
    assert!(text("VDMOS_IR", "IRLML6401_AB").contains("Rds=15MEG "));
}

#[test]
fn every_symbol_has_the_expected_number_of_parts() {
    let library = library();
    let count = |symbol| {
        entries(&library)
            .filter(|e| e.part.symbol() == symbol)
            .count()
    };
    use PartSymbol::*;
    assert_eq!([Diode, Zener, Schottky, Led].map(count), [253, 94, 46, 5]);
    assert_eq!(
        [Npn, Pnp, Nmos, Pmos, OpAmp].map(count),
        [796, 547, 1295, 160, 26]
    );
    assert_eq!(entries(&library).count(), 3222);
}

#[test]
fn parts_fit_the_symbol_of_their_library() {
    for e in entries(&library()) {
        use PartSymbol::*;
        let symbol = e.part.symbol();
        let fits = match e.part.library() {
            "Z-Diodes" => symbol == Zener,
            "DiodesSchottky" => symbol == Schottky,
            "LEDs" => symbol == Led,
            "Diodes" => matches!(symbol, Diode | Schottky),
            "Diodes_Extended" | "GeDiodes" | "Varactor" | "Varactor_RF" | "PIN_Diodes" => {
                symbol == Diode
            }
            "BJT_Darlington" | "BJT_Extended" | "Transistors" => matches!(symbol, Npn | Pnp),
            "NMOSFETs" => symbol == Nmos,
            "PMOSFETs" => symbol == Pmos,
            "MOSFETs" | "VDMOS" | "VDMOS_IR" => matches!(symbol, Nmos | Pmos),
            "OpAmp_140" | "OpAmp_544" | "SpiceOpamp" => symbol == OpAmp,
            _ => false,
        };
        assert!(fits, "{}/{}: {symbol:?}", e.part.library(), e.part.name());
    }
}
