//! Native file dialogs behind a trait, so tests can inject a fake.

use std::path::PathBuf;

/// File pickers used by the File menu and the simulation settings.
pub trait FileDialogs {
    /// Asks for a netlist to open (`*.cir` filter).
    fn pick_open(&mut self) -> Option<PathBuf>;
    /// Asks where to save a netlist, suggesting `suggested` as the file name.
    fn pick_save(&mut self, suggested: &str) -> Option<PathBuf>;
    /// Asks for an executable (no filter).
    fn pick_executable(&mut self) -> Option<PathBuf>;
}

/// Native dialogs through `rfd`.
#[derive(Clone, Copy, Debug, Default)]
pub struct RfdDialogs;

impl FileDialogs for RfdDialogs {
    fn pick_open(&mut self) -> Option<PathBuf> {
        rfd::FileDialog::new()
            .add_filter("ngspice netlist", &["cir", "net", "sp", "spice"])
            .add_filter("All files", &["*"])
            .pick_file()
    }

    fn pick_save(&mut self, suggested: &str) -> Option<PathBuf> {
        rfd::FileDialog::new()
            .add_filter("ngspice netlist", &["cir"])
            .set_file_name(suggested)
            .save_file()
    }

    fn pick_executable(&mut self) -> Option<PathBuf> {
        rfd::FileDialog::new().pick_file()
    }
}
