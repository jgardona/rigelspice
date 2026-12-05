//! The netlist of the file components (feature 023, contracts/circuit-file.md and research R2,
//! R7): each distinct definition and parameter set becomes a wrapper sub-circuit, which keeps
//! the names inside a model file local to it.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use crate::external::ExternalDefinition;
use crate::schematic::{Component, ComponentId, ComponentParams};

use super::parts::free_name;

/// A wrapper sub-circuit of a netlist.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExternalSection {
    /// The wrapper's name.
    pub name: String,
    /// The copied definition.
    pub definition: Arc<ExternalDefinition>,
    /// The parameters given to the part.
    pub params: Vec<(String, String)>,
}

impl ExternalSection {
    /// The lines of the wrapper.
    pub fn lines(&self) -> Vec<String> {
        let pins: Vec<String> = (1..=self.definition.pins().len())
            .map(|n| format!("rsx_p{n}"))
            .collect();
        let pins = pins.join(" ");
        let mut call = format!("X0 {pins} {}", self.definition.part());
        for (name, value) in &self.params {
            call.push_str(&format!(" {name}={value}"));
        }
        let mut lines = vec![format!(".subckt {} {pins}", self.name), call];
        lines.extend(self.definition.lines().iter().cloned());
        lines.push(format!(".ends {}", self.name));
        lines
    }
}

/// The wrappers that `components` need, in the order of first use, and the wrapper of each
/// component. `taken` holds the lower-case names that a wrapper must avoid.
pub(super) fn assign(
    components: &[&Component],
    taken: &mut HashSet<String>,
) -> (Vec<ExternalSection>, HashMap<ComponentId, String>) {
    let mut sections: Vec<ExternalSection> = Vec::new();
    let mut uses = HashMap::new();
    for c in components {
        let Some(definition) = c.params.external_definition() else {
            continue;
        };
        let params = match &c.params {
            ComponentParams::SpiceLibrary(d) => d.params(),
            _ => &[],
        };
        let known = sections
            .iter()
            .find(|s| s.definition.same_content(definition) && s.params == params);
        let name = match known {
            Some(section) => section.name.clone(),
            None => {
                let part: String = definition
                    .part()
                    .chars()
                    .map(|ch| if ch.is_ascii_alphanumeric() { ch } else { '_' })
                    .collect();
                let name = free_name(&format!("rsx_{part}"), taken);
                sections.push(ExternalSection {
                    name: name.clone(),
                    definition: Arc::clone(definition),
                    params: params.to_vec(),
                });
                name
            }
        };
        uses.insert(c.id, name);
    }
    (sections, uses)
}

/// The element line of a file component, or `None` for another component and for one without a
/// definition. `nodes` are the nodes of its terminals in order.
pub(super) fn element_line(
    params: &ComponentParams,
    designator: &str,
    nodes: &[String],
    wrapper: Option<&str>,
) -> Option<String> {
    match params {
        ComponentParams::SpiceLibrary(_) | ComponentParams::SpiceNetlist(_) => {
            Some(format!("{designator} {} {}", nodes.join(" "), wrapper?))
        }
        ComponentParams::SpiceGeneric(d) => {
            let mut line = format!("{}{designator} {}", d.letter(), nodes.join(" "));
            for text in [d.model(), d.params()] {
                if !text.is_empty() {
                    line.push(' ');
                    line.push_str(text);
                }
            }
            Some(line)
        }
        ComponentParams::XspiceGeneric(d) => Some(format!(
            "{designator} {} {}",
            d.ports().element_ports(nodes),
            d.model()
        )),
        _ => None,
    }
}
