//! Native file dialogs behind a trait, so tests can inject a fake.

use std::path::{Path, PathBuf};

/// What is exported from the plot pane.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExportKind {
    /// Data as comma-separated text.
    Csv,
    /// An image.
    Png,
}

impl ExportKind {
    /// The file extension.
    pub fn extension(self) -> &'static str {
        match self {
            ExportKind::Csv => "csv",
            ExportKind::Png => "png",
        }
    }
}

/// File pickers used by the File menu, the simulation settings, the plot export and image
/// paintings.
pub trait FileDialogs {
    /// Asks for a netlist to open (`*.cir` filter).
    fn pick_open(&mut self) -> Option<PathBuf>;
    /// Asks where to save a netlist, suggesting `suggested` as the file name.
    fn pick_save(&mut self, suggested: &str) -> Option<PathBuf>;
    /// Asks for an executable (no filter).
    fn pick_executable(&mut self) -> Option<PathBuf>;
    /// Asks where to export to, suggesting `suggested` as the file name.
    fn pick_export(&mut self, suggested: &str, kind: ExportKind) -> Option<PathBuf>;
    /// Asks for a picture to embed in an image painting.
    fn pick_image(&mut self) -> Option<PathBuf>;
    /// Asks for a model or netlist file of a file component, starting in `start` when given.
    fn pick_model_file(&mut self, start: Option<&Path>) -> Option<PathBuf>;
    /// Asks for a symbol file to open (`*.rsym` only).
    fn pick_symbol(&mut self) -> Option<PathBuf>;
    /// Asks where to save a symbol, suggesting `suggested` as the file name.
    fn pick_symbol_save(&mut self, suggested: &str) -> Option<PathBuf>;
}

/// Native dialogs through `rfd`.
#[derive(Clone, Copy, Debug, Default)]
pub struct RfdDialogs;

impl FileDialogs for RfdDialogs {
    fn pick_symbol(&mut self) -> Option<PathBuf> {
        rfd::FileDialog::new()
            .add_filter("RigelSpice symbol", &["rsym"])
            .pick_file()
    }

    fn pick_symbol_save(&mut self, suggested: &str) -> Option<PathBuf> {
        rfd::FileDialog::new()
            .add_filter("RigelSpice symbol", &["rsym"])
            .set_file_name(suggested)
            .save_file()
    }

    fn pick_model_file(&mut self, start: Option<&Path>) -> Option<PathBuf> {
        let dialog = rfd::FileDialog::new();
        let dialog = match start {
            Some(folder) => dialog.set_directory(folder),
            None => dialog,
        };
        dialog
            .add_filter(
                "SPICE models and netlists",
                &["lib", "cir", "sub", "mod", "sp", "spice", "net", "txt"],
            )
            .add_filter("All files", &["*"])
            .pick_file()
    }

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

    fn pick_export(&mut self, suggested: &str, kind: ExportKind) -> Option<PathBuf> {
        let name = match kind {
            ExportKind::Csv => "Comma-separated values",
            ExportKind::Png => "PNG image",
        };
        rfd::FileDialog::new()
            .add_filter(name, &[kind.extension()])
            .set_file_name(suggested)
            .save_file()
    }

    fn pick_image(&mut self) -> Option<PathBuf> {
        rfd::FileDialog::new()
            .add_filter("Images", &["bmp", "gif", "jpg", "jpeg", "png", "svg"])
            .pick_file()
    }
}
