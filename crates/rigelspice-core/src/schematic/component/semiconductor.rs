//! Diodes and transistors: their device models and parameters (feature 002, FR-009 to FR-013).

use std::fmt;
use std::sync::Arc;

use crate::schematic::NameError;
use crate::units::Value;

use super::{FieldKind, LibraryPart, ParamMeta, ParamSet};

/// The name of a device model defined outside the component, in a text block or a library file.
///
/// Invariant: not empty, without whitespace or any of `( ) = , { } ;`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModelName(String);

impl ModelName {
    /// Validates a model name. Surrounding whitespace is removed.
    ///
    /// # Errors
    ///
    /// Returns [`NameError::InvalidModelName`].
    pub fn new(text: &str) -> Result<Self, NameError> {
        let text = text.trim();
        let forbidden = |c: char| c.is_whitespace() || "()=,{};".contains(c);
        if text.is_empty() || text.contains(forbidden) {
            return Err(NameError::InvalidModelName(text.to_owned()));
        }
        Ok(Self(text.to_owned()))
    }

    /// The name as typed.
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Compares ignoring ASCII case, as ngspice does.
    pub fn eq_ignore_case(&self, other: &str) -> bool {
        self.0.eq_ignore_ascii_case(other)
    }
}

impl fmt::Display for ModelName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// The electrical model of a semiconductor component.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DeviceModel<P> {
    /// Parameters owned by the component; RigelSpice writes the `.model` line.
    Builtin(P),
    /// A model defined elsewhere, referred to by name.
    External(ModelName),
    /// A part of the model library, which the component keeps with its definition.
    Library(Arc<LibraryPart>),
}

impl<P: Default> Default for DeviceModel<P> {
    fn default() -> Self {
        Self::Builtin(P::default())
    }
}

impl<P: ParamSet> DeviceModel<P> {
    /// The name of an external model.
    pub fn external(&self) -> Option<&ModelName> {
        match self {
            Self::Builtin(_) | Self::Library(_) => None,
            Self::External(name) => Some(name),
        }
    }

    /// The library part.
    pub fn library_part(&self) -> Option<&Arc<LibraryPart>> {
        match self {
            Self::Builtin(_) | Self::External(_) => None,
            Self::Library(part) => Some(part),
        }
    }

    /// Metadata of the editable model fields; only a built-in model has them.
    pub fn meta(&self) -> &'static [ParamMeta] {
        match self {
            Self::Builtin(_) => P::param_meta(),
            Self::External(_) | Self::Library(_) => &[],
        }
    }

    /// Values in the order of [`Self::meta`].
    pub fn values(&self) -> Vec<&Value> {
        match self {
            Self::Builtin(p) => p.param_values(),
            Self::External(_) | Self::Library(_) => Vec::new(),
        }
    }

    /// Mutable values in the order of [`Self::meta`].
    pub fn values_mut(&mut self) -> Vec<&mut Value> {
        match self {
            Self::Builtin(p) => p.param_values_mut(),
            Self::External(_) | Self::Library(_) => Vec::new(),
        }
    }

    /// Chooses an external model, or returns from an external model or a library part to
    /// `builtin`. A built-in model stays as it is when `name` is `None`.
    pub(super) fn choose(&mut self, name: Option<ModelName>, builtin: Self) {
        match name {
            Some(name) => *self = Self::External(name),
            None if !matches!(self, Self::Builtin(_)) => *self = builtin,
            None => {}
        }
    }
}

param_struct! {
    /// Built-in model of the general-purpose diode, the Schottky diode and the LED.
    DiodeParams {
        saturation: "is", "IS", "10f", false, "saturation current in amperes";
        resistance: "rs", "RS", "0", false, "series resistance in ohms";
        emission: "n", "N", "1", false, "emission coefficient";
        capacitance: "cjo", "CJO", "0", false, "zero-bias junction capacitance in farads";
        transit: "tt", "TT", "0", false, "transit time in seconds";
    }
}

impl DiodeParams {
    fn with(saturation: &str, resistance: &str, emission: &str) -> Self {
        Self {
            saturation: Value::new(saturation),
            resistance: Value::new(resistance),
            emission: Value::new(emission),
            ..Self::default()
        }
    }

    /// Generic Schottky diode: about 0.25 V forward at 10 mA.
    pub fn schottky() -> Self {
        Self::with("1u", "0.5", "1.05")
    }

    /// Generic light-emitting diode: about 2.2 V forward at 10 mA.
    pub fn led() -> Self {
        Self::with("1e-20", "2", "2")
    }
}

param_struct! {
    /// Built-in model of the Zener diode.
    ZenerParams {
        saturation: "is", "IS", "10f", false, "saturation current in amperes";
        resistance: "rs", "RS", "0", false, "series resistance in ohms";
        emission: "n", "N", "1", false, "emission coefficient";
        capacitance: "cjo", "CJO", "0", false, "zero-bias junction capacitance in farads";
        transit: "tt", "TT", "0", false, "transit time in seconds";
        breakdown: "bv", "BV", "5.1", false, "reverse breakdown voltage in volts";
        breakdown_current: "ibv", "IBV", "1m", false, "current at the breakdown voltage in amperes";
    }
}

param_struct! {
    /// Built-in model of the junction field-effect transistors (the parameters of the Qucs-S
    /// `jfet` that ngspice understands, `../qucs_s/qucs/components/jfet.cpp`).
    JfetParams {
        vto: "vto", "VTO", "-2", false, "threshold voltage in volts";
        beta: "beta", "BETA", "100u", false, "transconductance coefficient in A/V^2";
        lambda: "lambda", "LAMBDA", "0", false, "channel-length modulation in 1/V";
        rd: "rd", "RD", "0", false, "drain resistance in ohms";
        rs: "rs", "RS", "0", false, "source resistance in ohms";
        saturation: "is", "IS", "10f", false, "gate junction saturation current in amperes";
        cgs: "cgs", "CGS", "0", false, "zero-bias gate-source capacitance in farads";
        cgd: "cgd", "CGD", "0", false, "zero-bias gate-drain capacitance in farads";
        pb: "pb", "PB", "1", false, "gate junction potential in volts";
        fc: "fc", "FC", "0.5", false, "forward-bias depletion capacitance coefficient";
    }
}

param_struct! {
    /// Built-in model of the bipolar transistors.
    BjtParams {
        saturation: "is", "IS", "10f", false, "transport saturation current in amperes";
        forward_gain: "bf", "BF", "100", false, "ideal forward current gain";
        reverse_gain: "br", "BR", "1", false, "ideal reverse current gain";
        early: "vaf", "VAF", "", false, "forward Early voltage in volts (optional)";
        emitter_capacitance: "cje", "CJE", "", false, "base-emitter capacitance in farads (optional)";
        collector_capacitance: "cjc", "CJC", "", false, "base-collector capacitance in farads (optional)";
        transit: "tf", "TF", "", false, "forward transit time in seconds (optional)";
    }
}

param_struct! {
    /// Built-in level 1 model of the MOS transistors. The defaults are those of the N channel.
    MosModelParams {
        threshold: "vto", "VTO", "1", false, "threshold voltage in volts";
        transconductance: "kp", "KP", "200u", false, "transconductance parameter in A/V²";
        modulation: "lambda", "Lambda", "0", false, "channel-length modulation in 1/V";
    }
}

impl MosModelParams {
    /// Defaults of the P-channel transistor.
    pub fn pmos() -> Self {
        Self {
            threshold: Value::new("-1"),
            transconductance: Value::new("100u"),
            ..Self::default()
        }
    }
}

param_struct! {
    /// Geometry of one MOS transistor; it applies to built-in and external models.
    MosInstanceParams {
        width: "w", "Width", "10u", false, "channel width in meters";
        length: "l", "Length", "1u", false, "channel length in meters";
    }
}

/// Parameters of a MOS transistor.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MosfetParams {
    /// Geometry.
    pub instance: MosInstanceParams,
    /// Whether the bulk has its own terminal; otherwise it is connected to the source.
    pub bulk_exposed: bool,
    /// The model.
    pub model: DeviceModel<MosModelParams>,
}

impl MosfetParams {
    /// A transistor with the default geometry and the given built-in model.
    pub(super) fn new(model: MosModelParams) -> Self {
        Self {
            instance: MosInstanceParams::default(),
            bulk_exposed: false,
            model: DeviceModel::Builtin(model),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn model_names() {
        for text in ["1N4148", "d_D1", "bat54-x", "nch.1"] {
            assert!(ModelName::new(text).is_ok(), "{text}");
        }
        for text in ["", "  ", "a b", "a(1)", "x=1", "{m}", "a,b", "a;b"] {
            assert!(ModelName::new(text).is_err(), "{text}");
        }
        assert!(ModelName::new("Abc").unwrap().eq_ignore_case("aBC"));
    }

    #[test]
    fn choosing_models() {
        let mut m: DeviceModel<DiodeParams> = DeviceModel::default();
        let led = DeviceModel::Builtin(DiodeParams::led());
        m.choose(None, led.clone());
        assert_eq!(m, DeviceModel::default(), "built-in stays");
        m.choose(Some(ModelName::new("x").unwrap()), led.clone());
        assert!(m.meta().is_empty() && m.values().is_empty());
        m.choose(None, led.clone());
        assert_eq!(m, led);
    }
}
