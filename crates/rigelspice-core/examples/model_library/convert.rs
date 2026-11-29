//! Turning the netlist lines of Qucs-S into library parts (research R3 and R4).

use std::collections::HashSet;
use std::fmt;

use rigelspice_core::schematic::{LibraryPart, PartFields, PartForm, PartSymbol};

use crate::export::Instance;
use crate::lib_file::{LibEntry, ModelShape};

/// The prefixes of the model names Qucs-S gives to component lines.
const QUCS_MODELS: [&str; 4] = ["DMOD_", "QMOD_", "MMOD_", "VDMOS_"];

/// The instance parameter that repeats the ngspice default and that a RigelSpice device line
/// does not hold.
const DEFAULT_AREA: &str = "AREA=1.0";

/// Why a library entry gives no part.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Skip {
    /// The part has another number of terminals than the symbol.
    Terminals(usize),
    /// The component type has no RigelSpice symbol.
    Unsupported,
    /// The exported netlist cannot be turned into a part.
    Invalid(String),
}

impl fmt::Display for Skip {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Skip::Terminals(n) => write!(f, "terminals ({n})"),
            Skip::Unsupported => f.write_str("unsupported type"),
            Skip::Invalid(reason) => write!(f, "ngspice error: {reason}"),
        }
    }
}

/// What the sub-circuit parts of a library are.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Family {
    Diode,
    Bjt,
    Nmos,
    Pmos,
    /// MOS transistors of both polarities.
    Mos,
    OpAmp,
}

fn family(library: &str) -> Option<Family> {
    Some(match library {
        "Z-Diodes" | "LEDs" | "Varactor_RF" | "PIN_Diodes" => Family::Diode,
        "Transistors" | "BJT_Darlington" => Family::Bjt,
        "NMOSFETs" => Family::Nmos,
        "PMOSFETs" => Family::Pmos,
        "MOSFETs" => Family::Mos,
        "OpAmp_140" | "OpAmp_544" | "SpiceOpamp" => Family::OpAmp,
        _ => return None,
    })
}

/// The definition and model name of a part.
pub fn definition_name(library: &str, part: &str) -> String {
    format!("{library}_{part}")
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
        .collect()
}

/// The diode symbol of an entry of `library`.
fn diode_symbol(library: &str, description: &[String]) -> PartSymbol {
    let schottky = || {
        description
            .iter()
            .any(|l| l.to_ascii_lowercase().contains("schottky"))
    };
    match library {
        "Z-Diodes" => PartSymbol::Zener,
        "DiodesSchottky" => PartSymbol::Schottky,
        "LEDs" => PartSymbol::Led,
        "Diodes" if schottky() => PartSymbol::Schottky,
        _ => PartSymbol::Diode,
    }
}

/// The first word of a line in lower case and the second one without a parameter list. Comment
/// and continuation lines give `None`.
fn words(line: &str) -> Option<(String, String)> {
    let line = line.trim_start();
    if line.starts_with(['*', '+']) {
        return None;
    }
    let mut words = line.split_whitespace();
    let first = words.next()?.to_ascii_lowercase();
    let second = words.next().unwrap_or("");
    Some((first, second.split('(').next().unwrap_or("").to_owned()))
}

/// The type of the first `.model` line whose type is one of `types`, in lower case.
fn model_type(definition: &[String], types: [&str; 2]) -> Option<String> {
    definition.iter().find_map(|line| {
        let (first, _) = words(line)?;
        if first != ".model" {
            return None;
        }
        let kind: String = line
            .split_whitespace()
            .nth(2)?
            .chars()
            .take_while(char::is_ascii_alphabetic)
            .collect::<String>()
            .to_ascii_lowercase();
        types.contains(&kind.as_str()).then_some(kind)
    })
}

/// A sub-circuit or a `.model` that stands at the top level of a netlist, with the comment lines
/// before it.
#[derive(Clone, Debug)]
struct Item {
    /// Definition name.
    name: String,
    subcircuit: bool,
    comments: Vec<String>,
    lines: Vec<String>,
}

/// Splits definition lines into their top-level items and the comments after the last one.
fn items(lines: &[String]) -> Result<(Vec<Item>, Vec<String>), String> {
    let mut items: Vec<Item> = Vec::new();
    let mut comments: Vec<String> = Vec::new();
    let mut open: Option<Item> = None;
    let mut depth = 0usize;
    for line in lines {
        let line = line.trim_end();
        if line.trim().is_empty() {
            continue;
        }
        let word = words(line);
        let first = word.as_ref().map(|(first, _)| first.as_str());
        if let Some(item) = open.as_mut() {
            item.lines.push(line.to_owned());
            match first {
                Some(".subckt") => depth += 1,
                Some(".ends") => {
                    depth -= 1;
                    if depth == 0 {
                        items.extend(open.take());
                    }
                }
                _ => {}
            }
            continue;
        }
        if line.trim_start().starts_with('+') {
            match items.last_mut() {
                Some(item) if !item.subcircuit && comments.is_empty() => {
                    item.lines.push(line.to_owned());
                }
                _ => return Err(format!("stray continuation line '{line}'")),
            }
            continue;
        }
        let Some((first, second)) = word else {
            comments.push(line.to_owned());
            continue;
        };
        match first.as_str() {
            ".end" => {}
            ".subckt" | ".model" => {
                let item = Item {
                    name: second,
                    subcircuit: first == ".subckt",
                    comments: std::mem::take(&mut comments),
                    lines: vec![line.to_owned()],
                };
                if item.subcircuit {
                    depth = 1;
                    open = Some(item);
                } else {
                    items.push(item);
                }
            }
            _ => return Err(format!("line outside a definition: '{line}'")),
        }
    }
    match open {
        Some(item) => Err(format!("'{}' is not closed", item.name)),
        None => Ok((items, comments)),
    }
}

/// The definition names that the `X` lines of `lines` call, in lower case.
fn calls(lines: &[String]) -> HashSet<String> {
    lines
        .iter()
        .map(|l| l.trim_start())
        .filter(|l| l.starts_with(['x', 'X']))
        .filter_map(|l| {
            l.split_whitespace()
                .take_while(|w| !w.contains('=') && !w.eq_ignore_ascii_case("params:"))
                .last()
        })
        .map(str::to_ascii_lowercase)
        .collect()
}

/// The path of an `.include` line.
fn included_path(line: &str) -> Option<&str> {
    let (first, _) = words(line)?;
    if first != ".include" && first != ".inc" {
        return None;
    }
    let rest = line.trim_start().split_once(char::is_whitespace)?.1.trim();
    Some(rest.trim_matches('"'))
}

/// The items of the included `file` that `called` names, directly or through each other, and its
/// top-level models.
fn needed(file: &str, called: &HashSet<String>) -> Result<Vec<Item>, String> {
    let lines: Vec<String> = file.lines().map(str::to_owned).collect();
    let (all, _) = items(&lines)?;
    let mut wanted = called.clone();
    loop {
        let before = wanted.len();
        for item in &all {
            if item.subcircuit && wanted.contains(&item.name.to_ascii_lowercase()) {
                wanted.extend(calls(&item.lines));
            }
        }
        if wanted.len() == before {
            break;
        }
    }
    Ok(all
        .into_iter()
        .filter(|i| !i.subcircuit || wanted.contains(&i.name.to_ascii_lowercase()))
        .collect())
}

/// Makes the exported lines of a sub-circuit part into one self-contained definition named
/// `name`. `called` is the name its instance line calls.
fn self_contained(
    lines: &[String],
    called: &str,
    library: &str,
    name: &str,
    read: &dyn Fn(&str) -> Result<String, String>,
) -> Result<Vec<String>, String> {
    let (includes, own): (Vec<String>, Vec<String>) = lines
        .iter()
        .cloned()
        .partition(|l| included_path(l).is_some());
    let (mut all, rest) = items(&own)?;
    let own_calls = calls(&own);
    let mut included = Vec::new();
    for line in &includes {
        let path = included_path(line).unwrap_or_default();
        included.extend(needed(&read(path)?, &own_calls)?);
    }
    let prefix: String = library.chars().take(4).collect::<String>().to_lowercase();
    let outer = all
        .iter()
        .position(|i| i.subcircuit && i.name.eq_ignore_ascii_case(called))
        // Qucs-S names some definitions differently from the part it calls.
        .or_else(|| {
            all.iter()
                .rposition(|i| i.subcircuit && i.name.to_lowercase().starts_with(&prefix))
        })
        .ok_or_else(|| format!("no definition of '{called}'"))?;
    let outer = all.remove(outer);
    let mut lines = outer.lines.into_iter();
    let head = lines.next().ok_or("an empty definition")?;
    let mut out = outer.comments;
    // The head line with its name replaced.
    let mut words = head.split_whitespace();
    let keyword = words.next().unwrap_or(".SUBCKT").to_owned();
    words.next();
    let ports: Vec<&str> = words.collect();
    out.push(format!("{keyword} {name}  {}", ports.join(" ")));
    let mut body: Vec<String> = lines.collect();
    let continuations = body
        .iter()
        .take_while(|l| l.trim_start().starts_with('+'))
        .count();
    out.extend(body.drain(..continuations));
    for helper in included.into_iter().chain(all) {
        out.extend(helper.comments);
        out.extend(helper.lines);
    }
    if let Some(last) = body.pop() {
        out.extend(body);
        let end = last.split_whitespace().next().unwrap_or(".ENDS");
        out.extend(rest);
        let closing = if last.split_whitespace().nth(1).is_some() {
            format!("{end} {name}")
        } else {
            last
        };
        out.push(closing);
    }
    Ok(out)
}

fn invalid(reason: impl fmt::Display) -> Skip {
    Skip::Invalid(reason.to_string())
}

/// A part made from a component line: one `.model` line and instance parameters.
fn device(library: &str, entry: &LibEntry, instance: &Instance) -> Result<PartFields, Skip> {
    let tokens: Vec<&str> = instance.element.split_whitespace().collect();
    let at = tokens
        .iter()
        .position(|t| {
            let t = t.to_ascii_uppercase();
            QUCS_MODELS.iter().any(|p| t.starts_with(p))
        })
        .ok_or_else(|| invalid("the element line names no model"))?;
    let qucs_name = tokens[at];
    let parameters: Vec<&str> = tokens[at + 1..]
        .iter()
        .copied()
        .filter(|t| !t.eq_ignore_ascii_case(DEFAULT_AREA))
        .collect();
    let name = definition_name(library, &entry.name);
    let model = instance
        .definition
        .first()
        .ok_or_else(|| invalid("no model line"))?
        .replacen(qucs_name, &name, 1);
    let definition = vec![model];
    let (symbol, nodes): (PartSymbol, &[&str]) = match entry.shape() {
        ModelShape::Diode => (diode_symbol(library, &entry.description), &["a", "k"]),
        ModelShape::Bjt => {
            let kind = model_type(&definition, ["npn", "pnp"])
                .and_then(|k| PartSymbol::parse(&k))
                .ok_or_else(|| invalid("the model is neither NPN nor PNP"))?;
            (kind, &["c", "b", "e"])
        }
        ModelShape::Mosfet => {
            let kind = model_type(&definition, ["nmos", "pmos"])
                .and_then(|k| PartSymbol::parse(&k))
                .ok_or_else(|| invalid("the model is neither NMOS nor PMOS"))?;
            (kind, &["d", "g", "s", "s"])
        }
        ModelShape::Vdmos => {
            let p_channel = definition[0].to_ascii_lowercase().contains("pchan");
            let kind = if p_channel {
                PartSymbol::Pmos
            } else {
                PartSymbol::Nmos
            };
            (kind, &["d", "g", "s"])
        }
        _ => return Err(Skip::Unsupported),
    };
    Ok(PartFields {
        library: library.to_owned(),
        name: entry.name.clone(),
        symbol,
        form: PartForm::Device,
        model: name,
        nodes: nodes.iter().map(|n| (*n).to_owned()).collect(),
        instance: parameters.join(" "),
        definition,
    })
}

/// A part made from a sub-circuit.
fn subcircuit(
    library: &str,
    entry: &LibEntry,
    instance: &Instance,
    read: &dyn Fn(&str) -> Result<String, String>,
) -> Result<PartFields, Skip> {
    let family = family(library).ok_or(Skip::Unsupported)?;
    let tokens: Vec<&str> = instance.element.split_whitespace().collect();
    // The element name, the ground node, the ports and the definition name.
    let (Some(called), Some(ports)) = (tokens.last(), tokens.len().checked_sub(3)) else {
        return Err(invalid("a short element line"));
    };
    let expected = match family {
        Family::Diode => 2,
        Family::OpAmp => 5,
        Family::Bjt | Family::Nmos | Family::Pmos | Family::Mos => 3,
    };
    if ports != expected {
        return Err(Skip::Terminals(ports));
    }
    let name = definition_name(library, &entry.name);
    let definition = self_contained(&instance.definition, called, library, &name, read)
        .map_err(Skip::Invalid)?;
    let polarity = |types| {
        model_type(&definition, types)
            .and_then(|k| PartSymbol::parse(&k))
            .ok_or_else(|| invalid("the definition has no transistor model"))
    };
    let (symbol, nodes): (PartSymbol, &[&str]) = match family {
        Family::Diode => (diode_symbol(library, &entry.description), &["0", "k", "a"]),
        Family::Bjt => (polarity(["npn", "pnp"])?, &["0", "c", "b", "e"]),
        Family::Nmos => (PartSymbol::Nmos, &["0", "g", "d", "s"]),
        Family::Pmos => (PartSymbol::Pmos, &["0", "g", "d", "s"]),
        Family::Mos => (polarity(["nmos", "pmos"])?, &["0", "g", "d", "s"]),
        Family::OpAmp => (PartSymbol::OpAmp, &["0", "inp", "inn", "vp", "vn", "out"]),
    };
    Ok(PartFields {
        library: library.to_owned(),
        name: entry.name.clone(),
        symbol,
        form: PartForm::Subcircuit,
        model: name,
        nodes: nodes.iter().map(|n| (*n).to_owned()).collect(),
        instance: String::new(),
        definition,
    })
}

/// The part of `entry` of `library` that Qucs-S wrote as `instance`. `read` returns the text of
/// an included file.
///
/// # Errors
///
/// Returns why the entry gives no part.
pub fn convert(
    library: &str,
    entry: &LibEntry,
    instance: &Instance,
    read: &dyn Fn(&str) -> Result<String, String>,
) -> Result<LibraryPart, Skip> {
    let fields = match entry.shape() {
        ModelShape::Subcircuit => subcircuit(library, entry, instance, read)?,
        shape if shape.is_component_line() => device(library, entry, instance)?,
        _ => return Err(Skip::Unsupported),
    };
    LibraryPart::new(fields).map_err(invalid)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(name: &str, model: &str, description: &str) -> LibEntry {
        LibEntry {
            name: name.to_owned(),
            description: vec![description.to_owned()],
            model: vec![model.to_owned()],
            attached: Vec::new(),
        }
    }

    fn instance(element: &str, definition: &str) -> Instance {
        Instance {
            element: element.to_owned(),
            definition: definition.lines().map(str::to_owned).collect(),
        }
    }

    fn no_files(path: &str) -> Result<String, String> {
        Err(format!("no file {path}"))
    }

    fn made(library: &str, e: &LibEntry, i: &Instance) -> LibraryPart {
        convert(library, e, i, &no_files).unwrap()
    }

    fn nodes(part: &LibraryPart) -> String {
        let nodes: Vec<&str> = part.nodes().iter().map(|n| n.as_str()).collect();
        nodes.join(" ")
    }

    #[test]
    fn names_use_only_letters_digits_and_underscores() {
        assert_eq!(definition_name("Z-Diodes", "1N5.1/A"), "Z_Diodes_1N5_1_A");
    }

    #[test]
    fn a_diode_line() {
        let e = entry("BAS40", "<Diode D>", "Schottky diode Si");
        let i = instance(
            "DP1 0 0 DMOD_P1 AREA=1.0",
            ".MODEL DMOD_P1 D (Is=1P Bv=75 )",
        );
        let part = made("Diodes", &e, &i);
        assert_eq!(part.symbol(), PartSymbol::Schottky);
        assert_eq!(part.definition(), [".MODEL Diodes_BAS40 D (Is=1P Bv=75 )"]);
        assert_eq!(part.instance(), "");
        assert_eq!(nodes(&part), "a k");
        // Only `Diodes` reads the description.
        assert_eq!(made("GeDiodes", &e, &i).symbol(), PartSymbol::Diode);
        assert_eq!(
            made("DiodesSchottky", &e, &i).symbol(),
            PartSymbol::Schottky
        );
    }

    #[test]
    fn transistor_lines() {
        let e = entry("q", "<_BJT T>", "");
        let i = instance("QP2 a b c QMOD_P2 AREA=1.0", ".MODEL QMOD_P2 pnp (Is=1)");
        let part = made("Transistors", &e, &i);
        assert_eq!(
            (part.symbol(), nodes(&part).as_str()),
            (PartSymbol::Pnp, "c b e")
        );

        let e = entry("m", "<_MOSFET M>", "");
        let i = instance(
            "MP3 a b c c MMOD_P3 L=1U W=2U",
            ".MODEL MMOD_P3 PMOS (Vt0=-1)",
        );
        let part = made("MOSFETs", &e, &i);
        assert_eq!(part.symbol(), PartSymbol::Pmos);
        assert_eq!(part.instance(), "L=1U W=2U");
        assert_eq!(nodes(&part), "d g s s");

        let e = entry("v", "<VDMOS V>", "");
        let i = instance("MP4 a b c VDMOS_P4 ", ".MODEL VDMOS_P4 VDMOS(pchan VtO=-1)");
        let part = made("VDMOS", &e, &i);
        assert_eq!(
            (part.symbol(), nodes(&part).as_str()),
            (PartSymbol::Pmos, "d g s")
        );
        assert_eq!(part.model().as_str(), "VDMOS_v");
    }

    #[test]
    fn a_subcircuit_with_a_differing_name_and_a_final_end() {
        let e = entry("1N5377B", ".Def:x _a _b", "");
        let i = instance(
            "XP5 0 _net0 _net1 Z_Diodes_1N5377B",
            ".SUBCKT Z-Diodes_1N5377B  gnd  _net0 _net1\nDD1 _net1 _net0 DMOD_D1 \n\
             .MODEL DMOD_D1 D(Is=1) \n.ENDS\n.end",
        );
        let part = made("Z-Diodes", &e, &i);
        assert_eq!(part.symbol(), PartSymbol::Zener);
        assert_eq!(nodes(&part), "0 k a");
        assert_eq!(
            part.definition()[0],
            ".SUBCKT Z_Diodes_1N5377B  gnd _net0 _net1"
        );
        assert_eq!(part.definition().last().unwrap(), ".ENDS");
        assert!(!part.definition().iter().any(|l| l == ".end"));
    }

    #[test]
    fn helpers_move_inside_the_part() {
        let e = entry("LF356", ".Def:x", "");
        let i = instance(
            "XP6 0 a b c d e SpiceOpamp_LF356",
            "* head\n.SUBCKT LF356_sub 1 2 3 4 5\nR1 1 2 1\n.ENDS LF356_sub\n.end\n\
             .SUBCKT SpiceOpamp_LF356  gnd a b c d e\n+ PARAMS: x=1\nXX1 a b c d e LF356_sub\n\
             .ENDS SpiceOpamp_LF356",
        );
        let part = made("SpiceOpamp", &e, &i);
        assert_eq!(
            part.definition(),
            [
                ".SUBCKT SpiceOpamp_LF356  gnd a b c d e",
                "+ PARAMS: x=1",
                "* head",
                ".SUBCKT LF356_sub 1 2 3 4 5",
                "R1 1 2 1",
                ".ENDS LF356_sub",
                "XX1 a b c d e LF356_sub",
                ".ENDS SpiceOpamp_LF356",
            ]
        );
        assert_eq!(nodes(&part), "0 inp inn vp vn out");
    }

    #[test]
    fn an_included_file_is_copied_with_its_notices() {
        let file = "*** From file A.LIB\n.SUBCKT tip140 1 2 3\nQ1 1 2 3 qm\n.MODEL qm npn\n\
                    +IS=1\n.ENDS\n*** From file B.LIB\n.SUBCKT tip145 1 2 3\n.MODEL qm pnp\n\
                    Q1 1 2 3 qm\n.ENDS\n";
        let e = entry("TIP140", ".Def:x", "");
        let i = instance(
            "XP7 0 a b c BJT_Darlington_TIP140",
            ".INCLUDE \"/tmp/x/D.cir\"\n\n.SUBCKT BJT_Darlington_TIP140  gnd a b c \n\
             XX1  a b c TIP140 \n.ENDS",
        );
        let read = |path: &str| {
            assert_eq!(path, "/tmp/x/D.cir");
            Ok(file.to_owned())
        };
        let part = convert("BJT_Darlington", &e, &i, &read).unwrap();
        assert_eq!(part.symbol(), PartSymbol::Npn);
        let text = part.definition().join("\n");
        assert!(text.contains("*** From file A.LIB"), "{text}");
        assert!(!text.contains("tip145"), "{text}");
        assert!(!text.contains("/tmp/"), "{text}");
    }

    #[test]
    fn parts_that_do_not_fit_are_skipped() {
        let e = entry("d", ".Def:x", "");
        let i = instance(
            "XP8 0 a b c PIN_Diodes_d",
            ".SUBCKT PIN_Diodes_d gnd a b c\n.ENDS",
        );
        assert_eq!(
            convert("PIN_Diodes", &e, &i, &no_files),
            Err(Skip::Terminals(3))
        );
        let e = entry("j", "<JFET J>", "");
        assert_eq!(
            convert("BJT_Extended", &e, &i, &no_files),
            Err(Skip::Unsupported)
        );
    }
}
