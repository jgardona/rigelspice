//! Units of plotted signals and measurements, with the small algebra over volts and amperes
//! (spec 003, FR-027).

use crate::sim::Quantity;

/// A unit. The declaration order is the order in which units claim the left Y axis of a plot
/// (spec 003, research R4).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Unit {
    /// Volts.
    Volt,
    /// Amperes.
    Ampere,
    /// Watts.
    Watt,
    /// Ohms.
    Ohm,
    /// Siemens.
    Siemens,
    /// Decibels.
    Decibel,
    /// Degrees of angle.
    Degree,
    /// Seconds.
    Second,
    /// Hertz.
    Hertz,
    /// Percent, used by measurement values only.
    Percent,
    /// No unit: a plain number, or a quantity whose unit is not known.
    #[default]
    None,
}

impl Unit {
    /// The unit symbol; empty for [`Unit::None`].
    pub fn symbol(self) -> &'static str {
        match self {
            Unit::Volt => "V",
            Unit::Ampere => "A",
            Unit::Watt => "W",
            Unit::Ohm => "Ω",
            Unit::Siemens => "S",
            Unit::Decibel => "dB",
            Unit::Degree => "°",
            Unit::Second => "s",
            Unit::Hertz => "Hz",
            Unit::Percent => "%",
            Unit::None => "",
        }
    }

    /// The unit of a product. [`Unit::None`] counts as a plain number here; a result outside the
    /// units above, or one involving decibels, degrees, seconds, hertz or percent, has no unit.
    ///
    /// Because "no unit" is also what an unknown combination yields, a caller that combines more
    /// than two signals and must remember that a unit is unknown has to track that itself.
    #[allow(clippy::should_implement_trait)] // reason: a lossy table lookup, not arithmetic.
    pub fn mul(self, other: Unit) -> Unit {
        Self::combine(self, other, 1)
    }

    /// The unit of a quotient, by the same rules as [`Unit::mul`].
    #[allow(clippy::should_implement_trait)] // reason: a lossy table lookup, not arithmetic.
    pub fn div(self, other: Unit) -> Unit {
        Self::combine(self, other, -1)
    }

    /// Exponents of volt and ampere, for the units that are made of them.
    fn exponents(self) -> Option<(i8, i8)> {
        match self {
            Unit::Volt => Some((1, 0)),
            Unit::Ampere => Some((0, 1)),
            Unit::Watt => Some((1, 1)),
            Unit::Ohm => Some((1, -1)),
            Unit::Siemens => Some((-1, 1)),
            Unit::None => Some((0, 0)),
            Unit::Decibel | Unit::Degree | Unit::Second | Unit::Hertz | Unit::Percent => None,
        }
    }

    fn combine(a: Unit, b: Unit, sign: i8) -> Unit {
        let (Some(a), Some(b)) = (a.exponents(), b.exponents()) else {
            return Unit::None;
        };
        let result = (a.0 + sign * b.0, a.1 + sign * b.1);
        [
            Unit::Volt,
            Unit::Ampere,
            Unit::Watt,
            Unit::Ohm,
            Unit::Siemens,
        ]
        .into_iter()
        .find(|u| u.exponents() == Some(result))
        .unwrap_or(Unit::None)
    }
}

impl From<&Quantity> for Unit {
    fn from(quantity: &Quantity) -> Self {
        match quantity {
            Quantity::Time => Unit::Second,
            Quantity::Frequency => Unit::Hertz,
            Quantity::Voltage => Unit::Volt,
            Quantity::Current => Unit::Ampere,
            Quantity::Other(_) => Unit::None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Unit::{self, *};
    use crate::sim::Quantity;

    const ALL: [Unit; 11] = [
        Volt, Ampere, Watt, Ohm, Siemens, Decibel, Degree, Second, Hertz, Percent, None,
    ];

    #[test]
    fn declaration_order_is_the_axis_priority() {
        let mut sorted = ALL;
        sorted.reverse();
        sorted.sort();
        assert_eq!(sorted, ALL);
    }

    #[test]
    fn symbols() {
        let symbols = ALL.map(Unit::symbol);
        assert_eq!(
            symbols,
            ["V", "A", "W", "Ω", "S", "dB", "°", "s", "Hz", "%", ""]
        );
    }

    #[test]
    fn products_and_quotients_of_volts_and_amperes() {
        assert_eq!(Volt.mul(Ampere), Watt);
        assert_eq!(Ampere.mul(Volt), Watt);
        assert_eq!(Volt.div(Ampere), Ohm);
        assert_eq!(Ampere.div(Volt), Siemens);
        for u in [Volt, Ampere, Watt, Ohm, Siemens] {
            assert_eq!(u.div(u), None, "{u:?}");
            assert_eq!(u.mul(None), u, "{u:?} times a number");
            assert_eq!(None.mul(u), u, "a number times {u:?}");
            assert_eq!(u.div(None), u, "{u:?} by a number");
        }
        // Derived relations of the same table.
        assert_eq!(Watt.div(Volt), Ampere);
        assert_eq!(Watt.div(Ampere), Volt);
        assert_eq!(Ohm.mul(Ampere), Volt);
        assert_eq!(Siemens.mul(Volt), Ampere);
        assert_eq!(None.div(Ohm), Siemens);
    }

    #[test]
    fn every_other_combination_has_no_unit() {
        assert_eq!(Volt.mul(Volt), None);
        assert_eq!(Watt.mul(Watt), None);
        assert_eq!(None.div(Volt), None);
        for odd in [Decibel, Degree, Second, Hertz, Percent] {
            for u in ALL {
                assert_eq!(odd.mul(u), None, "{odd:?} * {u:?}");
                assert_eq!(u.mul(odd), None, "{u:?} * {odd:?}");
                assert_eq!(odd.div(u), None, "{odd:?} / {u:?}");
                assert_eq!(u.div(odd), None, "{u:?} / {odd:?}");
            }
        }
    }

    #[test]
    fn units_of_ngspice_quantities() {
        assert_eq!(Unit::from(&Quantity::Time), Second);
        assert_eq!(Unit::from(&Quantity::Frequency), Hertz);
        assert_eq!(Unit::from(&Quantity::Voltage), Volt);
        assert_eq!(Unit::from(&Quantity::Current), Ampere);
        assert_eq!(Unit::from(&Quantity::Other("temp".into())), None);
    }
}
