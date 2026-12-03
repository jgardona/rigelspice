//! Component designators (R1, C2, …) and node names.

use std::fmt;

use thiserror::Error;

/// Errors raised when validating designators and node names.
#[derive(Clone, Debug, PartialEq, Eq, Error)]
pub enum NameError {
    /// The designator does not start with the expected element letter.
    #[error("designator '{text}' must start with '{expected}'")]
    WrongPrefix {
        /// Text that was given.
        text: String,
        /// Expected element letter.
        expected: char,
    },
    /// The designator has no characters after its prefix, or contains invalid characters.
    #[error("designator '{0}' must be the element letter followed by letters, digits or '_'")]
    InvalidDesignator(String),
    /// The label of a meter is not a name that its signal can carry.
    #[error("label '{0}' must be a letter followed by letters, digits or '_', and not 'gnd'")]
    InvalidLabel(String),
    /// The node name is empty.
    #[error("node name is empty")]
    EmptyNodeName,
    /// The node name contains a character ngspice does not accept in node names.
    #[error("node name '{0}' contains whitespace or one of ( ) = ,")]
    InvalidNodeName(String),
    /// A device model name is empty or contains a character that ends a name.
    #[error("model name '{0}' must not be empty or contain spaces or any of ( ) = , {{ }} ;")]
    InvalidModelName(String),
    /// The node name is reserved for ground.
    #[error("'{0}' is reserved for ground; use a ground symbol instead")]
    ReservedNodeName(String),
}

/// A component designator such as `R1` or `Vin`.
///
/// A meter's designator is its label, which may be any name ([`Designator::meter`]).
///
/// Invariant for the other kinds: the first character is the element letter of the component kind (`R`, `C`, `L`,
/// `V`, `S` or `W`, matched case-insensitively) and the rest is one or more of
/// `[A-Za-z0-9_]`.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Designator(String);

impl Designator {
    /// Validates `text` as a designator for an element whose letter is `prefix`.
    ///
    /// # Errors
    ///
    /// Returns [`NameError::WrongPrefix`] or [`NameError::InvalidDesignator`].
    pub fn new(text: &str, prefix: char) -> Result<Self, NameError> {
        let text = text.trim();
        let mut chars = text.chars();
        match chars.next() {
            Some(first) if first.eq_ignore_ascii_case(&prefix) => {}
            _ => {
                return Err(NameError::WrongPrefix {
                    text: text.to_owned(),
                    expected: prefix.to_ascii_uppercase(),
                });
            }
        }
        let rest = chars.as_str();
        if rest.is_empty() || !rest.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
            return Err(NameError::InvalidDesignator(text.to_owned()));
        }
        Ok(Self(text.to_owned()))
    }

    /// Validates `text` as the label of a voltmeter or an ammeter: a letter, followed by
    /// letters, digits or `_`. The name `gnd` is that of ground.
    ///
    /// # Errors
    ///
    /// Returns [`NameError::InvalidLabel`].
    pub fn meter(text: &str) -> Result<Self, NameError> {
        let text = text.trim();
        let valid = text.starts_with(|c: char| c.is_ascii_alphabetic())
            && text.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
            && !text.eq_ignore_ascii_case("gnd");
        if valid {
            Ok(Self(text.to_owned()))
        } else {
            Err(NameError::InvalidLabel(text.to_owned()))
        }
    }

    /// Returns the designator text.
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Returns the element letter, upper case.
    pub fn prefix(&self) -> char {
        self.0
            .chars()
            .next()
            .map_or('?', |c| c.to_ascii_uppercase())
    }

    /// Returns the number after the prefix when the rest is purely numeric (`R12` → 12).
    pub fn number(&self) -> Option<u32> {
        self.0.get(1..).and_then(|rest| rest.parse().ok())
    }

    /// Compares two designators ignoring ASCII case, as ngspice does.
    pub fn eq_ignore_case(&self, other: &str) -> bool {
        self.0.eq_ignore_ascii_case(other)
    }

    /// Returns the lowest-numbered designator `<prefix><n>` (n ≥ 1) not present in `existing`.
    pub fn next_free<'a>(prefix: &str, existing: impl IntoIterator<Item = &'a str>) -> Self {
        let taken: std::collections::HashSet<String> = existing
            .into_iter()
            .map(|s| s.to_ascii_uppercase())
            .collect();
        let prefix = prefix.to_ascii_uppercase();
        let mut n: u32 = 1;
        loop {
            let candidate = format!("{prefix}{n}");
            if !taken.contains(&candidate) {
                return Self(candidate);
            }
            n += 1;
        }
    }
}

impl fmt::Display for Designator {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// A user-visible node name given by a node label.
///
/// Invariant: non-empty, no whitespace and none of `(`, `)`, `=`, `,`; not `0` or `gnd`
/// (case-insensitive), which are reserved for ground.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct NodeName(String);

impl NodeName {
    /// Validates a node name.
    ///
    /// # Errors
    ///
    /// Returns [`NameError::EmptyNodeName`], [`NameError::InvalidNodeName`] or
    /// [`NameError::ReservedNodeName`].
    pub fn new(text: &str) -> Result<Self, NameError> {
        let text = text.trim();
        if text.is_empty() {
            return Err(NameError::EmptyNodeName);
        }
        if text
            .chars()
            .any(|c| c.is_whitespace() || matches!(c, '(' | ')' | '=' | ','))
        {
            return Err(NameError::InvalidNodeName(text.to_owned()));
        }
        if is_ground_name(text) {
            return Err(NameError::ReservedNodeName(text.to_owned()));
        }
        Ok(Self(text.to_owned()))
    }

    /// Returns the name.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for NodeName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// Returns `true` for node names that mean ground in ngspice (`0` and `gnd`, any case).
pub fn is_ground_name(text: &str) -> bool {
    text == "0" || text.eq_ignore_ascii_case("gnd")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn designator_validation() {
        assert!(Designator::new("R1", 'R').is_ok());
        assert!(Designator::new("rload", 'R').is_ok());
        assert!(Designator::new("V_in2", 'V').is_ok());
        assert!(matches!(
            Designator::new("C1", 'R'),
            Err(NameError::WrongPrefix { expected: 'R', .. })
        ));
        assert!(matches!(
            Designator::new("R", 'R'),
            Err(NameError::InvalidDesignator(_))
        ));
        assert!(matches!(
            Designator::new("R1.2", 'R'),
            Err(NameError::InvalidDesignator(_))
        ));
    }

    #[test]
    fn designator_parts() {
        let d = Designator::new("r12", 'R').unwrap();
        assert_eq!(d.prefix(), 'R');
        assert_eq!(d.number(), Some(12));
        assert!(d.eq_ignore_case("R12"));
        assert_eq!(Designator::new("Rload", 'R').unwrap().number(), None);
    }

    #[test]
    fn meter_prefixes_count_apart_from_their_letter() {
        let next = |prefix, taken: &[&str]| {
            Designator::next_free(prefix, taken.iter().copied()).to_string()
        };
        assert_eq!(next("VM", &["V1", "vm1"]), "VM2");
        assert_eq!(next("AM", &[]), "AM1");
        assert_eq!(next("V", &["VM1"]), "V1");
    }

    #[test]
    fn next_free_fills_gaps() {
        assert_eq!(Designator::next_free("R", []).as_str(), "R1");
        assert_eq!(
            Designator::next_free("R", ["R1", "R2", "R4"]).as_str(),
            "R3"
        );
        assert_eq!(Designator::next_free("c", ["c1"]).as_str(), "C2");
    }

    #[test]
    fn node_name_validation() {
        assert!(NodeName::new("out").is_ok());
        assert!(NodeName::new("n_1").is_ok());
        assert_eq!(NodeName::new(" "), Err(NameError::EmptyNodeName));
        assert!(matches!(
            NodeName::new("a b"),
            Err(NameError::InvalidNodeName(_))
        ));
        assert!(matches!(
            NodeName::new("v(out)"),
            Err(NameError::InvalidNodeName(_))
        ));
        assert!(matches!(
            NodeName::new("GND"),
            Err(NameError::ReservedNodeName(_))
        ));
        assert!(matches!(
            NodeName::new("0"),
            Err(NameError::ReservedNodeName(_))
        ));
    }
}
