//! Support for the tests that generate or check files of the repository: artwork, example
//! circuits and manual screenshots. It depends on nothing else in `common`, so that a test binary
//! can include it alone.

#![allow(dead_code)] // reason: each test binary uses a different subset of these helpers.

use std::path::PathBuf;

/// The variable that allows a test to write files into the repository.
pub const UPDATE_VARIABLE: &str = "RIGELSPICE_UPDATE_ASSETS";

/// Whether the tests may write the generated files into the repository. Without it they only
/// check.
pub fn update_requested() -> bool {
    std::env::var(UPDATE_VARIABLE).is_ok_and(|value| value == "1")
}

/// The absolute path of `relative`, a path from the repository root.
pub fn repo_path(relative: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(relative)
}
