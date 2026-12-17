//! The category of a part: the folder of the bundled library that holds it (research R5).

use crate::scan::{Shape, SourcePart};

/// A kind of part and its folder, in the order of data-model.md.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Category {
    Diodes,
    Bipolar,
    Mosfets,
    Jfets,
    OpAmps,
    Comparators,
    Timers,
    Regulators,
    Optocouplers,
    Digital,
    Thyristors,
    Other,
}

impl Category {
    /// Every category, in folder order.
    pub const ALL: [Category; 12] = [
        Category::Diodes,
        Category::Bipolar,
        Category::Mosfets,
        Category::Jfets,
        Category::OpAmps,
        Category::Comparators,
        Category::Timers,
        Category::Regulators,
        Category::Optocouplers,
        Category::Digital,
        Category::Thyristors,
        Category::Other,
    ];

    /// The folder name.
    pub fn folder(self) -> &'static str {
        match self {
            Category::Diodes => "Diodes",
            Category::Bipolar => "Bipolar Transistors",
            Category::Mosfets => "MOSFETs",
            Category::Jfets => "JFETs",
            Category::OpAmps => "Op-Amps",
            Category::Comparators => "Comparators",
            Category::Timers => "Timers",
            Category::Regulators => "Voltage Regulators",
            Category::Optocouplers => "Optocouplers",
            Category::Digital => "Digital Logic",
            Category::Thyristors => "Thyristors and Switches",
            Category::Other => "Other",
        }
    }
}

/// Which rule of research R5 chose the category.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rule {
    ModelType,
    SourceFolder,
    FileName,
    Comment,
    SingleDevice,
    Fallback,
}

impl Rule {
    /// The name written in the report.
    pub fn name(self) -> &'static str {
        match self {
            Rule::ModelType => "model type",
            Rule::SourceFolder => "source folder",
            Rule::FileName => "file name",
            Rule::Comment => "comment",
            Rule::SingleDevice => "single device",
            Rule::Fallback => "fallback",
        }
    }
}

/// The category of a `.model` device type, if it has one.
pub fn of_model_type(device_type: &str) -> Option<Category> {
    let t = device_type.to_ascii_lowercase();
    Some(match t.as_str() {
        "d" => Category::Diodes,
        "npn" | "pnp" | "lpnp" => Category::Bipolar,
        "nmos" | "pmos" | "vdmos" => Category::Mosfets,
        "njf" | "pjf" => Category::Jfets,
        "sw" | "csw" => Category::Thyristors,
        _ if t.starts_with("d_") => Category::Digital,
        _ => return None,
    })
}

/// Keywords, matched against the words of a text: a pattern ending in `*` matches the start of a
/// word. Earlier entries win, so the narrower kinds come first.
const KEYWORDS: [(&str, Category); 32] = [
    ("comparator*", Category::Comparators),
    ("opamp*", Category::OpAmps),
    ("opamps", Category::OpAmps),
    ("operational", Category::OpAmps),
    // The pin legend of PSpice macro-models: "non-inverting input | inverting input".
    ("inverting", Category::OpAmps),
    ("timer*", Category::Timers),
    ("555", Category::Timers),
    ("regulator*", Category::Regulators),
    ("ldo", Category::Regulators),
    ("opto*", Category::Optocouplers),
    ("photocoupler*", Category::Optocouplers),
    ("thyristor*", Category::Thyristors),
    ("triac*", Category::Thyristors),
    ("scr", Category::Thyristors),
    ("mosfet*", Category::Mosfets),
    ("irf*", Category::Mosfets),
    ("jfet*", Category::Jfets),
    ("logic", Category::Digital),
    ("ttl", Category::Digital),
    ("cmos", Category::Digital),
    ("74hc*", Category::Digital),
    ("74ls*", Category::Digital),
    ("cd4*", Category::Digital),
    ("igbt*", Category::Bipolar),
    ("transistor*", Category::Bipolar),
    ("bjt*", Category::Bipolar),
    ("diode*", Category::Diodes),
    ("zener*", Category::Diodes),
    ("schottky*", Category::Diodes),
    ("rectifier*", Category::Diodes),
    ("transil*", Category::Diodes),
    ("tvs", Category::Diodes),
];

/// Pieces of file names, which often join words (`StThyrTriac`, `LTC_ampliop`, `CoolMOSsimp`).
/// Earlier entries win.
const FILE_PIECES: [(&str, Category); 26] = [
    ("comparat", Category::Comparators),
    ("opamp", Category::OpAmps),
    ("ampliop", Category::OpAmps),
    ("timer", Category::Timers),
    ("555", Category::Timers),
    ("regul", Category::Regulators),
    ("ldo", Category::Regulators),
    ("opto", Category::Optocouplers),
    ("thyr", Category::Thyristors),
    ("triac", Category::Thyristors),
    ("coolmos", Category::Mosfets),
    ("mosfet", Category::Mosfets),
    ("nmos", Category::Mosfets),
    ("pmos", Category::Mosfets),
    ("irf", Category::Mosfets),
    ("jfet", Category::Jfets),
    ("igbt", Category::Bipolar),
    ("darl", Category::Bipolar),
    ("transist", Category::Bipolar),
    ("bjt", Category::Bipolar),
    ("transil", Category::Diodes),
    ("zener", Category::Diodes),
    ("schottky", Category::Diodes),
    ("diode", Category::Diodes),
    ("rectif", Category::Diodes),
    ("logic", Category::Digital),
];

/// The category of a file stem, from pieces of its name, then from its words.
pub fn by_file_name(stem: &str) -> Option<Category> {
    let lower = stem.to_ascii_lowercase();
    FILE_PIECES
        .iter()
        .find(|(piece, _)| lower.contains(piece))
        .map(|(_, c)| *c)
        .or_else(|| by_keyword(stem))
}

fn words(text: &str) -> impl Iterator<Item = String> + '_ {
    text.split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(|w| w.to_ascii_lowercase())
}

/// The category of the first keyword found in `text`, by keyword order. The phrase "op amp" counts
/// as `opamp`.
pub fn by_keyword(text: &str) -> Option<Category> {
    let text = text
        .to_ascii_lowercase()
        .replace("op amp", "opamp")
        .replace("op-amp", "opamp");
    let found: Vec<String> = words(&text).collect();
    KEYWORDS.iter().find_map(|(pattern, category)| {
        let hit = match pattern.strip_suffix('*') {
            Some(prefix) => found.iter().any(|w| w.starts_with(prefix)),
            None => found.iter().any(|w| w == pattern),
        };
        hit.then_some(*category)
    })
}

/// The category of a sub-circuit holding one active device and passive parts or diodes.
fn single_device(lines: &[String]) -> Option<Category> {
    let mut depth = 0usize;
    let (mut q, mut m, mut j, mut d, mut other) = (0, 0, 0, 0, 0);
    for line in lines {
        let first = line
            .split_whitespace()
            .next()
            .unwrap_or("")
            .to_ascii_lowercase();
        if first.starts_with(".subckt") {
            depth += 1;
            continue;
        }
        if first.starts_with(".ends") {
            depth = depth.saturating_sub(1);
            continue;
        }
        if depth != 1 || first.starts_with('.') || first.is_empty() {
            continue;
        }
        match first.chars().next() {
            Some('q') => q += 1,
            Some('m') => m += 1,
            Some('j') => j += 1,
            Some('d') => d += 1,
            Some('r' | 'c' | 'l') => {}
            _ => other += 1,
        }
    }
    if other > 0 {
        return None;
    }
    match (q, m, j) {
        (1, 0, 0) => Some(Category::Bipolar),
        (0, 1, 0) => Some(Category::Mosfets),
        (0, 0, 1) => Some(Category::Jfets),
        (0, 0, 0) if d > 0 => Some(Category::Diodes),
        _ => None,
    }
}

/// The category of a sub-circuit of the `Transistor` folder, from the model types it uses.
fn from_models(lines: &[String]) -> Option<Category> {
    lines.iter().find_map(|line| {
        let mut w = line.split_whitespace();
        let first = w.next()?;
        if !first.eq_ignore_ascii_case(".model") {
            return None;
        }
        let rest: Vec<&str> = w.skip(1).collect();
        let t = rest.join(" ");
        let t = t
            .split(|c: char| c.is_whitespace() || c == '(')
            .find(|s| !s.is_empty())?;
        of_model_type(t).filter(|c| *c != Category::Diodes)
    })
}

/// The category of a part and the rule that chose it.
pub fn classify(part: &SourcePart) -> (Category, Rule) {
    if let Shape::Model { device_type } = &part.shape {
        return match of_model_type(device_type) {
            Some(c) => (c, Rule::ModelType),
            None => (Category::Other, Rule::Fallback),
        };
    }
    let top = part.source.split('/').next().unwrap_or("");
    let folder = match top {
        "Operational Amplifier" => Some(Category::OpAmps),
        "Optocoupler" => Some(Category::Optocouplers),
        "Digital Logic" => Some(Category::Digital),
        "Diode" => Some(Category::Diodes),
        "Transistor" => from_models(&part.lines),
        _ => None,
    };
    if let Some(c) = folder {
        return (c, Rule::SourceFolder);
    }
    let file = part.source.rsplit('/').next().unwrap_or("");
    let stem = file.rsplit_once('.').map_or(file, |(s, _)| s);
    if let Some(c) = by_file_name(stem) {
        return (c, Rule::FileName);
    }
    if let Some(c) = by_keyword(&part.comments) {
        return (c, Rule::Comment);
    }
    if let Some(c) = single_device(&part.lines) {
        return (c, Rule::SingleDevice);
    }
    (Category::Other, Rule::Fallback)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sub(source: &str, comments: &str, lines: &[&str]) -> SourcePart {
        SourcePart {
            source: source.to_owned(),
            name: "P".to_owned(),
            shape: Shape::Subcircuit {
                pins: vec!["a".to_owned()],
            },
            lines: lines.iter().map(|l| (*l).to_owned()).collect(),
            comments: comments.to_owned(),
            order: 0,
        }
    }

    #[test]
    fn model_types_have_fixed_categories() {
        for (t, c) in [
            ("d", Category::Diodes),
            ("NPN", Category::Bipolar),
            ("pnp", Category::Bipolar),
            ("lpnp", Category::Bipolar),
            ("nmos", Category::Mosfets),
            ("pmos", Category::Mosfets),
            ("vdmos", Category::Mosfets),
            ("njf", Category::Jfets),
            ("pjf", Category::Jfets),
            ("sw", Category::Thyristors),
            ("csw", Category::Thyristors),
            ("d_and", Category::Digital),
        ] {
            assert_eq!(of_model_type(t), Some(c), "{t}");
        }
        assert_eq!(of_model_type("ako:"), None);
        let part = SourcePart {
            shape: Shape::Model {
                device_type: "npn".to_owned(),
            },
            ..sub("Manufacturer/x.lib", "", &[])
        };
        assert_eq!(classify(&part), (Category::Bipolar, Rule::ModelType));
    }

    #[test]
    fn source_folders_of_one_kind_decide() {
        let r = |s| classify(&sub(s, "timer", &[".subckt P a", "R1 a 0 1", ".ends"]));
        assert_eq!(
            r("Operational Amplifier/a.mod"),
            (Category::OpAmps, Rule::SourceFolder)
        );
        assert_eq!(
            r("Optocoupler/a.lib"),
            (Category::Optocouplers, Rule::SourceFolder)
        );
        assert_eq!(
            r("Digital Logic/a.lib"),
            (Category::Digital, Rule::SourceFolder)
        );
        assert_eq!(r("Diode/a.lib"), (Category::Diodes, Rule::SourceFolder));
        let t = sub(
            "Transistor/a.lib",
            "",
            &[
                ".subckt P a",
                "Q1 a a 0 qm",
                ".model qm NPN(BF=100)",
                ".ends",
            ],
        );
        assert_eq!(classify(&t), (Category::Bipolar, Rule::SourceFolder));
    }

    #[test]
    fn the_file_name_beats_the_comment() {
        let p = sub("uncategorized/x/OpAmp_TI.lib", "a voltage regulator", &[]);
        assert_eq!(classify(&p), (Category::OpAmps, Rule::FileName));
        let p = sub("uncategorized/x/timers.lib", "", &[]);
        assert_eq!(classify(&p), (Category::Timers, Rule::FileName));
    }

    #[test]
    fn a_comment_above_the_part_is_used_next() {
        let p = sub(
            "uncategorized/misc.lib",
            "* Low dropout voltage regulator",
            &[],
        );
        assert_eq!(classify(&p), (Category::Regulators, Rule::Comment));
        let p = sub("uncategorized/misc.lib", "* dual op amp, TI", &[]);
        assert_eq!(classify(&p), (Category::OpAmps, Rule::Comment));
        let p = sub(
            "uncategorized/misc.lib",
            "* high speed comparator with opamp input",
            &[],
        );
        assert_eq!(classify(&p), (Category::Comparators, Rule::Comment));
    }

    #[test]
    fn file_names_are_searched_for_pieces_of_words() {
        for (stem, c) in [
            ("StThyrTriac", Category::Thyristors),
            ("LTC_ampliop", Category::OpAmps),
            ("CoolMOSsimp", Category::Mosfets),
            ("transil_ST", Category::Diodes),
            ("IrfNmosFet", Category::Mosfets),
        ] {
            assert_eq!(by_file_name(stem), Some(c), "{stem}");
        }
        assert_eq!(by_file_name("analog"), None);
        let p = sub(
            "uncategorized/spice_complete/ti.lib",
            "* REV (N/A)  3 VOLT MODEL\n* CONNECTIONS:   NON-INVERTING INPUT\n*  | INVERTING INPUT",
            &[],
        );
        assert_eq!(classify(&p), (Category::OpAmps, Rule::Comment));
    }

    #[test]
    fn keywords_match_whole_words_or_marked_prefixes() {
        assert_eq!(by_keyword("description of the part"), None);
        assert_eq!(by_keyword("an SCR"), Some(Category::Thyristors));
        assert_eq!(by_keyword("IRF540N"), Some(Category::Mosfets));
    }

    #[test]
    fn a_single_device_sub_circuit_takes_its_category() {
        let m = sub(
            "uncategorized/misc.lib",
            "",
            &[
                ".subckt P d g s",
                "M1 d g s s mm",
                "D1 s d dd",
                "R1 g 0 1G",
                ".ends",
            ],
        );
        assert_eq!(classify(&m), (Category::Mosfets, Rule::SingleDevice));
        let two = sub(
            "uncategorized/misc.lib",
            "",
            &[".subckt P c b e", "Q1 c b x qm", "Q2 c x e qm", ".ends"],
        );
        assert_eq!(classify(&two), (Category::Other, Rule::Fallback));
    }

    #[test]
    fn every_category_has_its_own_folder() {
        let mut folders: Vec<_> = Category::ALL.iter().map(|c| c.folder()).collect();
        folders.dedup();
        assert_eq!(folders.len(), 12);
    }
}
