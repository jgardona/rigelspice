//! The open document: schematic, file path, unsaved-changes flag and history.
//!
//! This module holds state only. The file format lives in [`format`] (pure text ↔ schematic)
//! and file access in [`io`] (atomic save and read).

mod external_format;
pub mod format;
pub mod io;
mod painting_format;
mod part_format;
mod symbol_format;

use std::path::{Path, PathBuf};

use crate::history::History;
use crate::schematic::Schematic;

/// One circuit being edited.
#[derive(Clone, Debug, Default)]
pub struct Document {
    /// The drawing.
    pub schematic: Schematic,
    path: Option<PathBuf>,
    dirty: bool,
    history: History,
}

impl Document {
    /// Creates an empty, unsaved document.
    pub fn new() -> Self {
        Self::default()
    }

    /// Creates a document for a schematic loaded from `path` (not dirty, empty history).
    pub fn from_loaded(schematic: Schematic, path: Option<PathBuf>) -> Self {
        Self {
            schematic,
            path,
            dirty: false,
            history: History::default(),
        }
    }

    /// The file the document was loaded from or last saved to.
    pub fn path(&self) -> Option<&Path> {
        self.path.as_deref()
    }

    /// Whether there are unsaved changes.
    pub fn is_dirty(&self) -> bool {
        self.dirty
    }

    /// Name shown in the window title: the file name, or `untitled`.
    pub fn display_name(&self) -> String {
        self.path.as_ref().and_then(|p| p.file_name()).map_or_else(
            || "untitled".to_owned(),
            |n| n.to_string_lossy().into_owned(),
        )
    }

    /// Applies an edit. When it changes the schematic, the previous state is recorded for undo
    /// and the document becomes dirty.
    pub fn apply<R>(&mut self, edit: impl FnOnce(&mut Schematic) -> R) -> R {
        let before = self.schematic.clone();
        let result = edit(&mut self.schematic);
        self.commit_snapshot(before);
        result
    }

    /// Records `before` as one undo step when the schematic differs from it. Used for continuous
    /// interactions such as dragging, which mutate the schematic directly and commit once.
    pub fn commit_snapshot(&mut self, before: Schematic) {
        if before != self.schematic {
            self.history.commit(before);
            self.dirty = true;
        }
    }

    /// Undoes the last edit. Returns `false` when there is nothing to undo.
    pub fn undo(&mut self) -> bool {
        match self.history.undo(self.schematic.clone()) {
            Some(previous) => {
                self.schematic = previous;
                self.dirty = true;
                true
            }
            None => false,
        }
    }

    /// Redoes the last undone edit. Returns `false` when there is nothing to redo.
    pub fn redo(&mut self) -> bool {
        match self.history.redo(self.schematic.clone()) {
            Some(next) => {
                self.schematic = next;
                self.dirty = true;
                true
            }
            None => false,
        }
    }

    /// Whether an undo step is available.
    pub fn can_undo(&self) -> bool {
        self.history.can_undo()
    }

    /// Whether a redo step is available.
    pub fn can_redo(&self) -> bool {
        self.history.can_redo()
    }

    /// Records a successful save to `path`: sets the path and clears the dirty flag.
    pub fn mark_saved(&mut self, path: &Path) {
        self.path = Some(path.to_path_buf());
        self.dirty = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geometry::{GridPoint, Orientation};
    use crate::schematic::ComponentKind;
    use crate::schematic::edit::place_component;

    fn place(d: &mut Document) {
        d.apply(|s| {
            place_component(
                s,
                ComponentKind::Resistor,
                GridPoint::new(0, 0),
                Orientation::default(),
            )
        });
    }

    #[test]
    fn dirty_flag_transitions() {
        let mut d = Document::new();
        assert!(!d.is_dirty());
        // An edit that changes nothing does not dirty the document.
        d.apply(|_| ());
        assert!(!d.is_dirty());
        assert!(!d.can_undo());
        place(&mut d);
        assert!(d.is_dirty());
        d.mark_saved(Path::new("/tmp/a.cir"));
        assert!(!d.is_dirty());
        assert_eq!(d.display_name(), "a.cir");
        assert!(d.undo());
        assert!(d.is_dirty());
        assert!(d.schematic.components.is_empty());
        assert!(d.redo());
        assert_eq!(d.schematic.components.len(), 1);
    }

    #[test]
    fn commit_snapshot_records_one_step() {
        let mut d = Document::new();
        place(&mut d);
        let before = d.schematic.clone();
        for _ in 0..5 {
            d.schematic.components[0].position.x += 1;
        }
        d.commit_snapshot(before);
        assert!(d.undo());
        assert_eq!(d.schematic.components[0].position.x, 0);
    }
}
