//! The dialogs of the Symbol Editor: **Pin**, **Text** and **Symbol Properties** (feature 034,
//! contracts/user-interface.md, "Dialogs"). What keeps a symbol from being saved is shown by the
//! dialog that reports errors everywhere.

use eframe::egui::{self, Id, Key, Popup, TextEdit, Ui};
use rigelspice_core::symbol::{
    Align, Item, MAX_DESCRIPTION, MAX_NAME, MAX_PIN_NAME, MAX_PINS, MAX_TEXT, MAX_TEXT_SIZE,
    MIN_TEXT_SIZE, Pin, Point, Symbol, edit,
};

use super::EditorState;
use crate::app::symbols::SymbolDocument;
use crate::ui::dialogs::ERROR;
use crate::ui::modal::{self, DialogSize};

/// The width of the content.
const WIDTH: f32 = 360.0;

/// An open dialog of the editor.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EditorDialog {
    /// A new pin, or the one at `index`.
    Pin {
        /// The pin being changed; `None` adds one.
        index: Option<usize>,
        /// Where it connects.
        at: Point,
        /// Its name.
        name: String,
        /// Its place in the pin order, counted from 1.
        number: usize,
        /// Whether the name is drawn.
        show: bool,
        /// The side of the point the name is on.
        side: Align,
        /// The first field has been given the keyboard.
        focused: bool,
    },
    /// A new text, or the one at `index`.
    Text {
        /// The item being changed; `None` adds one.
        index: Option<usize>,
        /// The anchor.
        at: Point,
        /// The text.
        text: String,
        /// Size in percent.
        size: u16,
        /// The side of the anchor the text is on.
        align: Align,
        /// The first field has been given the keyboard.
        focused: bool,
    },
    /// Name and description of the symbol.
    Properties {
        /// Name.
        name: String,
        /// Description.
        description: String,
        /// The first field has been given the keyboard.
        focused: bool,
    },
}

/// The side that puts the name of a pin at `at` towards the middle of the drawing.
fn inward(symbol: &Symbol, at: Point) -> Align {
    let points: Vec<Point> = symbol.items.iter().flat_map(Item::points).collect();
    let middle = |of: fn(&Point) -> i32| {
        let low = points.iter().map(of).min().unwrap_or(0);
        let high = points.iter().map(of).max().unwrap_or(0);
        (low + high) / 2
    };
    let (dx, dy) = (at.x - middle(|p| p.x), at.y - middle(|p| p.y));
    match (dx.abs() >= dy.abs(), dx > 0, dy > 0) {
        (true, false, _) => Align::Left,
        (true, true, _) => Align::Right,
        (false, _, false) => Align::Top,
        (false, _, true) => Align::Bottom,
    }
}

impl EditorDialog {
    /// The dialog for a new pin at `at`.
    pub fn new_pin(symbol: &Symbol, at: Point) -> Self {
        Self::Pin {
            index: None,
            at,
            name: String::new(),
            number: symbol.pins.len() + 1,
            show: true,
            side: inward(symbol, at),
            focused: false,
        }
    }

    /// The dialog of the pin at `index`.
    pub fn pin(symbol: &Symbol, index: usize) -> Option<Self> {
        let pin = symbol.pins.get(index)?;
        Some(Self::Pin {
            index: Some(index),
            at: pin.at,
            name: pin.name.clone(),
            number: index + 1,
            show: pin.show,
            side: pin.align,
            focused: false,
        })
    }

    /// The dialog for a new text at `at`.
    pub fn new_text(at: Point) -> Self {
        Self::Text {
            index: None,
            at,
            text: String::new(),
            size: 100,
            align: Align::Center,
            focused: false,
        }
    }

    /// The dialog of the item at `index`, when it is a text.
    pub fn text(symbol: &Symbol, index: usize) -> Option<Self> {
        match symbol.items.get(index)? {
            Item::Text {
                at,
                text,
                size,
                align,
            } => Some(Self::Text {
                index: Some(index),
                at: *at,
                text: text.clone(),
                size: *size,
                align: *align,
                focused: false,
            }),
            _ => None,
        }
    }

    /// The dialog of the symbol's name and description.
    pub fn properties(symbol: &Symbol) -> Self {
        Self::Properties {
            name: symbol.name.clone(),
            description: symbol.description.clone(),
            focused: false,
        }
    }

    fn title(&self) -> &'static str {
        match self {
            Self::Pin { .. } => "Pin",
            Self::Text { .. } => "Text",
            Self::Properties { .. } => "Symbol Properties",
        }
    }

    /// Makes the change that the dialog describes, as one undo step.
    fn apply(&self, doc: &mut SymbolDocument) -> Result<(), String> {
        match self {
            Self::Pin {
                index,
                at,
                name,
                number,
                show,
                side,
                ..
            } => doc.apply(|s| {
                let old = index.and_then(|i| s.pins.get(i));
                // A side that was not changed keeps the place of the name.
                let label = old
                    .filter(|p| p.align == *side)
                    .map_or_else(|| edit::label_beside(*side), |p| p.label);
                let pin = Pin {
                    name: name.clone(),
                    at: *at,
                    label,
                    align: *side,
                    show: *show,
                };
                let place = match *index {
                    Some(i) => {
                        *s.pins.get_mut(i).ok_or("the pin is gone")? = pin;
                        i
                    }
                    None => edit::add_pin(s, pin).map_err(|e| e.to_string())?,
                };
                edit::reorder_pin(s, place, number.saturating_sub(1));
                Ok(())
            }),
            Self::Text {
                index,
                at,
                text,
                size,
                align,
                ..
            } => {
                let item = Item::Text {
                    at: *at,
                    text: text.clone(),
                    size: *size,
                    align: *align,
                };
                item.validate().map_err(|e| e.to_string())?;
                doc.apply(|s| match *index {
                    Some(i) => {
                        *s.items.get_mut(i).ok_or("the text is gone")? = item;
                        Ok(())
                    }
                    None => edit::add_item(s, item)
                        .map(|_| ())
                        .map_err(|e| e.to_string()),
                })
            }
            Self::Properties {
                name, description, ..
            } => {
                let mut symbol = Symbol::new(name.clone());
                symbol.description.clone_from(description);
                symbol.validate().map_err(|e| e.to_string())?;
                doc.apply(|s| {
                    s.name = symbol.name;
                    s.description = symbol.description;
                });
                Ok(())
            }
        }
    }
}

/// A list of sides, each with the words for it.
fn sides(ui: &mut Ui, label: &str, value: &mut Align, words: [(Align, &'static str); 5]) {
    let name = ui.label(label);
    let shown = words
        .iter()
        .find(|(a, _)| a == value)
        .map_or("", |(_, w)| *w);
    egui::ComboBox::from_id_salt(label)
        .selected_text(shown)
        .show_ui(ui, |ui| {
            for (align, word) in words {
                ui.selectable_value(value, align, word);
            }
        })
        .response
        .labelled_by(name.id);
    ui.end_row();
}

/// A one-line field that takes the keyboard when the dialog opens.
fn field(ui: &mut Ui, label: &str, value: &mut String, limit: usize, focused: Option<&mut bool>) {
    let name = ui.label(label);
    let response = ui
        .add(TextEdit::singleline(value).char_limit(limit))
        .labelled_by(name.id);
    if let Some(focused) = focused
        && !*focused
    {
        // The first pass of a new dialog only measures it, and takes no focus.
        // Done only once the focus has lasted into a later frame.
        if response.has_focus() {
            *focused = true;
        } else {
            response.request_focus();
            ui.ctx().request_repaint();
        }
    }
    ui.end_row();
}

fn rows(ui: &mut Ui, dialog: &mut EditorDialog) {
    match dialog {
        EditorDialog::Pin {
            name,
            number,
            show,
            side,
            focused,
            index,
            ..
        } => {
            field(ui, "Name", name, MAX_PIN_NAME, Some(focused));
            let label = ui.label("Number");
            // A new pin may take any place, the last one included.
            let last = if index.is_some() {
                (*number).max(1)
            } else {
                *number
            };
            ui.add(egui::DragValue::new(number).range(1..=last.max(MAX_PINS)))
                .labelled_by(label.id);
            ui.end_row();
            ui.label("");
            ui.checkbox(show, "Show name");
            ui.end_row();
            sides(
                ui,
                "Name side",
                side,
                [
                    (Align::Left, "Right of the pin"),
                    (Align::Right, "Left of the pin"),
                    (Align::Top, "Below the pin"),
                    (Align::Bottom, "Above the pin"),
                    (Align::Center, "On the pin"),
                ],
            );
        }
        EditorDialog::Text {
            text,
            size,
            align,
            focused,
            ..
        } => {
            field(ui, "Text", text, MAX_TEXT, Some(focused));
            let label = ui.label("Size");
            ui.add(
                egui::DragValue::new(size)
                    .range(MIN_TEXT_SIZE..=MAX_TEXT_SIZE)
                    .suffix(" %"),
            )
            .labelled_by(label.id);
            ui.end_row();
            sides(
                ui,
                "Alignment",
                align,
                [
                    (Align::Center, "Center"),
                    (Align::Left, "Starts at the point"),
                    (Align::Right, "Ends at the point"),
                    (Align::Top, "Below the point"),
                    (Align::Bottom, "Above the point"),
                ],
            );
        }
        EditorDialog::Properties {
            name,
            description,
            focused,
        } => {
            field(ui, "Name", name, MAX_NAME, Some(focused));
            let label = ui.label("Description");
            ui.add(TextEdit::multiline(description).char_limit(MAX_DESCRIPTION))
                .labelled_by(label.id);
            ui.end_row();
        }
    }
}

/// Shows the open dialog, if any, and makes its change when it is confirmed.
pub fn show(ctx: &egui::Context, state: &mut EditorState, doc: &mut SymbolDocument) {
    let Some(mut dialog) = state.dialog.take() else {
        return;
    };
    // An open list takes `Enter` and `Esc` for itself.
    let popup_open = Popup::is_any_open(ctx);
    let error_id = Id::unique("symbol_dialog_error");
    let error: Option<String> = ctx.data(|d| d.get_temp(error_id));
    // Whether the dialog was confirmed (`Some(true)`) or cancelled.
    let mut answer: Option<bool> = None;
    let title = dialog.title();
    modal::show(
        ctx,
        Id::unique("symbol_dialog"),
        title,
        DialogSize::Short { width: WIDTH },
        &mut (&mut dialog, &mut answer),
        |ui, (dialog, _)| {
            egui::Grid::new("symbol_dialog_grid")
                .num_columns(2)
                .spacing([12.0, 6.0])
                .show(ui, |ui| rows(ui, dialog));
            if let Some(error) = &error {
                ui.colored_label(ERROR, error);
            }
        },
        |ui, (_, answer)| {
            if modal::primary_button(ui, true, "OK").clicked() {
                **answer = Some(true);
            }
            if ui.add(modal::button("Cancel")).clicked() {
                **answer = Some(false);
            }
        },
    );
    if !popup_open && answer.is_none() {
        ctx.input(|i| {
            if i.key_pressed(Key::Escape) {
                answer = Some(false);
            } else if i.key_pressed(Key::Enter) && !i.modifiers.shift {
                answer = Some(true);
            }
        });
    }
    let close = match answer {
        None => false,
        Some(false) => true,
        Some(true) => match dialog.apply(doc) {
            Ok(()) => true,
            Err(e) => {
                ctx.data_mut(|d| d.insert_temp(error_id, e));
                false
            }
        },
    };
    if close {
        ctx.data_mut(|d| d.remove_temp::<String>(error_id));
    } else {
        state.dialog = Some(dialog);
    }
    if answer.is_some() {
        ctx.request_repaint();
    }
}
