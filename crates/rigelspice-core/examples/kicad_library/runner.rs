//! Running ngspice on a part and deciding whether it passes (research R3, R4).

use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use crate::circuit::INCLUDE;
use crate::correct::{Correction, correct};

/// The library modes tried, in order, after the attempts without a mode.
pub const MODES: [&str; 4] = ["ltps", "ps", "lt", "hs"];

/// The result of one ngspice run.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Attempt {
    Passed,
    /// The first line that shows the failure, or what went wrong around ngspice.
    Failed(String),
    TimedOut,
}

/// Something that runs a netlist with included definitions.
pub trait Simulator: Sync {
    /// Runs `netlist`, which includes `ext.inc` holding `include`, in `mode` (`None`: no mode).
    fn run(&self, include: &str, netlist: &str, mode: Option<&str>) -> Attempt;
}

/// Words in ngspice's output that show a failure. ngspice exits with success after many errors, so
/// its messages must be read.
const FAILURE_WORDS: [&str; 8] = [
    "error",
    "fatal",
    "unknown",
    "undefined",
    "singular",
    "aborted",
    "too small",
    "no convergence",
];

/// The pass rule: exit success and no line showing a failure.
pub fn judge(success: bool, output: &str) -> Attempt {
    let bad = output.lines().find(|line| {
        let lower = line.to_ascii_lowercase();
        FAILURE_WORDS.iter().any(|w| lower.contains(w))
    });
    match (success, bad) {
        (true, None) => Attempt::Passed,
        (_, Some(line)) => Attempt::Failed(line.trim().to_owned()),
        (false, None) => Attempt::Failed("ngspice ended with an error status".to_owned()),
    }
}

/// How a part fared.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    Bundled {
        mode: Option<&'static str>,
        corrections: Vec<Correction>,
    },
    Excluded(String),
}

/// The reason written for a failed first attempt.
fn reason(attempt: &Attempt) -> String {
    match attempt {
        Attempt::Passed => String::new(),
        Attempt::TimedOut => "time limit".to_owned(),
        Attempt::Failed(line) if line.to_ascii_lowercase().contains("unknown subckt") => {
            format!("needs a definition from another file: {line}")
        }
        Attempt::Failed(line) => format!("fails in ngspice: {line}"),
    }
}

/// Checks a part in the order of research R4: no mode as written, no mode corrected, then each
/// library mode as written and corrected. The first pass wins.
pub fn verify(sim: &dyn Simulator, lines: &[String], elements: &str) -> Outcome {
    let netlist = crate::circuit::netlist(elements);
    let raw = lines.join("\n");
    let (fixed_lines, corrections) = correct(lines);
    let fixed = (!corrections.is_empty()).then(|| fixed_lines.join("\n"));
    let mut first = None;
    for mode in std::iter::once(None).chain(MODES.iter().map(|m| Some(*m))) {
        let attempt = sim.run(&raw, &netlist, mode);
        if attempt == Attempt::Passed {
            return Outcome::Bundled {
                mode,
                corrections: Vec::new(),
            };
        }
        let timed_out = attempt == Attempt::TimedOut;
        first.get_or_insert(attempt);
        if let Some(fixed) = &fixed
            && sim.run(fixed, &netlist, mode) == Attempt::Passed
        {
            return Outcome::Bundled { mode, corrections };
        }
        // A part that hangs would hang in every mode: do not spend the time again.
        if timed_out && mode.is_none() {
            break;
        }
    }
    Outcome::Excluded(reason(first.as_ref().unwrap_or(&Attempt::TimedOut)))
}

/// ngspice as a child process, in a fresh folder for each run.
pub struct Ngspice {
    pub program: PathBuf,
    pub timeout: Duration,
}

static RUNS: AtomicUsize = AtomicUsize::new(0);

impl Ngspice {
    fn folder() -> PathBuf {
        let n = RUNS.fetch_add(1, Ordering::Relaxed);
        std::env::temp_dir().join(format!("rigelspice-kicad-{}-{n}", std::process::id()))
    }

    fn run_in(&self, dir: &Path, include: &str, netlist: &str, mode: Option<&str>) -> Attempt {
        let write = |name: &str, text: &str| fs::write(dir.join(name), text);
        // A `.spiceinit` is always written, so a mode set in the user's home folder is not used.
        let init = mode.map_or(String::new(), |m| format!("set ngbehavior={m}\n"));
        if let Err(e) = write(INCLUDE, include)
            .and_then(|()| write("t.cir", netlist))
            .and_then(|()| write(".spiceinit", &init))
        {
            return Attempt::Failed(format!("cannot write the run folder: {e}"));
        }
        let out = dir.join("out.txt");
        let Ok(log) = File::create(&out) else {
            return Attempt::Failed("cannot create the output file".to_owned());
        };
        let Ok(err) = log.try_clone() else {
            return Attempt::Failed("cannot create the output file".to_owned());
        };
        let child = Command::new(&self.program)
            .args(["-b", "t.cir"])
            .current_dir(dir)
            .stdin(Stdio::null())
            .stdout(log)
            .stderr(err)
            .spawn();
        let mut child = match child {
            Ok(child) => child,
            Err(e) => return Attempt::Failed(format!("cannot start ngspice: {e}")),
        };
        let start = Instant::now();
        let status = loop {
            match child.try_wait() {
                Ok(Some(status)) => break status,
                Ok(None) if start.elapsed() > self.timeout => {
                    let _ = child.kill();
                    let _ = child.wait();
                    return Attempt::TimedOut;
                }
                Ok(None) => std::thread::sleep(Duration::from_millis(5)),
                Err(e) => return Attempt::Failed(format!("lost ngspice: {e}")),
            }
        };
        let output = fs::read(&out)
            .map(|b| String::from_utf8_lossy(&b).into_owned())
            .unwrap_or_default();
        judge(status.success(), &output)
    }

    /// The version line of the program, which must name ngspice 47.
    ///
    /// # Errors
    ///
    /// Says what is wrong when ngspice cannot be run or has another version.
    pub fn check_version(&self) -> Result<String, String> {
        let out = Command::new(&self.program)
            .arg("--version")
            .output()
            .map_err(|e| format!("cannot run {}: {e}", self.program.display()))?;
        let text = String::from_utf8_lossy(&out.stdout).into_owned();
        let line = text
            .lines()
            .find(|l| l.contains("ngspice-"))
            .unwrap_or("")
            .trim()
            .trim_start_matches('*')
            .trim();
        // `ngspice-47 : Circuit level simulation program` → `ngspice-47`.
        let line = line.split(" :").next().unwrap_or(line).trim().to_owned();
        if line.contains("ngspice-47") {
            Ok(line)
        } else {
            Err(format!(
                "ngspice 47 is required; {} says: {}",
                self.program.display(),
                if line.is_empty() { "nothing" } else { &line }
            ))
        }
    }
}

impl Simulator for Ngspice {
    fn run(&self, include: &str, netlist: &str, mode: Option<&str>) -> Attempt {
        let dir = Self::folder();
        if let Err(e) = fs::create_dir_all(&dir) {
            return Attempt::Failed(format!("cannot create {}: {e}", dir.display()));
        }
        let attempt = self.run_in(&dir, include, netlist, mode);
        let _ = fs::remove_dir_all(&dir);
        attempt
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;

    use super::*;

    /// Passes when the included text contains `wanted` and the mode is `mode`; records each call.
    struct Fake {
        wanted: &'static str,
        mode: Option<&'static str>,
        calls: Mutex<Vec<(bool, Option<String>)>>,
    }

    impl Simulator for Fake {
        fn run(&self, include: &str, _: &str, mode: Option<&str>) -> Attempt {
            let fixed = !include.contains("mfg=");
            self.calls
                .lock()
                .unwrap()
                .push((fixed, mode.map(str::to_owned)));
            if include.contains(self.wanted) && mode == self.mode {
                Attempt::Passed
            } else {
                Attempt::Failed(format!("Error: bad in {mode:?}"))
            }
        }
    }

    fn fake(wanted: &'static str, mode: Option<&'static str>) -> Fake {
        Fake {
            wanted,
            mode,
            calls: Mutex::new(Vec::new()),
        }
    }

    fn lines() -> Vec<String> {
        vec![".model D1 D(Is=1n mfg=X)".to_owned()]
    }

    #[test]
    fn the_pass_rule_reads_the_messages() {
        assert_eq!(
            judge(true, "Circuit: t\nNo. of Data Rows : 1\n"),
            Attempt::Passed
        );
        for bad in [
            "Error on line 3",
            "MIF-ERROR - unable to find definition of model 1m",
            "unknown subckt: x1 a b lm555",
            "Undefined parameter [onsemi]",
            "singular matrix:  check node a",
            "Timestep too small",
            "simulation(s) aborted",
        ] {
            assert!(matches!(judge(true, bad), Attempt::Failed(_)), "{bad}");
        }
        assert!(matches!(judge(false, ""), Attempt::Failed(_)));
    }

    #[test]
    fn the_first_passing_attempt_wins_in_the_order_of_r4() {
        let sim = fake("D(Is=1n mfg=X)", None);
        assert_eq!(
            verify(&sim, &lines(), "D1 a 0 D1"),
            Outcome::Bundled {
                mode: None,
                corrections: Vec::new()
            }
        );
        let sim = fake("D(Is=1n)", None);
        let Outcome::Bundled { mode, corrections } = verify(&sim, &lines(), "") else {
            panic!("bundled expected");
        };
        assert_eq!((mode, corrections.len()), (None, 1));
        let sim = fake("D(Is=1n)", Some("ps"));
        let Outcome::Bundled { mode, .. } = verify(&sim, &lines(), "") else {
            panic!("bundled expected");
        };
        assert_eq!(mode, Some("ps"));
        let calls = sim.calls.lock().unwrap().clone();
        let expected: Vec<(bool, Option<String>)> = vec![
            (false, None),
            (true, None),
            (false, Some("ltps".into())),
            (true, Some("ltps".into())),
            (false, Some("ps".into())),
            (true, Some("ps".into())),
        ];
        assert_eq!(calls, expected);
    }

    #[test]
    fn an_excluded_part_keeps_the_reason_of_its_first_attempt() {
        let sim = fake("never", None);
        assert_eq!(
            verify(&sim, &lines(), ""),
            Outcome::Excluded("fails in ngspice: Error: bad in None".to_owned())
        );
        assert_eq!(sim.calls.lock().unwrap().len(), 10);
        assert_eq!(
            reason(&Attempt::Failed("Error: unknown subckt: x1 a lm1".into())),
            "needs a definition from another file: Error: unknown subckt: x1 a lm1"
        );
        assert_eq!(reason(&Attempt::TimedOut), "time limit");
    }

    #[test]
    fn a_part_without_corrections_is_run_once_per_mode() {
        let sim = fake("never", None);
        let plain = vec![".model D1 D(Is=1n)".to_owned()];
        verify(&sim, &plain, "");
        assert_eq!(sim.calls.lock().unwrap().len(), 5);
    }
}
