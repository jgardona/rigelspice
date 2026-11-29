//! Corrections of library values that Qucs-S misreads (research R7). A library line is corrected
//! before Qucs-S is asked to write it, so that Qucs-S still writes the model.

/// The property order of `qucs/components/diode.cpp` before commit `672481e3` (5 March 2007).
const OLD_DIODE: [&str; 27] = [
    "Is", "N", "Cj0", "M", "Vj", "Fc", "Cp", "Isr", "Nr", "Rs", "Tt", "Temp", "Kf", "Af", "Ffe",
    "Bv", "Ibv", "Xti", "Eg", "Tbv", "Trs", "Ttt1", "Ttt2", "Tm1", "Tm2", "Tnom", "Area",
];

/// The property order of `qucs/components/diode.cpp` today.
const NEW_DIODE: [&str; 32] = [
    "Is",
    "N",
    "Cj0",
    "M",
    "Vj",
    "Fc",
    "Cp",
    "Isr",
    "Nr",
    "Rs",
    "Tt",
    "Ikf",
    "Kf",
    "Af",
    "Ffe",
    "Bv",
    "Ibv",
    "Temp",
    "Xti",
    "Eg",
    "Tbv",
    "Trs",
    "Ttt1",
    "Ttt2",
    "Tm1",
    "Tm2",
    "Tnom",
    "Area",
    "Symbol",
    "UseGlobTemp",
    "LibName",
    "CompName",
];

/// The defaults of `diode.cpp` for the properties an old line may lack.
const DIODE_DEFAULTS: [(&str, &str); 16] = [
    ("Ikf", "0"),
    ("Temp", "26.85"),
    ("Xti", "3.0"),
    ("Eg", "1.11"),
    ("Tbv", "0.0"),
    ("Trs", "0.0"),
    ("Ttt1", "0.0"),
    ("Ttt2", "0.0"),
    ("Tm1", "0.0"),
    ("Tm2", "0.0"),
    ("Tnom", "26.85"),
    ("Area", "1.0"),
    ("Symbol", "normal"),
    ("UseGlobTemp", "yes"),
    ("LibName", "Generic"),
    ("CompName", "Generic"),
];

/// The number of values of a diode line in today's layout, as the libraries store it.
const CURRENT_DIODE_VALUES: usize = 28;

/// The parts of `VDMOS_IR` whose drain-source shunt is written with `M`.
const MEGA_PARTS: [&str; 3] = ["IRF740", "IRFP462", "IRLML6401_AB"];

/// The position of `Rds` among the values of a `VDMOS` line (`qucs/components/vdmos.cpp`).
const RDS: usize = 20;

/// The note on a diode read from the old layout.
const DIODE_NOTE: &str = "Values read by name from the layout Qucs used before March 2007 (the \
property order of qucs/components/diode.cpp before commit 672481e3). Qucs-S reads this layout \
wrongly: it puts the temperature in Ikf and, for short lines, sets Ibv to 0.";

/// A corrected component line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Correction {
    /// The line to give to Qucs-S.
    pub line: String,
    /// What was changed, and the source of the right values.
    pub note: String,
}

/// The quoted values of a component line.
fn values(line: &str) -> Vec<&str> {
    line.split('"').skip(1).step_by(2).collect()
}

/// The corrected form of the component line of part `name` of `library`, or `None` when the line
/// is right as it is.
///
/// # Errors
///
/// Returns a message when a line that needs a correction does not look as expected.
pub fn correct(library: &str, name: &str, line: &str) -> Result<Option<Correction>, String> {
    let line = line.trim();
    if line.starts_with("<Diode ") {
        return diode(name, line);
    }
    if line.starts_with("<VDMOS ") && library == "VDMOS_IR" && MEGA_PARTS.contains(&name) {
        return mega(name, line).map(Some);
    }
    Ok(None)
}

fn diode(name: &str, line: &str) -> Result<Option<Correction>, String> {
    let old = values(line);
    match old.len() {
        CURRENT_DIODE_VALUES => return Ok(None),
        17 | 27 => {}
        other => return Err(format!("diode '{name}' has {other} values")),
    }
    let head = line.split('"').next().unwrap_or_default();
    let new: Vec<String> = NEW_DIODE
        .iter()
        .map(|property| {
            let value = OLD_DIODE
                .iter()
                .zip(&old)
                .find(|(p, _)| *p == property)
                .map(|(_, value)| *value)
                .or_else(|| {
                    DIODE_DEFAULTS
                        .iter()
                        .find(|(p, _)| p == property)
                        .map(|(_, value)| *value)
                })
                .ok_or_else(|| format!("diode '{name}' has no value for {property}"))?;
            Ok(format!("\"{value}\" 0"))
        })
        .collect::<Result<_, String>>()?;
    Ok(Some(Correction {
        line: format!("{head}{}>", new.join(" ")),
        note: DIODE_NOTE.to_owned(),
    }))
}

fn mega(name: &str, line: &str) -> Result<Correction, String> {
    let mut segments: Vec<String> = line.split('"').map(str::to_owned).collect();
    let value = segments
        .get_mut(2 * RDS + 1)
        .ok_or_else(|| format!("'{name}' has no Rds"))?;
    let number = value
        .strip_suffix('M')
        .filter(|n| n.parse::<f64>().is_ok())
        .ok_or_else(|| format!("'{name}': Rds is '{value}', not a number followed by M"))?
        .to_owned();
    let note = format!(
        "The library writes Rds={number}M. In Qucs notation M means mega (qucs/misc.cpp), but \
ngspice reads it as milli, which would short the transistor; it is written {number}Meg."
    );
    *value = format!("{number}Meg");
    Ok(Correction {
        line: segments.join("\""),
        note,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The line of `1N4148` in `library/Diodes.lib`.
    const D1N4148: &str = r#"<Diode D_1N4148_ 1 0 0 -26 13 0 0 "222p" 1 "1.65" 1 "4p" 0 "0.333" 0 "0.7" 0 "0.5" 0 "0" 0 "0" 0 "2" 0 "68.6m" 0 "5.76n" 0 "26.85" 0 "0" 0 "1" 0 "1" 0 "75" 0 "1u" 0>"#;

    fn value<'a>(line: &'a str, property: &str) -> &'a str {
        let i = NEW_DIODE.iter().position(|p| *p == property).unwrap();
        values(line)[i]
    }

    #[test]
    fn a_short_diode_line_is_read_by_the_old_order() {
        let c = correct("Diodes", "1N4148", D1N4148).unwrap().unwrap();
        assert!(
            c.line
                .starts_with("<Diode D_1N4148_ 1 0 0 -26 13 0 0 \"222p\" 0")
        );
        assert!(c.line.ends_with("\"Generic\" 0>"));
        assert_eq!(values(&c.line).len(), NEW_DIODE.len());
        for (property, expected) in [
            ("Is", "222p"),
            ("Rs", "68.6m"),
            ("Tt", "5.76n"),
            ("Bv", "75"),
            ("Ibv", "1u"),
            ("Ikf", "0"),
            ("Temp", "26.85"),
            ("Xti", "3.0"),
            ("Area", "1.0"),
        ] {
            assert_eq!(value(&c.line, property), expected, "{property}");
        }
        assert!(c.note.contains("672481e3"));
    }

    #[test]
    fn a_line_of_27_values_keeps_its_own_values() {
        let old: Vec<String> = (0..27).map(|i| format!("\"v{i}\" 0")).collect();
        let line = format!("<Diode D_ 1 0 0 0 0 0 0 {}>", old.join(" "));
        let c = correct("Diodes", "x", &line).unwrap().unwrap();
        assert_eq!(value(&c.line, "Temp"), "v11");
        assert_eq!(value(&c.line, "Bv"), "v15");
        assert_eq!(value(&c.line, "Xti"), "v17");
        assert_eq!(value(&c.line, "Area"), "v26");
        assert_eq!(value(&c.line, "Ikf"), "0");
    }

    #[test]
    fn current_diode_lines_stay_and_unknown_layouts_fail() {
        let line = |n: usize| format!("<Diode D {}>", "\"1\" 0 ".repeat(n));
        assert_eq!(correct("GeDiodes", "x", &line(28)), Ok(None));
        for n in [1, 16, 26, 29] {
            assert!(correct("Diodes", "x", &line(n)).is_err(), "{n}");
        }
    }

    #[test]
    fn mega_is_written_for_the_three_mosfets_only() {
        let mut v = vec!["1"; 35];
        v[RDS] = "15M";
        let body: Vec<String> = v.iter().map(|v| format!("\"{v}\" 0")).collect();
        let line = format!("<VDMOS X_ 1 0 0 15 -26 0 0 {}>", body.join(" "));
        let c = correct("VDMOS_IR", "IRF740", &line).unwrap().unwrap();
        assert_eq!(c.line, line.replace("\"15M\"", "\"15Meg\""));
        assert!(c.note.contains("15Meg"));
        assert_eq!(correct("VDMOS_IR", "IRF1302", &line), Ok(None));
        assert_eq!(correct("VDMOS", "IRF740", &line), Ok(None));
        let unexpected = line.replace("15M", "15");
        assert!(correct("VDMOS_IR", "IRF740", &unexpected).is_err());
    }

    #[test]
    fn other_lines_are_left_alone() {
        let bjt = r#"<_BJT BSX59_ 1 "npn" 0 "5.51M" 0>"#;
        assert_eq!(correct("BJT_Extended", "BSX59", bjt), Ok(None));
    }
}
