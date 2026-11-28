//! The parameter popup (FR-012 to FR-015).

use std::collections::HashMap;

use eframe::egui::{self, Color32, Ui};
use rigelspice_core::document::Document;
use rigelspice_core::schematic::edit::set_component;
use rigelspice_core::schematic::validate::{FieldError, validate_designator, validate_params};
use rigelspice_core::schematic::{
    ComponentId, ComponentKind, ComponentParams, Schematic, SwitchState,
};
use rigelspice_core::units::Value;

/// Editing state of the popup.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParamDialog {
    /// Component being edited.
    pub id: ComponentId,
    /// Its kind.
    pub kind: ComponentKind,
    /// Designator text.
    pub designator: String,
    /// Parameter texts in metadata order.
    pub values: Vec<String>,
    /// Initial switch state (switches only).
    pub state: SwitchState,
}

/// Result of one frame of the popup.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ParamOutcome {
    /// Still open.
    Open,
    /// Changes applied; close.
    Applied,
    /// Cancelled; close.
    Cancelled,
}

impl ParamDialog {
    /// Opens the popup for a component. Returns `None` for ground or unknown ids.
    pub fn open(s: &Schematic, id: ComponentId) -> Option<Self> {
        let c = s.component(id)?;
        let designator = c.designator.as_ref()?.to_string();
        Some(Self {
            id,
            kind: c.kind(),
            designator,
            values: c.params.values().iter().map(|v| v.to_string()).collect(),
            state: c.params.switch_state().unwrap_or_default(),
        })
    }

    /// Builds parameters from the texts.
    pub fn params(&self) -> ComponentParams {
        let mut p = ComponentParams::defaults(self.kind);
        for (slot, text) in p.values_mut().into_iter().zip(&self.values) {
            *slot = Value::new(text.as_str());
        }
        p.set_switch_state(self.state);
        p
    }

    /// Validates every field; returns errors keyed by field key.
    pub fn errors(&self, s: &Schematic) -> HashMap<&'static str, FieldError> {
        let mut errors: HashMap<&'static str, FieldError> = validate_params(&self.params())
            .into_iter()
            .map(|e| (e.key(), e))
            .collect();
        let prefix = self.kind.letter().unwrap_or('?');
        if let Err(e) = validate_designator(s, self.id, prefix, &self.designator) {
            errors.insert("designator", e);
        }
        errors
    }

    /// Applies the edit as one undo step. Returns `false` when validation fails.
    pub fn apply(&self, doc: &mut Document) -> bool {
        if !self.errors(&doc.schematic).is_empty() {
            return false;
        }
        let prefix = self.kind.letter().unwrap_or('?');
        let Ok(designator) = validate_designator(&doc.schematic, self.id, prefix, &self.designator)
        else {
            return false;
        };
        let params = self.params();
        let id = self.id;
        doc.apply(|s| set_component(s, id, Some(designator), params));
        true
    }
}

fn error_line(ui: &mut Ui, errors: &HashMap<&'static str, FieldError>, key: &str) {
    if let Some(e) = errors.get(key) {
        ui.colored_label(Color32::from_rgb(220, 60, 60), e.to_string());
    }
}

/// Shows the popup as a modal window.
pub fn show(ctx: &egui::Context, dialog: &mut ParamDialog, doc: &mut Document) -> ParamOutcome {
    let errors = dialog.errors(&doc.schematic);
    let sources: Vec<String> = doc
        .schematic
        .components
        .iter()
        .filter(|c| {
            matches!(
                c.kind(),
                ComponentKind::DcVoltageSource | ComponentKind::AcVoltageSource
            )
        })
        .filter_map(|c| c.designator.as_ref().map(ToString::to_string))
        .collect();
    let meta = ComponentParams::defaults(dialog.kind).meta();
    let mut outcome = ParamOutcome::Open;
    let title = format!("{} — {}", dialog.designator, dialog.kind.display_name());
    egui::Modal::new(egui::Id::unique("param_dialog")).show(ctx, |ui| {
        ui.heading(&title);
        ui.add_space(4.0);
        egui::Grid::new("param_grid")
            .num_columns(2)
            .spacing([12.0, 6.0])
            .show(ui, |ui| {
                let label = ui.label("Designator");
                let invalid = errors.contains_key("designator");
                ui.vertical(|ui| {
                    ui.add(
                        egui::TextEdit::singleline(&mut dialog.designator)
                            .desired_width(160.0)
                            .text_color_opt(invalid.then_some(Color32::from_rgb(220, 60, 60))),
                    )
                    .labelled_by(label.id);
                    error_line(ui, &errors, "designator");
                });
                ui.end_row();

                for (m, text) in meta.iter().zip(dialog.values.iter_mut()) {
                    let label = ui.label(m.label).on_hover_text(m.description);
                    ui.vertical(|ui| {
                        if m.key == "control" {
                            ui.horizontal(|ui| {
                                ui.add(egui::TextEdit::singleline(text).desired_width(100.0))
                                    .labelled_by(label.id);
                                ui.menu_button("Pick source", |ui| {
                                    for src in &sources {
                                        if ui.button(src).clicked() {
                                            *text = src.clone();
                                            ui.close();
                                        }
                                    }
                                    if sources.is_empty() {
                                        ui.label("no voltage sources");
                                    }
                                });
                            });
                        } else {
                            ui.add(
                                egui::TextEdit::singleline(text)
                                    .desired_width(160.0)
                                    .hint_text(if m.required { "" } else { "optional" }),
                            )
                            .labelled_by(label.id)
                            .on_hover_text(m.description);
                        }
                        error_line(ui, &errors, m.key);
                    });
                    ui.end_row();
                }

                if matches!(
                    dialog.kind,
                    ComponentKind::VoltageSwitch | ComponentKind::CurrentSwitch
                ) {
                    ui.label("Initial state");
                    egui::ComboBox::from_id_salt("switch_state")
                        .selected_text(dialog.state.keyword())
                        .show_ui(ui, |ui| {
                            ui.selectable_value(&mut dialog.state, SwitchState::Off, "OFF");
                            ui.selectable_value(&mut dialog.state, SwitchState::On, "ON");
                        });
                    ui.end_row();
                }
            });
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            let ok = ui.add_enabled(errors.is_empty(), egui::Button::new("OK"));
            if ok.clicked() {
                outcome = ParamOutcome::Applied;
            }
            if ui.button("Cancel").clicked() {
                outcome = ParamOutcome::Cancelled;
            }
        });
    });
    if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
        outcome = ParamOutcome::Cancelled;
    }
    if outcome == ParamOutcome::Applied && !dialog.apply(doc) {
        outcome = ParamOutcome::Open;
    }
    outcome
}

#[cfg(test)]
mod tests {
    use super::*;
    use rigelspice_core::geometry::{GridPoint, Orientation};
    use rigelspice_core::schematic::edit::place_component;

    #[test]
    fn apply_and_undo() {
        let mut doc = Document::new();
        let id = doc.apply(|s| {
            place_component(
                s,
                ComponentKind::Resistor,
                GridPoint::new(0, 0),
                Orientation::default(),
            )
        });
        let mut dlg = ParamDialog::open(&doc.schematic, id).unwrap();
        dlg.values[0] = "4.7k".into();
        assert!(dlg.apply(&mut doc));
        assert_eq!(
            doc.schematic
                .component(id)
                .unwrap()
                .params
                .get("r")
                .unwrap()
                .as_str(),
            "4.7k"
        );
        doc.undo();
        assert_eq!(
            doc.schematic
                .component(id)
                .unwrap()
                .params
                .get("r")
                .unwrap()
                .as_str(),
            "1k"
        );
    }

    #[test]
    fn invalid_values_block_apply() {
        let mut doc = Document::new();
        let id = doc.apply(|s| {
            place_component(
                s,
                ComponentKind::Capacitor,
                GridPoint::new(0, 0),
                Orientation::default(),
            )
        });
        let mut dlg = ParamDialog::open(&doc.schematic, id).unwrap();
        dlg.values[0].clear();
        assert!(dlg.errors(&doc.schematic).contains_key("c"));
        assert!(!dlg.apply(&mut doc));
    }
}
