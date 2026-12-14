//! Snapshot-based undo and redo (research R10).

use crate::schematic::Schematic;

/// Maximum number of undo steps kept.
pub const HISTORY_CAP: usize = 200;

/// Undo and redo stacks of snapshots: of a schematic, or of a symbol (feature 034).
#[derive(Clone, Debug)]
pub struct History<T = Schematic> {
    undo: Vec<T>,
    redo: Vec<T>,
}

impl<T> Default for History<T> {
    fn default() -> Self {
        Self {
            undo: Vec::new(),
            redo: Vec::new(),
        }
    }
}

impl<T> History<T> {
    /// Records `before`, the state preceding a committed edit. Clears the redo stack.
    pub fn commit(&mut self, before: T) {
        self.undo.push(before);
        if self.undo.len() > HISTORY_CAP {
            self.undo.remove(0);
        }
        self.redo.clear();
    }

    /// Steps back: given the current state, returns the previous one, or `None` when there is
    /// nothing to undo.
    pub fn undo(&mut self, current: T) -> Option<T> {
        let previous = self.undo.pop()?;
        self.redo.push(current);
        Some(previous)
    }

    /// Steps forward: given the current state, returns the next one, or `None` when there is
    /// nothing to redo.
    pub fn redo(&mut self, current: T) -> Option<T> {
        let next = self.redo.pop()?;
        self.undo.push(current);
        Some(next)
    }

    /// Returns `true` when an undo step is available.
    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }

    /// Returns `true` when a redo step is available.
    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }

    /// Number of undo steps available.
    pub fn undo_len(&self) -> usize {
        self.undo.len()
    }

    /// Removes every snapshot.
    pub fn clear(&mut self) {
        self.undo.clear();
        self.redo.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(title: &str) -> Schematic {
        Schematic::new(title)
    }

    #[test]
    fn undo_redo_in_order() {
        let mut h = History::default();
        h.commit(s("a"));
        h.commit(s("b"));
        let back = h.undo(s("c")).unwrap();
        assert_eq!(back.title, "b");
        let back = h.undo(back).unwrap();
        assert_eq!(back.title, "a");
        assert!(h.undo(back.clone()).is_none());
        let fwd = h.redo(back).unwrap();
        assert_eq!(fwd.title, "b");
        let fwd = h.redo(fwd).unwrap();
        assert_eq!(fwd.title, "c");
        assert!(!h.can_redo());
    }

    #[test]
    fn symbols_have_a_history_too() {
        use crate::symbol::Symbol;
        let mut h: History<Symbol> = History::default();
        for i in 0..(HISTORY_CAP + 1) {
            h.commit(Symbol::new(i.to_string()));
        }
        assert_eq!(h.undo_len(), HISTORY_CAP);
        let back = h.undo(Symbol::new("now")).unwrap();
        assert_eq!(back.name, HISTORY_CAP.to_string());
        assert_eq!(h.redo(back).unwrap().name, "now");
    }

    #[test]
    fn commit_clears_redo() {
        let mut h = History::default();
        h.commit(s("a"));
        let _ = h.undo(s("b"));
        assert!(h.can_redo());
        h.commit(s("a2"));
        assert!(!h.can_redo());
    }

    #[test]
    fn cap_drops_oldest() {
        let mut h = History::default();
        for i in 0..(HISTORY_CAP + 10) {
            h.commit(s(&i.to_string()));
        }
        assert_eq!(h.undo_len(), HISTORY_CAP);
        let mut cur = s("now");
        let mut last = String::new();
        while let Some(prev) = h.undo(cur.clone()) {
            last = prev.title.clone();
            cur = prev;
        }
        assert_eq!(last, "10");
    }
}
