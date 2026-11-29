//! Element lines of components that use a library part (feature 010,
//! contracts/circuit-file.md, "Netlist").

use crate::schematic::{LibraryPart, PartForm, PartNode};

/// The element name that the component `designator` gets for `part`, before it is made unique:
/// the designator itself for a device, and for a sub-circuit a name starting with `X`.
pub fn part_element_name(designator: &str, part: &LibraryPart) -> String {
    match part.form() {
        PartForm::Device => designator.to_owned(),
        PartForm::Subcircuit if designator.starts_with(['x', 'X']) => designator.to_owned(),
        PartForm::Subcircuit => format!("X{designator}"),
    }
}

/// The element line of `part`: the element name, the nodes in the order the part needs, the
/// definition name used in this netlist and the instance text. `node` gives the node connected
/// to a terminal of the component.
pub fn part_element_line(
    element: &str,
    node: impl Fn(&str) -> String,
    part: &LibraryPart,
    definition: &str,
) -> String {
    let mut line = element.to_owned();
    for n in part.nodes() {
        line.push(' ');
        match n {
            PartNode::Ground => line.push_str(n.as_str()),
            PartNode::Terminal(name) => line.push_str(&node(name)),
        }
    }
    line.push(' ');
    line.push_str(definition);
    if !part.instance().is_empty() {
        line.push(' ');
        line.push_str(part.instance());
    }
    line
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::schematic::{PartFields, PartSymbol};

    fn part(symbol: PartSymbol, form: PartForm, nodes: &[&str], instance: &str) -> LibraryPart {
        let definition = match form {
            PartForm::Device => vec![".model m D".to_owned()],
            PartForm::Subcircuit => vec![".subckt m a b".to_owned(), ".ends".to_owned()],
        };
        LibraryPart::new(PartFields {
            library: "L".into(),
            name: "P".into(),
            symbol,
            form,
            model: "m".into(),
            nodes: nodes.iter().map(|n| (*n).to_owned()).collect(),
            instance: instance.into(),
            definition,
        })
        .unwrap()
    }

    fn line(designator: &str, p: &LibraryPart) -> String {
        let element = part_element_name(designator, p);
        part_element_line(&element, |t| format!("n_{t}"), p, "m_2")
    }

    #[test]
    fn a_device_keeps_the_designator() {
        let p = part(PartSymbol::Diode, PartForm::Device, &["a", "k"], "");
        assert_eq!(line("D1", &p), "D1 n_a n_k m_2");
    }

    #[test]
    fn a_mos_device_repeats_the_source_and_keeps_its_geometry() {
        let nodes = ["d", "g", "s", "s"];
        let p = part(PartSymbol::Nmos, PartForm::Device, &nodes, "L=1u W=2u");
        assert_eq!(line("M1", &p), "M1 n_d n_g n_s n_s m_2 L=1u W=2u");
    }

    #[test]
    fn a_subcircuit_is_called_by_an_x_element() {
        let nodes = ["0", "k", "a"];
        let p = part(PartSymbol::Zener, PartForm::Subcircuit, &nodes, "");
        assert_eq!(line("D2", &p), "XD2 0 n_k n_a m_2");
    }

    #[test]
    fn an_op_amp_keeps_its_x_designator() {
        let nodes = ["0", "inp", "inn", "vp", "vn", "out"];
        let p = part(PartSymbol::OpAmp, PartForm::Subcircuit, &nodes, "");
        assert_eq!(line("X1", &p), "X1 0 n_inp n_inn n_vp n_vn n_out m_2");
        assert_eq!(part_element_name("x7", &p), "x7");
    }
}
