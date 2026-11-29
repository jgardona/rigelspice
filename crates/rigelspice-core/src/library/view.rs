//! What a list of library parts shows: its rows, and how a saved part compares with the library
//! (feature 010, data-model.md, "Part status").

use std::collections::BTreeSet;

use super::{LibraryEntry, ModelLibrary};
use crate::schematic::{LibraryPart, PartSymbol};

/// How the part a component keeps compares with the library.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PartStatus {
    /// The library has an equal part.
    Current,
    /// The library has a part of this library and name with other content.
    Differs,
    /// The library has no such library or name.
    Missing,
}

/// One row of the list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Row<'a> {
    /// The header of a library group.
    Group {
        /// Library name.
        name: &'a str,
        /// Whether its parts are shown.
        open: bool,
    },
    /// A part of the group above.
    Part(&'a LibraryEntry),
}

impl ModelLibrary {
    /// How `part` compares with this library.
    pub fn status(&self, part: &LibraryPart) -> PartStatus {
        match self.entry(part.library(), part.name()) {
            Some(entry) if *entry.part == *part => PartStatus::Current,
            Some(_) => PartStatus::Differs,
            None => PartStatus::Missing,
        }
    }

    /// The rows of the parts of `symbol`, grouped by library.
    ///
    /// Without a search text every group with such parts is listed, and those named in `open`
    /// show their parts. With one, parts are filtered by name, ignoring case; only groups with
    /// a match are listed, and they are open.
    pub fn rows(&self, symbol: PartSymbol, search: &str, open: &BTreeSet<String>) -> Vec<Row<'_>> {
        let search = search.trim().to_lowercase();
        let mut rows = Vec::new();
        for group in self.groups() {
            let mut matching = group
                .parts
                .iter()
                .filter(|e| e.part.symbol() == symbol)
                .filter(|e| search.is_empty() || e.part.name().to_lowercase().contains(&search))
                .peekable();
            if matching.peek().is_none() {
                continue;
            }
            let shown = !search.is_empty() || open.contains(&group.name);
            rows.push(Row::Group {
                name: &group.name,
                open: shown,
            });
            if shown {
                rows.extend(matching.map(Row::Part));
            }
        }
        rows
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::schematic::{PartFields, PartForm};

    fn group(library: &str, parts: &[(&str, &str)]) -> String {
        let parts: Vec<String> = parts
            .iter()
            .map(|(name, symbol)| {
                format!(
                    r#"{{"name":"{name}","symbol":"{symbol}","form":"device",
                        "model":"{library}_{name}","nodes":["a","k"],"instance":"",
                        "description":[],"definition":[".model {library}_{name} D"]}}"#
                )
            })
            .collect();
        format!(
            r#"{{"library":"{library}","source":"s","parts":[{}]}}"#,
            parts.join(",")
        )
    }

    fn library() -> ModelLibrary {
        let a = group(
            "A",
            &[("1N4148", "diode"), ("BAT", "schottky"), ("S2", "diode")],
        );
        let b = group("B", &[("bat54", "schottky")]);
        let c = group("C", &[("1n4007", "diode")]);
        ModelLibrary::from_texts([a.as_str(), b.as_str(), c.as_str()]).unwrap()
    }

    fn shown(library: &ModelLibrary, search: &str, open: &[&str]) -> Vec<String> {
        let open = open.iter().map(|s| (*s).to_owned()).collect();
        library
            .rows(PartSymbol::Diode, search, &open)
            .into_iter()
            .map(|row| match row {
                Row::Group { name, open } => format!("{name}{}", if open { "-" } else { "+" }),
                Row::Part(e) => e.part.name().to_owned(),
            })
            .collect()
    }

    #[test]
    fn groups_hold_only_parts_of_the_symbol() {
        let library = library();
        assert_eq!(shown(&library, "", &[]), ["A+", "C+"]);
        assert_eq!(shown(&library, "", &["A"]), ["A-", "1N4148", "S2", "C+"]);
        assert_eq!(shown(&library, "", &["B", "C"]), ["A+", "C-", "1n4007"]);
    }

    #[test]
    fn a_search_ignores_case_and_opens_matching_groups() {
        let library = library();
        assert_eq!(
            shown(&library, " 1n4 ", &[]),
            ["A-", "1N4148", "C-", "1n4007"]
        );
        assert_eq!(shown(&library, "s2", &["C"]), ["A-", "S2"]);
        assert_eq!(shown(&library, "nothing", &["A"]), Vec::<String>::new());
    }

    #[test]
    fn a_saved_part_is_compared_with_the_library() {
        let library = library();
        let part = library.entry("A", "S2").unwrap().part.clone();
        assert_eq!(library.status(&part), PartStatus::Current);
        let other = |library_name: &str, name: &str, definition: &str| {
            LibraryPart::new(PartFields {
                library: library_name.to_owned(),
                name: name.to_owned(),
                symbol: PartSymbol::Diode,
                form: PartForm::Device,
                model: "A_S2".to_owned(),
                nodes: vec!["a".to_owned(), "k".to_owned()],
                instance: String::new(),
                definition: vec![definition.to_owned()],
            })
            .unwrap()
        };
        let changed = other("A", "S2", ".model A_S2 D(is=1)");
        assert_eq!(library.status(&changed), PartStatus::Differs);
        for missing in [
            other("A", "S3", ".model A_S2 D"),
            other("Z", "S2", ".model A_S2 D"),
        ] {
            assert_eq!(library.status(&missing), PartStatus::Missing);
        }
    }
}
