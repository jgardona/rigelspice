//! The library data and its format (feature 010, contracts/library-data.md).

use std::sync::Arc;

use serde::Deserialize;
use thiserror::Error;

use crate::schematic::{LibraryPart, PartError, PartFields, PartForm, PartSymbol};

/// Why library data cannot be used.
#[derive(Clone, Debug, PartialEq, Eq, Error)]
pub enum LibraryError {
    /// The text is not the library format.
    #[error("library data cannot be read: {0}")]
    Format(String),
    /// A symbol or form has an unknown name.
    #[error("{library}, part '{name}': unknown {what} '{value}'")]
    Unknown {
        /// Library name.
        library: String,
        /// Part name.
        name: String,
        /// `symbol` or `form`.
        what: &'static str,
        /// The text found.
        value: String,
    },
    /// A part breaks a rule of parts.
    #[error("{library}, part '{name}': {error}")]
    Part {
        /// Library name.
        library: String,
        /// Part name.
        name: String,
        /// The broken rule.
        error: PartError,
    },
    /// Two parts of a library have one name.
    #[error("{library}: two parts are named '{name}'")]
    DuplicatePart {
        /// Library name.
        library: String,
        /// The repeated name.
        name: String,
    },
    /// Two texts describe one library.
    #[error("library '{0}' is given twice")]
    DuplicateLibrary(String),
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PartData {
    name: String,
    symbol: String,
    form: String,
    model: String,
    nodes: Vec<String>,
    instance: String,
    description: Vec<String>,
    #[serde(default)]
    correction: Option<String>,
    definition: Vec<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct GroupData {
    library: String,
    source: String,
    parts: Vec<PartData>,
}

/// One part of the library.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LibraryEntry {
    /// What a component that uses the part keeps.
    pub part: Arc<LibraryPart>,
    /// Description lines.
    pub description: Vec<String>,
    /// Which values were corrected, and the source of the right ones.
    pub correction: Option<String>,
}

/// The parts of one Qucs-S library.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LibraryGroup {
    /// Library name, for example `Z-Diodes`.
    pub name: String,
    /// The Qucs-S file the parts come from.
    pub source: String,
    /// The parts, in the order of the source file.
    pub parts: Vec<LibraryEntry>,
}

impl LibraryGroup {
    fn read(text: &str) -> Result<Self, LibraryError> {
        let data: GroupData =
            serde_json::from_str(text).map_err(|e| LibraryError::Format(e.to_string()))?;
        let library = data.library;
        let mut names = std::collections::HashSet::new();
        let mut parts = Vec::with_capacity(data.parts.len());
        for p in data.parts {
            let name = p.name;
            if !names.insert(name.clone()) {
                return Err(LibraryError::DuplicatePart { library, name });
            }
            let unknown = |what, value: &str| LibraryError::Unknown {
                library: library.clone(),
                name: name.clone(),
                what,
                value: value.to_owned(),
            };
            let symbol =
                PartSymbol::parse(&p.symbol).ok_or_else(|| unknown("symbol", &p.symbol))?;
            let form = PartForm::parse(&p.form).ok_or_else(|| unknown("form", &p.form))?;
            let part = LibraryPart::new(PartFields {
                library: library.clone(),
                name: name.clone(),
                symbol,
                form,
                model: p.model,
                nodes: p.nodes,
                instance: p.instance,
                definition: p.definition,
            })
            .map_err(|error| LibraryError::Part {
                library: library.clone(),
                name: name.clone(),
                error,
            })?;
            parts.push(LibraryEntry {
                part: Arc::new(part),
                description: p.description,
                correction: p.correction,
            });
        }
        Ok(Self {
            name: library,
            source: data.source,
            parts,
        })
    }
}

/// The component model library: its groups, sorted by name.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ModelLibrary {
    groups: Vec<LibraryGroup>,
}

impl ModelLibrary {
    /// Reads one text per Qucs-S library.
    ///
    /// # Errors
    ///
    /// Returns the first [`LibraryError`] of the texts.
    pub fn from_texts<'a>(texts: impl IntoIterator<Item = &'a str>) -> Result<Self, LibraryError> {
        let mut groups = texts
            .into_iter()
            .map(LibraryGroup::read)
            .collect::<Result<Vec<_>, _>>()?;
        groups.sort_by_key(|g| (g.name.to_ascii_lowercase(), g.name.clone()));
        if let Some(pair) = groups.windows(2).find(|w| w[0].name == w[1].name) {
            return Err(LibraryError::DuplicateLibrary(pair[0].name.clone()));
        }
        Ok(Self { groups })
    }

    /// The groups, sorted by name.
    pub fn groups(&self) -> &[LibraryGroup] {
        &self.groups
    }

    /// The group of this name.
    pub fn group(&self, name: &str) -> Option<&LibraryGroup> {
        self.groups.iter().find(|g| g.name == name)
    }

    /// The part `name` of `library`.
    pub fn entry(&self, library: &str, name: &str) -> Option<&LibraryEntry> {
        self.group(library)?
            .parts
            .iter()
            .find(|e| e.part.name() == name)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn group(library: &str, parts: &str) -> String {
        format!(r#"{{"library":"{library}","source":"library/{library}.lib","parts":[{parts}]}}"#)
    }

    fn part(name: &str, extra: &str) -> String {
        format!(
            r#"{{"name":"{name}","symbol":"diode","form":"device","model":"m_{name}",
                "nodes":["a","k"],"instance":"","description":["d"],{extra}
                "definition":[".model m_{name} D"]}}"#
        )
    }

    #[test]
    fn groups_are_sorted_and_parts_keep_their_order() {
        let b = group("b", &format!("{},{}", part("z", ""), part("a", "")));
        let a = group("A", &part("c", r#""correction":"note","#));
        let library = ModelLibrary::from_texts([b.as_str(), a.as_str()]).unwrap();
        let names: Vec<&str> = library.groups().iter().map(|g| g.name.as_str()).collect();
        assert_eq!(names, ["A", "b"]);
        let order: Vec<&str> = library
            .group("b")
            .unwrap()
            .parts
            .iter()
            .map(|e| e.part.name())
            .collect();
        assert_eq!(order, ["z", "a"]);
        let entry = library.entry("A", "c").unwrap();
        assert_eq!(entry.correction.as_deref(), Some("note"));
        assert_eq!(entry.part.library(), "A");
        assert_eq!(library.entry("b", "a").unwrap().correction, None);
        assert_eq!(library.entry("b", "c"), None);
        assert_eq!(library.entry("c", "a"), None);
    }

    #[test]
    fn bad_data_is_rejected() {
        let read = |text: &str| ModelLibrary::from_texts([text]).unwrap_err();
        assert!(matches!(read("{}"), LibraryError::Format(_)));
        let unknown_key = group("l", &part("p", r#""colour":"red","#));
        assert!(matches!(read(&unknown_key), LibraryError::Format(_)));
        let symbol = group("l", &part("p", "").replace("\"diode\"", "\"triac\""));
        assert!(matches!(
            read(&symbol),
            LibraryError::Unknown { what: "symbol", .. }
        ));
        let form = group("l", &part("p", "").replace("\"device\"", "\"chip\""));
        assert!(matches!(
            read(&form),
            LibraryError::Unknown { what: "form", .. }
        ));
        let invalid = group(
            "l",
            &part("p", "").replace(".model m_p D", ".model other D"),
        );
        assert!(matches!(read(&invalid), LibraryError::Part { .. }));
        let twice = group("l", &format!("{},{}", part("p", ""), part("p", "")));
        assert!(matches!(read(&twice), LibraryError::DuplicatePart { .. }));
        let one = group("l", &part("p", ""));
        assert_eq!(
            ModelLibrary::from_texts([one.as_str(), one.as_str()]),
            Err(LibraryError::DuplicateLibrary("l".to_owned()))
        );
    }
}
