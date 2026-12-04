//! The simulator port (dependency inversion) and its ngspice adapter.
//!
//! The user interface depends only on [`Simulator`] and [`RunHandle`]; the concrete
//! [`ngspice::NgspiceSimulator`] is injected by the binary. See
//! `specs/001-ngspice-circuit-editor/contracts/simulator.md` for the contract every
//! implementation honors.

pub mod compat;
pub mod ngspice;
pub mod rawfile;
pub mod results;
mod startup;

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use thiserror::Error;

pub use compat::CompatMode;
pub use rawfile::RawError;
pub use results::{AnalysisKind, Complex64, PlotData, Quantity, ResultSet, Vector, VectorData};

/// A request to run one simulation.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RunRequest {
    /// Netlist text to simulate.
    pub netlist: String,
    /// Working directory for the simulator, normally the document folder, so that relative
    /// `.include` paths resolve.
    pub working_dir_hint: Option<PathBuf>,
    /// Simulator executable chosen in Simulation → Settings…; `None` searches `PATH` (FR-041).
    pub ngspice_path: Option<PathBuf>,
    /// The netlist dialect ngspice is told to read, chosen in Simulation → Settings… (spec 013).
    pub compat_mode: CompatMode,
}

/// Output stream of a log line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stream {
    /// Standard output.
    Stdout,
    /// Standard error.
    Stderr,
}

/// One line printed by the simulator.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LogLine {
    /// Stream the line came from.
    pub stream: Stream,
    /// Text without the line ending.
    pub text: String,
}

impl LogLine {
    /// Returns `true` when the line reports an error: `Error…` at the start (after whitespace),
    /// or ngspice's notices that a simulation was aborted or interrupted.
    pub fn is_error(&self) -> bool {
        let text = self.text.trim_start();
        let lower = text.to_ascii_lowercase();
        text.starts_with("Error")
            || lower.contains("simulation(s) aborted")
            || lower.contains("simulation interrupted")
    }
}

/// What a running simulation printed since it was last read.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LogUpdate {
    /// The new lines, in order per stream.
    pub lines: Vec<LogLine>,
    /// The latest progress text, which is not part of the log.
    pub progress: Option<String>,
}

/// What a finished (or running) simulation produced.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RunOutput {
    /// Log lines, in order per stream.
    pub log: Vec<LogLine>,
    /// Results; `Some` only for a successful run.
    pub results: Option<ResultSet>,
    /// Wall time from start to the terminal state.
    pub duration: Duration,
    /// Time from the simulator process exit to the terminal state (SC-005).
    pub post_exit: Duration,
}

/// Errors of a simulation run.
#[derive(Clone, Debug, PartialEq, Eq, Error)]
pub enum SimError {
    /// The simulator executable was not found.
    #[error("ngspice was not found (searched: {}); set its location in Simulation → Settings…", display_paths(.searched))]
    NotFound {
        /// Paths that were tried.
        searched: Vec<PathBuf>,
    },
    /// The process could not be started.
    #[error("could not start ngspice: {0}")]
    Spawn(String),
    /// The process exited with a failure status.
    #[error("ngspice exited with status {}", .code.map_or("unknown".to_owned(), |c| c.to_string()))]
    Exit {
        /// Exit code, when known.
        code: Option<i32>,
    },
    /// The simulator printed error lines.
    #[error("ngspice reported errors: {}", .lines.join(" | "))]
    ReportedErrors {
        /// The error lines.
        lines: Vec<String>,
    },
    /// The result file could not be read.
    #[error("could not read the simulation results: {0}")]
    RawFile(RawError),
    /// Another I/O failure.
    #[error("I/O error: {0}")]
    Io(String),
}

fn display_paths(paths: &[PathBuf]) -> String {
    if paths.is_empty() {
        return "PATH is empty".to_owned();
    }
    paths
        .iter()
        .map(|p| p.display().to_string())
        .collect::<Vec<_>>()
        .join(", ")
}

/// State of a run. Terminal states are final.
#[derive(Clone, Debug, PartialEq)]
pub enum RunStatus {
    /// Still running.
    Running,
    /// Finished successfully with results.
    Succeeded(Arc<RunOutput>),
    /// Finished with an error. No results are published.
    Failed(Arc<RunOutput>, SimError),
    /// Cancelled by the user.
    Stopped(Arc<RunOutput>),
}

impl RunStatus {
    /// Returns `true` for `Succeeded`, `Failed` and `Stopped`.
    pub fn is_terminal(&self) -> bool {
        !matches!(self, RunStatus::Running)
    }

    /// Returns the output of a terminal state.
    pub fn output(&self) -> Option<&RunOutput> {
        match self {
            RunStatus::Running => None,
            RunStatus::Succeeded(o) | RunStatus::Failed(o, _) | RunStatus::Stopped(o) => Some(o),
        }
    }
}

/// Handle to a started run.
pub trait RunHandle: Send {
    /// Returns the current status without blocking. Once terminal, every later call returns the
    /// same status.
    fn poll(&mut self) -> RunStatus;

    /// Requests cancellation. Idempotent; leads to `Stopped` unless already terminal.
    fn cancel(&mut self);

    /// Returns, without blocking, the output that arrived since the previous call. Each line is
    /// returned once. Once the run is terminal, [`RunOutput::log`] is the complete log and this
    /// may return nothing.
    fn read_output(&mut self) -> LogUpdate {
        LogUpdate::default()
    }
}

/// A circuit simulator.
pub trait Simulator: Send + Sync {
    /// Starts a run and returns immediately.
    ///
    /// # Errors
    ///
    /// Returns [`SimError::NotFound`] when the executable cannot be located and
    /// [`SimError::Spawn`] or [`SimError::Io`] when the run cannot be prepared or started.
    fn start(&self, request: RunRequest) -> Result<Box<dyn RunHandle>, SimError>;
}
