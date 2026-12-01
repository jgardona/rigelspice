//! ngspice child-process adapter (research R3, contracts/simulator.md).
//!
//! Each run writes the netlist into a fresh temporary directory, starts
//! `ngspice -b -r <run>/result.raw <run>/circuit.cir`, drains stdout and stderr on reader
//! threads, and supervises the child on a separate thread that polls for exit every 20 ms and
//! honors cancellation. A run with a compatibility mode also gets a start-up file in that
//! directory (see `startup.rs`). The integration follows the role of
//! `../qucs_s/qucs/extsimkernels/ngspice.cpp` (batch run plus raw output) re-expressed in Rust.

use std::io::{BufRead, BufReader, Read};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use super::rawfile::read_raw;
use super::startup::{self, UserDirs};
use super::{LogLine, RunHandle, RunOutput, RunRequest, RunStatus, SimError, Simulator, Stream};

const POLL_INTERVAL: Duration = Duration::from_millis(20);
const RAW_NAME: &str = "result.raw";
const NETLIST_NAME: &str = "circuit.cir";

/// Runs ngspice as a child process. Stateless: the executable path comes with each request.
#[derive(Clone, Copy, Debug, Default)]
pub struct NgspiceSimulator;

impl NgspiceSimulator {
    /// Creates the adapter.
    pub fn new() -> Self {
        Self
    }
}

/// Locates ngspice: `configured` when set, otherwise the first `ngspice` found on `PATH`.
///
/// # Errors
///
/// Returns [`SimError::NotFound`] listing every path tried.
pub fn locate(configured: Option<&Path>) -> Result<PathBuf, SimError> {
    if let Some(path) = configured {
        return if path.is_file() {
            Ok(path.to_path_buf())
        } else {
            Err(SimError::NotFound {
                searched: vec![path.to_path_buf()],
            })
        };
    }
    let exe = if cfg!(windows) {
        "ngspice.exe"
    } else {
        "ngspice"
    };
    let mut searched = Vec::new();
    if let Some(paths) = std::env::var_os("PATH") {
        for dir in std::env::split_paths(&paths) {
            let candidate = dir.join(exe);
            if candidate.is_file() {
                return Ok(candidate);
            }
            searched.push(candidate);
        }
    }
    Err(SimError::NotFound { searched })
}

/// Control commands that write every plot of the session to `raw` and end the batch run.
fn write_all_commands(raw_path: &Path) -> String {
    format!(
        "set appendwrite\nforeach rigel_plot $plots\n  setplot $rigel_plot\n  write {}\nend\nquit\n",
        quote_path(raw_path)
    )
}

/// Prepares the netlist sent to ngspice so that its results end up in `raw_path`.
///
/// ngspice is never given `-r`: ngspice-47 crashes (SIGSEGV) with `-r` when a netlist error
/// interrupts circuit parsing, and it discards a file written by `write` when `-r` is also given
/// (both observed with ngspice-47 on the development machine). Instead:
///
/// - with a `.control` section, commands that write every plot and `quit` are inserted before
///   its last `.endc` (before a final `quit`/`exit` the user wrote, so they still run);
/// - without one, a `.control` section with `run`, those commands and `quit` is added before
///   `.end`.
///
/// The saved file is never changed; only the copy sent to ngspice is.
pub fn prepare_netlist(netlist: &str, raw_path: &Path) -> String {
    let mut lines: Vec<String> = netlist.lines().map(str::to_owned).collect();
    let write = write_all_commands(raw_path);
    let is = |l: &str, word: &str| l.trim().eq_ignore_ascii_case(word);
    if let Some(endc) = lines.iter().rposition(|l| is(l, ".endc")) {
        let mut at = endc;
        while at > 0 {
            let first = lines[at - 1]
                .split_whitespace()
                .next()
                .unwrap_or("")
                .to_ascii_lowercase();
            if first == "quit" || first == "exit" {
                at -= 1;
            } else {
                break;
            }
        }
        lines.insert(at, write.trim_end().to_owned());
    } else {
        let block = format!(".control\nrun\n{}.endc", write);
        match lines.iter().rposition(|l| is(l, ".end")) {
            Some(end) => lines.insert(end, block),
            None => lines.push(block),
        }
    }
    let mut out = lines.join("\n");
    out.push('\n');
    out
}

fn quote_path(path: &Path) -> String {
    let text = path.display().to_string();
    if text.contains(char::is_whitespace) {
        format!("\"{text}\"")
    } else {
        text
    }
}

/// Drops ngspice's internal `constants` plot, which `write` includes along with the analyses.
pub fn without_constants(mut results: super::ResultSet) -> super::ResultSet {
    results
        .plots
        .retain(|p| !p.name.trim().eq_ignore_ascii_case("constants"));
    results
}

/// Classifies a finished run (contracts/simulator.md step 5).
///
/// Success requires exit code 0, no error lines, and a raw file that parses. Otherwise the first
/// applicable reason is reported: exit status, then reported errors, then the raw file.
pub fn classify(
    exit_code: Option<i32>,
    log: &[LogLine],
    raw: Option<Result<super::ResultSet, SimError>>,
) -> Result<super::ResultSet, SimError> {
    if exit_code != Some(0) {
        return Err(SimError::Exit { code: exit_code });
    }
    let errors: Vec<String> = log
        .iter()
        .filter(|l| l.is_error())
        .map(|l| l.text.clone())
        .collect();
    if !errors.is_empty() {
        return Err(SimError::ReportedErrors { lines: errors });
    }
    match raw {
        Some(result) => result,
        None => Err(SimError::Io("ngspice wrote no result file".to_owned())),
    }
}

fn unique_run_dir() -> PathBuf {
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let n = COUNTER.fetch_add(1, Ordering::Relaxed);
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.subsec_nanos());
    std::env::temp_dir().join(format!("rigelspice-run-{}-{n}-{nanos}", std::process::id()))
}

impl Simulator for NgspiceSimulator {
    fn start(&self, request: RunRequest) -> Result<Box<dyn RunHandle>, SimError> {
        Ok(Box::new(self.start_run(request)?))
    }
}

impl NgspiceSimulator {
    /// Starts a run and returns the concrete handle, which also exposes the process id.
    ///
    /// # Errors
    ///
    /// Same as [`Simulator::start`].
    pub fn start_run(&self, request: RunRequest) -> Result<NgspiceRun, SimError> {
        let exe = locate(request.ngspice_path.as_deref())?;
        let run_dir = unique_run_dir();
        std::fs::create_dir_all(&run_dir).map_err(|e| SimError::Io(e.to_string()))?;
        let raw_path = run_dir.join(RAW_NAME);
        let netlist_path = run_dir.join(NETLIST_NAME);
        let netlist = prepare_netlist(&request.netlist, &raw_path);
        let user_dirs = UserDirs::from_env(request.working_dir_hint.as_deref());
        let written = std::fs::write(&netlist_path, netlist)
            .and_then(|()| startup::write(&run_dir, request.compat_mode, &user_dirs));
        if let Err(e) = written {
            let _ = std::fs::remove_dir_all(&run_dir);
            return Err(SimError::Io(e.to_string()));
        }

        let mut command = Command::new(&exe);
        command
            .arg("-b")
            .arg(&netlist_path)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        if let Some(dir) = request.working_dir_hint.as_ref().filter(|d| d.is_dir()) {
            command.current_dir(dir);
        }
        let started = Instant::now();
        let mut child = match command.spawn() {
            Ok(child) => child,
            Err(e) => {
                let _ = std::fs::remove_dir_all(&run_dir);
                return Err(SimError::Spawn(e.to_string()));
            }
        };

        let log: Arc<Mutex<Vec<LogLine>>> = Arc::new(Mutex::new(Vec::new()));
        let readers = [
            child
                .stdout
                .take()
                .map(|s| spawn_reader(s, Stream::Stdout, Arc::clone(&log))),
            child
                .stderr
                .take()
                .map(|s| spawn_reader(s, Stream::Stderr, Arc::clone(&log))),
        ];
        let status = Arc::new(Mutex::new(RunStatus::Running));
        let cancel = Arc::new(AtomicBool::new(false));
        let pid = child.id();
        let supervisor = {
            let status = Arc::clone(&status);
            let cancel = Arc::clone(&cancel);
            thread::spawn(move || {
                supervise(
                    child, readers, log, status, cancel, run_dir, raw_path, started,
                );
            })
        };
        Ok(NgspiceRun {
            status,
            cancel,
            pid,
            _supervisor: supervisor,
        })
    }
}

fn spawn_reader(
    source: impl Read + Send + 'static,
    stream: Stream,
    log: Arc<Mutex<Vec<LogLine>>>,
) -> JoinHandle<()> {
    thread::spawn(move || {
        let reader = BufReader::new(source);
        for line in reader.split(b'\n') {
            let Ok(bytes) = line else { break };
            let text = String::from_utf8_lossy(&bytes)
                .trim_end_matches('\r')
                .to_owned();
            log.lock()
                .unwrap_or_else(PoisonError::into_inner)
                .push(LogLine { stream, text });
        }
    })
}

#[allow(clippy::too_many_arguments)] // reason: one-shot thread body; a struct would only rename these.
fn supervise(
    mut child: Child,
    readers: [Option<JoinHandle<()>>; 2],
    log: Arc<Mutex<Vec<LogLine>>>,
    status: Arc<Mutex<RunStatus>>,
    cancel: Arc<AtomicBool>,
    run_dir: PathBuf,
    raw_path: PathBuf,
    started: Instant,
) {
    let mut stopped = false;
    let exit = loop {
        if cancel.load(Ordering::SeqCst) {
            let _ = child.kill();
            stopped = true;
            break child.wait().ok();
        }
        match child.try_wait() {
            Ok(Some(exit)) => break Some(exit),
            Ok(None) => thread::sleep(POLL_INTERVAL),
            Err(_) => break None,
        }
    };
    let exited_at = Instant::now();
    for reader in readers.into_iter().flatten() {
        let _ = reader.join();
    }
    let lines = std::mem::take(&mut *log.lock().unwrap_or_else(PoisonError::into_inner));
    let final_status = if stopped {
        RunStatus::Stopped(Arc::new(RunOutput {
            log: lines,
            results: None,
            duration: started.elapsed(),
            post_exit: exited_at.elapsed(),
        }))
    } else {
        let raw = std::fs::read(&raw_path).ok().map(|bytes| {
            read_raw(&bytes)
                .map(without_constants)
                .map_err(SimError::RawFile)
        });
        let code = exit.and_then(|e| e.code());
        let outcome = classify(code, &lines, raw);
        let mut output = RunOutput {
            log: lines,
            results: None,
            duration: Duration::ZERO,
            post_exit: Duration::ZERO,
        };
        match outcome {
            Ok(results) => {
                output.results = Some(results);
                output.duration = started.elapsed();
                output.post_exit = exited_at.elapsed();
                RunStatus::Succeeded(Arc::new(output))
            }
            Err(e) => {
                output.duration = started.elapsed();
                output.post_exit = exited_at.elapsed();
                RunStatus::Failed(Arc::new(output), e)
            }
        }
    };
    let _ = std::fs::remove_dir_all(&run_dir);
    *status.lock().unwrap_or_else(PoisonError::into_inner) = final_status;
}

/// A running (or finished) ngspice process.
pub struct NgspiceRun {
    status: Arc<Mutex<RunStatus>>,
    cancel: Arc<AtomicBool>,
    pid: u32,
    _supervisor: JoinHandle<()>,
}

impl NgspiceRun {
    /// Operating-system process id of the ngspice child.
    pub fn pid(&self) -> u32 {
        self.pid
    }
}

impl RunHandle for NgspiceRun {
    fn poll(&mut self) -> RunStatus {
        self.status
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    fn cancel(&mut self) {
        self.cancel.store(true, Ordering::SeqCst);
    }
}

impl Drop for NgspiceRun {
    fn drop(&mut self) {
        // Dropping a running handle cancels the run so that no orphan process remains.
        self.cancel.store(true, Ordering::SeqCst);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::RawError;

    #[test]
    fn plain_netlist_gets_a_control_section_before_end() {
        let out = prepare_netlist("t\nR1 a 0 1k\n.op\n.end\n", Path::new("/tmp/x/result.raw"));
        assert_eq!(
            out,
            "t\nR1 a 0 1k\n.op\n.control\nrun\nset appendwrite\nforeach rigel_plot $plots\n  \
             setplot $rigel_plot\n  write /tmp/x/result.raw\nend\nquit\n.endc\n.end\n"
        );
        assert!(prepare_netlist("t\n.op", Path::new("/r")).ends_with(".endc\n"));
    }

    #[test]
    fn user_control_section_gets_write_before_endc_and_quit() {
        let out = prepare_netlist("t\n.control\nop\nquit\n.endc\n.end\n", Path::new("/r.raw"));
        assert_eq!(
            out,
            "t\n.control\nop\nset appendwrite\nforeach rigel_plot $plots\n  setplot $rigel_plot\n  \
             write /r.raw\nend\nquit\nquit\n.endc\n.end\n"
        );
        let spaced = prepare_netlist(".control\n.ENDC\n", Path::new("/a b/r.raw"));
        assert!(spaced.contains("write \"/a b/r.raw\"\nend\nquit\n.ENDC"));
    }

    #[test]
    fn constants_plot_is_dropped() {
        let plot = |name: &str| crate::sim::PlotData {
            name: name.into(),
            analysis: crate::sim::AnalysisKind::from_plot_name(name),
            scale: crate::sim::Vector {
                name: "x".into(),
                quantity: crate::sim::Quantity::Other("x".into()),
                data: crate::sim::VectorData::Real(vec![0.0]),
            },
            vectors: vec![],
        };
        let rs = crate::sim::ResultSet {
            plots: vec![plot("constants"), plot("Operating Point")],
        };
        let names: Vec<String> = without_constants(rs)
            .plots
            .into_iter()
            .map(|p| p.name)
            .collect();
        assert_eq!(names, ["Operating Point"]);
    }

    fn line(text: &str) -> LogLine {
        LogLine {
            stream: Stream::Stdout,
            text: text.to_owned(),
        }
    }

    #[test]
    fn classification_order() {
        let ok = || Some(Ok(crate::sim::ResultSet::default()));
        assert!(classify(Some(0), &[line("Note: fine")], ok()).is_ok());
        assert_eq!(
            classify(Some(1), &[line("Error: x")], ok()),
            Err(SimError::Exit { code: Some(1) })
        );
        assert_eq!(
            classify(Some(0), &[line("  Error: unknown subckt")], ok()),
            Err(SimError::ReportedErrors {
                lines: vec!["  Error: unknown subckt".into()]
            })
        );
        assert_eq!(
            classify(Some(0), &[], Some(Err(SimError::RawFile(RawError::Empty)))),
            Err(SimError::RawFile(RawError::Empty))
        );
        assert!(matches!(classify(Some(0), &[], None), Err(SimError::Io(_))));
    }

    #[test]
    fn locate_configured_missing_path() {
        let missing = Path::new("/nonexistent/ngspice");
        assert_eq!(
            locate(Some(missing)),
            Err(SimError::NotFound {
                searched: vec![missing.to_path_buf()]
            })
        );
    }
}
