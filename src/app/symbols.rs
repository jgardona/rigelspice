//! The symbol open in the Symbol Editor, and what menus and shortcuts do with it (feature 034,
//! User Story 1).

use std::path::{Path, PathBuf};

use eframe::egui;
use rigelspice_core::history::History;
use rigelspice_core::symbol::{Point, Symbol, UNITS_PER_GRID, edit, format};

use super::RigelApp;
use crate::ui::dialogs::{Dialog, PendingAction};
use crate::ui::menu::Command;
use crate::ui::symbol_editor::EditorState;
use crate::ui::view_tabs::ViewTab;

/// The name of a symbol that was never saved or named.
const UNTITLED: &str = "untitled";

/// A symbol, its file and its history.
#[derive(Debug)]
pub struct SymbolDocument {
    /// The symbol as it is being edited.
    pub symbol: Symbol,
    saved: Symbol,
    path: Option<PathBuf>,
    history: History<Symbol>,
}

impl Default for SymbolDocument {
    fn default() -> Self {
        Self::new(Symbol::new(UNTITLED), None)
    }
}

impl SymbolDocument {
    fn new(symbol: Symbol, path: Option<PathBuf>) -> Self {
        Self {
            saved: symbol.clone(),
            symbol,
            path,
            history: History::default(),
        }
    }

    /// Changes the symbol as one undo step, when the change makes a difference.
    pub fn apply<R>(&mut self, change: impl FnOnce(&mut Symbol) -> R) -> R {
        let before = self.symbol.clone();
        let out = change(&mut self.symbol);
        self.commit(before);
        out
    }

    /// Records `before`, the state preceding changes already made to [`Self::symbol`].
    pub fn commit(&mut self, before: Symbol) {
        if before != self.symbol {
            self.history.commit(before);
        }
    }

    /// Whether there are changes that are not in the file.
    pub fn is_dirty(&self) -> bool {
        self.symbol != self.saved
    }

    /// The file of the symbol, when it has one.
    pub fn path(&self) -> Option<&Path> {
        self.path.as_deref()
    }

    /// The name of the file, or the one a new symbol would get.
    pub fn display_name(&self) -> String {
        self.path.as_deref().and_then(Path::file_name).map_or_else(
            || format!("{UNTITLED}.{}", format::EXTENSION),
            |name| name.to_string_lossy().into_owned(),
        )
    }

    /// Whether an undo step is available.
    pub fn can_undo(&self) -> bool {
        self.history.can_undo()
    }

    /// Whether a redo step is available.
    pub fn can_redo(&self) -> bool {
        self.history.can_redo()
    }

    fn undo(&mut self) {
        if let Some(previous) = self.history.undo(self.symbol.clone()) {
            self.symbol = previous;
        }
    }

    fn redo(&mut self) {
        if let Some(next) = self.history.redo(self.symbol.clone()) {
            self.symbol = next;
        }
    }
}

/// The Symbol Editor: the open symbol and the state of its view.
#[derive(Debug, Default)]
pub struct SymbolEditor {
    /// The open symbol.
    pub doc: SymbolDocument,
    /// Tool, selection, view and dialog.
    pub state: EditorState,
}

impl SymbolEditor {
    fn replace(&mut self, doc: SymbolDocument) {
        self.doc = doc;
        self.state.reset();
    }
}

impl RigelApp {
    /// Takes a menu or shortcut command for the symbol, when the Symbol Editor is shown and the
    /// command acts on the shown document. Returns whether it did.
    pub(super) fn execute_on_symbol(&mut self, ctx: &egui::Context, command: Command) -> bool {
        if self.view_tab != ViewTab::SymbolEditor {
            return false;
        }
        let SymbolEditor { doc, state } = &mut self.symbols;
        match command {
            Command::New => self.guard_symbol(ctx, PendingAction::NewSymbol),
            Command::Open => self.guard_symbol(ctx, PendingAction::OpenSymbol),
            Command::Save => {
                self.save_symbol();
            }
            Command::SaveAs => {
                self.save_symbol_as();
            }
            Command::Undo => {
                doc.undo();
                state.cancel();
            }
            Command::Redo => {
                doc.redo();
                state.cancel();
            }
            Command::Copy => state.clipboard = edit::copy(&doc.symbol, &state.selection),
            Command::Cut => {
                state.clipboard = edit::copy(&doc.symbol, &state.selection);
                state.delete_selection(doc);
            }
            Command::Paste => {
                if !state.clipboard.is_empty() {
                    let step = Point::new(UNITS_PER_GRID, UNITS_PER_GRID);
                    let clip = state.clipboard.clone();
                    match doc.apply(|s| edit::paste(s, &clip, step)) {
                        Ok(selection) => {
                            // Successive pastes keep moving down-right.
                            state.clipboard = edit::copy(&doc.symbol, &selection);
                            state.selection = selection;
                        }
                        Err(e) => self.status_message = Some(format!("Cannot paste: {e}")),
                    }
                }
            }
            Command::Delete => state.delete_selection(doc),
            Command::SelectAll => state.selection = edit::Selection::all(&doc.symbol),
            Command::Rotate => state.rotate(doc),
            Command::Mirror => state.mirror(doc),
            Command::FitView => state.fit_request = true,
            _ => return false,
        }
        true
    }

    /// Does `action`, after asking about unsaved changes of the symbol.
    fn guard_symbol(&mut self, ctx: &egui::Context, action: PendingAction) {
        if self.symbols.doc.is_dirty() {
            self.dialog = Some(Dialog::Unsaved(action));
        } else {
            self.perform(ctx, action);
        }
    }

    /// Replaces the open symbol with an empty one.
    pub(super) fn new_symbol(&mut self) {
        self.symbols.replace(SymbolDocument::default());
    }

    /// Opens a symbol chosen with the file dialog. An error leaves the open symbol as it is.
    pub(super) fn open_symbol(&mut self) {
        let Some(path) = self.file_dialogs.pick_symbol() else {
            return;
        };
        match format::load(&path) {
            Ok(symbol) => self
                .symbols
                .replace(SymbolDocument::new(symbol, Some(path))),
            Err(e) => {
                self.dialog = Some(Dialog::Error {
                    title: "Cannot open the symbol".to_owned(),
                    message: e.to_string(),
                });
            }
        }
    }

    /// Saves the symbol to its file, or asks for one. Returns `true` on success.
    pub(super) fn save_symbol(&mut self) -> bool {
        match self.symbols.doc.path.clone() {
            Some(path) => self.save_symbol_to(path),
            None => self.save_symbol_as(),
        }
    }

    fn save_symbol_as(&mut self) -> bool {
        if !self.symbol_can_be_saved() {
            return false;
        }
        let suggested = self.symbols.doc.display_name();
        let Some(mut path) = self.file_dialogs.pick_symbol_save(&suggested) else {
            return false;
        };
        if path.extension().is_none() {
            path.set_extension(format::EXTENSION);
        }
        self.save_symbol_to(path)
    }

    /// Says what keeps the symbol from being saved, when something does.
    fn symbol_can_be_saved(&mut self) -> bool {
        match self.symbols.doc.symbol.validate() {
            Ok(()) => true,
            Err(e) => {
                self.dialog = Some(Dialog::Error {
                    title: "Cannot save the symbol".to_owned(),
                    message: e.to_string(),
                });
                false
            }
        }
    }

    fn save_symbol_to(&mut self, path: PathBuf) -> bool {
        if !self.symbol_can_be_saved() {
            return false;
        }
        let doc = &mut self.symbols.doc;
        let mut symbol = doc.symbol.clone();
        // A symbol that was never named takes the name of its file.
        if symbol.name == UNTITLED
            && let Some(stem) = path.file_stem()
        {
            let stem = stem.to_string_lossy();
            symbol.name = stem
                .chars()
                .take(rigelspice_core::symbol::MAX_NAME)
                .collect();
        }
        match format::save(&symbol, &path) {
            Ok(()) => {
                doc.saved = symbol.clone();
                doc.symbol = symbol;
                doc.path = Some(path);
                true
            }
            Err(e) => {
                self.dialog = Some(Dialog::Error {
                    title: "Cannot save the symbol".to_owned(),
                    message: e.to_string(),
                });
                false
            }
        }
    }
}
