//! Modal dialogs (contracts/ui.md, "Dialogs").

use std::path::PathBuf;

use eframe::egui::{self, Color32, ComboBox, Key, Modifiers, RichText, TextStyle};
use rigelspice_core::check::CheckWarning;
use rigelspice_core::netlist::ImportReport;
use rigelspice_core::sim::ngspice::locate;
use rigelspice_core::sim::{CompatMode, RunOutput, Stream};

use crate::identity;
use crate::platform::file_dialogs::FileDialogs;
use crate::ui::modal::{self, DialogSize};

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
    /// The compatibility mode chosen in the list, not yet confirmed.
    pub compat_mode: CompatMode,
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
    /// The online manual could not be opened, so its address is shown to be copied.
    ManualAddress {
        /// The address of the manual.
        url: String,
        /// Why the browser did not open it.
        reason: String,
    },
    /// Who wrote RigelSpice and what it uses.
    About,
}

impl Dialog {
    /// The id of the area that shows this dialog. Each kind has its own, so that none starts
    /// with the size of another.
    pub fn area_id(&self) -> egui::Id {
        let kind = match self {
            Dialog::Error { .. } => "error",
            Dialog::ImportReport { .. } => "import_report",
            Dialog::LoadWarnings(_) => "load_warnings",
            Dialog::Warnings(_) => "warnings",
            Dialog::Unsaved(_) => "unsaved",
            Dialog::Netlist(_) => "netlist",
            Dialog::Log => "log",
            Dialog::Settings(_) => "settings",
            Dialog::ManualAddress { .. } => "manual_address",
            Dialog::About => "about",
        };
        egui::Id::unique(("app_dialog", kind))
    }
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
    /// Settings confirmed.
    SettingsOk {
        /// The ngspice executable; `None` searches `PATH`.
        ngspice_path: Option<PathBuf>,
        /// The compatibility mode of later runs.
        compat_mode: CompatMode,
    },
}

/// The width of a dialog that asks or reports something.
const SIZE: DialogSize = DialogSize::Short { width: 440.0 };
/// The width of the settings dialog, which holds a path.
const SETTINGS_SIZE: DialogSize = DialogSize::Short { width: 520.0 };
/// Room kept between the open compatibility list and the edges of the window.
const LIST_GAP: f32 = 8.0;
const ERROR: Color32 = Color32::from_rgb(230, 70, 70);

/// The color of warnings: orange, darker on a light background so that it can be read.
fn warning_color(dark_mode: bool) -> Color32 {
    if dark_mode {
        Color32::from_rgb(230, 160, 60)
    } else {
        Color32::from_rgb(150, 90, 0)
    }
}

/// Adds a button of dialog size and tells whether it was clicked.
fn clicked(ui: &mut egui::Ui, label: &str) -> bool {
    ui.add(modal::button(label)).clicked()
}

/// Adds the button that confirms a dialog and tells whether it was clicked.
fn confirmed(ui: &mut egui::Ui, label: &str) -> bool {
    modal::primary_button(ui, true, label).clicked()
}

/// A dialog that only reports something and is closed with **OK**.
fn report(
    ctx: &egui::Context,
    id: egui::Id,
    title: &str,
    outcome: &mut DialogOutcome,
    body: impl FnOnce(&mut egui::Ui),
) {
    modal::show(
        ctx,
        id,
        title,
        SIZE,
        outcome,
        |ui, _| body(ui),
        |ui, outcome| {
            if confirmed(ui, "OK") {
                *outcome = DialogOutcome::Close;
            }
        },
    );
}

fn bullets<'a, T: std::fmt::Display + 'a>(ui: &mut egui::Ui, lines: impl Iterator<Item = &'a T>) {
    for line in lines {
        ui.label(format!("• {line}"));
    }
}

/// Shows `dialog`; `log` is the output of the last run.
pub fn show(
    ctx: &egui::Context,
    dialog: &mut Dialog,
    log: Option<&RunOutput>,
    dialogs: &mut dyn FileDialogs,
) -> DialogOutcome {
    let mut outcome = DialogOutcome::Open;
    let id = dialog.area_id();
    match dialog {
        Dialog::Error { title, message } => {
            report(ctx, id, title, &mut outcome, |ui| {
                ui.label(message.as_str());
            });
        }
        Dialog::ImportReport {
            report: r,
            warnings,
        } => {
            report(ctx, id, "Netlist imported", &mut outcome, |ui| {
                ui.label(format!(
                    "{} placed as symbols, {} kept as text.",
                    r.placed_elements, r.verbatim_lines
                ));
                bullets(ui, r.notes.iter().chain(warnings.iter()));
            });
        }
        Dialog::LoadWarnings(warnings) => {
            report(ctx, id, "File opened with warnings", &mut outcome, |ui| {
                bullets(ui, warnings.iter());
            });
        }
        Dialog::ManualAddress { url, reason } => modal::show(
            ctx,
            id,
            "Cannot open the user manual",
            SIZE,
            &mut outcome,
            |ui, _| {
                ui.label(reason.as_str());
                ui.label("The manual is at this address:");
                ui.add(egui::Label::new(RichText::new(url.as_str()).monospace()).selectable(true));
            },
            |ui, outcome| {
                if clicked(ui, "Copy address") {
                    ui.ctx().copy_text(url.clone());
                }
                let escape = ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape));
                if confirmed(ui, "OK") || escape {
                    *outcome = DialogOutcome::Close;
                }
            },
        ),
        Dialog::About => modal::show(
            ctx,
            id,
            "About RigelSpice",
            SIZE,
            &mut outcome,
            |ui, _| about(ui),
            |ui, outcome| {
                let escape = ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape));
                if confirmed(ui, "Close") || escape {
                    *outcome = DialogOutcome::Close;
                }
            },
        ),
        Dialog::Warnings(warnings) => modal::show(
            ctx,
            id,
            "Check before simulation",
            SIZE,
            &mut outcome,
            |ui, _| bullets(ui, warnings.iter()),
            |ui, outcome| {
                if confirmed(ui, "Run anyway") {
                    *outcome = DialogOutcome::RunAnyway;
                }
                if clicked(ui, "Cancel") {
                    *outcome = DialogOutcome::Close;
                }
            },
        ),
        Dialog::Unsaved(action) => {
            let action = *action;
            modal::show(
                ctx,
                id,
                "Unsaved changes",
                SIZE,
                &mut outcome,
                |ui, _| {
                    ui.label("The circuit has unsaved changes. Save them first?");
                },
                |ui, outcome| {
                    if confirmed(ui, "Save") {
                        *outcome = DialogOutcome::Save(action);
                    }
                    if clicked(ui, "Discard") {
                        *outcome = DialogOutcome::Discard(action);
                    }
                    if clicked(ui, "Cancel") {
                        *outcome = DialogOutcome::Close;
                    }
                },
            );
        }
        Dialog::Netlist(text) => modal::show(
            ctx,
            id,
            "Netlist",
            DialogSize::Reading,
            &mut outcome,
            |ui, _| netlist(ui, text),
            |ui, outcome| {
                if clicked(ui, "Copy") {
                    ui.ctx().copy_text(text.clone());
                }
                if clicked(ui, "Close") {
                    *outcome = DialogOutcome::Close;
                }
            },
        ),
        Dialog::Log => modal::show(
            ctx,
            id,
            "ngspice output",
            DialogSize::Reading,
            &mut outcome,
            |ui, _| output_log(ui, log),
            |ui, outcome| {
                if clicked(ui, "Close") {
                    *outcome = DialogOutcome::Close;
                }
            },
        ),
        Dialog::Settings(state) => modal::show(
            ctx,
            id,
            "Simulation settings",
            SETTINGS_SIZE,
            &mut (state, &mut outcome),
            |ui, (state, _)| settings(ui, state, dialogs),
            |ui, (state, outcome)| {
                if confirmed(ui, "OK") {
                    **outcome = DialogOutcome::SettingsOk {
                        ngspice_path: state.configured(),
                        compat_mode: state.compat_mode,
                    };
                }
                // Escape does what Cancel does. The open list has already taken the key.
                let escape = ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape));
                if clicked(ui, "Cancel") || escape {
                    **outcome = DialogOutcome::Close;
                }
            },
        ),
    }
    outcome
}

/// The application icon, twice as large as it is shown, so that it is sharp on dense screens.
const ICON_FILE: &[u8] = include_bytes!("../../assets/identity/icons/rigelspice-128.png");
/// The side in points of the icon in the About dialog.
const ICON_SIDE: f32 = 64.0;

/// The texture of the application icon, made when it is first shown.
fn icon(ctx: &egui::Context) -> egui::TextureHandle {
    let id = egui::Id::unique("app_icon");
    if let Some(texture) = ctx.data(|d| d.get_temp::<egui::TextureHandle>(id)) {
        return texture;
    }
    let decoded = image::load_from_memory(ICON_FILE)
        .expect("the built-in icon is a valid PNG image")
        .into_rgba8();
    let size = [decoded.width() as usize, decoded.height() as usize];
    let pixels = egui::ColorImage::from_rgba_unmultiplied(size, decoded.as_raw());
    let texture = ctx.load_texture("app_icon", pixels, egui::TextureOptions::LINEAR);
    ctx.data_mut(|d| d.insert_temp(id, texture.clone()));
    texture
}

/// What RigelSpice is, who wrote it and the components it uses (spec 017).
fn about(ui: &mut egui::Ui) {
    let texture = icon(ui.ctx());
    ui.horizontal(|ui| {
        ui.add(
            egui::Image::new(&texture)
                .fit_to_exact_size(egui::Vec2::splat(ICON_SIDE))
                .alt_text("RigelSpice icon"),
        );
        ui.vertical(|ui| {
            ui.label(format!("RigelSpice {}", identity::VERSION));
            ui.label(identity::DESCRIPTION);
            ui.label(format!("Author: {}", identity::AUTHOR));
            ui.label(format!("License: {}", identity::LICENSE));
        });
    });
    ui.separator();
    ui.label(RichText::new("Components").strong());
    for credit in identity::CREDITS {
        ui.add_space(ui.spacing().item_spacing.y);
        ui.label(format!("{} — {}", credit.name, credit.license));
        // Indented rather than dimmed, so that it is as easy to read as the name.
        ui.indent(credit.name, |ui| ui.label(credit.role));
    }
}

/// The netlist as a read-only code editor that fills the body.
fn netlist(ui: &mut egui::Ui, text: &str) {
    let row = ui.text_style_height(&TextStyle::Monospace);
    // The editor adds a margin above and below its rows.
    let rows = ((ui.available_height() - 8.0) / row).floor().max(1.0);
    ui.add(
        egui::TextEdit::multiline(&mut &*text)
            .code_editor()
            .desired_width(ui.available_width())
            .desired_rows(rows as usize),
    );
}

/// The lines that ngspice printed, errors and warnings in color.
fn output_log(ui: &mut egui::Ui, log: Option<&RunOutput>) {
    let Some(out) = log else {
        ui.label("No simulation has run yet.");
        return;
    };
    for line in &out.log {
        let mut text = RichText::new(&line.text).monospace();
        if line.is_error() {
            text = text.color(ERROR).strong();
        } else if line.stream == Stream::Stderr {
            text = text.color(warning_color(ui.visuals().dark_mode));
        }
        ui.add(egui::Label::new(text).extend());
    }
}

/// The ngspice path with its buttons, the program that will be used, and the compatibility mode.
fn settings(ui: &mut egui::Ui, state: &mut SettingsDialog, dialogs: &mut dyn FileDialogs) {
    let label = ui.label("ngspice path");
    ui.add(
        egui::TextEdit::singleline(&mut state.path)
            .hint_text("search PATH")
            .desired_width(f32::INFINITY),
    )
    .labelled_by(label.id);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = modal::BUTTON_GAP;
        if clicked(ui, "Browse…")
            && let Some(p) = dialogs.pick_executable()
        {
            state.path = p.display().to_string();
        }
        if clicked(ui, "Use PATH") {
            state.path.clear();
        }
    });
    match locate(state.configured().as_deref()) {
        Ok(path) => ui.label(format!("Will use: {}", path.display())),
        Err(_) => ui.colored_label(ERROR, "ngspice: not found"),
    };
    ui.separator();
    compatibility(ui, &mut state.compat_mode);
}

/// The drop-down list of compatibility modes, and what the chosen one does (spec 013,
/// contracts/compatibility-mode.md).
fn compatibility(ui: &mut egui::Ui, mode: &mut CompatMode) {
    let label = ui.label("Compatibility mode");
    // One width for every entry, that of the longest name.
    let font = TextStyle::Button.resolve(ui.style());
    let widest = CompatMode::ALL
        .into_iter()
        .map(|entry| {
            let text = entry.label().to_owned();
            let galley = ui
                .painter()
                .layout_no_wrap(text, font.clone(), Color32::PLACEHOLDER);
            galley.size().x
        })
        .fold(0.0, f32::max);
    let spacing = ui.spacing();
    let width = widest + spacing.icon_spacing + spacing.icon_width + 2.0 * spacing.button_padding.x;
    // As high as the window allows, so that the list scrolls only in a small one.
    let height = ui.ctx().content_rect().height() - 2.0 * LIST_GAP;
    let list = ComboBox::from_id_salt("compat_mode")
        .width(width.min(ui.available_width()))
        .height(height)
        .selected_text(mode.label())
        .show_ui(ui, |ui| {
            for entry in CompatMode::ALL {
                ui.selectable_value(mode, entry, entry.label());
            }
        });
    list.response.labelled_by(label.id);
    // The key that closed the open list must not close the dialog too.
    if list.inner.is_some() {
        ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape));
    }
    // Room for two lines, so that the actions stay where they are when the mode changes.
    let two_lines = 2.0 * ui.text_style_height(&TextStyle::Body);
    ui.scope(|ui| {
        ui.set_min_height(two_lines);
        ui.label(mode.description());
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::Theme;

    /// WCAG 2 relative luminance.
    fn luminance(c: Color32) -> f64 {
        let linear = |v: u8| {
            let v = f64::from(v) / 255.0;
            if v <= 0.040_45 {
                v / 12.92
            } else {
                ((v + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * linear(c.r()) + 0.7152 * linear(c.g()) + 0.0722 * linear(c.b())
    }

    #[test]
    fn warnings_can_be_read_in_both_themes() {
        for theme in [Theme::Dark, Theme::Light] {
            let background = theme.default_style().visuals.window_fill();
            let color = warning_color(theme == Theme::Dark);
            let (a, b) = (luminance(color), luminance(background));
            // WCAG 2 asks for 4.5 : 1 for text.
            let contrast = (a.max(b) + 0.05) / (a.min(b) + 0.05);
            assert!(contrast >= 4.5, "{theme:?}: {contrast:.2}");
        }
    }
}
