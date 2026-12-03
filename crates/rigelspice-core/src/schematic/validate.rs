//! Validation of parameter values and designators for the parameter popup (FR-014, FR-015).

use crate::schematic::ComponentKind;
use thiserror::Error;

use crate::units::{Value, braces_balanced, parse_spice_number};

use super::{ComponentId, ComponentParams, Designator, FieldKind, ModelName, PwlPoint, Schematic};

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
    /// The name of an external device model is empty or malformed.
    #[error("{0}")]
    BadModelName(String),
    /// An external model is asked for, but neither a library part nor a name is given.
    #[error("choose a part from the list or type a model name")]
    NoModelChosen,
    /// A behavioral expression cannot be written to a netlist line.
    #[error("expr: {0}")]
    BadExpression(String),
    /// The points of a piecewise-linear source do not describe a waveform.
    #[error("points: {0}")]
    BadWaveform(String),
    /// A pulse time is empty although a later one is set.
    #[error("{key}: set this value or clear the later pulse times")]
    PulseGap {
        /// Parameter key of the empty field.
        key: &'static str,
    },
    /// An AC phase is given without an AC magnitude.
    #[error("ac_phase: set the AC magnitude too, or clear the phase")]
    PhaseWithoutMagnitude,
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
            FieldError::Required { key }
            | FieldError::NotAValue { key, .. }
            | FieldError::PulseGap { key } => key,
            FieldError::BadWaveform(_) => "points",
            FieldError::BadExpression(_) => "expr",
            FieldError::PhaseWithoutMagnitude => "ac_phase",
            FieldError::BadControl(_) => "control",
            FieldError::BadModelName(_) | FieldError::NoModelChosen => "model",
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
        if meta.field == FieldKind::ControlSource {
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
        if meta.field == FieldKind::Expression {
            errors.extend(expression_error(value.as_str()).map(FieldError::BadExpression));
            continue;
        }
        if !is_valid_value_text(value.as_str()) {
            errors.push(FieldError::NotAValue {
                key: meta.key,
                text: value.to_string(),
            });
        }
    }
    errors.extend(pulse_gap(params));
    let empty = |key| params.get(key).is_some_and(Value::is_empty);
    if empty("ac_mag") && params.get("ac_phase").is_some_and(|v| !v.is_empty()) {
        errors.push(FieldError::PhaseWithoutMagnitude);
    }
    if let Some(points) = params.points() {
        errors.extend(waveform_error(points).map(FieldError::BadWaveform));
    }
    errors
}

/// What keeps `text` from being used as a behavioral expression, if anything. ngspice judges
/// the expression itself; these are the forms that would silently change or break the netlist
/// line.
pub fn expression_error(text: &str) -> Option<String> {
    let text = text.trim();
    if text.is_empty() {
        return Some("a value is required".to_owned());
    }
    if text.contains(['\n', '\r']) {
        return Some("the expression must be one line".to_owned());
    }
    if text.contains(';') {
        return Some("';' starts a comment in ngspice".to_owned());
    }
    if text.split_whitespace().any(|word| word == "$") {
        return Some("a lone '$' starts a comment in ngspice".to_owned());
    }
    let mut open = Vec::new();
    for c in text.chars() {
        match c {
            '(' => open.push(')'),
            '{' => open.push('}'),
            ')' | '}' if open.pop() != Some(c) => {
                return Some(format!("unmatched '{c}'"));
            }
            _ => {}
        }
    }
    open.pop().map(|c| format!("missing '{c}'"))
}

/// The first pulse time that is empty while a later one is set. ngspice reads these values by
/// position.
fn pulse_gap(params: &ComponentParams) -> Option<FieldError> {
    let mut gap = None;
    for key in ["td", "tr", "tf", "pw", "per"] {
        let value = params.get(key)?;
        if value.is_empty() {
            gap = gap.or(Some(key));
        } else if let Some(key) = gap {
            return Some(FieldError::PulseGap { key });
        }
    }
    None
}

/// What is wrong with the points of a piecewise-linear source, if anything. Times that are not
/// numbers are not compared.
fn waveform_error(points: &[PwlPoint]) -> Option<String> {
    if points.len() < 2 {
        return Some("at least two points are needed".to_owned());
    }
    let mut last_time: Option<f64> = None;
    for (i, point) in points.iter().enumerate() {
        let number = i + 1;
        for value in [&point.time, &point.value] {
            if value.is_empty() {
                return Some(format!("point {number} is incomplete"));
            }
            if !is_valid_value_text(value.as_str()) {
                return Some(format!("point {number}: '{value}' is not a value"));
            }
        }
        if let Some(time) = point.time.numeric() {
            if last_time.is_some_and(|last| time <= last) {
                return Some(format!("the time of point {number} does not increase"));
            }
            last_time = Some(time);
        }
    }
    None
}

/// Validates the name of an external device model.
///
/// # Errors
///
/// Returns [`FieldError::BadModelName`].
pub fn validate_model_name(text: &str) -> Result<ModelName, FieldError> {
    ModelName::new(text).map_err(|e| FieldError::BadModelName(e.to_string()))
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
    unused(s, id, designator)
}

/// Validates the label typed for the meter `id`: a name ([`Designator::meter`]) that no other
/// component has and, for a voltmeter, no node label, since its signal is `v(label)`.
///
/// # Errors
///
/// Returns [`FieldError::BadDesignator`] or [`FieldError::DuplicateDesignator`].
pub fn validate_meter_label(
    s: &Schematic,
    id: ComponentId,
    text: &str,
) -> Result<Designator, FieldError> {
    let label = Designator::meter(text).map_err(|e| FieldError::BadDesignator(e.to_string()))?;
    let voltmeter = s
        .component(id)
        .is_some_and(|c| c.kind() == ComponentKind::Voltmeter);
    if voltmeter
        && s.labels
            .iter()
            .any(|l| l.name.as_str().eq_ignore_ascii_case(label.as_str()))
    {
        return Err(FieldError::DuplicateDesignator(label.to_string()));
    }
    unused(s, id, label)
}

/// `designator`, when no component other than `id` and no sense source has it.
fn unused(
    s: &Schematic,
    id: ComponentId,
    designator: Designator,
) -> Result<Designator, FieldError> {
    let same = |other: &Designator| other.eq_ignore_case(designator.as_str());
    let taken = s.components.iter().any(|c| {
        (c.id != id && c.designator.as_ref().is_some_and(same))
            || c.params.sense_name().is_some_and(same)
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
    use crate::schematic::PwlPoint;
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
    fn model_names_are_checked() {
        assert_eq!(validate_model_name(" 1N4148 ").unwrap().as_str(), "1N4148");
        let error = validate_model_name("").unwrap_err();
        assert!(matches!(error, FieldError::BadModelName(_)));
        assert_eq!(error.key(), "model");
    }

    #[test]
    fn pulse_times_cannot_have_gaps() {
        let mut p = ComponentParams::defaults(ComponentKind::PulseVoltageSource);
        for key in ["pw", "per"] {
            p.set(key, Value::new(""));
        }
        assert!(validate_params(&p).is_empty());
        p.set("tr", Value::new(""));
        assert_eq!(validate_params(&p), [FieldError::PulseGap { key: "tr" }]);
    }

    #[test]
    fn an_ac_phase_needs_a_magnitude() {
        let mut p = ComponentParams::defaults(ComponentKind::PwlCurrentSource);
        p.set("ac_phase", Value::new("90"));
        assert_eq!(validate_params(&p), [FieldError::PhaseWithoutMagnitude]);
        p.set("ac_mag", Value::new("1"));
        assert!(validate_params(&p).is_empty());
    }

    #[test]
    fn waveforms() {
        let check = |points: &[(&str, &str)]| {
            let mut p = ComponentParams::defaults(ComponentKind::PwlVoltageSource);
            *p.points_mut().unwrap() = points.iter().map(|&(t, v)| PwlPoint::new(t, v)).collect();
            validate_params(&p)
                .first()
                .map(ToString::to_string)
                .unwrap_or_default()
        };
        assert_eq!(check(&[("0", "0"), ("1m", "1")]), "");
        assert_eq!(check(&[("0", "0"), ("{t}", "1"), ("1u", "{v}")]), "");
        for (points, needle) in [
            (&[("0", "0")][..], "two points"),
            (&[("0", "0"), ("1m", "")], "incomplete"),
            (&[("0", "0"), ("0", "1")], "increase"),
            (&[("1m", "0"), ("{t}", "1"), ("1u", "1")], "increase"),
            (&[("0", "0"), ("1m", "a b")], "not a value"),
        ] {
            assert!(
                check(points).contains(needle),
                "{points:?}: {}",
                check(points)
            );
        }
    }

    #[test]
    fn expressions() {
        for text in [
            "0",
            "v(a)*v(b, c)",
            "{k}*v(a) > 0 ? 1 : 2",
            "i(V1)*2",
            "a$b",
        ] {
            assert_eq!(expression_error(text), None, "{text}");
        }
        for text in [
            "", " ", "v(a);x", "v(a) $ c", "$ v(a)", "v(a", "v(a))", "{x)", "1\n2",
        ] {
            assert!(expression_error(text).is_some(), "{text}");
        }
    }

    #[test]
    fn designators_cannot_take_a_kept_sense_name() {
        let mut s = Schematic::default();
        let at = |x| GridPoint::new(x, 0);
        let f = place_component(&mut s, ComponentKind::Cccs, at(0), Orientation::default());
        let v = place_component(
            &mut s,
            ComponentKind::DcVoltageSource,
            at(10),
            Orientation::default(),
        );
        s.component_mut(f)
            .unwrap()
            .params
            .set_sense(Some(Designator::new("Vsense", 'V').unwrap()));
        assert_eq!(
            validate_designator(&s, v, 'V', "VSENSE"),
            Err(FieldError::DuplicateDesignator("VSENSE".into()))
        );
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
