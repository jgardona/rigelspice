//! The names under which the library parts of a drawing appear in its netlist (feature 010,
//! research R10).

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use crate::schematic::{Component, ComponentId, LibraryPart, Schematic};

use super::elements::part_element_name;
use super::names::DefinedNames;

/// A library definition of a netlist, under the name it has there.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PartSection {
    /// The part.
    pub part: Arc<LibraryPart>,
    /// The definition name in this netlist: the part's own, or one with a suffix.
    pub name: String,
    /// The definition lines under that name.
    pub lines: Vec<String>,
}

/// How the element line of a component refers to its part.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PartUse {
    /// The definition name in this netlist.
    pub definition: String,
    /// The name of the element.
    pub element: String,
}

/// `base`, or `base` with the first suffix `_2`, `_3`, … that is not in `taken`; the result is
/// added to `taken`. Names are compared ignoring case.
pub(super) fn free_name(base: &str, taken: &mut HashSet<String>) -> String {
    let mut name = base.to_owned();
    let mut suffix = 1u32;
    while !taken.insert(name.to_ascii_lowercase()) {
        suffix += 1;
        name = format!("{base}_{suffix}");
    }
    name
}

/// The sections of the parts that `components` use, in the order of their names, and how each
/// component refers to its part. `components` are in netlist order, which decides which of two
/// parts of one name keeps it.
///
/// A part keeps its name unless a text block defines it, a component uses it as an external
/// model, or another part of the drawing has it.
pub(crate) fn assign(
    s: &Schematic,
    components: &[&Component],
    defined: &DefinedNames,
) -> (Vec<PartSection>, HashMap<ComponentId, PartUse>) {
    let mut taken: HashSet<String> = defined
        .models
        .iter()
        .chain(&defined.subcircuits)
        .cloned()
        .collect();
    taken.extend(
        s.components
            .iter()
            .filter_map(|c| c.params.external_model())
            .map(|n| n.as_str().to_ascii_lowercase()),
    );
    let mut elements: HashSet<String> = s
        .components
        .iter()
        .filter_map(|c| c.designator.as_ref())
        .map(|d| d.as_str().to_ascii_lowercase())
        .chain(s.sense_names().map(str::to_ascii_lowercase))
        .collect();

    let mut sections: Vec<PartSection> = Vec::new();
    let mut uses = HashMap::new();
    for c in components {
        let (Some(designator), Some(part)) = (&c.designator, c.params.library_part()) else {
            continue;
        };
        let definition = match sections.iter().find(|section| section.part == *part) {
            Some(section) => section.name.clone(),
            None => {
                let name = free_name(part.model().as_str(), &mut taken);
                sections.push(PartSection {
                    part: Arc::clone(part),
                    lines: part.definition_as(&name),
                    name: name.clone(),
                });
                name
            }
        };
        let base = part_element_name(designator.as_str(), part);
        // The component's own designator is its element name already.
        let element = if base.eq_ignore_ascii_case(designator.as_str()) {
            base
        } else {
            free_name(&base, &mut elements)
        };
        uses.insert(
            c.id,
            PartUse {
                definition,
                element,
            },
        );
    }
    sections.sort_by_key(|section| section.name.to_ascii_lowercase());
    (sections, uses)
}
