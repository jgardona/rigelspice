//! Simulation result data read from ngspice raw files.

use std::ops::{Add, Div, Mul, Neg, Sub};

use crate::netlist::MeterReading;

/// A complex number (kept in-house to avoid a dependency).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Complex64 {
    /// Real part.
    pub re: f64,
    /// Imaginary part.
    pub im: f64,
}

impl Complex64 {
    /// Creates a complex number.
    pub const fn new(re: f64, im: f64) -> Self {
        Self { re, im }
    }

    /// Magnitude.
    pub fn abs(self) -> f64 {
        self.re.hypot(self.im)
    }

    /// Argument in radians.
    pub fn arg(self) -> f64 {
        self.im.atan2(self.re)
    }
}

impl Add for Complex64 {
    type Output = Self;

    fn add(self, other: Self) -> Self {
        Self::new(self.re + other.re, self.im + other.im)
    }
}

impl Sub for Complex64 {
    type Output = Self;

    fn sub(self, other: Self) -> Self {
        Self::new(self.re - other.re, self.im - other.im)
    }
}

impl Mul for Complex64 {
    type Output = Self;

    fn mul(self, other: Self) -> Self {
        Self::new(
            self.re * other.re - self.im * other.im,
            self.re * other.im + self.im * other.re,
        )
    }
}

impl Div for Complex64 {
    type Output = Self;

    /// Smith's method, which does not square the divisor and so keeps very small and very large
    /// values. Division by zero gives parts that are not finite.
    fn div(self, other: Self) -> Self {
        let (a, b, c, d) = (self.re, self.im, other.re, other.im);
        if c == 0.0 && d == 0.0 {
            Self::new(a / c, b / c)
        } else if c.abs() >= d.abs() {
            let ratio = d / c;
            let scale = c + d * ratio;
            Self::new((a + b * ratio) / scale, (b - a * ratio) / scale)
        } else {
            let ratio = c / d;
            let scale = c * ratio + d;
            Self::new((a * ratio + b) / scale, (b * ratio - a) / scale)
        }
    }
}

impl Neg for Complex64 {
    type Output = Self;

    fn neg(self) -> Self {
        Self::new(-self.re, -self.im)
    }
}

/// Kind of analysis that produced a plot.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AnalysisKind {
    /// Transient analysis (`.tran`).
    Transient,
    /// Small-signal AC analysis (`.ac`).
    Ac,
    /// DC sweep (`.dc`).
    DcSweep,
    /// Operating point (`.op`).
    Op,
    /// Spectrum of the ngspice `fft` and `spec` commands.
    Spectrum,
    /// Any other plot, with its ngspice plot name.
    Other(String),
}

impl AnalysisKind {
    /// Whether the X axis is a frequency and the values are complex: an AC analysis or a spectrum.
    pub fn is_frequency_domain(&self) -> bool {
        matches!(self, AnalysisKind::Ac | AnalysisKind::Spectrum)
    }

    /// Infers the analysis from an ngspice plot name.
    pub fn from_plot_name(name: &str) -> Self {
        let lower = name.to_ascii_lowercase();
        if lower.starts_with("transient") {
            AnalysisKind::Transient
        } else if lower.starts_with("ac analysis") {
            AnalysisKind::Ac
        } else if lower.starts_with("dc transfer") {
            AnalysisKind::DcSweep
        } else if lower.starts_with("operating point") {
            AnalysisKind::Op
        } else if lower.starts_with("spectrum") {
            AnalysisKind::Spectrum
        } else {
            AnalysisKind::Other(name.to_owned())
        }
    }
}

/// Physical quantity of a vector.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Quantity {
    /// Seconds.
    Time,
    /// Hertz.
    Frequency,
    /// Volts.
    Voltage,
    /// Amperes.
    Current,
    /// Anything else, with the ngspice type name.
    Other(String),
}

impl Quantity {
    /// Maps an ngspice variable type (`time`, `frequency`, `voltage`, `current`, …).
    pub fn from_type(name: &str) -> Self {
        match name.to_ascii_lowercase().as_str() {
            "time" => Quantity::Time,
            "frequency" => Quantity::Frequency,
            "voltage" => Quantity::Voltage,
            "current" => Quantity::Current,
            other => Quantity::Other(other.to_owned()),
        }
    }

    /// SI unit symbol (empty when unknown).
    pub fn unit(&self) -> &'static str {
        match self {
            Quantity::Time => "s",
            Quantity::Frequency => "Hz",
            Quantity::Voltage => "V",
            Quantity::Current => "A",
            Quantity::Other(_) => "",
        }
    }
}

/// Values of a vector.
#[derive(Clone, Debug, PartialEq)]
pub enum VectorData {
    /// Real values.
    Real(Vec<f64>),
    /// Complex values.
    Complex(Vec<Complex64>),
}

impl VectorData {
    /// Number of points.
    pub fn len(&self) -> usize {
        match self {
            VectorData::Real(v) => v.len(),
            VectorData::Complex(v) => v.len(),
        }
    }

    /// Returns `true` when empty.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Real values; for complex data, the real parts (useful for the scale of an AC plot,
    /// whose frequencies are stored as complex numbers with zero imaginary part).
    pub fn real_parts(&self) -> Vec<f64> {
        match self {
            VectorData::Real(v) => v.clone(),
            VectorData::Complex(v) => v.iter().map(|c| c.re).collect(),
        }
    }
}

/// A named vector of a plot.
#[derive(Clone, Debug, PartialEq)]
pub struct Vector {
    /// ngspice name, for example `v(out)` or `i(v1)`.
    pub name: String,
    /// Physical quantity.
    pub quantity: Quantity,
    /// Values.
    pub data: VectorData,
}

/// One plot (one analysis) of a raw file.
#[derive(Clone, Debug, PartialEq)]
pub struct PlotData {
    /// ngspice plot name, for example "Transient Analysis".
    pub name: String,
    /// Analysis inferred from the name.
    pub analysis: AnalysisKind,
    /// The independent variable (the first variable of the plot).
    pub scale: Vector,
    /// The other variables.
    pub vectors: Vec<Vector>,
}

impl PlotData {
    /// Whether this is an operating-point result: one value per signal, shown as a table.
    pub fn is_operating_point(&self) -> bool {
        self.analysis == AnalysisKind::Op || self.scale.data.len() <= 1
    }

    /// Finds a vector by name, ignoring case.
    pub fn vector(&self, name: &str) -> Option<&Vector> {
        self.vectors
            .iter()
            .find(|v| v.name.eq_ignore_ascii_case(name))
    }
}

/// All plots of a completed run, in raw file order.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ResultSet {
    /// Plots.
    pub plots: Vec<PlotData>,
}

impl ResultSet {
    /// Gives the vectors that hold the readings of `meters` the names under which they are
    /// shown, in every plot and in its scale, and takes out the signals of the inside of a
    /// meter. Names are compared ignoring ASCII case.
    pub fn name_readings(&mut self, meters: &[MeterReading]) {
        for plot in &mut self.plots {
            let internal = |name: &str| meters.iter().any(|m| m.is_internal(name));
            plot.vectors.retain(|v| !internal(&v.name));
            // An operating point stores its first signal as the scale.
            if plot.is_operating_point() && internal(&plot.scale.name) && !plot.vectors.is_empty() {
                plot.scale = plot.vectors.remove(0);
            }
            for vector in std::iter::once(&mut plot.scale).chain(&mut plot.vectors) {
                if let Some(meter) = meters
                    .iter()
                    .find(|m| m.raw_vector.eq_ignore_ascii_case(&vector.name))
                {
                    vector.name.clone_from(&meter.signal);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{AnalysisKind, Complex64, PlotData, Quantity, Vector, VectorData};

    #[test]
    fn the_plot_of_the_fft_command_is_a_spectrum() {
        // ngspice names the plot of `fft` and `spec` "Spectrum".
        assert_eq!(
            AnalysisKind::from_plot_name("Spectrum"),
            AnalysisKind::Spectrum
        );
        assert!(AnalysisKind::Spectrum.is_frequency_domain());
        assert!(AnalysisKind::Ac.is_frequency_domain());
        assert!(!AnalysisKind::Transient.is_frequency_domain());
    }

    #[test]
    fn one_point_or_an_op_analysis_is_an_operating_point() {
        let plot = |analysis, points: usize| PlotData {
            name: "p".into(),
            analysis,
            scale: Vector {
                name: "time".into(),
                quantity: Quantity::Time,
                data: VectorData::Real(vec![0.0; points]),
            },
            vectors: Vec::new(),
        };
        assert!(plot(AnalysisKind::Op, 3).is_operating_point());
        assert!(plot(AnalysisKind::Transient, 1).is_operating_point());
        assert!(!plot(AnalysisKind::Transient, 2).is_operating_point());
    }

    const fn c(re: f64, im: f64) -> Complex64 {
        Complex64::new(re, im)
    }

    /// Within 1e-12 of the magnitude of `expected` (analytical values).
    fn close(value: Complex64, expected: Complex64) {
        let tolerance = 1e-12 * expected.abs().max(f64::MIN_POSITIVE);
        assert!(
            (value.re - expected.re).abs() <= tolerance
                && (value.im - expected.im).abs() <= tolerance,
            "{value:?} != {expected:?}"
        );
    }

    #[test]
    fn complex_arithmetic() {
        close(c(1.0, 2.0) + c(3.0, -5.0), c(4.0, -3.0));
        close(c(1.0, 2.0) - c(3.0, -5.0), c(-2.0, 7.0));
        close(c(1.0, 2.0) * c(3.0, -5.0), c(13.0, 1.0));
        close(c(13.0, 1.0) / c(3.0, -5.0), c(1.0, 2.0));
        close(c(0.0, 1.0) / c(0.0, 2.0), c(0.5, 0.0));
        close(-c(1.0, -2.0), c(-1.0, 2.0));
    }

    #[test]
    fn division_keeps_its_accuracy_far_from_one() {
        // The square of the divisor would underflow or overflow.
        close(c(1e-200, 0.0) / c(1e-200, 1e-200), c(0.5, -0.5));
        close(c(1e200, 1e200) / c(1e200, 0.0), c(1.0, 1.0));
    }

    #[test]
    fn division_by_zero_is_not_finite() {
        let q = c(1.0, 1.0) / c(0.0, 0.0);
        assert!(!q.re.is_finite() && !q.im.is_finite(), "{q:?}");
    }
}
