//! The port list of an XSPICE device, such as `v,vd,[d,d]` (research R7, from the XSPICE generic
//! device of Qucs-S, `spicecomponents/xspicegeneric.cpp`).

use thiserror::Error;

/// The port types of XSPICE code models.
const TYPES: [&str; 9] = ["v", "i", "g", "h", "d", "vd", "id", "gd", "hd"];
/// The most terminals a typed port list may give.
const MAX_TERMINALS: usize = 64;

/// Why a port list is not usable.
#[derive(Clone, Debug, PartialEq, Eq, Error)]
pub enum PortListError {
    /// No port is named.
    #[error("name at least one port")]
    Empty,
    /// A word is not a port type.
    #[error("'{0}' is not a port type (v, i, g, h, d, vd, id, gd, hd)")]
    UnknownType(String),
    /// Brackets do not pair up.
    #[error("brackets must pair up and may not be nested")]
    Brackets,
    /// There are too many terminals.
    #[error("at most {MAX_TERMINALS} terminals are possible")]
    TooMany,
}

/// One port.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Port {
    /// The port type.
    pub kind: &'static str,
    /// Whether an array opens before this port.
    pub opens: bool,
    /// Whether an array closes after this port.
    pub closes: bool,
}

impl Port {
    /// Whether the port has a positive and a negative terminal.
    pub fn differential(&self) -> bool {
        self.kind.len() == 2
    }
}

/// A parsed port list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PortList {
    text: String,
    ports: Vec<Port>,
}

impl PortList {
    /// Parses a comma separated list of port types, with `[` `]` around array ports.
    ///
    /// # Errors
    ///
    /// Returns [`PortListError`].
    pub fn parse(text: &str) -> Result<Self, PortListError> {
        let mut ports = Vec::new();
        let mut open = false;
        for item in text.split(',') {
            let mut item = item.trim();
            let opens = item.starts_with('[');
            if opens {
                item = item[1..].trim_start();
            }
            let closes = item.ends_with(']');
            if closes {
                item = item[..item.len() - 1].trim_end();
            }
            if (opens && open) || (closes && !(open || opens)) {
                return Err(PortListError::Brackets);
            }
            open = (open || opens) && !closes;
            if item.is_empty() {
                return Err(PortListError::Empty);
            }
            if item.contains(['[', ']']) {
                return Err(PortListError::Brackets);
            }
            let kind = TYPES
                .iter()
                .find(|t| t.eq_ignore_ascii_case(item))
                .ok_or_else(|| PortListError::UnknownType(item.to_owned()))?;
            ports.push(Port {
                kind,
                opens,
                closes,
            });
        }
        if open {
            return Err(PortListError::Brackets);
        }
        let list = Self {
            text: text.trim().to_owned(),
            ports,
        };
        if list.terminal_names().len() > MAX_TERMINALS {
            return Err(PortListError::TooMany);
        }
        Ok(list)
    }

    /// The list as typed.
    pub fn text(&self) -> &str {
        &self.text
    }

    /// The names of the terminals, in netlist order.
    pub fn terminal_names(&self) -> Vec<String> {
        let mut names = Vec::new();
        for (k, port) in self.ports.iter().enumerate() {
            if port.differential() {
                names.push(format!("{}{k}+", port.kind));
                names.push(format!("{}{k}-", port.kind));
            } else {
                names.push(format!("{}{k}", port.kind));
            }
        }
        names
    }

    /// The port part of the element line, for the nodes of the terminals in order.
    pub fn element_ports(&self, nodes: &[String]) -> String {
        let mut nodes = nodes.iter();
        let mut next = || nodes.next().map_or("0", String::as_str);
        let mut out = Vec::new();
        for port in &self.ports {
            let mut text = if port.differential() {
                let (p, n) = (next(), next());
                format!("%{}({p} {n})", port.kind)
            } else {
                format!("%{}({})", port.kind, next())
            };
            if port.opens {
                text.insert(0, '[');
            }
            if port.closes {
                text.push(']');
            }
            out.push(text);
        }
        out.join(" ")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ports_give_terminals_and_the_element_text() {
        let list = PortList::parse("v, vd, [d, d]").unwrap();
        assert_eq!(list.terminal_names(), ["v0", "vd1+", "vd1-", "d2", "d3"]);
        let nodes: Vec<String> = ["a", "b", "c", "d", "e"].map(String::from).into();
        assert_eq!(list.element_ports(&nodes), "%v(a) %vd(b c) [%d(d) %d(e)]");
    }

    #[test]
    fn bad_lists_are_refused() {
        for text in ["", "x", "[v", "v]", "[[v]]", "v,,v"] {
            assert!(PortList::parse(text).is_err(), "{text}");
        }
    }
}
