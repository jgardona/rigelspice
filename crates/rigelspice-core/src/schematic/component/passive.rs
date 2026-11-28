//! Parameters of the passive elements and switches.

use crate::units::Value;

use super::{FieldKind, ParamMeta};

param_struct! {
    /// Resistor parameters.
    ResistorParams {
        r: "r", "Resistance", "1k", true, "resistance in ohms";
        tc1: "tc1", "TC1", "", false, "first-order temperature coefficient (optional)";
        tc2: "tc2", "TC2", "", false, "second-order temperature coefficient (optional)";
    }
}

param_struct! {
    /// Capacitor parameters.
    CapacitorParams {
        c: "c", "Capacitance", "1u", true, "capacitance in farads";
        ic: "ic", "IC", "", false, "initial voltage, used with UIC (optional)";
    }
}

param_struct! {
    /// Inductor parameters.
    InductorParams {
        l: "l", "Inductance", "1m", true, "inductance in henries";
        ic: "ic", "IC", "", false, "initial current, used with UIC (optional)";
    }
}

param_struct! {
    /// Voltage-controlled switch parameters (model `SW`).
    VoltageSwitchParams {
        ron: "ron", "Ron", "1", true, "on resistance in ohms";
        roff: "roff", "Roff", "1meg", true, "off resistance in ohms";
        vt: "vt", "Vt", "0.5", true, "threshold voltage in volts";
        vh: "vh", "Vh", "0", true, "hysteresis voltage in volts";
    }
}

param_struct! {
    /// Current-controlled switch parameters (model `CSW`).
    CurrentSwitchParams {
        control: "control", "Control source", "", true, "designator of the voltage source whose current controls the switch", ControlSource;
        ron: "ron", "Ron", "1", true, "on resistance in ohms";
        roff: "roff", "Roff", "1meg", true, "off resistance in ohms";
        it: "it", "It", "1m", true, "threshold current in amperes";
        ih: "ih", "Ih", "0", true, "hysteresis current in amperes";
    }
}

/// Initial state of a switch.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum SwitchState {
    /// The switch starts closed.
    On,
    /// The switch starts open.
    #[default]
    Off,
}

impl SwitchState {
    /// The ngspice keyword (`ON` or `OFF`).
    pub fn keyword(self) -> &'static str {
        match self {
            SwitchState::On => "ON",
            SwitchState::Off => "OFF",
        }
    }
}
