//! Linear controlled sources and the ideal op-amp (feature 002, FR-014 and FR-015).

use crate::schematic::Designator;
use crate::units::Value;

use super::{FieldKind, ParamMeta};

param_struct! {
    /// Voltage-controlled voltage source parameters.
    VcvsParams {
        gain: "gain", "Voltage gain", "1", true, "output voltage per volt across the control pins";
    }
}

param_struct! {
    /// Voltage-controlled current source parameters.
    VccsParams {
        gain: "gain", "Transconductance", "1m", true, "output current per volt across the control pins, in siemens";
    }
}

param_struct! {
    /// Gain of the current-controlled current source.
    CurrentGain {
        gain: "gain", "Current gain", "1", true, "output current per ampere through the control pins";
    }
}

param_struct! {
    /// Gain of the current-controlled voltage source.
    Transresistance {
        gain: "gain", "Transresistance", "1k", true, "output voltage per ampere through the control pins, in ohms";
    }
}

/// Parameters of a current-controlled source. The control current flows through its two control
/// pins, where the netlist holds a zero-volt sense source.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SensedParams<G> {
    /// The gain.
    pub gain: G,
    /// Name of the sense source kept from an imported netlist; `None` for the automatic name
    /// `V_<designator>`.
    pub sense: Option<Designator>,
}

param_struct! {
    /// Ideal op-amp parameters.
    OpAmpParams {
        gain: "gain", "Open-loop gain", "100k", true, "open-loop voltage gain";
        input_resistance: "rin", "Input resistance", "10meg", true, "resistance between the inputs in ohms";
        output_resistance: "rout", "Output resistance", "10", true, "series output resistance in ohms";
    }
}
