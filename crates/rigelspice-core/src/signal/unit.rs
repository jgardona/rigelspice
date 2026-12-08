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
    /// Radians of angle.
    Radian,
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
            Unit::Radian => "rad",
            Unit::Second => "s",
            Unit::Hertz => "Hz",
            Unit::Percent => "%",
            Unit::None => "",
        }
    }

    /// The exponents of volt and ampere that make up the unit, for products and quotients of
    /// signals (V·A = W, V/A = Ω, A/V = S). [`Unit::None`] is a plain number; decibels, degrees,
    /// seconds, hertz and percent take no part.
    pub fn dimension(self) -> Option<(i32, i32)> {
        match self {
            Unit::Volt => Some((1, 0)),
            Unit::Ampere => Some((0, 1)),
            Unit::Watt => Some((1, 1)),
            Unit::Ohm => Some((1, -1)),
            Unit::Siemens => Some((-1, 1)),
            Unit::None => Some((0, 0)),
            Unit::Decibel
            | Unit::Degree
            | Unit::Radian
            | Unit::Second
            | Unit::Hertz
            | Unit::Percent => None,
        }
    }

    /// The unit with these exponents of volt and ampere; [`Unit::None`] when none of the units
    /// has them.
    pub fn from_dimension(dimension: (i32, i32)) -> Unit {
        [
            Unit::Volt,
            Unit::Ampere,
            Unit::Watt,
            Unit::Ohm,
            Unit::Siemens,
        ]
        .into_iter()
        .find(|u| u.dimension() == Some(dimension))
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
            // ngspice types the vectors that `db()` and `ph()` make: they hold decibels and
            // radians, and must not be taken for volts or ratios.
            Quantity::Other(kind) => match kind.as_str() {
                "decibel" => Unit::Decibel,
                "phase" => Unit::Radian,
                _ => Unit::None,
            },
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
    fn dimensions_of_volts_and_amperes() {
        for u in [Volt, Ampere, Watt, Ohm, Siemens, None] {
            let d = u.dimension().expect("has a dimension");
            assert_eq!(Unit::from_dimension(d), u, "{u:?}");
        }
        let product = |a: Unit, b: Unit| {
            let (a, b) = (a.dimension().unwrap(), b.dimension().unwrap());
            Unit::from_dimension((a.0 + b.0, a.1 + b.1))
        };
        assert_eq!(product(Volt, Ampere), Watt);
        assert_eq!(product(Ohm, Ampere), Volt);
        assert_eq!(product(Siemens, Volt), Ampere);
        assert_eq!(product(Volt, Volt), None);
        assert_eq!(Unit::from_dimension((1, -1)), Ohm);
        assert_eq!(Unit::from_dimension((2, 0)), None);
    }

    #[test]
    fn other_units_take_no_part() {
        for u in [Decibel, Degree, Second, Hertz, Percent] {
            assert_eq!(u.dimension(), Option::None, "{u:?}");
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

#[cfg(test)]
mod typed_tests {
    use super::Unit;
    use crate::sim::Quantity;

    #[test]
    fn vectors_that_ngspice_types_as_decibel_or_phase_keep_their_unit() {
        // Regression: `let av = db(...)` came out as Unit::None and was converted to dB again.
        assert_eq!(Unit::from(&Quantity::from_type("decibel")), Unit::Decibel);
        assert_eq!(Unit::from(&Quantity::from_type("phase")), Unit::Radian);
        assert_eq!(Unit::from(&Quantity::from_type("notype")), Unit::None);
    }
}
