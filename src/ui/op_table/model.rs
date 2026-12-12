//! The rows of an operating-point table and everything that is done to them without drawing:
//! sections, the text of a value, the filter, the order and the comparison with a reference
//! (spec 029). Nothing here knows egui.

use std::cmp::Ordering;
use std::collections::HashMap;

use rigelspice_core::signal::unlabeled::HiddenSignals;
use rigelspice_core::sim::{PlotData, Quantity, VectorData};

/// What a signal is, which decides its section.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum SignalKind {
    /// A node voltage.
    Voltage,
    /// A branch current.
    Current,
    /// Anything else.
    Other,
}

impl SignalKind {
    /// The title of the section of this kind.
    pub fn title(self) -> &'static str {
        match self {
            Self::Voltage => "Node voltages",
            Self::Current => "Branch currents",
            Self::Other => "Other",
        }
    }

    /// The word that the Kind column shows.
    pub fn label(self) -> &'static str {
        match self {
            Self::Voltage => "voltage",
            Self::Current => "current",
            Self::Other => "other",
        }
    }
}

/// One signal of the operating point.
#[derive(Clone, Debug, PartialEq)]
pub struct OpRow {
    /// The name the results give it, such as `v(vr1)`. Names are compared ignoring letter case.
    pub name: String,
    /// What it is.
    pub kind: SignalKind,
    /// Its value: the magnitude for a complex one; `None` for a vector with no data.
    pub value: Option<f64>,
    /// The unit symbol, empty when there is none.
    pub unit: &'static str,
}

/// The words a cell shows when a value cannot be written as a number.
pub const NO_DATA: &str = "no data";
/// The words for a value that is not finite.
pub const NON_FINITE: &str = "non-finite";

/// Every offered signal of an operating-point plot: the first one, which ngspice stores as the
/// plot's scale and which can therefore still be among the hidden ones, then the others, minus
/// the hidden signals (FR-014).
pub fn rows_of(plot: &PlotData, hidden: &HiddenSignals) -> Vec<OpRow> {
    std::iter::once(&plot.scale)
        .chain(&plot.vectors)
        .filter(|v| !hidden.contains(&v.name))
        .map(|v| OpRow {
            name: v.name.clone(),
            kind: match v.quantity {
                Quantity::Voltage => SignalKind::Voltage,
                Quantity::Current => SignalKind::Current,
                _ => SignalKind::Other,
            },
            value: match &v.data {
                VectorData::Real(d) => d.first().copied(),
                VectorData::Complex(d) => d.first().map(|c| c.abs()),
            },
            unit: v.quantity.unit(),
        })
        .collect()
}

/// A group of rows of one kind.
#[derive(Clone, Debug, PartialEq)]
pub struct Section {
    /// Its kind.
    pub kind: SignalKind,
    /// The rows, in the circuit's order until an ordering is applied.
    pub rows: Vec<OpRow>,
}

/// Groups `rows` by kind in the fixed order voltages, currents, other. A kind with no row has no
/// section.
pub fn sections_of(rows: &[OpRow]) -> Vec<Section> {
    [SignalKind::Voltage, SignalKind::Current, SignalKind::Other]
        .into_iter()
        .filter_map(|kind| {
            let rows: Vec<OpRow> = rows.iter().filter(|r| r.kind == kind).cloned().collect();
            (!rows.is_empty()).then_some(Section { kind, rows })
        })
        .collect()
}

const PREFIXES: [(i32, &str); 11] = [
    (12, "T"),
    (9, "G"),
    (6, "M"),
    (3, "k"),
    (0, ""),
    (-3, "m"),
    (-6, "µ"),
    (-9, "n"),
    (-12, "p"),
    (-15, "f"),
    (-18, "a"),
];

/// A finite, non-zero value as a mantissa with `digits` significant digits (trailing zeros kept,
/// so that mantissas line up on the decimal point) and the SI prefix that goes with it; scientific
/// notation without a prefix beyond the prefixes.
fn engineering(value: f64, digits: usize) -> (String, &'static str) {
    if !(1e-18..999.95e12).contains(&value.abs()) {
        let text = format!("{value:.*e}", digits.saturating_sub(1));
        return (text, "");
    }
    let exponent = value.abs().log10().floor() as i32;
    let mut step = (exponent.div_euclid(3) * 3).clamp(-18, 12);
    loop {
        let scaled = if step < 0 {
            value * 10f64.powi(-step)
        } else {
            value / 10f64.powi(step)
        };
        let whole = scaled.abs().log10().floor() as i32 + 1;
        let decimals = (digits as i32 - whole.max(1)).max(0) as usize;
        let text = format!("{scaled:.decimals$}");
        let carried = text.trim_start_matches('-').parse::<f64>().unwrap_or(0.0) >= 1000.0;
        if carried && step < 12 {
            // 999.97 at four digits is 1000: the next prefix holds it.
            step += 3;
            continue;
        }
        let prefix = PREFIXES
            .iter()
            .find(|(e, _)| *e == step)
            .map_or("", |(_, p)| p);
        return (text, prefix);
    }
}

/// The parts of a value as the grid shows it: the mantissa, which is right-aligned, and the
/// slot after it with the SI prefix and the unit. A value that is absent or not finite gives its
/// words and an empty slot.
pub fn value_parts(value: Option<f64>, digits: usize, unit: &str) -> (String, String) {
    match value {
        None => (NO_DATA.to_owned(), String::new()),
        Some(v) if !v.is_finite() => (NON_FINITE.to_owned(), String::new()),
        Some(0.0) => ("0".to_owned(), unit.to_owned()),
        Some(v) => {
            let (mantissa, prefix) = engineering(v, digits.max(1));
            (mantissa, format!("{prefix}{unit}"))
        }
    }
}

/// The value to twelve significant digits, trailing zeros trimmed, with its prefix and unit: the
/// text of the readout.
pub fn exact_text(value: Option<f64>, unit: &str) -> String {
    let (mantissa, slot) = match value {
        Some(v) if v.is_finite() && v != 0.0 => {
            let (mantissa, prefix) = engineering(v, 12);
            let mantissa = if mantissa.contains('.') && !mantissa.contains('e') {
                mantissa
                    .trim_end_matches('0')
                    .trim_end_matches('.')
                    .to_owned()
            } else {
                mantissa
            };
            (mantissa, format!("{prefix}{unit}"))
        }
        other => value_parts(other, 12, unit),
    };
    format!("{mantissa} {slot}").trim_end().to_owned()
}

/// Whether `text` starts a word of `name`: at its start or after any character that is not a
/// letter or a digit. Case is ignored; an empty text matches everything.
pub fn matches_filter(name: &str, text: &str) -> bool {
    let text = text.trim().to_lowercase();
    if text.is_empty() {
        return true;
    }
    let name = name.to_lowercase();
    let mut previous_word = false;
    for (i, c) in name.char_indices() {
        if !previous_word && name[i..].starts_with(&text) {
            return true;
        }
        previous_word = c.is_alphanumeric();
    }
    false
}

/// Keeps the rows that match `text`, and drops the sections that are left empty.
pub fn filter(sections: Vec<Section>, text: &str) -> Vec<Section> {
    sections
        .into_iter()
        .filter_map(|mut s| {
            s.rows.retain(|r| matches_filter(&r.name, text));
            (!s.rows.is_empty()).then_some(s)
        })
        .collect()
}

/// A column of the table that can order the rows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Column {
    /// The signal's name.
    Name,
    /// Its value.
    Value,
    /// Its kind.
    Kind,
    /// The difference with the reference.
    Difference,
}

/// The direction of an ordering.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    /// Smallest first.
    Ascending,
    /// Largest first.
    Descending,
}

/// An ordering, or `None` for the circuit's order.
pub type Order = Option<(Column, Direction)>;

/// The ordering after a click on `clicked`: ascending, then descending, then the circuit's order;
/// another column starts again at ascending.
pub fn next_order(current: Order, clicked: Column) -> Order {
    match current {
        Some((c, Direction::Ascending)) if c == clicked => Some((c, Direction::Descending)),
        Some((c, Direction::Descending)) if c == clicked => None,
        _ => Some((clicked, Direction::Ascending)),
    }
}

/// Orders `rows`, stably. A missing or non-finite key is last in both directions. `difference`
/// gives the key of the Difference column.
pub fn order(rows: &mut [OpRow], by: Order, difference: impl Fn(&OpRow) -> Option<f64>) {
    let Some((column, direction)) = by else {
        return;
    };
    let number = |key: Option<f64>| key.filter(|k| k.is_finite());
    let compare_numbers = |a: Option<f64>, b: Option<f64>| match (number(a), number(b)) {
        (Some(a), Some(b)) => {
            let o = a.total_cmp(&b);
            if direction == Direction::Descending {
                o.reverse()
            } else {
                o
            }
        }
        (Some(_), None) => Ordering::Less,
        (None, Some(_)) => Ordering::Greater,
        (None, None) => Ordering::Equal,
    };
    rows.sort_by(|a, b| match column {
        Column::Value => compare_numbers(a.value, b.value),
        Column::Difference => compare_numbers(difference(a), difference(b)),
        Column::Name | Column::Kind => {
            let o = if column == Column::Kind {
                a.kind
                    .cmp(&b.kind)
                    .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
            } else {
                a.name.to_lowercase().cmp(&b.name.to_lowercase())
            };
            if direction == Direction::Descending {
                o.reverse()
            } else {
                o
            }
        }
    });
}

/// An operating point that the designer kept to compare with.
#[derive(Clone, Debug, PartialEq)]
pub struct Reference {
    /// Its rows with a finite value.
    pub rows: Vec<OpRow>,
    /// The netlist of the run it came from.
    pub netlist: String,
    index: HashMap<String, usize>,
}

impl Reference {
    /// Keeps the rows of `rows` that have a finite value.
    pub fn new(rows: &[OpRow], netlist: &str) -> Self {
        let rows: Vec<OpRow> = rows
            .iter()
            .filter(|r| r.value.is_some_and(f64::is_finite))
            .cloned()
            .collect();
        let index = rows
            .iter()
            .enumerate()
            .map(|(i, r)| (r.name.to_lowercase(), i))
            .collect();
        Self {
            rows,
            netlist: netlist.to_owned(),
            index,
        }
    }

    /// The row of the same name, ignoring case.
    pub fn find(&self, name: &str) -> Option<&OpRow> {
        self.index.get(&name.to_lowercase()).map(|&i| &self.rows[i])
    }
}

/// How a row stands against the reference.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum RowChange {
    /// Within the threshold, or not comparable.
    Same,
    /// Different: the signed difference and, when the reference is not zero, its percentage of it.
    Changed {
        /// The value minus the reference.
        delta: f64,
        /// The difference as a percentage of the reference's magnitude.
        percent: Option<f64>,
    },
    /// Not in the reference.
    New,
}

/// The relative threshold under which a difference is noise (research R8).
const RELATIVE_THRESHOLD: f64 = 1e-3;
/// The absolute floor under which a difference is noise.
const ABSOLUTE_FLOOR: f64 = 1e-15;

/// Compares a row with the reference, by name.
pub fn change_of(row: &OpRow, reference: &Reference) -> RowChange {
    let Some(old) = reference.find(&row.name) else {
        return RowChange::New;
    };
    let (Some(new), Some(old)) = (row.value.filter(|v| v.is_finite()), old.value) else {
        return RowChange::Same;
    };
    let delta = new - old;
    if delta.abs() <= RELATIVE_THRESHOLD * new.abs().max(old.abs()) || delta.abs() <= ABSOLUTE_FLOOR
    {
        return RowChange::Same;
    }
    RowChange::Changed {
        delta,
        percent: (old != 0.0).then(|| delta / old.abs() * 100.0),
    }
}

/// The rows of the reference that `rows` does not have.
pub fn missing_rows<'a>(rows: &[OpRow], reference: &'a Reference) -> Vec<&'a OpRow> {
    reference
        .rows
        .iter()
        .filter(|r| !rows.iter().any(|x| x.name.eq_ignore_ascii_case(&r.name)))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use rigelspice_core::sim::{AnalysisKind, Vector};

    fn vector(name: &str, quantity: Quantity, v: f64) -> Vector {
        Vector {
            name: name.into(),
            quantity,
            data: VectorData::Real(vec![v]),
        }
    }

    fn row(name: &str, kind: SignalKind, value: Option<f64>) -> OpRow {
        OpRow {
            name: name.into(),
            kind,
            value,
            unit: match kind {
                SignalKind::Voltage => "V",
                SignalKind::Current => "A",
                SignalKind::Other => "",
            },
        }
    }

    fn op() -> PlotData {
        PlotData {
            name: "Operating Point".into(),
            analysis: AnalysisKind::Op,
            scale: vector("v(in)", Quantity::Voltage, 1.0),
            vectors: vec![
                vector("i(v1)", Quantity::Current, -0.001),
                vector("v(vr1)", Quantity::Voltage, 0.25),
                vector("temp", Quantity::Other("x".into()), 27.0),
            ],
        }
    }

    #[test]
    fn rows_include_the_first_vector_and_leave_the_hidden_ones() {
        let rows = rows_of(&op(), &HiddenSignals::default());
        let names: Vec<_> = rows.iter().map(|r| r.name.as_str()).collect();
        assert_eq!(names, ["v(in)", "i(v1)", "v(vr1)", "temp"]);
        assert_eq!(rows[0].kind, SignalKind::Voltage);
        assert_eq!(rows[1].kind, SignalKind::Current);
        assert_eq!(rows[3].kind, SignalKind::Other);
        assert_eq!(rows[1].unit, "A");
    }

    #[test]
    fn complex_values_are_their_magnitude_and_no_data_is_none() {
        let mut plot = op();
        plot.scale.data = VectorData::Complex(vec![rigelspice_core::sim::Complex64::new(3.0, 4.0)]);
        plot.vectors[0].data = VectorData::Real(vec![]);
        let rows = rows_of(&plot, &HiddenSignals::default());
        assert_eq!(rows[0].value, Some(5.0));
        assert_eq!(rows[1].value, None);
    }

    #[test]
    fn sections_come_in_a_fixed_order_and_empty_ones_are_absent() {
        let rows = rows_of(&op(), &HiddenSignals::default());
        let sections = sections_of(&rows);
        let kinds: Vec<_> = sections.iter().map(|s| (s.kind, s.rows.len())).collect();
        assert_eq!(
            kinds,
            [
                (SignalKind::Voltage, 2),
                (SignalKind::Current, 1),
                (SignalKind::Other, 1)
            ]
        );
        let only_voltages = sections_of(&rows[..1]);
        assert_eq!(only_voltages.len(), 1);
    }

    // Expected texts are analytic: 0.25 V is 250 mV; -250 µA is -250e-6 A.
    #[test]
    fn values_split_into_a_mantissa_and_a_slot() {
        assert_eq!(
            value_parts(Some(0.25), 4, "V"),
            ("250.0".into(), "mV".into())
        );
        assert_eq!(
            value_parts(Some(-250e-6), 4, "A"),
            ("-250.0".into(), "µA".into())
        );
        assert_eq!(value_parts(Some(0.0), 4, "V"), ("0".into(), "V".into()));
        assert_eq!(
            value_parts(Some(1e-15), 3, "A"),
            ("1.00".into(), "fA".into())
        );
        assert_eq!(
            value_parts(Some(1e9), 3, "Hz"),
            ("1.00".into(), "GHz".into())
        );
        assert_eq!(
            value_parts(Some(1.5), 9, "V"),
            ("1.50000000".into(), "V".into())
        );
        assert_eq!(value_parts(Some(0.25), 3, "V"), ("250".into(), "mV".into()));
    }

    #[test]
    fn rounding_that_carries_moves_to_the_next_prefix() {
        assert_eq!(
            value_parts(Some(0.99997), 4, "V"),
            ("1.000".into(), "V".into())
        );
        assert_eq!(
            value_parts(Some(999.97), 4, "V"),
            ("1.000".into(), "kV".into())
        );
    }

    #[test]
    fn a_value_that_is_not_a_number_says_so_in_words() {
        assert_eq!(value_parts(None, 4, "V").0, NO_DATA);
        assert_eq!(value_parts(Some(f64::NAN), 4, "V").0, NON_FINITE);
        assert_eq!(value_parts(Some(f64::INFINITY), 4, "V").0, NON_FINITE);
    }

    #[test]
    fn beyond_the_prefixes_the_mantissa_is_scientific() {
        assert_eq!(
            value_parts(Some(2.763e19), 4, "A"),
            ("2.763e19".into(), "A".into())
        );
    }

    #[test]
    fn the_exact_text_has_twelve_digits_and_no_trailing_zeros() {
        assert_eq!(exact_text(Some(0.25), "V"), "250 mV");
        assert_eq!(exact_text(Some(-250e-6), "A"), "-250 µA");
        assert_eq!(exact_text(Some(0.123456789), "V"), "123.456789 mV");
        assert_eq!(exact_text(Some(0.0), "V"), "0 V");
        assert_eq!(exact_text(None, "V"), NO_DATA);
        assert_eq!(exact_text(Some(1.0), ""), "1");
    }

    #[test]
    fn the_filter_matches_the_start_of_a_word() {
        assert!(matches_filter("v(out)", "out"));
        assert!(matches_filter("v(out2)", "OUT"));
        assert!(!matches_filter("v(about)", "out"));
        assert!(matches_filter("v(out)", "v(o"));
        assert!(matches_filter("i(v1)", ""));
        assert!(matches_filter("r.x1.r2", "r2"));
    }

    #[test]
    fn the_filter_drops_emptied_sections() {
        let rows = rows_of(&op(), &HiddenSignals::default());
        let kept = filter(sections_of(&rows), "vr");
        assert_eq!(kept.len(), 1);
        assert_eq!(kept[0].rows[0].name, "v(vr1)");
        assert!(filter(sections_of(&rows), "zzz").is_empty());
        assert_eq!(filter(sections_of(&rows), "").len(), 3);
    }

    #[test]
    fn a_click_cycles_ascending_descending_and_the_circuit_order() {
        let a = next_order(None, Column::Value);
        assert_eq!(a, Some((Column::Value, Direction::Ascending)));
        let d = next_order(a, Column::Value);
        assert_eq!(d, Some((Column::Value, Direction::Descending)));
        assert_eq!(next_order(d, Column::Value), None);
        assert_eq!(
            next_order(d, Column::Name),
            Some((Column::Name, Direction::Ascending))
        );
    }

    #[test]
    fn missing_and_non_finite_values_are_last_in_both_directions() {
        let base = vec![
            row("a", SignalKind::Voltage, Some(2.0)),
            row("b", SignalKind::Voltage, None),
            row("c", SignalKind::Voltage, Some(-1.0)),
            row("d", SignalKind::Voltage, Some(f64::NAN)),
            row("e", SignalKind::Voltage, Some(5.0)),
        ];
        let names = |rows: &[OpRow]| rows.iter().map(|r| r.name.clone()).collect::<String>();
        let mut up = base.clone();
        order(&mut up, Some((Column::Value, Direction::Ascending)), |_| {
            None
        });
        assert_eq!(names(&up), "caebd");
        let mut down = base.clone();
        order(
            &mut down,
            Some((Column::Value, Direction::Descending)),
            |_| None,
        );
        assert_eq!(names(&down), "eacbd");
        let mut circuit = base.clone();
        order(&mut circuit, None, |_| None);
        assert_eq!(names(&circuit), "abcde");
    }

    #[test]
    fn names_order_ignoring_case_and_stably() {
        let mut rows = vec![
            row("V(b)", SignalKind::Voltage, Some(1.0)),
            row("i(a)", SignalKind::Current, Some(1.0)),
            row("v(a)", SignalKind::Voltage, Some(1.0)),
        ];
        order(
            &mut rows,
            Some((Column::Name, Direction::Ascending)),
            |_| None,
        );
        assert_eq!(rows[0].name, "i(a)");
        assert_eq!(rows[2].name, "V(b)");
    }

    #[test]
    fn rows_compare_with_a_reference_by_name() {
        let before = vec![
            row("v(a)", SignalKind::Voltage, Some(1.0)),
            row("v(gone)", SignalKind::Voltage, Some(2.0)),
            row("v(z)", SignalKind::Voltage, Some(0.0)),
            row("v(bad)", SignalKind::Voltage, Some(f64::NAN)),
        ];
        let reference = Reference::new(&before, "net");
        assert_eq!(reference.rows.len(), 3);
        let now = vec![
            row("V(A)", SignalKind::Voltage, Some(1.5)),
            row("v(new)", SignalKind::Voltage, Some(3.0)),
            row("v(z)", SignalKind::Voltage, Some(0.5)),
        ];
        assert_eq!(
            change_of(&now[0], &reference),
            RowChange::Changed {
                delta: 0.5,
                percent: Some(50.0)
            }
        );
        assert_eq!(change_of(&now[1], &reference), RowChange::New);
        assert_eq!(
            change_of(&now[2], &reference),
            RowChange::Changed {
                delta: 0.5,
                percent: None
            }
        );
        let missing = missing_rows(&now, &reference);
        assert_eq!(missing.len(), 1);
        assert_eq!(missing[0].name, "v(gone)");
    }

    #[test]
    fn a_difference_under_the_threshold_is_the_same() {
        let reference = Reference::new(&[row("v(a)", SignalKind::Voltage, Some(1.0))], "");
        let near = row("v(a)", SignalKind::Voltage, Some(1.0005));
        assert_eq!(change_of(&near, &reference), RowChange::Same);
        let tiny = Reference::new(&[row("i(a)", SignalKind::Current, Some(1e-16))], "");
        let also = row("i(a)", SignalKind::Current, Some(5e-16));
        assert_eq!(change_of(&also, &tiny), RowChange::Same);
    }
}
