//! Simulation result data read from ngspice raw files.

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
    /// Any other plot, with its ngspice plot name.
    Other(String),
}

impl AnalysisKind {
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
