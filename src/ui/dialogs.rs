//! Modal dialogs (contracts/ui.md, "Dialogs").

use std::path::PathBuf;

use eframe::egui::{self, Color32, RichText};
use rigelspice_core::check::CheckWarning;
use rigelspice_core::netlist::ImportReport;
use rigelspice_core::sim::ngspice::locate;
use rigelspice_core::sim::{RunOutput, Stream};

use crate::platform::file_dialogs::FileDialogs;

/// What to do after the unsaved-changes question.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PendingAction {
    /// Start a new document.
    New,
    /// Open a file.
    Open,
    /// Leave the application.
    Exit,
}

/// State of the Simulation → Settings… dialog.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SettingsDialog {
    /// ngspice path text; empty means search `PATH`.
    pub path: String,
}

impl SettingsDialog {
    /// The configured path, `None` when empty.
    pub fn configured(&self) -> Option<PathBuf> {
        let t = self.path.trim();
        (!t.is_empty()).then(|| PathBuf::from(t))
    }
}

/// The open dialog.
#[derive(Clone, Debug, PartialEq)]
pub enum Dialog {
    /// An error with a title and message.
    Error {
        /// Title.
        title: String,
        /// Message.
        message: String,
    },
    /// Result of importing a foreign netlist, with load warnings.
    ImportReport {
        /// Report.
        report: ImportReport,
        /// Load warnings.
        warnings: Vec<String>,
    },
    /// Load warnings of a RigelSpice file.
    LoadWarnings(Vec<String>),
    /// Pre-run warnings (FR-030).
    Warnings(Vec<CheckWarning>),
    /// Unsaved changes question (FR-032).
    Unsaved(PendingAction),
    /// Read-only netlist view.
    Netlist(String),
    /// Output log of the last run.
    Log,
    /// Simulation settings.
    Settings(SettingsDialog),
}

/// Result of one frame of a dialog.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DialogOutcome {
    /// Keep the dialog open.
    Open,
    /// Close it.
    Close,
    /// Run despite warnings.
    RunAnyway,
    /// Unsaved changes: save, then continue.
    Save(PendingAction),
    /// Unsaved changes: discard, then continue.
    Discard(PendingAction),
    /// Settings confirmed with this path.
    SettingsOk(Option<PathBuf>),
}

fn buttons_close(ui: &mut egui::Ui) -> bool {
    ui.add_space(6.0);
    ui.button("OK").clicked()
}

/// Shows `dialog`; `log` is the output of the last run.
pub fn show(
    ctx: &egui::Context,
    dialog: &mut Dialog,
    log: Option<&RunOutput>,
    dialogs: &mut dyn FileDialogs,
) -> DialogOutcome {
    let mut outcome = DialogOutcome::Open;
    let modal = egui::Modal::new(egui::Id::unique("app_dialog"));
    match dialog {
        Dialog::Error { title, message } => {
            modal.show(ctx, |ui| {
                ui.heading(title.as_str());
                ui.label(message.as_str());
                if buttons_close(ui) {
                    outcome = DialogOutcome::Close;
                }
            });
        }
        Dialog::ImportReport { report, warnings } => {
            modal.show(ctx, |ui| {
                ui.heading("Netlist imported");
                ui.label(format!(
                    "{} placed as symbols, {} kept as text.",
                    report.placed_elements, report.verbatim_lines
                ));
                for note in report.notes.iter().chain(warnings.iter()) {
                    ui.label(format!("• {note}"));
                }
                if buttons_close(ui) {
                    outcome = DialogOutcome::Close;
                }
            });
        }
        Dialog::LoadWarnings(warnings) => {
            modal.show(ctx, |ui| {
                ui.heading("File opened with warnings");
                for w in warnings.iter() {
                    ui.label(format!("• {w}"));
                }
                if buttons_close(ui) {
                    outcome = DialogOutcome::Close;
                }
            });
        }
        Dialog::Warnings(warnings) => {
            modal.show(ctx, |ui| {
                ui.heading("Check before simulation");
                for w in warnings.iter() {
                    ui.label(format!("• {w}"));
                }
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    if ui.button("Run anyway").clicked() {
                        outcome = DialogOutcome::RunAnyway;
                    }
                    if ui.button("Cancel").clicked() {
                        outcome = DialogOutcome::Close;
                    }
                });
            });
        }
        Dialog::Unsaved(action) => {
            let action = *action;
            modal.show(ctx, |ui| {
                ui.heading("Unsaved changes");
                ui.label("The circuit has unsaved changes. Save them first?");
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    if ui.button("Save").clicked() {
                        outcome = DialogOutcome::Save(action);
                    }
                    if ui.button("Discard").clicked() {
                        outcome = DialogOutcome::Discard(action);
                    }
                    if ui.button("Cancel").clicked() {
                        outcome = DialogOutcome::Close;
                    }
                });
            });
        }
        Dialog::Netlist(text) => {
            modal.show(ctx, |ui| {
                ui.heading("Netlist");
                egui::ScrollArea::both().max_height(420.0).show(ui, |ui| {
                    ui.add(
                        egui::TextEdit::multiline(&mut text.as_str())
                            .code_editor()
                            .desired_width(600.0),
                    );
                });
                ui.horizontal(|ui| {
                    if ui.button("Copy").clicked() {
                        ui.ctx().copy_text(text.clone());
                    }
                    if ui.button("Close").clicked() {
                        outcome = DialogOutcome::Close;
                    }
                });
            });
        }
        Dialog::Log => {
            modal.show(ctx, |ui| {
                ui.heading("ngspice output");
                egui::ScrollArea::both()
                    .max_height(420.0)
                    .show(ui, |ui| match log {
                        None => {
                            ui.label("No simulation has run yet.");
                        }
                        Some(out) => {
                            for line in &out.log {
                                let mut text = RichText::new(&line.text).monospace();
                                if line.is_error() {
                                    text = text.color(Color32::from_rgb(230, 70, 70)).strong();
                                } else if line.stream == Stream::Stderr {
                                    text = text.color(Color32::from_rgb(230, 160, 60));
                                }
                                ui.label(text);
                            }
                        }
                    });
                if ui.button("Close").clicked() {
                    outcome = DialogOutcome::Close;
                }
            });
        }
        Dialog::Settings(state) => {
            modal.show(ctx, |ui| {
                ui.heading("Simulation settings");
                ui.horizontal(|ui| {
                    let label = ui.label("ngspice path");
                    ui.add(
                        egui::TextEdit::singleline(&mut state.path)
                            .hint_text("search PATH")
                            .desired_width(320.0),
                    )
                    .labelled_by(label.id);
                    if ui.button("Browse…").clicked()
                        && let Some(p) = dialogs.pick_executable()
                    {
                        state.path = p.display().to_string();
                    }
                    if ui.button("Use PATH").clicked() {
                        state.path.clear();
                    }
                });
                match locate(state.configured().as_deref()) {
                    Ok(path) => ui.label(format!("Will use: {}", path.display())),
                    Err(_) => {
                        ui.colored_label(Color32::from_rgb(230, 70, 70), "ngspice: not found")
                    }
                };
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    if ui.button("OK").clicked() {
                        outcome = DialogOutcome::SettingsOk(state.configured());
                    }
                    if ui.button("Cancel").clicked() {
                        outcome = DialogOutcome::Close;
                    }
                });
            });
        }
    }
    outcome
}
