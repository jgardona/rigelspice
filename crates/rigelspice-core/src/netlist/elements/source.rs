//! Parsing of independent source specifications.

use crate::schematic::ComponentParams;
use crate::schematic::component::{
    AcSourceParams, DcSourceParams, PulseParams, PwlParams, PwlPoint, PwlSpecParams,
};
use crate::units::Value;

use super::{is_punctuation, is_value};

/// The values between the parentheses that follow the function name at `rest[i]`, and the index
/// after the closing parenthesis.
fn arguments(rest: &[String], i: usize) -> Option<(Vec<String>, usize)> {
    if rest.get(i + 1).map(String::as_str) != Some("(") {
        return None;
    }
    let mut values = Vec::new();
    let mut j = i + 2;
    loop {
        let v = rest.get(j)?;
        if v == ")" {
            return Some((values, j + 1));
        }
        if is_punctuation(v) {
            return None;
        }
        values.push(v.clone());
        j += 1;
    }
}

/// The transient function of a source line.
enum Transient {
    Sin(Vec<String>),
    Pulse(Vec<String>),
    Pwl(Vec<String>),
}

/// Parses the source specification of a `V` or `I` line (everything after the nodes). Returns
/// `None` for forms that no source component can represent.
pub(super) fn parse_source(letter: char, rest: &[String]) -> Option<ComponentParams> {
    let mut dc: Option<String> = None;
    let mut ac: Option<(String, Option<String>)> = None;
    let mut transient: Option<Transient> = None;
    let mut ac_phase_key: Option<String> = None;
    let keyed = |i: usize| -> Option<String> {
        (rest.get(i + 1).map(String::as_str) == Some("="))
            .then(|| rest.get(i + 2).filter(|v| !is_punctuation(v)).cloned())
            .flatten()
    };
    let mut i = 0;
    while i < rest.len() {
        let t = rest[i].to_ascii_lowercase();
        match t.as_str() {
            "dc" => {
                let v = rest.get(i + 1).filter(|v| is_value(v))?;
                dc = Some(v.clone());
                i += 2;
            }
            "ac" => {
                let mag = rest.get(i + 1).filter(|v| is_value(v)).cloned();
                let Some(mag) = mag else {
                    ac = Some(("1".to_owned(), None));
                    i += 1;
                    continue;
                };
                let phase = rest.get(i + 2).filter(|v| is_value(v)).cloned();
                i += if phase.is_some() { 3 } else { 2 };
                ac = Some((mag, phase));
            }
            "acmag" if ac.is_none() => {
                ac = Some((keyed(i)?, None));
                i += 3;
            }
            "acphase" => {
                ac_phase_key = Some(keyed(i)?);
                i += 3;
            }
            "sin" | "pulse" | "pwl" if transient.is_none() => {
                let (values, next) = arguments(rest, i)?;
                let count = values.len();
                transient = Some(match t.as_str() {
                    "sin" if (3..=6).contains(&count) => Transient::Sin(values),
                    // An eighth value, the number of pulses, has no field.
                    "pulse" if (2..=7).contains(&count) => Transient::Pulse(values),
                    "pwl" if count >= 4 && count % 2 == 0 => Transient::Pwl(values),
                    _ => return None,
                });
                i = next;
            }
            _ if i == 0 && is_value(&rest[i]) => {
                dc = Some(rest[i].clone());
                i += 1;
            }
            _ => return None,
        }
    }
    if let Some(phase) = ac_phase_key {
        match ac.as_mut() {
            Some((_, slot @ None)) => *slot = Some(phase),
            _ => return None,
        }
    }
    let voltage = letter == 'V';
    let optional = |v: Option<&String>| Value::new(v.map_or("", String::as_str));
    let ac_mag = optional(ac.as_ref().map(|(m, _)| m));
    let ac_phase = optional(ac.as_ref().and_then(|(_, p)| p.as_ref()));
    match transient {
        Some(Transient::Pulse(values)) => {
            let at = |k: usize| optional(values.get(k));
            let p = PulseParams {
                initial: at(0),
                pulsed: at(1),
                delay: at(2),
                rise: at(3),
                fall: at(4),
                width: at(5),
                period: at(6),
                dc: optional(dc.as_ref()),
                ac_mag,
                ac_phase,
            };
            Some(if voltage {
                ComponentParams::PulseVoltageSource(p)
            } else {
                ComponentParams::PulseCurrentSource(p)
            })
        }
        Some(Transient::Pwl(values)) => {
            let p = PwlParams {
                points: values
                    .as_chunks::<2>()
                    .0
                    .iter()
                    .map(|[time, value]| PwlPoint::new(time, value))
                    .collect(),
                spec: PwlSpecParams {
                    dc: optional(dc.as_ref()),
                    ac_mag,
                    ac_phase,
                },
            };
            Some(if voltage {
                ComponentParams::PwlVoltageSource(p)
            } else {
                ComponentParams::PwlCurrentSource(p)
            })
        }
        sine => {
            let dc_value = dc.unwrap_or_else(|| "0".to_owned());
            if ac.is_none() && sine.is_none() {
                let p = DcSourceParams {
                    dc: Value::new(dc_value),
                };
                return Some(if voltage {
                    ComponentParams::DcVoltageSource(p)
                } else {
                    ComponentParams::DcCurrentSource(p)
                });
            }
            let (ac_mag, ac_phase) = match ac {
                Some((m, p)) => (m, p.unwrap_or_else(|| "0".to_owned())),
                // No AC specification means a magnitude of zero in ngspice.
                None => ("0".to_owned(), "0".to_owned()),
            };
            let sin = match sine {
                Some(Transient::Sin(values)) => values,
                // No transient function: the transient value is the DC value.
                _ => vec![dc_value.clone(), "0".to_owned(), "1k".to_owned()],
            };
            let at = |k: usize, d: &str| sin.get(k).cloned().unwrap_or_else(|| d.to_owned());
            let p = AcSourceParams {
                dc: Value::new(dc_value.clone()),
                ac_mag: Value::new(ac_mag),
                ac_phase: Value::new(ac_phase),
                sin_offset: Value::new(at(0, "0")),
                sin_ampl: Value::new(at(1, "0")),
                sin_freq: Value::new(at(2, "1k")),
                sin_delay: Value::new(at(3, "0")),
                sin_damping: Value::new(at(4, "0")),
                sin_phase: Value::new(at(5, "0")),
            };
            Some(if voltage {
                ComponentParams::AcVoltageSource(p)
            } else {
                ComponentParams::AcCurrentSource(p)
            })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::parse;
    use crate::schematic::ComponentKind;

    #[test]
    fn dc_sources() {
        for text in ["V1 a 0 5", "V1 a 0 DC 5", "V1 a 0 dc 5"] {
            let v = parse(text).unwrap();
            assert_eq!(v.params.kind(), ComponentKind::DcVoltageSource, "{text}");
            assert_eq!(v.params.get("dc").unwrap().as_str(), "5");
        }
        assert_eq!(
            parse("V1 a 0").unwrap().params.get("dc").unwrap().as_str(),
            "0"
        );
    }

    #[test]
    fn ac_sources_with_defaults() {
        let v = parse("V1 a 0 AC 1").unwrap();
        assert_eq!(v.params.kind(), ComponentKind::AcVoltageSource);
        assert_eq!(v.params.get("ac_mag").unwrap().as_str(), "1");
        assert_eq!(v.params.get("ac_phase").unwrap().as_str(), "0");
        assert_eq!(v.params.get("sin_ampl").unwrap().as_str(), "0");
        let v = parse("V2 a 0 DC 1 SIN(0 2 50)").unwrap();
        assert_eq!(v.params.get("ac_mag").unwrap().as_str(), "0");
        assert_eq!(v.params.get("sin_ampl").unwrap().as_str(), "2");
        assert_eq!(v.params.get("sin_freq").unwrap().as_str(), "50");
        assert_eq!(v.params.get("sin_phase").unwrap().as_str(), "0");
        let full = parse("V3 a 0 DC 0 AC 1 90 SIN(0 1 1k 1m 10 45)").unwrap();
        assert_eq!(full.params.get("ac_phase").unwrap().as_str(), "90");
        assert_eq!(full.params.get("sin_phase").unwrap().as_str(), "45");
    }

    #[test]
    fn keyword_ac_magnitude_and_phase() {
        let v = parse("V1 a 0 DC 0 acmag=1 acphase=90").unwrap();
        assert_eq!(v.params.kind(), ComponentKind::AcVoltageSource);
        assert_eq!(v.params.get("ac_mag").unwrap().as_str(), "1");
        assert_eq!(v.params.get("ac_phase").unwrap().as_str(), "90");
        let v = parse("V1 a 0 acmag=m SIN( off 1 1k)").unwrap();
        assert_eq!(v.params.get("ac_mag").unwrap().as_str(), "m");
        assert_eq!(v.params.get("ac_phase").unwrap().as_str(), "0");
        assert_eq!(v.params.get("sin_offset").unwrap().as_str(), "off");
        assert!(parse("V1 a 0 acphase=90").is_none());
    }
}
