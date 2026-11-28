//! Parameters of the independent sources.

use crate::units::Value;

use super::{FieldKind, ParamMeta};

param_struct! {
    /// DC voltage and current source parameters.
    DcSourceParams {
        dc: "dc", "DC value", "1", true, "DC value in volts or amperes";
    }
}

impl DcSourceParams {
    /// Defaults of the current source.
    pub fn current() -> Self {
        Self {
            dc: Value::new("1m"),
        }
    }
}

param_struct! {
    /// AC voltage and current source parameters: DC offset, AC small-signal specification and
    /// SIN waveform.
    AcSourceParams {
        dc: "dc", "DC value", "0", true, "DC value for operating point and DC analysis";
        ac_mag: "ac_mag", "AC magnitude", "1", true, "small-signal AC magnitude";
        ac_phase: "ac_phase", "AC phase", "0", true, "small-signal AC phase in degrees";
        sin_offset: "sin_offset", "SIN offset", "0", true, "transient sine offset";
        sin_ampl: "sin_ampl", "SIN amplitude", "1", true, "transient sine amplitude";
        sin_freq: "sin_freq", "SIN frequency", "1k", true, "transient sine frequency in hertz";
        sin_delay: "sin_delay", "SIN delay", "0", true, "transient sine delay in seconds";
        sin_damping: "sin_damping", "SIN damping", "0", true, "transient sine damping factor in 1/s";
        sin_phase: "sin_phase", "SIN phase", "0", true, "transient sine phase in degrees";
    }
}

impl AcSourceParams {
    /// Defaults of the current source.
    pub fn current() -> Self {
        Self {
            sin_ampl: Value::new("1m"),
            ..Self::default()
        }
    }
}

param_struct! {
    /// Pulse voltage and current source parameters. The defaults are those of the voltage
    /// source. Each of `td` to `per` may be empty only when all later ones are empty too.
    PulseParams {
        initial: "v1", "Initial value", "0", true, "value before the first pulse";
        pulsed: "v2", "Pulsed value", "5", true, "value during the pulse";
        delay: "td", "Delay", "0", false, "delay before the first pulse in seconds";
        rise: "tr", "Rise time", "1n", false, "rise time in seconds";
        fall: "tf", "Fall time", "1n", false, "fall time in seconds";
        width: "pw", "Pulse width", "500u", false, "width of the pulse in seconds";
        period: "per", "Period", "1m", false, "period in seconds";
        dc: "dc", "DC value", "", false, "DC value for operating point and DC analysis (optional)";
        ac_mag: "ac_mag", "AC magnitude", "", false, "small-signal AC magnitude (optional)";
        ac_phase: "ac_phase", "AC phase", "", false, "small-signal AC phase in degrees (optional)";
    }
}

impl PulseParams {
    /// Defaults of the current source.
    pub fn current() -> Self {
        Self {
            pulsed: Value::new("1m"),
            ..Self::default()
        }
    }
}

/// One time and value pair of a piecewise-linear source.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PwlPoint {
    /// Time in seconds.
    pub time: Value,
    /// Value of the source at that time.
    pub value: Value,
}

impl PwlPoint {
    /// A point from the texts of its time and value.
    pub fn new(time: &str, value: &str) -> Self {
        Self {
            time: Value::new(time),
            value: Value::new(value),
        }
    }
}

param_struct! {
    /// The optional DC and AC specification of a piecewise-linear source.
    PwlSpecParams {
        dc: "dc", "DC value", "", false, "DC value for operating point and DC analysis (optional)";
        ac_mag: "ac_mag", "AC magnitude", "", false, "small-signal AC magnitude (optional)";
        ac_phase: "ac_phase", "AC phase", "", false, "small-signal AC phase in degrees (optional)";
    }
}

/// Piecewise-linear voltage and current source parameters.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PwlParams {
    /// The waveform, at least two points with increasing times.
    pub points: Vec<PwlPoint>,
    /// The optional DC and AC specification.
    pub spec: PwlSpecParams,
}

impl PwlParams {
    /// A ramp from 0 at time 0 to `end` at 1 ms.
    pub fn ramp_to(end: &str) -> Self {
        Self {
            points: vec![PwlPoint::new("0", "0"), PwlPoint::new("1m", end)],
            spec: PwlSpecParams::default(),
        }
    }
}

param_struct! {
    /// Behavioral voltage and current source parameters.
    BehavioralParams {
        expr: "expr", "Expression", "0", true, "ngspice expression for the output, for example v(a)*v(b)", Expression;
    }
}
