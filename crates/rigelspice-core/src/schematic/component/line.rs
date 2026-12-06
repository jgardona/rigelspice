//! Parameters of the ideal transmission lines (feature 024), after the Qucs-S parts `tline` and
//! `tline_4port`.

use crate::units::Value;

use super::{FieldKind, ParamMeta};

param_struct! {
    /// An ideal transmission line. ngspice's `T` element is lossless, so `alpha` and `temp` are
    /// kept in the circuit but never written to the netlist.
    LineParams {
        z: "z", "Z0", "50", true, "characteristic impedance in ohms";
        length: "length", "Length", "1", true, "physical length in meters";
        alpha: "alpha", "Loss", "0", false, "loss in dB, kept but not simulated (the line is lossless)";
        temp: "temp", "Temp", "26.85", false, "temperature in degrees Celsius, kept but not simulated";
    }
}
