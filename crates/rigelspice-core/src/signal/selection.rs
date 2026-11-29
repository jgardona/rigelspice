//! The signals chosen to be drawn, each with the color slot it holds while it is displayed
//! (spec 004, FR-013 and FR-018).

/// An index into a trace palette, below [`ColorSlot::COUNT`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ColorSlot(usize);

impl ColorSlot {
    /// The number of slots, and so of colors in a palette.
    pub const COUNT: usize = 10;

    /// The index, from zero.
    pub fn index(self) -> usize {
        self.0
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Displayed {
    name: String,
    slot: ColorSlot,
}

/// The displayed signals, in the order in which they were displayed.
///
/// Names are compared ignoring ASCII case, and none occurs twice. A signal takes the color slot
/// with the fewest users when it is shown, the lowest among equals, and keeps it until it is
/// hidden. So no two share a slot while at most [`ColorSlot::COUNT`] signals are shown.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Selection {
    entries: Vec<Displayed>,
}

impl Selection {
    fn position(&self, name: &str) -> Option<usize> {
        self.entries
            .iter()
            .position(|e| e.name.eq_ignore_ascii_case(name))
    }

    /// Whether the signal is displayed.
    pub fn contains(&self, name: &str) -> bool {
        self.position(name).is_some()
    }

    /// The color slot of a displayed signal.
    pub fn slot(&self, name: &str) -> Option<ColorSlot> {
        self.position(name).map(|i| self.entries[i].slot)
    }

    /// The names of the displayed signals, in display order.
    pub fn names(&self) -> impl Iterator<Item = &str> {
        self.entries.iter().map(|e| e.name.as_str())
    }

    /// The number of displayed signals.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Whether no signal is displayed.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    fn free_slot(&self) -> ColorSlot {
        let mut users = [0_usize; ColorSlot::COUNT];
        for e in &self.entries {
            users[e.slot.index()] += 1;
        }
        // Of equal minima, `min_by_key` returns the first.
        let slot = (0..ColorSlot::COUNT).min_by_key(|&i| users[i]);
        ColorSlot(slot.unwrap_or(0))
    }

    /// Displays a signal; nothing changes when it already is.
    pub fn show(&mut self, name: impl Into<String>) {
        let name = name.into();
        if !self.contains(&name) {
            let slot = self.free_slot();
            self.entries.push(Displayed { name, slot });
        }
    }

    /// Displays signals, which take their slots in the given order.
    pub fn show_all<S: Into<String>>(&mut self, names: impl IntoIterator<Item = S>) {
        for name in names {
            self.show(name);
        }
    }

    /// Hides a signal and frees its slot.
    pub fn hide(&mut self, name: &str) {
        if let Some(i) = self.position(name) {
            self.entries.remove(i);
        }
    }

    /// Displays this signal and no other. A signal that was displayed keeps its slot.
    pub fn only(&mut self, name: impl Into<String>) {
        let name = name.into();
        self.entries.retain(|e| e.name.eq_ignore_ascii_case(&name));
        self.show(name);
    }

    /// Hides every signal.
    pub fn clear(&mut self) {
        self.entries.clear();
    }

    /// Keeps the signals whose names satisfy `keep`.
    pub fn retain(&mut self, mut keep: impl FnMut(&str) -> bool) {
        self.entries.retain(|e| keep(&e.name));
    }

    /// Gives a displayed signal another name; it keeps its slot.
    pub fn rename(&mut self, old: &str, new: &str) {
        if let Some(i) = self.position(old) {
            new.clone_into(&mut self.entries[i].name);
        }
    }
}

impl<S: Into<String>> FromIterator<S> for Selection {
    fn from_iter<I: IntoIterator<Item = S>>(names: I) -> Self {
        let mut selection = Self::default();
        selection.show_all(names);
        selection
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn slot(s: &Selection, name: &str) -> usize {
        s.slot(name).expect("displayed").index()
    }

    fn names(s: &Selection) -> Vec<&str> {
        s.names().collect()
    }

    fn numbered(count: usize) -> Selection {
        (0..count).map(|i| format!("v(n{i})")).collect()
    }

    #[test]
    fn signals_take_slots_in_the_order_they_are_shown() {
        let mut s = Selection::default();
        assert!(s.is_empty());
        s.show("v(a)");
        s.show("v(b)");
        s.show("i(v1)");
        assert_eq!(s.len(), 3);
        assert_eq!(names(&s), ["v(a)", "v(b)", "i(v1)"]);
        assert_eq!(
            [slot(&s, "v(a)"), slot(&s, "v(b)"), slot(&s, "i(v1)")],
            [0, 1, 2]
        );
        assert_eq!(s.slot("v(c)"), None);
    }

    #[test]
    fn showing_a_displayed_signal_changes_nothing() {
        let mut s = numbered(2);
        let before = s.clone();
        s.show("v(n0)");
        s.show("V(N1)");
        assert_eq!(s, before);
        assert!(s.contains("V(n0)"));
        assert_eq!(slot(&s, "V(N1)"), 1);
    }

    #[test]
    fn hiding_frees_the_slot_and_the_others_keep_theirs() {
        let mut s = numbered(4);
        s.hide("V(N1)");
        assert_eq!(names(&s), ["v(n0)", "v(n2)", "v(n3)"]);
        assert_eq!(
            [slot(&s, "v(n0)"), slot(&s, "v(n2)"), slot(&s, "v(n3)")],
            [0, 2, 3]
        );
        s.hide("v(absent)");
        s.show("v(new)");
        assert_eq!(slot(&s, "v(new)"), 1);
        s.show("v(next)");
        assert_eq!(slot(&s, "v(next)"), 4);
    }

    #[test]
    fn above_ten_the_least_used_slot_is_taken_lowest_first() {
        let mut s = numbered(12);
        assert_eq!(slot(&s, "v(n9)"), 9);
        assert_eq!(slot(&s, "v(n10)"), 0);
        assert_eq!(slot(&s, "v(n11)"), 1);
        // Slot 4 loses its only user and is then the least used.
        s.hide("v(n4)");
        s.show("v(back)");
        assert_eq!(slot(&s, "v(back)"), 4);
    }

    #[test]
    fn show_all_assigns_in_the_given_order() {
        let mut s = Selection::default();
        s.show("v(c)");
        s.show_all(["v(b)", "V(C)", "v(a)"]);
        assert_eq!(names(&s), ["v(c)", "v(b)", "v(a)"]);
        assert_eq!([slot(&s, "v(b)"), slot(&s, "v(a)")], [1, 2]);
    }

    #[test]
    fn only_keeps_the_color_of_a_displayed_signal() {
        let mut s = numbered(4);
        s.only("V(N2)");
        assert_eq!(names(&s), ["v(n2)"]);
        assert_eq!(slot(&s, "v(n2)"), 2);
        s.only("v(other)");
        assert_eq!(names(&s), ["v(other)"]);
        assert_eq!(slot(&s, "v(other)"), 0);
    }

    #[test]
    fn retain_clear_and_rename_keep_slots() {
        let mut s = numbered(5);
        s.retain(|name| name != "v(n0)" && name != "v(n3)");
        assert_eq!(names(&s), ["v(n1)", "v(n2)", "v(n4)"]);
        assert_eq!(
            [slot(&s, "v(n1)"), slot(&s, "v(n2)"), slot(&s, "v(n4)")],
            [1, 2, 4]
        );
        s.rename("V(N2)", "power");
        assert_eq!(names(&s), ["v(n1)", "power", "v(n4)"]);
        assert_eq!(slot(&s, "power"), 2);
        let before = s.clone();
        s.rename("v(absent)", "x");
        assert_eq!(s, before);
        s.clear();
        assert!(s.is_empty());
    }

    #[test]
    fn up_to_ten_displayed_signals_never_share_a_slot() {
        // SC-006: a fixed pseudo-random sequence (linear congruential, seed 7).
        let mut s = Selection::default();
        let mut state: u64 = 7;
        for _ in 0..500 {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1);
            let name = format!("v(n{})", (state >> 33) % 20);
            if s.contains(&name) {
                s.hide(&name);
            } else if s.len() < ColorSlot::COUNT {
                s.show(&name);
            }
            let mut used: Vec<usize> = s.names().map(|n| slot(&s, n)).collect();
            used.sort_unstable();
            used.dedup();
            assert_eq!(used.len(), s.len(), "{s:?}");
        }
    }

    #[test]
    fn collecting_shows_every_name_once() {
        let s: Selection = ["v(a)", "V(A)", "v(b)"].into_iter().collect();
        assert_eq!(names(&s), ["v(a)", "v(b)"]);
        assert_eq!(slot(&s, "v(b)"), 1);
    }
}
