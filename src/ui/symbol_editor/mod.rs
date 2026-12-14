//! The Symbol Editor (feature 034): its canvas, its tool panel and its dialogs.

pub mod canvas;
pub mod dialogs;
pub mod tools;

use eframe::egui::{Pos2, Rect};
use rigelspice_core::symbol::edit::{self, Clip, Selection};
use rigelspice_core::symbol::{Point, Symbol};

use self::dialogs::EditorDialog;
use self::tools::SymbolTool;
use crate::app::symbols::SymbolDocument;
use crate::ui::canvas::View;

/// What the pointer is dragging.
#[derive(Debug)]
enum Drag {
    /// The selection; `moved` is how far it has gone.
    Move {
        before: Box<Symbol>,
        from: Pos2,
        moved: Point,
    },
    /// A handle of an item.
    Resize {
        before: Box<Symbol>,
        item: usize,
        handle: usize,
    },
    /// An area to select in; `add` keeps what was selected.
    Area { from: Pos2, add: bool },
    /// The view.
    Pan,
}

/// The state of the Symbol Editor's view, kept across frames.
#[derive(Debug)]
pub struct EditorState {
    /// View transform; one grid unit is 100 symbol units.
    pub view: View,
    /// Screen rectangle of the canvas in the last frame.
    pub canvas_rect: Option<Rect>,
    /// What is selected.
    pub selection: Selection,
    /// The internal clipboard.
    pub clipboard: Clip,
    /// Fit the view to the symbol on the next frame.
    pub fit_request: bool,
    /// The open dialog, if any.
    pub dialog: Option<EditorDialog>,
    tool: SymbolTool,
    /// The points clicked for the item being drawn.
    points: Vec<Point>,
    /// Where the arc being drawn starts, in sixteenths of a degree.
    arc_start: Option<i32>,
    /// The point under the pointer, snapped for the tool.
    pub hover: Option<Point>,
    drag: Option<Drag>,
}

impl Default for EditorState {
    fn default() -> Self {
        Self {
            view: View::default(),
            canvas_rect: None,
            selection: Selection::default(),
            clipboard: Clip::default(),
            fit_request: true,
            dialog: None,
            tool: SymbolTool::Select,
            points: Vec::new(),
            arc_start: None,
            hover: None,
            drag: None,
        }
    }
}

impl EditorState {
    /// The tool in use.
    pub fn tool(&self) -> SymbolTool {
        self.tool
    }

    /// Takes up `tool`, dropping an unfinished item.
    pub fn choose(&mut self, tool: SymbolTool) {
        self.tool = tool;
        self.points.clear();
        self.arc_start = None;
        self.drag = None;
    }

    /// Forgets the selection, a drag and an unfinished item: the symbol is about to change under
    /// them.
    pub fn cancel(&mut self) {
        self.choose(self.tool);
        self.selection = Selection::default();
        self.dialog = None;
    }

    /// Starts over for another symbol; the clipboard is kept.
    pub fn reset(&mut self) {
        self.cancel();
        self.tool = SymbolTool::Select;
        self.fit_request = true;
    }

    /// Removes what is selected, as one undo step.
    pub fn delete_selection(&mut self, doc: &mut SymbolDocument) {
        let selection = std::mem::take(&mut self.selection);
        self.drag = None;
        doc.apply(|s| edit::delete(s, &selection));
    }

    /// Turns the selection by a quarter turn.
    pub fn rotate(&mut self, doc: &mut SymbolDocument) {
        doc.apply(|s| edit::rotate(s, &self.selection));
    }

    /// Mirrors the selection.
    pub fn mirror(&mut self, doc: &mut SymbolDocument) {
        doc.apply(|s| edit::mirror(s, &self.selection));
    }
}
