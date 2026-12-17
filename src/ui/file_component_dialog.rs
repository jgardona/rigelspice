//! The popup of a file component (feature 023, contracts/user-interface.md).
//!
//! Model files are read on another thread, so that a large one never holds up a frame.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::mpsc::{self, Receiver, TryRecvError};

use eframe::egui::{
    self, Color32, Role, ScrollArea, TextEdit, TextStyle, TextWrapMode, Ui, WidgetInfo,
};
use rigelspice_core::document::Document;
use rigelspice_core::external::{
    DiskReader, ExternalDefinition, ModelFile, ModelFileError, PartSummary, relative_source,
    resolve_source,
};
use rigelspice_core::gallery::GallerySymbol;
use rigelspice_core::schematic::edit::set_component;
use rigelspice_core::schematic::validate::validate_designator;
use rigelspice_core::schematic::{
    ComponentId, ComponentKind, ComponentParams, GenericDevice, LibraryDevice, NetlistBlock,
    Schematic, SymbolChoice, XspiceDevice, default_assignment,
};
use rigelspice_core::symbol::format as symbol_file;
use rigelspice_core::symbol::geometry as symbol_geometry;

use super::canvas::symbols::{Pen, boxed, custom};
use super::modal::{self, DialogSize};
use super::model_window::{self, ModelText};
use super::symbol_gallery::{self, Choice};
use crate::platform::file_dialogs::FileDialogs;
use crate::platform::model_folder::model_folder;

const ERROR: Color32 = Color32::from_rgb(220, 60, 60);
/// The width of the content in points.
const WIDTH: f32 = 400.0;
/// The width of the label column.
const LABEL_WIDTH: f32 = 128.0;
/// The width of the field column, where every field begins and ends.
const FIELD_WIDTH: f32 = 262.0;
/// How many rows the part and node lists show at once.
const ROWS_SHOWN: usize = 8;
/// The most left-out lines listed.
const DROPPED_SHOWN: usize = 20;

/// How the file on disk compares with the copy the circuit holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FileState {
    /// The file gives the same definition.
    Same,
    /// The file gives another definition, or none of that name.
    Differs,
    /// The file cannot be read.
    Missing,
}

/// A file that has been read, with what the lists show of it.
#[derive(Debug)]
struct Loaded {
    file: ModelFile,
    /// The sub-circuits; the message when there is none.
    parts: Result<Vec<PartSummary>, String>,
    nodes: Vec<String>,
}

#[derive(Debug)]
enum Load {
    Idle,
    Loading(Receiver<Result<Box<Loaded>, ModelFileError>>),
    Loaded(Box<Loaded>),
    Failed(String),
}

/// Editing state of the popup.
#[derive(Debug)]
pub struct FileComponentDialog {
    /// Component being edited.
    pub id: ComponentId,
    /// Its kind.
    pub kind: ComponentKind,
    /// Designator text.
    pub designator: String,
    /// The folder of the saved circuit, from which relative paths start.
    folder: Option<PathBuf>,
    /// The path of the model file, as the circuit will hold it.
    pub path: String,
    section: Option<String>,
    sections: Vec<String>,
    load: Load,
    /// The text of the part search.
    pub search: String,
    /// The definition that **OK** stores.
    definition: Option<Arc<ExternalDefinition>>,
    /// The copy the circuit held when the popup opened.
    held: Option<Arc<ExternalDefinition>>,
    /// How the file compares with that copy, once read.
    pub file_state: Option<FileState>,
    /// Why the last chosen part or node set cannot be used.
    problem: Option<String>,
    /// Parameter names and typed values; an empty value keeps the part's default.
    pub params: Vec<(String, String)>,
    /// The chosen nodes of a netlist file, in pin order.
    pub nodes: Vec<String>,
    symbol: SymbolChoice,
    /// The pin of each terminal of the symbol.
    pub assignment: Vec<Option<usize>>,
    gallery: Option<usize>,
    /// Why the last symbol file cannot be used.
    symbol_problem: Option<String>,
    viewing: Option<ModelText>,
    /// Pin count of a generic device.
    pub pins: String,
    /// Element letter of a generic device.
    pub letter: String,
    /// Model of a generic or XSPICE device.
    pub model: String,
    /// Parameter text of a generic device.
    pub extra: String,
    /// Port list of an XSPICE device.
    pub ports: String,
}

/// The number of pins a symbol has; the box fits any part.
fn terminals(choice: &SymbolChoice) -> Option<usize> {
    match choice {
        SymbolChoice::Box => None,
        SymbolChoice::Gallery(s) => Some(s.terminals.len()),
        SymbolChoice::File(s) => Some(s.pins.len()),
    }
}

fn read(path: &Path, source: &str, section: Option<&str>) -> Result<Box<Loaded>, ModelFileError> {
    let file = ModelFile::read(&DiskReader, path, source, section)?;
    let parts = file.parts().map_err(|e| e.to_string());
    let nodes = file.nodes();
    Ok(Box::new(Loaded { file, parts, nodes }))
}

/// The rows of `definition`'s parameters, with the values `given`.
fn param_rows(
    definition: &ExternalDefinition,
    given: &[(String, String)],
) -> Vec<(String, String)> {
    definition
        .params()
        .iter()
        .map(|(name, _)| {
            let value = given
                .iter()
                .find(|(n, _)| n.eq_ignore_ascii_case(name))
                .map_or_else(String::new, |(_, v)| v.clone());
            (name.clone(), value)
        })
        .collect()
}

impl FileComponentDialog {
    /// Opens the popup of a file component; `None` for any other component. `folder` is that of
    /// the saved circuit.
    pub fn open(
        s: &Schematic,
        id: ComponentId,
        folder: Option<&Path>,
        ctx: &egui::Context,
    ) -> Option<Self> {
        let c = s.component(id)?;
        if !c.kind().is_file_component() {
            return None;
        }
        let held = c.params.external_definition().cloned();
        let mut dialog = Self {
            id,
            kind: c.kind(),
            designator: c.designator.as_ref()?.to_string(),
            folder: folder.map(Path::to_path_buf),
            path: held
                .as_ref()
                .map_or_else(String::new, |d| d.source().to_owned()),
            section: held.as_ref().and_then(|d| d.section().map(str::to_owned)),
            sections: Vec::new(),
            load: Load::Idle,
            search: String::new(),
            definition: held.clone(),
            held,
            file_state: None,
            problem: None,
            params: Vec::new(),
            nodes: Vec::new(),
            symbol: SymbolChoice::Box,
            assignment: Vec::new(),
            gallery: None,
            symbol_problem: None,
            viewing: None,
            pins: String::new(),
            letter: String::new(),
            model: String::new(),
            extra: String::new(),
            ports: String::new(),
        };
        match &c.params {
            ComponentParams::SpiceLibrary(d) => {
                if let Some(definition) = d.definition() {
                    dialog.params = param_rows(definition, d.params());
                }
                dialog.symbol = d.choice().clone();
                dialog.assignment = d.assignment().iter().map(|&p| Some(p)).collect();
            }
            ComponentParams::SpiceNetlist(d) => {
                dialog.nodes = d.definition().map_or_else(Vec::new, |d| d.pins().to_vec());
            }
            ComponentParams::SpiceGeneric(d) => {
                dialog.pins = d.pins().to_string();
                dialog.letter = d.letter().to_string();
                dialog.model = d.model().to_owned();
                dialog.extra = d.params().to_owned();
            }
            ComponentParams::XspiceGeneric(d) => {
                dialog.ports = d.ports().text().to_owned();
                dialog.model = d.model().to_owned();
            }
            _ => {}
        }
        if !dialog.path.is_empty() {
            dialog.start_reading(ctx);
        }
        Some(dialog)
    }

    /// The folder the model file picker opens in: that of the chosen file, or else the bundled
    /// model library (feature 036, contracts/user-interface.md).
    pub fn start_folder(&self) -> Option<PathBuf> {
        (!self.path.is_empty())
            .then(|| resolve_source(&self.path, self.folder.as_deref()))
            .and_then(|file| file.parent().filter(|d| d.is_dir()).map(Path::to_path_buf))
            .or_else(model_folder)
    }

    /// Reads the file at [`Self::path`] on another thread.
    fn start_reading(&mut self, ctx: &egui::Context) {
        let (send, receive) = mpsc::channel();
        let path = resolve_source(&self.path, self.folder.as_deref());
        let (source, section) = (self.path.clone(), self.section.clone());
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            // The popup may have been closed meanwhile.
            let _ = send.send(read(&path, &source, section.as_deref()));
            ctx.request_repaint();
        });
        self.load = Load::Loading(receive);
    }

    /// Takes the file the user picked.
    fn choose_file(&mut self, file: &Path, ctx: &egui::Context) {
        self.path = relative_source(file, self.folder.as_deref());
        self.section = None;
        self.sections.clear();
        self.definition = None;
        self.held = None;
        self.file_state = None;
        self.problem = None;
        self.nodes.clear();
        self.start_reading(ctx);
    }

    /// Whether a file is being read.
    pub fn is_reading(&self) -> bool {
        matches!(self.load, Load::Loading(_))
    }

    /// Takes the result of the reading thread, if it has finished.
    fn poll(&mut self) {
        let Load::Loading(receive) = &self.load else {
            return;
        };
        let result = match receive.try_recv() {
            Err(TryRecvError::Empty) => return,
            Err(TryRecvError::Disconnected) => {
                self.load = Load::Failed("the file could not be read".to_owned());
                return;
            }
            Ok(result) => result,
        };
        match result {
            Ok(loaded) => {
                if let Some(held) = &self.held {
                    let current = if self.kind == ComponentKind::SpiceNetlist {
                        loaded.file.block(held.pins())
                    } else {
                        loaded.file.definition(held.part())
                    };
                    let same = current.is_ok_and(|d| d.same_content(held));
                    self.file_state = Some(if same {
                        FileState::Same
                    } else {
                        FileState::Differs
                    });
                }
                self.load = Load::Loaded(loaded);
            }
            Err(ModelFileError::NeedsSection { sections, .. }) => {
                self.sections = sections;
                self.load = Load::Idle;
            }
            Err(e) => {
                if self.held.is_some() {
                    self.file_state = Some(FileState::Missing);
                }
                self.load = Load::Failed(format!("{}: {e}", self.designator));
            }
        }
    }

    /// Chooses a part of the file.
    fn choose_part(&mut self, name: &str) {
        let Load::Loaded(loaded) = &self.load else {
            return;
        };
        match loaded.file.definition(name) {
            Ok(definition) => {
                let pins = definition.pins().len();
                if terminals(&self.symbol).is_some_and(|n| n != pins) {
                    self.symbol = SymbolChoice::Box;
                    self.assignment.clear();
                }
                self.params = param_rows(&definition, &self.params);
                self.definition = Some(Arc::new(definition));
                self.problem = None;
                self.file_state = None;
            }
            Err(e) => self.problem = Some(format!("{}: {}: {e}", self.designator, self.path)),
        }
    }

    /// Adds the node to the terminals, or removes it. The copy is made again.
    fn toggle_node(&mut self, node: &str) {
        match self.nodes.iter().position(|n| n == node) {
            Some(i) => {
                self.nodes.remove(i);
            }
            None => self.nodes.push(node.to_owned()),
        }
        let Load::Loaded(loaded) = &self.load else {
            return;
        };
        match loaded.file.block(&self.nodes) {
            Ok(definition) => {
                self.definition = Some(Arc::new(definition));
                self.problem = None;
                self.file_state = None;
            }
            Err(e) => {
                self.definition = None;
                self.problem = Some(format!("{}: {}: {e}", self.designator, self.path));
            }
        }
    }

    /// Draws the part with the box or a gallery symbol, whose terminals are not yet assigned in
    /// another order.
    fn choose_symbol(&mut self, symbol: Option<&'static GallerySymbol>) {
        let choice = symbol.map_or(SymbolChoice::Box, SymbolChoice::Gallery);
        if choice == self.symbol {
            return;
        }
        self.symbol = choice;
        self.assignment =
            symbol.map_or_else(Vec::new, |s| (0..s.terminals.len()).map(Some).collect());
    }

    /// Draws the part with the symbol of the file at `path`, its pins assigned by name or in
    /// order.
    ///
    /// # Errors
    ///
    /// Returns why the file cannot be used; nothing is then changed.
    fn take_symbol_file(&mut self, path: &Path) -> Result<(), String> {
        let symbol = symbol_file::load(path).map_err(|e| e.to_string())?;
        let definition = self.definition.as_ref().ok_or("choose a part first")?;
        let pins = definition.pins();
        if symbol.pins.len() != pins.len() {
            return Err(format!(
                "{} has {} pins and the part has {}.",
                symbol.name,
                symbol.pins.len(),
                pins.len()
            ));
        }
        self.assignment = default_assignment(&symbol, pins)
            .into_iter()
            .map(Some)
            .collect();
        self.symbol = SymbolChoice::File(Arc::new(symbol));
        Ok(())
    }

    /// The parameters that the popup describes, or why **OK** cannot be pressed.
    ///
    /// # Errors
    ///
    /// Returns the reason in plain words.
    pub fn result(&self) -> Result<ComponentParams, String> {
        let no_part = "choose a part from a model file";
        match self.kind {
            ComponentKind::SpiceLibrary => {
                let definition = self.definition.clone().ok_or(no_part)?;
                let mut device = LibraryDevice::default();
                device.set_definition(Arc::clone(&definition));
                let params = self
                    .params
                    .iter()
                    .map(|(n, v)| (n.clone(), v.trim().to_owned()))
                    .filter(|(_, v)| !v.is_empty())
                    .collect();
                device.set_params(params).map_err(|e| e.to_string())?;
                if self.symbol != SymbolChoice::Box {
                    let assignment = self
                        .assignment
                        .iter()
                        .enumerate()
                        .map(|(i, pin)| pin.ok_or_else(|| format!("terminal {} has no pin", i + 1)))
                        .collect::<Result<Vec<_>, _>>()?;
                    match &self.symbol {
                        SymbolChoice::Box => Ok(()),
                        SymbolChoice::Gallery(symbol) => device.set_symbol(symbol, assignment),
                        SymbolChoice::File(symbol) => {
                            device.set_file_symbol(Arc::clone(symbol), assignment)
                        }
                    }
                    .map_err(|e| e.to_string())?;
                }
                Ok(ComponentParams::SpiceLibrary(device))
            }
            ComponentKind::SpiceNetlist => {
                let definition = self
                    .definition
                    .clone()
                    .ok_or("choose a file and the nodes that are terminals")?;
                let mut block = NetlistBlock::default();
                block.set_definition(definition);
                Ok(ComponentParams::SpiceNetlist(block))
            }
            ComponentKind::SpiceGeneric => {
                let pins = self
                    .pins
                    .trim()
                    .parse()
                    .map_err(|_| "a generic device has 1 to 64 pins".to_owned())?;
                let mut letters = self.letter.trim().chars();
                let letter = letters
                    .next()
                    .filter(|_| letters.next().is_none())
                    .unwrap_or(' ');
                GenericDevice::new(pins, letter, &self.model, &self.extra)
                    .map(ComponentParams::SpiceGeneric)
                    .map_err(|e| e.to_string())
            }
            _ => XspiceDevice::new(&self.ports, &self.model)
                .map(ComponentParams::XspiceGeneric)
                .map_err(|e| e.to_string()),
        }
    }

    /// Applies the edit as one undo step.
    ///
    /// # Errors
    ///
    /// Returns why nothing was changed.
    pub fn apply(&self, doc: &mut Document) -> Result<(), String> {
        let letter = self.kind.letter().unwrap_or('X');
        let designator = validate_designator(&doc.schematic, self.id, letter, &self.designator)
            .map_err(|e| e.to_string())?;
        let params = self.result()?;
        let id = self.id;
        doc.apply(|s| set_component(s, id, Some(designator), params));
        Ok(())
    }
}

fn error(ui: &mut Ui, text: &str) {
    ui.scope(|ui| {
        ui.set_max_width(WIDTH);
        ui.style_mut().wrap_mode = Some(TextWrapMode::Wrap);
        ui.colored_label(ERROR, text);
    });
}

fn note(ui: &mut Ui, text: &str) {
    ui.scope(|ui| {
        ui.set_max_width(WIDTH);
        ui.style_mut().wrap_mode = Some(TextWrapMode::Wrap);
        ui.label(text);
    });
}

/// A row of the popup: its label in the first column and its content in the second. The content
/// receives the identifier of the label.
fn row<R>(ui: &mut Ui, label: &str, content: impl FnOnce(&mut Ui, egui::Id) -> R) -> R {
    ui.horizontal_top(|ui| {
        let size = egui::vec2(LABEL_WIDTH, ui.spacing().interact_size.y);
        let layout = egui::Layout::left_to_right(egui::Align::Center);
        let id = ui
            .allocate_ui_with_layout(size, layout, |ui| {
                ui.set_min_size(size);
                // An empty label only keeps the content in its column.
                ui.add(egui::Label::new(label).truncate()).id
            })
            .inner;
        ui.vertical(|ui| {
            ui.set_width(FIELD_WIDTH);
            content(ui, id)
        })
        .inner
    })
    .inner
}

/// A one-line text field that is `width` points wide, margins included.
fn line_edit<'a>(text: &'a mut dyn egui::TextBuffer, hint: &str, width: f32) -> TextEdit<'a> {
    TextEdit::singleline(text)
        .hint_text(hint.to_owned())
        .min_size(egui::vec2(width, modal::BUTTON_SIZE.y))
        .desired_width(width - 8.0)
        .align(egui::Align2::LEFT_CENTER)
}

/// A labeled one-line text field.
fn field(ui: &mut Ui, label: &str, text: &mut String, hint: &str) {
    row(ui, label, |ui, label| {
        ui.add(line_edit(text, hint, FIELD_WIDTH))
            .labelled_by(label);
    });
}

/// A scrolled list of which only the rows in view are laid out.
fn rows(ui: &mut Ui, salt: &str, count: usize, mut row: impl FnMut(&mut Ui, usize)) {
    let height = ui
        .text_style_height(&TextStyle::Button)
        .max(ui.spacing().interact_size.y);
    let spacing = ui.spacing().item_spacing.y;
    let most = ROWS_SHOWN as f32 * (height + spacing);
    ScrollArea::vertical()
        .id_salt(salt)
        .max_height(most)
        // Inside a row of the popup the area would otherwise be one line high.
        .min_scrolled_height(most)
        .auto_shrink([false, true])
        .show_rows(ui, height, count, |ui, range| {
            for i in range {
                row(ui, i);
            }
        });
}

fn file_rows(ui: &mut Ui, dialog: &mut FileComponentDialog, files: &mut dyn FileDialogs) {
    row(ui, "Model file", |ui, label| {
        ui.horizontal(|ui| {
            let width = FIELD_WIDTH - modal::BUTTON_SIZE.x - ui.spacing().item_spacing.x;
            let mut shown = dialog.path.as_str();
            ui.add(line_edit(&mut shown, "no file chosen", width))
                .labelled_by(label)
                .on_hover_text(&dialog.path);
            if ui.add(modal::button("Browse…")).clicked()
                && let Some(path) = files.pick_model_file(dialog.start_folder().as_deref())
            {
                dialog.choose_file(&path, ui.ctx());
            }
        });
    });
    if !dialog.sections.is_empty() {
        let mut chosen = dialog.section.clone();
        row(ui, "Section", |ui, _| {
            egui::ComboBox::from_id_salt("lib_section")
                .width(FIELD_WIDTH)
                .selected_text(chosen.clone().unwrap_or_else(|| "choose…".to_owned()))
                .show_ui(ui, |ui| {
                    for section in &dialog.sections {
                        ui.selectable_value(&mut chosen, Some(section.clone()), section);
                    }
                });
        });
        if chosen != dialog.section {
            dialog.section = chosen;
            dialog.definition = None;
            dialog.start_reading(ui.ctx());
        }
    }
    match dialog.file_state {
        Some(FileState::Same) => note(ui, "The circuit holds the same definition as the file."),
        Some(FileState::Differs) => note(
            ui,
            "The file differs from the copy saved with this circuit. Choose the part again to \
             take the new definition.",
        ),
        Some(FileState::Missing) => note(
            ui,
            "The file was not found or cannot be read; the circuit keeps its own copy.",
        ),
        None => {}
    }
    match &dialog.load {
        Load::Loading(_) => {
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label("Reading the file…");
            });
        }
        Load::Failed(message) => error(ui, message),
        Load::Loaded(loaded) if !loaded.file.dropped().is_empty() => {
            let dropped = loaded.file.dropped();
            ui.collapsing(format!("{} line(s) are left out", dropped.len()), |ui| {
                note(
                    ui,
                    "Only definitions are copied. Commands, analyses and options never reach \
                     the simulator.",
                );
                for line in dropped.iter().take(DROPPED_SHOWN) {
                    ui.add(egui::Label::new(egui::RichText::new(line).monospace()).truncate());
                }
            });
        }
        _ => {}
    }
}

fn part_rows(ui: &mut Ui, dialog: &mut FileComponentDialog) {
    let Load::Loaded(loaded) = &dialog.load else {
        return;
    };
    let parts = match &loaded.parts {
        Ok(parts) => parts,
        Err(message) => {
            error(ui, &format!("{}: {message}", dialog.designator));
            return;
        }
    };
    field(ui, "Search parts", &mut dialog.search, "name");
    let needle = dialog.search.to_ascii_lowercase();
    let found: Vec<&PartSummary> = parts
        .iter()
        .filter(|p| p.name.to_ascii_lowercase().contains(&needle))
        .collect();
    let count = found.len();
    let selected = dialog.definition.as_ref().map(|d| d.part().to_owned());
    let mut clicked = None;
    row(ui, "", |ui, _| {
        if count == 0 {
            ui.label("No part matches.");
        }
        rows(ui, "parts", count, |ui, i| {
            let name = &found[i].name;
            let on = selected.as_deref() == Some(name.as_str());
            // As wide as the column, so that the rows line up with the fields.
            let justified = egui::Layout::top_down_justified(egui::Align::LEFT);
            let entry = ui.with_layout(justified, |ui| ui.selectable_label(on, name.as_str()));
            if entry.inner.clicked() {
                clicked = Some(name.clone());
            }
        });
    });
    if let Some(name) = clicked {
        dialog.choose_part(&name);
    }
}

fn node_rows(ui: &mut Ui, dialog: &mut FileComponentDialog) {
    let Load::Loaded(loaded) = &dialog.load else {
        return;
    };
    ui.label("Terminals, in the order they are chosen:");
    let nodes = &loaded.nodes;
    let mut toggled = None;
    rows(ui, "nodes", nodes.len(), |ui, i| {
        let node = &nodes[i];
        let at = dialog.nodes.iter().position(|n| n == node);
        let mut on = at.is_some();
        let text = at.map_or_else(|| node.clone(), |k| format!("{node} (pin {})", k + 1));
        let response = ui.checkbox(&mut on, text);
        response.widget_info(|| WidgetInfo::selected(Role::CheckBox, true, on, node.as_str()));
        if response.changed() {
            toggled = Some(node.clone());
        }
    });
    if let Some(node) = toggled {
        dialog.toggle_node(&node);
    }
}

/// The chosen part: its pins, its parameters, its symbol and the pin assignment. Returns `true`
/// when **Show model** is clicked.
fn definition_rows(ui: &mut Ui, dialog: &mut FileComponentDialog) -> bool {
    let Some(definition) = dialog.definition.clone() else {
        return false;
    };
    ui.separator();
    ui.strong(definition.part());
    row(ui, "Pins", |ui, _| {
        // On the line of the label, and wrapped when there are many.
        ui.horizontal_wrapped(|ui| ui.label(definition.pins().join(", ")));
    });
    for ((name, value), (_, default)) in dialog.params.iter_mut().zip(definition.params()) {
        field(ui, name, value, default);
    }
    let show = row(ui, "", |ui, _| {
        let button =
            modal::button("Show model").min_size(egui::vec2(FIELD_WIDTH, modal::BUTTON_SIZE.y));
        ui.add(button).clicked()
    });
    if dialog.kind != ComponentKind::SpiceLibrary {
        return show;
    }
    row(ui, "Symbol", |ui, label| {
        // Laid out as the model file row: a read-only field and its button.
        ui.horizontal(|ui| {
            let width = FIELD_WIDTH - modal::BUTTON_SIZE.x - ui.spacing().item_spacing.x;
            let mut shown = match &dialog.symbol {
                SymbolChoice::Box => "Box",
                SymbolChoice::Gallery(symbol) => symbol.title,
                SymbolChoice::File(symbol) => symbol.name.as_str(),
            };
            ui.add(line_edit(&mut shown, "", width)).labelled_by(label);
            if ui.add(modal::button("Gallery…")).clicked() {
                dialog.gallery = Some(0);
                dialog.symbol_problem = None;
            }
        });
    });
    assignment_rows(ui, dialog, definition.pins());
    show
}

/// The pin of each terminal of a symbol, and the drawing that shows which terminal is which.
fn assignment_rows(ui: &mut Ui, dialog: &mut FileComponentDialog, pins: &[String]) {
    if dialog.symbol == SymbolChoice::Box {
        return;
    }
    for (i, pin) in dialog.assignment.iter_mut().enumerate() {
        let label = match &dialog.symbol {
            SymbolChoice::File(s) if s.pins.get(i).is_some_and(|p| !p.name.is_empty()) => {
                format!("Terminal {} ({})", i + 1, s.pin_label(i))
            }
            _ => format!("Terminal {}", i + 1),
        };
        row(ui, &label, |ui, label| {
            let shown = pin
                .and_then(|p| pins.get(p))
                .map_or("choose…", String::as_str);
            egui::ComboBox::from_id_salt(("terminal", i))
                .width(FIELD_WIDTH)
                .selected_text(shown)
                .show_ui(ui, |ui| {
                    for (p, name) in pins.iter().enumerate() {
                        ui.selectable_value(pin, Some(p), name);
                    }
                })
                .response
                .labelled_by(label);
        });
    }
    symbol_drawing(ui, &dialog.symbol);
}

fn symbol_drawing(ui: &mut Ui, choice: &SymbolChoice) {
    let size = egui::vec2(WIDTH.min(ui.available_width()), 130.0);
    let (rect, _) = ui.allocate_exact_size(size, egui::Sense::hover());
    let color = ui.visuals().text_color();
    // Half extent and center in grid units, and the terminals.
    let (half, center, terminals): (egui::Vec2, egui::Vec2, Vec<egui::Vec2>) = match choice {
        SymbolChoice::Box => return,
        SymbolChoice::Gallery(s) => (
            egui::Vec2::ZERO,
            egui::Vec2::ZERO,
            s.terminals
                .iter()
                .map(|&(x, y)| egui::vec2(x as f32, y as f32))
                .collect(),
        ),
        SymbolChoice::File(s) => {
            let (low, high) = symbol_geometry::bounds(s).unwrap_or_default();
            let (low, high) = (egui::vec2(low.0, low.1), egui::vec2(high.0, high.1));
            (
                (high - low) / 2.0,
                (high + low) / 2.0,
                s.pins
                    .iter()
                    .map(|p| {
                        let (x, y) = symbol_geometry::to_grid(p.at);
                        egui::vec2(x, y)
                    })
                    .collect(),
            )
        }
    };
    // A large symbol is drawn smaller, so that all of it is shown.
    let room = rect.size() / 2.0 - egui::Vec2::splat(10.0);
    let scale = (room.x / half.x.max(0.1))
        .min(room.y / half.y.max(0.1))
        .min(16.0);
    let origin = rect.center() - center * scale;
    let painter = ui.painter_at(rect);
    let pen = Pen::new(
        &painter,
        origin,
        scale,
        Default::default(),
        egui::Stroke::new(1.4, color),
    );
    match choice {
        SymbolChoice::Box => {}
        SymbolChoice::Gallery(s) => boxed::gallery(&pen, s),
        SymbolChoice::File(s) => custom::draw(&pen, s),
    }
    for (i, &at) in terminals.iter().enumerate() {
        painter.text(
            origin + at * scale,
            egui::Align2::CENTER_CENTER,
            format!("({})", i + 1),
            egui::FontId::proportional(12.0),
            ui.visuals().strong_text_color(),
        );
    }
}

/// Shows the popup as a modal window. Returns `true` when it is to be closed.
pub fn show(
    ctx: &egui::Context,
    dialog: &mut FileComponentDialog,
    doc: &mut Document,
    files: &mut dyn FileDialogs,
) -> bool {
    dialog.poll();
    // A window over this one takes the keys.
    let covered = dialog.gallery.is_some() || dialog.viewing.is_some();
    let checked = validate_designator(
        &doc.schematic,
        dialog.id,
        dialog.kind.letter().unwrap_or('X'),
        &dialog.designator,
    )
    .map_err(|e| e.to_string())
    .and_then(|_| dialog.result().map(|_| ()));
    let title = format!("{} — {}", dialog.designator, dialog.kind.display_name());
    let mut ok = false;
    let mut cancel = false;
    let mut show_model = false;
    modal::show(
        ctx,
        egui::Id::unique("file_component_dialog"),
        &title,
        DialogSize::Short {
            width: WIDTH + 40.0,
        },
        &mut (&mut *dialog, &mut ok, &mut cancel),
        |ui, (dialog, _, _)| {
            field(ui, "Designator", &mut dialog.designator, "");
            match dialog.kind {
                ComponentKind::SpiceLibrary => {
                    file_rows(ui, dialog, files);
                    part_rows(ui, dialog);
                    show_model |= definition_rows(ui, dialog);
                }
                ComponentKind::SpiceNetlist => {
                    file_rows(ui, dialog, files);
                    node_rows(ui, dialog);
                    show_model |= definition_rows(ui, dialog);
                }
                ComponentKind::SpiceGeneric => {
                    field(ui, "Number of pins", &mut dialog.pins, "1 to 64");
                    field(ui, "Element letter", &mut dialog.letter, "A to Z");
                    field(ui, "Model", &mut dialog.model, "optional");
                    field(ui, "Parameters", &mut dialog.extra, "optional");
                }
                _ => {
                    field(ui, "Port list", &mut dialog.ports, "v,vd,[d,d]");
                    field(ui, "Model name", &mut dialog.model, "name of a .model");
                    note(ui, "Define the .model in a text block.");
                }
            }
            if let Some(problem) = &dialog.problem {
                error(ui, problem);
            }
            if let Err(reason) = &checked {
                error(ui, reason);
            }
        },
        |ui, (_, ok, cancel)| {
            if modal::primary_button(ui, checked.is_ok(), "OK").clicked() {
                **ok = true;
            }
            if ui.add(modal::button("Cancel")).clicked() {
                **cancel = true;
            }
        },
    );
    if let Some(cursor) = &mut dialog.gallery {
        let pins = dialog.definition.as_ref().map_or(0, |d| d.pins().len());
        let problem = dialog.symbol_problem.as_deref();
        match symbol_gallery::show(ctx, pins, cursor, problem) {
            Choice::Open => {}
            Choice::FromFile => {
                if let Some(path) = files.pick_symbol() {
                    match dialog.take_symbol_file(&path) {
                        Ok(()) => dialog.gallery = None,
                        Err(problem) => dialog.symbol_problem = Some(problem),
                    }
                }
                ctx.request_repaint();
            }
            Choice::Cancelled => dialog.gallery = None,
            Choice::Chosen(symbol) => {
                dialog.gallery = None;
                dialog.choose_symbol(symbol);
                ctx.request_repaint();
            }
        }
    }
    if show_model && let Some(definition) = &dialog.definition {
        dialog.viewing = Some(ModelText {
            title: format!("{} / {}", definition.source(), definition.part()),
            description: Vec::new(),
            correction: None,
            spice: definition.lines().join("\n"),
        });
        ctx.request_repaint();
    } else if let Some(text) = &dialog.viewing
        && model_window::show(ctx, text)
    {
        dialog.viewing = None;
    }
    if !covered && ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
        cancel = true;
    }
    if ok && dialog.apply(doc).is_err() {
        ok = false;
    }
    ok || cancel
}
