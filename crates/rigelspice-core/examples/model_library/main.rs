//! Generates the component model library of RigelSpice from Qucs-S (feature 010,
//! contracts/library-data.md). The maintainer runs it; the build never does.
//!
//! ```text
//! cargo run --release -p rigelspice-core --example model_library -- \
//!     --qucs-lib ../qucs_s/library --qucs-s <program> [--ngspice ngspice]
//! ```

mod convert;
mod correct;
mod export;
mod family_check;
mod lib_file;

use std::collections::{BTreeMap, BTreeSet};
use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;

use rigelspice_core::schematic::LibraryPart;
use serde::Serialize;

use convert::{Skip, convert};
use export::{Instance, Qucs};
use family_check::Outcome;
use lib_file::{LibEntry, ModelShape};

/// The libraries whose parts are offered.
const LIBRARIES: [&str; 20] = [
    "BJT_Darlington",
    "BJT_Extended",
    "Diodes",
    "DiodesSchottky",
    "Diodes_Extended",
    "GeDiodes",
    "LEDs",
    "MOSFETs",
    "NMOSFETs",
    "OpAmp_140",
    "OpAmp_544",
    "PIN_Diodes",
    "PMOSFETs",
    "SpiceOpamp",
    "Transistors",
    "VDMOS",
    "VDMOS_IR",
    "Varactor",
    "Varactor_RF",
    "Z-Diodes",
];

/// The libraries that are not offered, by reason (source-inventory.md).
const NOT_OFFERED: [(&str, &[&str]); 5] = [
    (
        "no RigelSpice symbol",
        &["JFETs", "Thyristor", "Tubes", "TubesExtended"],
    ),
    (
        "terminals differ from every symbol",
        &[
            "BF998",
            "Bridges",
            "DualGateMOSFET",
            "LaserDiodes",
            "Optocoupler",
            "Thermistor",
            "Varistors",
        ],
    ),
    (
        "integrated circuits, macros and other parts with no matching symbol",
        &[
            "555_timer",
            "Analog",
            "AudioIC",
            "Crystal",
            "Ideal",
            "Loudspeaker",
            "MixerIC",
            "Neon",
            "OutputDevices",
            "PWM_Controller",
            "PhotovoltaicRelay",
            "RC",
            "Regulators",
            "Transformers",
            "VoltageComparators",
            "VoltageReferences",
            "VoltageRegulators",
            "Xanalogue",
        ],
    ),
    (
        "outside the scope of the specification",
        &[
            "Cores",
            "Digital_AUX",
            "Digital_CD",
            "Digital_HC",
            "Digital_LV",
            "Digital_XSPICE",
            "FerritesAmidon",
            "FerritesEpcos",
            "FerritesFerroxcube",
            "SPICE_TLine",
        ],
    ),
    (
        "hidden by Qucs-S for ngspice (library/ngspice.blacklist)",
        &[
            "OpAmps",
            "Substrates",
            "XyceDigital",
            "Xyce_Digital_TTL_Technology",
        ],
    ),
];

/// The maintainer's approvals recorded in the plan of feature 010.
const APPROVALS: &str = "\
The following parts have no stated license or origin of their own. The maintainer approved
including them on 2026-11-29 because Qucs-S, a GPL project, distributes them (plan of feature
010). If an owner objects, the part is excluded and the data generated again.

| Parts | Source file |
|-------|-------------|
| `TL071`, `MAX495`, `ad822`, `OP491`, `LF356` | `library/SpiceOpamp.lib` |
| `TIP140`, `TIP141`, `TIP142`, `TIP145`, `TIP146`, `TIP147` | `library/BJT_Darlington.lib`, `library/BJT_Darlington/DarlingtonTIP14X.cir` |
";

/// How many parts of every library get a reference netlist.
const REFERENCES: usize = 2;

type Result<T> = std::result::Result<T, Box<dyn Error>>;

/// The program arguments.
struct Arguments {
    qucs_lib: PathBuf,
    qucs_s: PathBuf,
    ngspice: PathBuf,
}

fn arguments(mut words: impl Iterator<Item = String>) -> Result<Arguments> {
    let (mut qucs_lib, mut qucs_s, mut ngspice) = (None, None, PathBuf::from("ngspice"));
    while let Some(word) = words.next() {
        let value = words
            .next()
            .ok_or_else(|| format!("{word} needs a value"))?;
        match word.as_str() {
            "--qucs-lib" => qucs_lib = Some(PathBuf::from(value)),
            "--qucs-s" => qucs_s = Some(PathBuf::from(value)),
            "--ngspice" => ngspice = PathBuf::from(value),
            _ => return Err(format!("unknown argument {word}").into()),
        }
    }
    Ok(Arguments {
        qucs_lib: qucs_lib.ok_or("--qucs-lib <folder> is required")?,
        qucs_s: qucs_s.ok_or("--qucs-s <program> is required")?,
        ngspice,
    })
}

/// A library entry on its way to become a part.
struct Candidate {
    library: &'static str,
    entry: LibEntry,
    /// The note on a corrected value.
    correction: Option<String>,
    /// The component line given to Qucs-S, for a part made from one.
    line: Option<String>,
}

/// Applies `work` to every item on all processors, keeping the order of the items.
fn in_parallel<T: Sync, R: Send>(items: &[T], work: impl Fn(usize, &T) -> R + Sync) -> Vec<R> {
    let next = AtomicUsize::new(0);
    let results = Mutex::new(Vec::with_capacity(items.len()));
    let threads = thread::available_parallelism().map_or(4, |n| n.get());
    thread::scope(|scope| {
        for _ in 0..threads {
            scope.spawn(|| {
                loop {
                    let i = next.fetch_add(1, Ordering::Relaxed);
                    let Some(item) = items.get(i) else {
                        break;
                    };
                    let result = work(i, item);
                    if let Ok(mut results) = results.lock() {
                        results.push((i, result));
                    }
                }
            });
        }
    });
    let mut results = results.into_inner().unwrap_or_default();
    results.sort_by_key(|(i, _)| *i);
    results.into_iter().map(|(_, r)| r).collect()
}

/// The names of the `.lib` files of a folder.
fn library_files(folder: &Path) -> Result<BTreeSet<String>> {
    let mut names = BTreeSet::new();
    for entry in fs::read_dir(folder)? {
        let path = entry?.path();
        if path.extension().is_some_and(|e| e == "lib")
            && let Some(name) = path.file_stem().and_then(|s| s.to_str())
        {
            names.insert(name.to_owned());
        }
    }
    Ok(names)
}

/// Every library of the folder must be offered or listed as not offered.
fn account_for(found: &BTreeSet<String>) -> Result<()> {
    let listed: BTreeSet<String> = LIBRARIES
        .iter()
        .chain(NOT_OFFERED.iter().flat_map(|(_, names)| names.iter()))
        .map(|n| (*n).to_owned())
        .collect();
    let unknown: Vec<&String> = found.difference(&listed).collect();
    let missing: Vec<&String> = listed.difference(found).collect();
    if !unknown.is_empty() || !missing.is_empty() {
        return Err(format!(
            "the library folder changed: not accounted for {unknown:?}, missing {missing:?}"
        )
        .into());
    }
    Ok(())
}

/// An entry that gives no part: library, part name and reason.
type Excluded = (&'static str, String, String);

fn read_candidates(folder: &Path, excluded: &mut Vec<Excluded>) -> Result<Vec<Candidate>> {
    let mut candidates = Vec::new();
    for library in LIBRARIES {
        let path = folder.join(format!("{library}.lib"));
        let text = String::from_utf8_lossy(&fs::read(&path)?).into_owned();
        let parsed = lib_file::parse(&text).map_err(|e| format!("{library}: {e}"))?;
        excluded.extend(
            parsed
                .duplicates
                .into_iter()
                .map(|name| (library, name, "duplicate name".to_owned())),
        );
        for entry in parsed.entries {
            let shape = entry.shape();
            if matches!(shape, ModelShape::OtherComponent | ModelShape::Missing) {
                excluded.push((library, entry.name, Skip::Unsupported.to_string()));
                continue;
            }
            let mut line = None;
            let mut correction = None;
            if shape.is_component_line() {
                let original = entry.model.join("\n");
                match correct::correct(library, &entry.name, &original)? {
                    Some(c) => {
                        line = Some(c.line);
                        correction = Some(c.note);
                    }
                    None => line = Some(original.trim().to_owned()),
                }
            }
            candidates.push(Candidate {
                library,
                entry,
                correction,
                line,
            });
        }
    }
    Ok(candidates)
}

/// What Qucs-S writes for every candidate, and the version it names.
fn export_all(
    qucs: &Qucs,
    candidates: &[Candidate],
) -> Result<(Vec<std::result::Result<Instance, String>>, String)> {
    let mut lines = Vec::new();
    for (n, candidate) in candidates.iter().enumerate() {
        if let Some(line) = &candidate.line {
            lines.push(
                export::line_instance(line, n)
                    .ok_or_else(|| format!("{}: a short component line", candidate.entry.name))?,
            );
        }
    }
    let netlist = qucs.export("lines", &lines)?;
    let version = export::version(&netlist).unwrap_or("unknown").to_owned();
    let mut by_line = export::line_netlist(&netlist);
    let subcircuits: Vec<usize> = (0..candidates.len())
        .filter(|&n| candidates[n].line.is_none())
        .collect();
    let exported = in_parallel(&subcircuits, |_, &n| {
        let candidate = &candidates[n];
        let component = export::library_instance(n, candidate.library, &candidate.entry.name);
        let netlist = qucs.export(&format!("part{n}"), &[component])?;
        export::library_netlist(&netlist, n).ok_or_else(|| "no element line".to_owned())
    });
    let mut by_library: BTreeMap<usize, std::result::Result<Instance, String>> =
        subcircuits.into_iter().zip(exported).collect();
    let all = (0..candidates.len())
        .map(|n| {
            by_line
                .remove(&n)
                .map(Ok)
                .or_else(|| by_library.remove(&n))
                .unwrap_or_else(|| Err("no netlist".to_owned()))
        })
        .collect();
    Ok((all, version))
}

#[derive(Serialize)]
struct PartData<'a> {
    name: &'a str,
    symbol: &'a str,
    form: &'a str,
    model: &'a str,
    nodes: Vec<&'a str>,
    instance: &'a str,
    description: &'a [String],
    #[serde(skip_serializing_if = "Option::is_none")]
    correction: Option<&'a str>,
    definition: &'a [String],
}

#[derive(Serialize)]
struct LibraryData<'a> {
    library: &'a str,
    source: String,
    parts: Vec<PartData<'a>>,
}

#[derive(Serialize)]
struct ReferencePart<'a> {
    name: &'a str,
    /// The element line Qucs-S wrote.
    element: &'a str,
    /// The terminal or ground of each node of that line.
    nodes: Vec<&'a str>,
    /// The definition lines Qucs-S wrote.
    definition: Vec<String>,
}

#[derive(Serialize)]
struct Reference<'a> {
    library: &'a str,
    parts: Vec<ReferencePart<'a>>,
}

/// An offered part with what the generator keeps about it.
struct Offered<'a> {
    candidate: &'a Candidate,
    instance: &'a Instance,
    part: LibraryPart,
}

fn write_json(path: &Path, value: &impl Serialize) -> Result<()> {
    let mut text = serde_json::to_string_pretty(value)?;
    text.push('\n');
    fs::write(path, text)?;
    Ok(())
}

/// Removes the generated files of an earlier run and makes the folder.
fn clear(folder: &Path) -> Result<()> {
    fs::create_dir_all(folder)?;
    for entry in fs::read_dir(folder)? {
        let path = entry?.path();
        if path.extension().is_some_and(|e| e == "json") {
            fs::remove_file(path)?;
        }
    }
    Ok(())
}

/// The reference lines of a part: the definition as Qucs-S wrote it, with included files in place
/// of the lines that name them, so that it stands alone.
fn reference_definition(instance: &Instance) -> Result<Vec<String>> {
    let mut lines = Vec::new();
    for line in &instance.definition {
        let trimmed = line.trim();
        let lower = trimmed.to_ascii_lowercase();
        if lower == ".end" || trimmed.is_empty() {
            continue;
        }
        if lower.starts_with(".include ") {
            let path = trimmed[".include ".len()..].trim().trim_matches('"');
            lines.extend(
                fs::read_to_string(path)?
                    .lines()
                    .map(str::trim_end)
                    .filter(|l| !l.is_empty() && !l.trim().eq_ignore_ascii_case(".end"))
                    .map(str::to_owned),
            );
        } else {
            lines.push(line.clone());
        }
    }
    Ok(lines)
}

fn write_data(out: &Path, references: &Path, offered: &[Offered<'_>]) -> Result<()> {
    clear(out)?;
    clear(references)?;
    for library in LIBRARIES {
        let parts: Vec<&Offered<'_>> = offered
            .iter()
            .filter(|o| o.candidate.library == library)
            .collect();
        if parts.is_empty() {
            return Err(format!("{library}: no part passed").into());
        }
        let data = LibraryData {
            library,
            source: format!("library/{library}.lib"),
            parts: parts
                .iter()
                .map(|o| PartData {
                    name: o.part.name(),
                    symbol: o.part.symbol().as_str(),
                    form: o.part.form().as_str(),
                    model: o.part.model().as_str(),
                    nodes: o.part.nodes().iter().map(|n| n.as_str()).collect(),
                    instance: o.part.instance(),
                    description: &o.candidate.entry.description,
                    correction: o.candidate.correction.as_deref(),
                    definition: o.part.definition(),
                })
                .collect(),
        };
        write_json(&out.join(format!("{library}.json")), &data)?;
        let reference = Reference {
            library,
            parts: parts
                .iter()
                .take(REFERENCES)
                .map(|o| {
                    Ok(ReferencePart {
                        name: o.part.name(),
                        element: &o.instance.element,
                        nodes: o.part.nodes().iter().map(|n| n.as_str()).collect(),
                        definition: reference_definition(o.instance)?,
                    })
                })
                .collect::<Result<_>>()?,
        };
        write_json(&references.join(format!("{library}.json")), &reference)?;
    }
    Ok(())
}

fn write_excluded(out: &Path, excluded: &[Excluded]) -> Result<()> {
    let mut text = String::from(
        "# Qucs-S Libraries and Parts Not Offered\n\nGenerated by the model library generator; \
         do not edit.\n\n## Libraries not offered\n\n| Library | Reason |\n|---------|--------|\n",
    );
    for (reason, names) in NOT_OFFERED {
        for name in names {
            text.push_str(&format!("| {name} | {reason} |\n"));
        }
    }
    text.push_str(
        "\n## Parts not offered\n\n| Library | Part | Reason |\n|---------|------|--------|\n",
    );
    for (library, name, reason) in excluded {
        let reason = reason.replace('|', "/");
        text.push_str(&format!("| {library} | {name} | {reason} |\n"));
    }
    fs::write(out.join("EXCLUDED.md"), text)?;
    Ok(())
}

fn write_notice(
    out: &Path,
    qucs_lib: &Path,
    version: &str,
    candidates: &[Candidate],
) -> Result<()> {
    let revision = Command::new("git")
        .arg("-C")
        .arg(qucs_lib)
        .args(["rev-parse", "HEAD"])
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_owned())
        .ok_or("cannot read the Qucs-S revision with git")?;
    let mut sources = BTreeSet::new();
    for c in candidates {
        sources.insert(format!("library/{}.lib", c.library));
        sources.extend(
            c.entry
                .attached
                .iter()
                .map(|file| format!("library/{}/{file}", c.library)),
        );
    }
    let sources: Vec<String> = sources.iter().map(|s| format!("- `{s}`")).collect();
    let text = format!(
        "# Notice: Component Model Library\n\n\
The data in this folder is derived from the component libraries of\n\
[Qucs-S](https://github.com/ra3xdh/qucs_s), distributed under the GNU General Public License,\n\
version 2 or any later version. It is distributed here under GPL-3.0-or-later. Part\n\
descriptions and model comments keep their author, source and manufacturer lines.\n\n\
- Qucs-S revision: `{revision}`\n\
- Netlists written by Qucs-S {version}\n\n\
## Approved parts\n\n{APPROVALS}\n## Source files\n\n{}\n",
        sources.join("\n")
    );
    fs::write(out.join("NOTICE.md"), text)?;
    Ok(())
}

fn generate(args: &Arguments, work: &Path) -> Result<()> {
    account_for(&library_files(&args.qucs_lib)?)?;
    let mut excluded = Vec::new();
    let candidates = read_candidates(&args.qucs_lib, &mut excluded)?;
    println!("{} candidate parts; exporting", candidates.len());
    let qucs = Qucs::new(&args.qucs_s, &args.qucs_lib, &work.join("qucs"))?;
    let (instances, version) = export_all(&qucs, &candidates)?;
    let read = |path: &str| fs::read_to_string(path).map_err(|e| format!("{path}: {e}"));
    println!("converting and simulating");
    let checks = work.join("checks");
    fs::create_dir_all(&checks)?;
    let results = in_parallel(&candidates, |n, candidate| {
        let instance = instances[n]
            .as_ref()
            .map_err(|e| Skip::Invalid(e.clone()))?;
        let part = convert(candidate.library, &candidate.entry, instance, &read)?;
        match family_check::check(&part, &args.ngspice, &checks, &format!("p{n}")) {
            Outcome::Pass => Ok(part),
            Outcome::Behavior(what) => Err(Skip::Invalid(format!("family check: {what}"))),
            Outcome::Error(error) => Err(Skip::Invalid(error)),
        }
    });
    let mut offered = Vec::new();
    for ((candidate, instance), result) in candidates.iter().zip(&instances).zip(results) {
        match (result, instance) {
            (Ok(part), Ok(instance)) => offered.push(Offered {
                candidate,
                instance,
                part,
            }),
            (result, _) => {
                let reason = match result {
                    Err(Skip::Invalid(why)) if why.starts_with("family check") => why,
                    Err(skip) => skip.to_string(),
                    Ok(_) => "no netlist".to_owned(),
                };
                excluded.push((candidate.library, candidate.entry.name.clone(), reason));
            }
        }
    }
    let mut names = BTreeSet::new();
    for o in &offered {
        if !names.insert(o.part.model().as_str().to_ascii_lowercase()) {
            return Err(format!("two parts are named {}", o.part.model()).into());
        }
    }
    excluded.sort_by(|a, b| (a.0, &a.1).cmp(&(b.0, &b.1)));
    let core = Path::new(env!("CARGO_MANIFEST_DIR"));
    let out = core.join("library");
    write_data(&out, &core.join("tests/data/library_reference"), &offered)?;
    write_excluded(&out, &excluded)?;
    write_notice(&out, &args.qucs_lib, &version, &candidates)?;
    report(&offered, &excluded);
    Ok(())
}

/// Prints the counts per library and per symbol.
fn report(offered: &[Offered<'_>], excluded: &[Excluded]) {
    println!("{:<18} {:>7} {:>8}", "library", "offered", "excluded");
    for library in LIBRARIES {
        let ok = offered.iter().filter(|o| o.candidate.library == library);
        let not = excluded.iter().filter(|e| e.0 == library);
        println!("{library:<18} {:>7} {:>8}", ok.count(), not.count());
    }
    let mut symbols = BTreeMap::new();
    for o in offered {
        *symbols.entry(o.part.symbol().as_str()).or_insert(0usize) += 1;
    }
    let mut reasons = BTreeMap::new();
    for (_, _, reason) in excluded {
        let reason = reason.split([':', '(']).next().unwrap_or(reason).trim();
        *reasons.entry(reason).or_insert(0usize) += 1;
    }
    println!("offered: {} {symbols:?}", offered.len());
    println!("excluded: {} {reasons:?}", excluded.len());
}

fn main() -> Result<()> {
    let args = arguments(std::env::args().skip(1))?;
    let work = std::env::temp_dir().join(format!("rigelspice-library-{}", std::process::id()));
    fs::create_dir_all(&work)?;
    let result = generate(&args, &work);
    // The folder holds only copies and generated netlists.
    if let Err(e) = fs::remove_dir_all(&work) {
        eprintln!("cannot remove {}: {e}", work.display());
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arguments_are_read() {
        let words = ["--qucs-lib", "l", "--qucs-s", "q"].map(str::to_owned);
        let args = arguments(words.into_iter()).unwrap();
        assert_eq!(args.ngspice, PathBuf::from("ngspice"));
        assert!(arguments(["--qucs-s".to_owned()].into_iter()).is_err());
        assert!(arguments(["--x", "y"].map(str::to_owned).into_iter()).is_err());
    }

    #[test]
    fn every_library_is_listed_once() {
        let listed: Vec<&str> = LIBRARIES
            .into_iter()
            .chain(NOT_OFFERED.iter().flat_map(|(_, n)| n.iter().copied()))
            .collect();
        let unique: BTreeSet<&str> = listed.iter().copied().collect();
        assert_eq!(listed.len(), unique.len());
        assert_eq!(listed.len(), 63);
    }

    #[test]
    fn parallel_work_keeps_the_order() {
        let items: Vec<usize> = (0..200).collect();
        assert_eq!(in_parallel(&items, |_, &i| i * 2)[199], 398);
    }
}
