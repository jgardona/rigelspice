//! Validation of parameter values and designators for the parameter popup (FR-014, FR-015).

use thiserror::Error;

use crate::units::{Value, braces_balanced, parse_spice_number};

use super::{ComponentId, ComponentParams, Designator, Schematic};

/// A problem with one field of the parameter popup.
#[derive(Clone, Debug, PartialEq, Eq, Error)]
pub enum FieldError {
    /// A required value is empty.
    #[error("{key}: a value is required")]
    Required {
        /// Parameter key.
        key: &'static str,
    },
    /// The value is neither a number, a brace expression nor a parameter name.
    #[error("{key}: '{text}' is not a number, a {{expression}} or a parameter name")]
    NotAValue {
        /// Parameter key.
        key: &'static str,
        /// The offending text.
        text: String,
    },
    /// The control source of a current switch is not a voltage source designator.
    #[error("control: '{0}' must be the designator of a voltage source (V…)")]
    BadControl(String),
    /// The designator is malformed.
    #[error("{0}")]
    BadDesignator(String),
    /// Another component already uses the designator.
    #[error("designator '{0}' is already used by another component")]
    DuplicateDesignator(String),
}

impl FieldError {
    /// Returns the key of the field the error refers to (`designator` for designator errors).
    pub fn key(&self) -> &'static str {
        match self {
            FieldError::Required { key } | FieldError::NotAValue { key, .. } => key,
            FieldError::BadControl(_) => "control",
            FieldError::BadDesignator(_) | FieldError::DuplicateDesignator(_) => "designator",
        }
    }
}

/// Returns `true` when `text` is acceptable as an ngspice value: a number with optional suffix, a
/// balanced brace expression, or a bare parameter identifier.
pub fn is_valid_value_text(text: &str) -> bool {
    let text = text.trim();
    if text.is_empty() {
        return false;
    }
    if text.starts_with('{') {
        return text.ends_with('}') && braces_balanced(text);
    }
    if parse_spice_number(text).is_some() {
        // ngspice ignores trailing letters (`1kOhm`), but not punctuation.
        return text
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '+' | '-' | '_'));
    }
    let mut chars = text.chars();
    matches!(chars.next(), Some(c) if c.is_ascii_alphabetic() || c == '_')
        && chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
}

/// Validates every parameter value. Returns one error per invalid field.
pub fn validate_params(params: &ComponentParams) -> Vec<FieldError> {
    let mut errors = Vec::new();
    for (meta, value) in params.meta().iter().zip(params.values()) {
        if meta.key == "control" {
            if value.is_empty() {
                errors.push(FieldError::Required { key: meta.key });
            } else if Designator::new(value.as_str(), 'V').is_err() {
                errors.push(FieldError::BadControl(value.to_string()));
            }
            continue;
        }
        if value.is_empty() {
            if meta.required {
                errors.push(FieldError::Required { key: meta.key });
            }
            continue;
        }
        if !is_valid_value_text(value.as_str()) {
            errors.push(FieldError::NotAValue {
                key: meta.key,
                text: value.to_string(),
            });
        }
    }
    errors
}

/// Validates a designator typed for component `id`: correct prefix and characters, and unique
/// among the other components (ignoring case).
///
/// # Errors
///
/// Returns [`FieldError::BadDesignator`] or [`FieldError::DuplicateDesignator`].
pub fn validate_designator(
    s: &Schematic,
    id: ComponentId,
    prefix: char,
    text: &str,
) -> Result<Designator, FieldError> {
    let designator =
        Designator::new(text, prefix).map_err(|e| FieldError::BadDesignator(e.to_string()))?;
    let taken = s.components.iter().any(|c| {
        c.id != id
            && c.designator
                .as_ref()
                .is_some_and(|d| d.eq_ignore_case(designator.as_str()))
    });
    if taken {
        return Err(FieldError::DuplicateDesignator(designator.to_string()));
    }
    Ok(designator)
}

/// Convenience: validates a single value for `key` with `required`.
pub fn validate_value(key: &'static str, required: bool, value: &Value) -> Option<FieldError> {
    if value.is_empty() {
        return required.then_some(FieldError::Required { key });
    }
    (!is_valid_value_text(value.as_str())).then(|| FieldError::NotAValue {
        key,
        text: value.to_string(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geometry::{GridPoint, Orientation};
    use crate::schematic::ComponentKind;
    use crate::schematic::edit::place_component;

    #[test]
    fn accepted_value_forms() {
        for text in [
            "10k",
            "4.7u",
            "1meg",
            "{rload}",
            "{2*rload}",
            "rload",
            "-1.5e-3",
        ] {
            assert!(is_valid_value_text(text), "{text}");
        }
        for text in ["", "{rload", "1k}x{", "a b", "{a}}"] {
            assert!(!is_valid_value_text(text), "{text}");
        }
    }

    #[test]
    fn required_empty_is_rejected_optional_empty_is_fine() {
        let mut p = ComponentParams::defaults(ComponentKind::Resistor);
        assert!(validate_params(&p).is_empty());
        p.set("r", Value::new(""));
        assert_eq!(validate_params(&p), vec![FieldError::Required { key: "r" }]);
        p.set("r", Value::new("{bad"));
        assert!(matches!(
            validate_params(&p)[0],
            FieldError::NotAValue { key: "r", .. }
        ));
    }

    #[test]
    fn current_switch_requires_a_voltage_source_control() {
        let mut p = ComponentParams::defaults(ComponentKind::CurrentSwitch);
        assert_eq!(
            validate_params(&p),
            vec![FieldError::Required { key: "control" }]
        );
        p.set("control", Value::new("R1"));
        assert!(matches!(validate_params(&p)[0], FieldError::BadControl(_)));
        p.set("control", Value::new("Vsense"));
        assert!(validate_params(&p).is_empty());
    }

    #[test]
    fn designator_rules() {
        let mut s = Schematic::default();
        let r1 = place_component(
            &mut s,
            ComponentKind::Resistor,
            GridPoint::new(0, 0),
            Orientation::default(),
        );
        let r2 = place_component(
            &mut s,
            ComponentKind::Resistor,
            GridPoint::new(5, 0),
            Orientation::default(),
        );
        assert!(validate_designator(&s, r2, 'R', "R7").is_ok());
        // Keeping its own designator is fine.
        assert!(validate_designator(&s, r1, 'R', "R1").is_ok());
        assert_eq!(
            validate_designator(&s, r2, 'R', "r1"),
            Err(FieldError::DuplicateDesignator("r1".into()))
        );
        assert!(matches!(
            validate_designator(&s, r2, 'R', "C3"),
            Err(FieldError::BadDesignator(_))
        ));
    }
}
