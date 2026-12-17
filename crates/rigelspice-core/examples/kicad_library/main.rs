//! Generates the RigelSpice model library from the KiCad SPICE Library (feature 036,
//! contracts/maintainer-tool.md). The maintainer runs it; the build never does.
//!
//! ```text
//! cargo run --release -p rigelspice-core --example kicad_library -- \
//!     --source ../../KiCad-Spice-Library [--ngspice ngspice] [--jobs 4] [--out models]
//! cargo run --release -p rigelspice-core --example kicad_library -- --check [--out models]
//! ```

mod category;
mod circuit;
mod correct;
mod runner;
mod scan;
mod toplevel;
mod write;

use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use rigelspice_core::external::{DiskReader, ModelFile};

use runner::{Attempt, Ngspice, Outcome, Simulator, verify};
use scan::{Exclusions, Shape, SourcePart};
use write::{Bundled, Row, Stamp, Totals};

/// The options of contracts/maintainer-tool.md.
#[derive(Debug)]
struct Options {
    source: Option<PathBuf>,
    ngspice: PathBuf,
    jobs: usize,
    out: PathBuf,
    timeout: Duration,
    check: bool,
}

fn options() -> Result<Options, String> {
    let mut o = Options {
        source: None,
        ngspice: PathBuf::from("ngspice"),
        jobs: 4,
        out: PathBuf::from("models"),
        timeout: Duration::from_secs(20),
        check: false,
    };
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        let mut value = || args.next().ok_or_else(|| format!("{arg} needs a value"));
        match arg.as_str() {
            "--source" => o.source = Some(PathBuf::from(value()?)),
            "--ngspice" => o.ngspice = PathBuf::from(value()?),
            "--out" => o.out = PathBuf::from(value()?),
            "--jobs" => {
                o.jobs = value()?
                    .parse()
                    .map_err(|_| "--jobs needs a number".to_owned())?;
            }
            "--timeout" => {
                let s: u64 = value()?
                    .parse()
                    .map_err(|_| "--timeout needs a number of seconds".to_owned())?;
                o.timeout = Duration::from_secs(s);
            }
            "--check" => o.check = true,
            other => return Err(format!("unknown option {other}")),
        }
    }
    o.jobs = o.jobs.max(1);
    Ok(o)
}

/// Today's date as `YYYY-MM-DD` (UTC).
fn today() -> String {
    let days = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs() / 86_400) as i64;
    // Civil date from days since 1970-01-01 (H. Hinnant's algorithm).
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!("{y:04}-{m:02}-{d:02}")
}

fn revision(source: &Path) -> String {
    Command::new("git")
        .arg("-C")
        .arg(source)
        .args(["rev-parse", "--short", "HEAD"])
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_owned())
        .unwrap_or_else(|| "unknown".to_owned())
}

/// The elements of the test circuit of a part, or `None` for a model type without one.
fn elements(part: &SourcePart) -> Option<String> {
    match &part.shape {
        Shape::Subcircuit { pins } => Some(circuit::subcircuit_circuit(&part.name, pins)),
        Shape::Model { device_type } => circuit::model_circuit(&part.name, device_type),
    }
}

/// Runs `work` on every index below `count` on `jobs` threads, printing progress.
fn parallel<T: Send>(count: usize, jobs: usize, work: impl Fn(usize) -> T + Sync) -> Vec<T> {
    let next = AtomicUsize::new(0);
    let done = AtomicUsize::new(0);
    let results: Mutex<Vec<(usize, T)>> = Mutex::new(Vec::with_capacity(count));
    let start = Instant::now();
    std::thread::scope(|s| {
        for _ in 0..jobs {
            s.spawn(|| {
                loop {
                    let i = next.fetch_add(1, Ordering::Relaxed);
                    if i >= count {
                        break;
                    }
                    let r = work(i);
                    results
                        .lock()
                        .unwrap_or_else(|e| e.into_inner())
                        .push((i, r));
                    let d = done.fetch_add(1, Ordering::Relaxed) + 1;
                    if d.is_multiple_of(500) || d == count {
                        eprintln!("{d}/{count} ({:.0} s)", start.elapsed().as_secs_f64());
                    }
                }
            });
        }
    });
    let mut results = results.into_inner().unwrap_or_else(|e| e.into_inner());
    results.sort_by_key(|(i, _)| *i);
    results.into_iter().map(|(_, r)| r).collect()
}

fn generate(
    o: &Options,
    source: &Path,
    sim: &Ngspice,
    version: &str,
) -> Result<(), Box<dyn Error>> {
    let models = source.join("Models");
    if !models.is_dir() {
        return Err(format!("{} has no Models folder", source.display()).into());
    }
    let started = Instant::now();
    let listed = Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/kicad_library/excluded.txt");
    let exclusions = Exclusions::parse(&fs::read_to_string(listed).unwrap_or_default());
    let found = scan::scan(&models, &exclusions);
    let files = scan::files(&models).len();
    eprintln!(
        "{} parts in {files} files; checking with {} jobs",
        found.parts.len(),
        o.jobs
    );
    let outcomes = parallel(found.parts.len(), o.jobs, |i| {
        let part = &found.parts[i];
        match elements(part) {
            Some(e) => verify(sim, &part.lines, &e),
            None => {
                let t = match &part.shape {
                    Shape::Model { device_type } => device_type.as_str(),
                    Shape::Subcircuit { .. } => "",
                };
                Outcome::Excluded(format!("unknown model type: {t}"))
            }
        }
    });
    let mut rows: Vec<Row> = found
        .rejected
        .iter()
        .map(|r| Row::excluded(&r.source, &r.name, r.kind, &r.reason))
        .collect();
    let mut bundled = Vec::new();
    for (part, outcome) in found.parts.iter().zip(outcomes) {
        match outcome {
            Outcome::Bundled { mode, corrections } => {
                let (category, rule) = category::classify(part);
                let b = Bundled {
                    part: part.clone(),
                    category,
                    rule,
                    mode,
                    corrections: corrections.iter().map(ToString::to_string).collect(),
                };
                rows.push(Row::bundled(&b));
                bundled.push(b);
            }
            Outcome::Excluded(reason) => {
                rows.push(Row::excluded(
                    &part.source,
                    &part.name,
                    part.shape.kind(),
                    &reason,
                ));
            }
        }
    }
    let stamp = Stamp {
        revision: &revision(source),
        ngspice: version,
    };
    let fresh = o.out.with_extension("new");
    let _ = fs::remove_dir_all(&fresh);
    fs::create_dir_all(&fresh)?;
    let empty = Vec::new();
    for ((category, name), group) in write::plan(&bundled) {
        let dir = fresh.join(category.folder());
        fs::create_dir_all(&dir)?;
        let notice = found.notices.get(group.source).unwrap_or(&empty);
        fs::write(dir.join(name), write::render(&group, notice, &stamp))?;
    }
    fs::write(fresh.join("REPORT.csv"), write::report(&rows))?;
    let totals = Totals::from_rows(&rows, files);
    fs::write(
        fresh.join("README.md"),
        write::readme(&totals, &stamp, &today()),
    )?;
    if o.out.exists() {
        fs::remove_dir_all(&o.out)?;
    }
    fs::rename(&fresh, &o.out)?;
    println!(
        "parts {}, bundled {}, excluded {}, in {:.0} min",
        totals.parts,
        totals.bundled,
        totals.parts - totals.bundled,
        started.elapsed().as_secs_f64() / 60.0
    );
    for (category, n) in &totals.by_category {
        println!("  {category}: {n}");
    }
    for (mode, n) in &totals.by_mode {
        println!("  mode {mode}: {n}");
    }
    for (reason, n) in &totals.by_reason {
        println!("  excluded, {reason}: {n}");
    }
    Ok(())
}

/// The mode a bundled file's name states: `Name (ltps).lib` → `ltps`.
fn mode_of(file: &Path) -> Option<&'static str> {
    let name = file.file_name()?.to_str()?;
    runner::MODES
        .into_iter()
        .find(|m| name.ends_with(&format!(" ({m}).lib")))
}

/// Splits one line of `REPORT.csv` (RFC 4180 quoting).
fn csv_fields(line: &str) -> Vec<String> {
    let mut out = vec![String::new()];
    let mut quoted = false;
    let mut chars = line.chars().peekable();
    while let Some(c) = chars.next() {
        let field = out.last_mut().expect("one field at least");
        match c {
            '"' if quoted && chars.peek() == Some(&'"') => {
                chars.next();
                field.push('"');
            }
            '"' => quoted = !quoted,
            ',' if !quoted => out.push(String::new()),
            _ => field.push(c),
        }
    }
    out
}

/// A bundled part as the report and a file name it: (category folder, source, mode, kind, name in
/// lower case).
type Listed = (String, String, String, String, String);

/// The bundled parts of `REPORT.csv`.
fn bundled_in_report(out: &Path) -> std::collections::HashSet<Listed> {
    let text = fs::read_to_string(out.join("REPORT.csv")).unwrap_or_default();
    text.lines()
        .skip(1)
        .map(csv_fields)
        .filter(|f| f.len() == 9 && f[3] == "bundled")
        .map(|f| {
            (
                f[4].clone(),
                f[0].clone(),
                f[5].clone(),
                f[2].clone(),
                f[1].to_ascii_lowercase(),
            )
        })
        .collect()
}

/// Checks every bundled part and file again (SC-001). Only the parts the report lists as bundled
/// are run alone: the definitions they need, which a file also holds, may have been left out as
/// parts of their own. Returns the failures.
fn check(out: &Path, sim: &dyn Simulator, jobs: usize) -> Vec<String> {
    let listed = bundled_in_report(out);
    let files: Vec<PathBuf> = scan::files(out)
        .into_iter()
        .filter(|p| p.extension().is_some_and(|e| e == "lib"))
        .collect();
    let mut work: Vec<(String, Option<&'static str>, String, String)> = Vec::new();
    let mut failures = Vec::new();
    for path in &files {
        let shown = scan::relative(out, path);
        let mode = mode_of(path);
        let file = match ModelFile::read(&DiskReader, path, &shown, None) {
            Ok(f) => f,
            Err(e) => {
                failures.push(format!("{shown}: {e}"));
                continue;
            }
        };
        let whole = fs::read(path).map(|b| scan::decode(&b)).unwrap_or_default();
        let source = whole
            .lines()
            .find_map(|l| l.strip_prefix("* Source: KiCad SPICE Library, Models/"))
            .unwrap_or("")
            .to_owned();
        let category = path
            .parent()
            .and_then(|p| p.file_name())
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        let is_listed = |kind: &str, name: &str| {
            listed.contains(&(
                category.clone(),
                source.clone(),
                mode.unwrap_or("").to_owned(),
                kind.to_owned(),
                name.to_ascii_lowercase(),
            ))
        };
        work.push((
            shown.clone(),
            mode,
            whole.clone(),
            "R1 rsa 0 1k\nV1 rsa 0 1".to_owned(),
        ));
        // A name defined twice in a file is one part, as in the report: the first definition.
        let mut seen = std::collections::HashSet::new();
        for part in file.parts().unwrap_or_default() {
            if !is_listed("subckt", &part.name) || !seen.insert(part.name.to_ascii_lowercase()) {
                continue;
            }
            match file.definition(&part.name) {
                Ok(def) => work.push((
                    format!("{shown}: {}", part.name),
                    mode,
                    def.lines().join("\n"),
                    circuit::subcircuit_circuit(&part.name, &part.pins),
                )),
                Err(e) => failures.push(format!("{shown}: {}: {e}", part.name)),
            }
        }
        let top = toplevel::top_level(&file, &whole);
        let mut seen = std::collections::HashSet::new();
        for m in top.models {
            if !is_listed("model", &m.name) || !seen.insert(m.name.to_ascii_lowercase()) {
                continue;
            }
            let Some(e) = circuit::model_circuit(&m.name, &m.device_type) else {
                failures.push(format!("{shown}: {}: no test circuit", m.name));
                continue;
            };
            let include: Vec<String> = top.globals.iter().cloned().chain([m.line]).collect();
            work.push((format!("{shown}: {}", m.name), mode, include.join("\n"), e));
        }
    }
    let parts = work.len() - files.len();
    if parts + failures.len() != listed.len() {
        failures.push(format!(
            "the report lists {} bundled parts, the files hold {parts}",
            listed.len()
        ));
    }
    eprintln!("checking {} files, {} runs", files.len(), work.len());
    let results = parallel(work.len(), jobs, |i| {
        let (what, mode, include, elements) = &work[i];
        match sim.run(include, &circuit::netlist(elements), *mode) {
            Attempt::Passed => None,
            Attempt::Failed(line) => Some(format!("{what}: {line}")),
            Attempt::TimedOut => Some(format!("{what}: time limit")),
        }
    });
    failures.extend(results.into_iter().flatten());
    failures
}

fn main() -> Result<(), Box<dyn Error>> {
    let o = options()?;
    let sim = Ngspice {
        program: o.ngspice.clone(),
        timeout: o.timeout,
    };
    let version = sim.check_version()?;
    if o.check {
        let failures = check(&o.out, &sim, o.jobs);
        for f in &failures {
            println!("FAIL {f}");
        }
        println!("{} failures", failures.len());
        if !failures.is_empty() {
            std::process::exit(1);
        }
        return Ok(());
    }
    let source = o
        .source
        .clone()
        .ok_or("--source names the KiCad SPICE Library folder (or use --check)")?;
    generate(&o, &source, &sim, &version)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_mode_is_read_from_the_file_name() {
        assert_eq!(
            mode_of(Path::new("m/Op-Amps/OpAmp_TI (ltps).lib")),
            Some("ltps")
        );
        assert_eq!(mode_of(Path::new("m/Op-Amps/OpAmp_TI (TI).lib")), None);
        assert_eq!(
            mode_of(Path::new("m/Op-Amps/OpAmp_TI (TI) (hs).lib")),
            Some("hs")
        );
    }

    #[test]
    fn report_lines_are_split_with_quotes() {
        assert_eq!(
            csv_fields("a,\"b, \"\"c\"\"\",,d"),
            ["a", "b, \"c\"", "", "d"]
        );
    }

    #[test]
    fn today_is_a_date() {
        let d = today();
        assert_eq!(d.len(), 10);
        assert!(d.starts_with("20"));
    }
}
