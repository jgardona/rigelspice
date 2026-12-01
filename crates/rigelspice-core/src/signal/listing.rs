//! Which signals a list shows, and in which order (spec 004, FR-006 to FR-010).

use std::cmp::Ordering;

use crate::sim::Quantity;

/// The group under which a list shows a signal. The order of the variants is that of the groups.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SignalGroup {
    /// Signals that probes name, in the order the probes were made (spec 015).
    Probed,
    /// Node voltages.
    Voltages,
    /// Branch currents.
    Currents,
    /// Every other result signal.
    Other,
    /// Math signals.
    Math,
}

impl SignalGroup {
    const ALL: [Self; 5] = [
        Self::Probed,
        Self::Voltages,
        Self::Currents,
        Self::Other,
        Self::Math,
    ];

    /// The heading of the group.
    pub fn label(self) -> &'static str {
        match self {
            Self::Probed => "Probed",
            Self::Voltages => "Voltages",
            Self::Currents => "Currents",
            Self::Other => "Other",
            Self::Math => "Math",
        }
    }
}

impl From<&Quantity> for SignalGroup {
    /// The group of a result signal.
    fn from(quantity: &Quantity) -> Self {
        match quantity {
            Quantity::Voltage => Self::Voltages,
            Quantity::Current => Self::Currents,
            Quantity::Time | Quantity::Frequency | Quantity::Other(_) => Self::Other,
        }
    }
}

/// A signal that a list offers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SignalEntry {
    /// Its name.
    pub name: String,
    /// Where the list shows it.
    pub group: SignalGroup,
    /// False for a math signal whose sources are missing.
    pub available: bool,
}

/// Splits the digits at the start of `text`, without their leading zeros, from the rest.
fn number(text: &[u8]) -> (&[u8], &[u8]) {
    let end = text
        .iter()
        .position(|c| !c.is_ascii_digit())
        .unwrap_or(text.len());
    let (digits, rest) = text.split_at(end);
    let first = digits
        .iter()
        .position(|&d| d != b'0')
        .unwrap_or(digits.len());
    (&digits[first..], rest)
}

/// The order of signal names: ASCII case is ignored and runs of digits, of any length, are
/// compared by value, so that `v(n2)` comes before `v(n10)`. Names that are equal so far are
/// ordered as written.
pub fn natural_cmp(a: &str, b: &str) -> Ordering {
    let (mut x, mut y) = (a.as_bytes(), b.as_bytes());
    loop {
        let step = match (x.first(), y.first()) {
            (None, None) => return a.cmp(b),
            (None, Some(_)) => return Ordering::Less,
            (Some(_), None) => return Ordering::Greater,
            (Some(p), Some(q)) if p.is_ascii_digit() && q.is_ascii_digit() => {
                let ((m, after_m), (n, after_n)) = (number(x), number(y));
                (x, y) = (after_m, after_n);
                // Without leading zeros the longer number is the larger one.
                m.len().cmp(&n.len()).then_with(|| m.cmp(n))
            }
            (Some(p), Some(q)) => {
                (x, y) = (&x[1..], &y[1..]);
                p.to_ascii_lowercase().cmp(&q.to_ascii_lowercase())
            }
        };
        if step != Ordering::Equal {
            return step;
        }
    }
}

/// The entries that match `filter`, in their groups; groups without any are left out. Result
/// signals are ordered by [`natural_cmp`], math and probed signals stay in the order given.
pub fn arrange<'a>(
    entries: &'a [SignalEntry],
    filter: &str,
) -> Vec<(SignalGroup, Vec<&'a SignalEntry>)> {
    SignalGroup::ALL
        .into_iter()
        .filter_map(|group| {
            let mut found: Vec<&SignalEntry> = entries
                .iter()
                .filter(|e| e.group == group && matches(&e.name, filter))
                .collect();
            if !matches!(group, SignalGroup::Math | SignalGroup::Probed) {
                found.sort_by(|a, b| natural_cmp(&a.name, &b.name));
            }
            (!found.is_empty()).then_some((group, found))
        })
        .collect()
}

/// Whether `name` contains `filter`, ignoring ASCII case. An empty filter matches every name.
pub fn matches(name: &str, filter: &str) -> bool {
    name.to_ascii_lowercase()
        .contains(&filter.to_ascii_lowercase())
}

#[cfg(test)]
mod tests {
    use std::cmp::Ordering;

    use super::*;

    fn entry(name: &str, group: SignalGroup) -> SignalEntry {
        SignalEntry {
            name: name.into(),
            group,
            available: true,
        }
    }

    fn sorted(mut names: Vec<&str>) -> Vec<&str> {
        names.sort_by(|a, b| natural_cmp(a, b));
        names
    }

    #[test]
    fn numbers_inside_names_are_compared_by_value() {
        assert_eq!(natural_cmp("v(n2)", "v(n10)"), Ordering::Less);
        assert_eq!(natural_cmp("v(n10)", "v(n2)"), Ordering::Greater);
        assert_eq!(natural_cmp("v(B)", "v(a)"), Ordering::Greater);
        // Thirty digits do not fit any integer type.
        let low = "v(123456789012345678901234567890)";
        let high = "v(123456789012345678901234567891)";
        assert_eq!(natural_cmp(low, high), Ordering::Less);
        // Leading zeros do not change a value.
        assert_eq!(natural_cmp("n007", "n8"), Ordering::Less);
        assert_eq!(natural_cmp("n010", "n9"), Ordering::Greater);
        // Equal values and letters: the text as written decides.
        assert_eq!(natural_cmp("n01", "n1"), Ordering::Less);
        assert_eq!(natural_cmp("V(a)", "v(a)"), Ordering::Less);
        assert_eq!(natural_cmp("v(a)", "v(a)"), Ordering::Equal);
    }

    #[test]
    fn the_name_order_is_total() {
        let names = [
            "", "1", "01", "2", "10", "a", "A", "a1", "a01", "a2", "a10", "a1b", "a1b2", "b",
            "v(n1)", "v(n)",
        ];
        for a in names {
            for b in names {
                assert_eq!(natural_cmp(a, b), natural_cmp(b, a).reverse(), "{a} {b}");
                assert_eq!(natural_cmp(a, b) == Ordering::Equal, a == b, "{a} {b}");
                for c in names {
                    if natural_cmp(a, b).is_le() && natural_cmp(b, c).is_le() {
                        assert!(natural_cmp(a, c).is_le(), "{a} {b} {c}");
                    }
                }
            }
        }
        assert_eq!(
            sorted(vec!["a10", "b", "a2", "a1b", "a1"]),
            ["a1", "a1b", "a2", "a10", "b"]
        );
    }

    #[test]
    fn a_result_signal_is_grouped_by_its_quantity() {
        let cases = [
            (Quantity::Voltage, SignalGroup::Voltages),
            (Quantity::Current, SignalGroup::Currents),
            (Quantity::Time, SignalGroup::Other),
            (Quantity::Frequency, SignalGroup::Other),
            (Quantity::Other("temperature".into()), SignalGroup::Other),
        ];
        for (quantity, group) in cases {
            assert_eq!(SignalGroup::from(&quantity), group, "{quantity:?}");
        }
        assert_eq!(SignalGroup::Voltages.label(), "Voltages");
        assert_eq!(SignalGroup::Currents.label(), "Currents");
        assert_eq!(SignalGroup::Other.label(), "Other");
        assert_eq!(SignalGroup::Math.label(), "Math");
        assert_eq!(SignalGroup::Probed.label(), "Probed");
    }

    #[test]
    fn probed_signals_come_first_and_keep_the_order_they_were_given() {
        let entries = [
            entry("v(b)", SignalGroup::Voltages),
            entry("v(n9)", SignalGroup::Probed),
            entry("v(n10)", SignalGroup::Probed),
            entry("v(n2)", SignalGroup::Probed),
        ];
        let groups = arrange(&entries, "");
        assert_eq!(groups[0].0, SignalGroup::Probed);
        let names: Vec<&str> = groups[0].1.iter().map(|e| e.name.as_str()).collect();
        assert_eq!(names, ["v(n9)", "v(n10)", "v(n2)"]);
        assert_eq!(groups[1].0, SignalGroup::Voltages);
        assert!(
            arrange(&entries[..1], "")
                .iter()
                .all(|(g, _)| *g != SignalGroup::Probed)
        );
    }

    #[test]
    fn entries_are_arranged_in_groups_with_math_as_defined() {
        use SignalGroup::{Currents, Math, Other, Voltages};
        let entries = [
            entry("zeta", Math),
            entry("temp", Other),
            entry("v(n10)", Voltages),
            entry("alpha", Math),
            entry("i(v1)", Currents),
            entry("v(n2)", Voltages),
        ];
        let names = |filter: &str| -> Vec<(SignalGroup, Vec<String>)> {
            arrange(&entries, filter)
                .into_iter()
                .map(|(g, found)| (g, found.iter().map(|e| e.name.clone()).collect()))
                .collect()
        };
        let owned = |names: &[&str]| names.iter().map(ToString::to_string).collect::<Vec<_>>();
        assert_eq!(
            names(""),
            [
                (Voltages, owned(&["v(n2)", "v(n10)"])),
                (Currents, owned(&["i(v1)"])),
                (Other, owned(&["temp"])),
                (Math, owned(&["zeta", "alpha"])),
            ]
        );
        // Empty groups are left out.
        assert_eq!(names("A"), [(Math, owned(&["zeta", "alpha"]))]);
        assert!(names("nothing").is_empty());
    }

    #[test]
    fn a_name_matches_a_part_of_it_in_any_case() {
        for filter in ["", "v(", "OUT", "(Out)", "ut)", "v(out)"] {
            assert!(matches("v(Out)", filter), "{filter:?}");
        }
        for filter in ["x", "v(out) ", "vout", "o.t"] {
            assert!(!matches("v(Out)", filter), "{filter:?}");
        }
    }
}
