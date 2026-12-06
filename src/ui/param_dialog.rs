//! The parameter popup (FR-012 to FR-015).

use std::collections::HashMap;
use std::sync::Arc;

use eframe::egui::containers::menu::MenuButton;
use eframe::egui::{self, Color32, Role, TextWrapMode, Ui, WidgetInfo};
use rigelspice_core::document::Document;
use rigelspice_core::library::{ModelLibrary, PartStatus};
use rigelspice_core::netlist::generate_lenient;
use rigelspice_core::schematic::edit::set_component;
use rigelspice_core::schematic::validate::{
    FieldError, validate_designator, validate_meter_label, validate_model_name, validate_params,
};
use rigelspice_core::schematic::{
    ComponentId, ComponentKind, ComponentParams, Designator, FieldKind, LibraryPart, ModelName,
    PwlPoint, Schematic, SwitchState,
};
use rigelspice_core::units::Value;

use super::modal::{self, DialogSize};
use super::model_window::{self, ModelText};
use super::part_picker::{self, PickerState};

const ERROR: Color32 = Color32::from_rgb(220, 60, 60);
/// The widest line of an error message in points.
const ERROR_WIDTH: f32 = 300.0;

/// Editing state of the popup.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParamDialog {
    /// Component being edited.
    pub id: ComponentId,
    /// Its kind.
    pub kind: ComponentKind,
    /// Designator text.
    pub designator: String,
    /// Parameter texts in the metadata order of the default parameters, so that built-in model
    /// values stay while an external model hides them.
    pub values: Vec<String>,
    /// Initial switch state (switches only).
    pub state: SwitchState,
    /// Whether the model is external (semiconductors only).
    pub external: bool,
    /// Name typed for the external model, or the definition name of the chosen part.
    pub model_name: String,
    /// The library part chosen as external model.
    pub part: Option<Arc<LibraryPart>>,
    /// The list of library parts.
    pub picker: PickerState,
    /// What the model window shows, while it is open.
    pub viewing: Option<ModelText>,
    /// Whether the bulk terminal is exposed (MOS transistors only).
    pub bulk_exposed: bool,
    /// Time and value texts of the points (piecewise-linear sources only).
    pub points: Vec<(String, String)>,
    /// The kept sense source name (current-controlled sources only); the popup does not edit it.
    sense: Option<Designator>,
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
        let defaults = ComponentParams::defaults(c.kind());
        let values = defaults
            .meta()
            .iter()
            .zip(defaults.values())
            .map(|(m, default)| c.params.get(m.key).unwrap_or(default).to_string())
            .collect();
        let external = c.params.external_model();
        let part = c.params.library_part().cloned();
        let mut picker = PickerState::default();
        if let Some(part) = &part {
            picker.reveal(part);
        }
        Some(Self {
            id,
            kind: c.kind(),
            designator,
            values,
            state: c.params.switch_state().unwrap_or_default(),
            external: external.is_some() || part.is_some(),
            model_name: external
                .or_else(|| part.as_ref().map(|p| p.model()))
                .map(ToString::to_string)
                .unwrap_or_default(),
            part,
            picker,
            viewing: None,
            bulk_exposed: c.params.bulk_exposed().unwrap_or(false),
            points: c
                .params
                .points()
                .unwrap_or_default()
                .iter()
                .map(|p| (p.time.to_string(), p.value.to_string()))
                .collect(),
            sense: c.params.sense_name().cloned(),
        })
    }

    /// The parameters the texts describe, and the problem with the model name, if any.
    fn draft(&self) -> (ComponentParams, Option<FieldError>) {
        let mut p = ComponentParams::defaults(self.kind);
        for (slot, text) in p.values_mut().into_iter().zip(&self.values) {
            *slot = Value::new(text.as_str());
        }
        p.set_switch_state(self.state);
        p.set_bulk_exposed(self.bulk_exposed);
        p.set_sense(self.sense.clone());
        if let Some(points) = p.points_mut() {
            *points = self
                .points
                .iter()
                .map(|(time, value)| PwlPoint::new(time, value))
                .collect();
        }
        if !self.external {
            return (p, None);
        }
        if let Some(part) = &self.part
            && p.set_library_part(Arc::clone(part)).is_ok()
        {
            return (p, None);
        }
        // An op-amp takes parts only; it has no model that could be named.
        let unnamed = self.kind == ComponentKind::OpAmp || self.model_name.trim().is_empty();
        let name = if self.kind.offers_library_parts() && unnamed {
            Err(FieldError::NoModelChosen)
        } else {
            validate_model_name(&self.model_name)
        };
        match name {
            Ok(name) => {
                p.set_external_model(Some(name));
                (p, None)
            }
            Err(error) => {
                // Any name hides the model fields, so that only visible fields are checked.
                if let Ok(placeholder) = ModelName::new("unnamed") {
                    p.set_external_model(Some(placeholder));
                }
                (p, Some(error))
            }
        }
    }

    /// Builds parameters from the texts.
    pub fn params(&self) -> ComponentParams {
        self.draft().0
    }

    /// The typed designator, or the label of a meter, when it can be used.
    fn checked_designator(&self, s: &Schematic) -> Result<Designator, FieldError> {
        if self.kind.is_meter() {
            validate_meter_label(s, self.id, &self.designator)
        } else {
            let prefix = self.kind.letter().unwrap_or('?');
            validate_designator(s, self.id, prefix, &self.designator)
        }
    }

    /// Validates every field; returns errors keyed by field key.
    pub fn errors(&self, s: &Schematic) -> HashMap<&'static str, FieldError> {
        let (params, model_error) = self.draft();
        let mut errors: HashMap<&'static str, FieldError> = validate_params(&params)
            .into_iter()
            .chain(model_error)
            .map(|e| (e.key(), e))
            .collect();
        if let Err(e) = self.checked_designator(s) {
            errors.insert("designator", e);
        }
        errors
    }

    /// What the model window shows of the chosen part: its code as the netlist of the circuit
    /// with this edit would hold it. `None` without a part.
    fn model_text(&self, s: &Schematic, library: Option<&ModelLibrary>) -> Option<ModelText> {
        let part = self.part.as_deref()?;
        let mut draft = s.clone();
        let designator = draft.component(self.id)?.designator.clone();
        set_component(&mut draft, self.id, designator.clone(), self.params());
        let netlist = generate_lenient(&draft);
        let definition = netlist
            .elements
            .iter()
            .filter(|e| {
                designator
                    .as_ref()
                    .is_some_and(|d| e.designator == d.as_str())
            })
            .find_map(|e| e.part.as_ref())
            .map(|used| &used.definition)?;
        let section = netlist.parts.iter().find(|p| p.name == *definition)?;
        let spice = section.lines.join("\n");
        let entry = library.and_then(|l| l.entry(part.library(), part.name()));
        // A correction belongs to the saved definition only while the library has the same.
        let current = entry.filter(|e| *e.part == *part);
        Some(ModelText {
            title: format!("{} / {}", part.library(), part.name()),
            description: entry.map(|e| e.description.clone()).unwrap_or_default(),
            correction: current.and_then(|e| e.correction.clone()),
            spice,
        })
    }

    /// Applies the edit as one undo step. Returns `false` when validation fails.
    pub fn apply(&self, doc: &mut Document) -> bool {
        if !self.errors(&doc.schematic).is_empty() {
            return false;
        }
        let Ok(designator) = self.checked_designator(&doc.schematic) else {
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
        // Wrapped within what the column has left, so that no message widens the popup.
        let room = ui.available_width().min(ERROR_WIDTH);
        ui.scope(|ui| {
            ui.set_max_width(room);
            ui.style_mut().wrap_mode = Some(TextWrapMode::Wrap);
            ui.colored_label(ERROR, e.to_string());
        });
    }
}

/// The editable time and value pairs of a piecewise-linear source.
fn points_table(ui: &mut Ui, points: &mut Vec<(String, String)>) {
    let removable = points.len() > 2;
    let mut remove = None;
    egui::ScrollArea::vertical()
        .max_height(180.0)
        .show(ui, |ui| {
            egui::Grid::new("pwl_points").num_columns(3).show(ui, |ui| {
                let time_header = ui.label("Time");
                let value_header = ui.label("Value");
                ui.end_row();
                for (i, (time, value)) in points.iter_mut().enumerate() {
                    ui.add(egui::TextEdit::singleline(time).desired_width(90.0))
                        .labelled_by(time_header.id);
                    ui.add(egui::TextEdit::singleline(value).desired_width(90.0))
                        .labelled_by(value_header.id);
                    let button = ui.add_enabled(removable, modal::button("Remove"));
                    button.widget_info(|| {
                        let name = format!("Remove point {}", i + 1);
                        WidgetInfo::labeled(Role::Button, removable, name)
                    });
                    if button.clicked() {
                        remove = Some(i);
                    }
                    ui.end_row();
                }
            });
        });
    if let Some(i) = remove {
        points.remove(i);
    }
    if ui.add(modal::button("Add point")).clicked() {
        points.push((String::new(), String::new()));
    }
}

/// The chosen part: its name and library, its description and, when it is not as the library
/// has it, a note saying so.
fn part_info(ui: &mut Ui, library: Option<&ModelLibrary>, part: &LibraryPart) {
    ui.scope(|ui| {
        ui.set_max_width(part_picker::WIDTH);
        ui.style_mut().wrap_mode = Some(TextWrapMode::Wrap);
        ui.strong(format!("{} · {}", part.name(), part.library()));
        let Some(library) = library else {
            return;
        };
        if let Some(entry) = library.entry(part.library(), part.name()) {
            for line in &entry.description {
                ui.label(line);
            }
        }
        match library.status(part) {
            PartStatus::Current => {}
            PartStatus::Differs => {
                ui.label("The library's part differs from the one saved with this circuit.");
            }
            PartStatus::Missing => {
                ui.label("This part is not in the library; the circuit keeps its own copy.");
            }
        }
    });
}

/// The rows of an external model: the list of library parts where the kind offers them, the
/// model name (an op-amp has none to type) and the button that shows the part's code. Returns
/// `true` when that button is clicked.
fn external_rows(
    ui: &mut Ui,
    dialog: &mut ParamDialog,
    library: Option<&ModelLibrary>,
    errors: &HashMap<&'static str, FieldError>,
) -> bool {
    let named = dialog.kind != ComponentKind::OpAmp;
    if let Some(symbol) = dialog
        .kind
        .part_symbol()
        .filter(|_| dialog.kind.offers_library_parts())
    {
        ui.label("");
        ui.vertical(|ui| {
            let selected = dialog.part.as_deref();
            if let Some(part) = part_picker::show(ui, &mut dialog.picker, library, symbol, selected)
            {
                dialog.model_name = part.model().to_string();
                dialog.part = Some(part);
            }
            if let Some(part) = &dialog.part {
                part_info(ui, library, part);
            }
            if !named {
                error_line(ui, errors, "model");
            }
        });
        ui.end_row();
    }
    if named {
        let label = ui.label("Model name");
        ui.vertical(|ui| {
            let field = ui
                .add(egui::TextEdit::singleline(&mut dialog.model_name).desired_width(200.0))
                .labelled_by(label.id)
                .on_hover_text("name of a .model in a text block or library file");
            // A typed name is the user's own model, not the part.
            if field.changed() {
                dialog.part = None;
            }
            error_line(ui, errors, "model");
        });
        ui.end_row();
    }
    let mut show = false;
    if dialog.kind.offers_library_parts() {
        ui.label("");
        show = ui
            .add_enabled(dialog.part.is_some(), modal::button("Show model"))
            .clicked();
        ui.end_row();
    }
    show
}

/// Shows the popup as a modal window. `library` holds the parts offered, once it has been read.
pub fn show(
    ctx: &egui::Context,
    dialog: &mut ParamDialog,
    doc: &mut Document,
    library: Option<&ModelLibrary>,
) -> ParamOutcome {
    let errors = dialog.errors(&doc.schematic);
    let sources: Vec<String> = doc
        .schematic
        .components
        .iter()
        .filter(|c| c.kind().letter() == Some('V'))
        .filter_map(|c| c.designator.as_ref().map(ToString::to_string))
        .collect();
    let defaults = ComponentParams::defaults(dialog.kind);
    let meta = defaults.meta();
    // Rows from here on are hidden under an external model: the built-in model's, and all of
    // them for the ideal op-amp. A library part also fixes the geometry of a MOS transistor.
    let model_rows = if dialog.kind == ComponentKind::OpAmp || dialog.part.is_some() {
        0
    } else {
        meta.len() - defaults.model_field_count()
    };
    let mut outcome = ParamOutcome::Open;
    let mut show_model = false;
    let title = format!("{} — {}", dialog.designator, dialog.kind.display_name());
    let body = |ui: &mut Ui, (dialog, _): &mut (&mut ParamDialog, &mut ParamOutcome)| {
        egui::Grid::new("param_grid")
            .num_columns(2)
            .spacing([12.0, 6.0])
            .show(ui, |ui| {
                let label = ui.label("Designator");
                let invalid = errors.contains_key("designator");
                ui.vertical(|ui| {
                    ui.add(
                        egui::TextEdit::singleline(&mut dialog.designator)
                            .desired_width(200.0)
                            .text_color_opt(invalid.then_some(ERROR)),
                    )
                    .labelled_by(label.id);
                    error_line(ui, &errors, "designator");
                });
                ui.end_row();

                if defaults.model_type().is_some() || dialog.kind.offers_library_parts() {
                    ui.label("Model");
                    ui.horizontal(|ui| {
                        ui.radio_value(&mut dialog.external, false, "Built-in");
                        ui.radio_value(&mut dialog.external, true, "External");
                    });
                    ui.end_row();
                    if dialog.external {
                        show_model |= external_rows(ui, dialog, library, &errors);
                    }
                }

                for (row, (m, text)) in meta.iter().zip(dialog.values.iter_mut()).enumerate() {
                    if dialog.external && row >= model_rows {
                        continue;
                    }
                    let label = ui.label(m.label).on_hover_text(m.description);
                    ui.vertical(|ui| {
                        if m.field == FieldKind::ControlSource {
                            ui.horizontal(|ui| {
                                ui.add(egui::TextEdit::singleline(text).desired_width(130.0))
                                    .labelled_by(label.id);
                                MenuButton::from_button(modal::button("Pick source")).ui(
                                    ui,
                                    |ui| {
                                        for src in &sources {
                                            if ui.add(modal::button(src.as_str())).clicked() {
                                                *text = src.clone();
                                                ui.close();
                                            }
                                        }
                                        if sources.is_empty() {
                                            ui.label("no voltage sources");
                                        }
                                    },
                                );
                            });
                        } else {
                            let width = if m.field == FieldKind::Expression {
                                360.0
                            } else {
                                200.0
                            };
                            ui.add(
                                egui::TextEdit::singleline(text)
                                    .desired_width(width)
                                    .hint_text(if m.required { "" } else { "optional" }),
                            )
                            .labelled_by(label.id)
                            .on_hover_text(m.description);
                        }
                        error_line(ui, &errors, m.key);
                    });
                    ui.end_row();
                }

                // ngspice's transmission line is lossless: say so when a loss is entered.
                if matches!(
                    dialog.kind,
                    ComponentKind::TransmissionLine | ComponentKind::TransmissionLine4
                ) && let Some(at) = meta.iter().position(|m| m.key == "alpha")
                    && dialog
                        .values
                        .get(at)
                        .is_some_and(|v| Value::new(v.as_str()).numeric().is_some_and(|x| x != 0.0))
                {
                    ui.label("");
                    ui.label(
                        "The simulator treats the line as lossless; the loss is kept but not used.",
                    );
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

                if defaults.points().is_some() {
                    ui.label("Points");
                    ui.vertical(|ui| {
                        points_table(ui, &mut dialog.points);
                        error_line(ui, &errors, "points");
                    });
                    ui.end_row();
                }

                // A library part has no bulk terminal.
                let from_library = dialog.external && dialog.part.is_some();
                if defaults.bulk_exposed().is_some() && !from_library {
                    ui.label("Bulk");
                    ui.checkbox(&mut dialog.bulk_exposed, "Expose bulk terminal");
                    ui.end_row();
                }
            });
    };
    let actions = |ui: &mut Ui, (_, outcome): &mut (&mut ParamDialog, &mut ParamOutcome)| {
        let ok = modal::primary_button(ui, errors.is_empty(), "OK");
        if ok.clicked() {
            **outcome = ParamOutcome::Applied;
        }
        if ui.add(modal::button("Cancel")).clicked() {
            **outcome = ParamOutcome::Cancelled;
        }
    };
    modal::show(
        ctx,
        egui::Id::unique("param_dialog"),
        &title,
        DialogSize::Short { width: 440.0 },
        &mut (&mut *dialog, &mut outcome),
        body,
        actions,
    );
    if show_model {
        dialog.viewing = dialog.model_text(&doc.schematic, library);
        // Shown from the next frame, over this one.
        ctx.request_repaint();
    } else if let Some(text) = &dialog.viewing
        && model_window::show(ctx, text)
    {
        dialog.viewing = None;
    }
    if ctx.input(|i| i.key_pressed(egui::Key::Escape)) && dialog.viewing.is_none() {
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
