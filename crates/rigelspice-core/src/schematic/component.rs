//! Component kinds, their ngspice parameters with defaults (FR-010), and terminal layout.
//!
//! The parameter sets were checked against the Qucs-S component definitions in
//! `../qucs_s/qucs/components/{resistor,capacitor,inductor,volt_dc,volt_ac,switch,ground}.cpp`;
//! names and syntax follow the ngspice manual.

use crate::geometry::GridPoint;
use crate::units::Value;

/// The closed set of component kinds offered by the component bar.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ComponentKind {
    /// Resistor (`R`).
    Resistor,
    /// Capacitor (`C`).
    Capacitor,
    /// Inductor (`L`).
    Inductor,
    /// Independent DC voltage source (`V`).
    DcVoltageSource,
    /// Independent voltage source with AC small-signal and SIN transient specification (`V`).
    AcVoltageSource,
    /// Voltage-controlled switch (`S`).
    VoltageSwitch,
    /// Current-controlled switch (`W`).
    CurrentSwitch,
    /// Ground symbol; its terminal is node `0`.
    Ground,
}

impl ComponentKind {
    /// Every kind, in component bar order.
    pub const ALL: [ComponentKind; 8] = [
        ComponentKind::Resistor,
        ComponentKind::Capacitor,
        ComponentKind::Inductor,
        ComponentKind::DcVoltageSource,
        ComponentKind::AcVoltageSource,
        ComponentKind::VoltageSwitch,
        ComponentKind::CurrentSwitch,
        ComponentKind::Ground,
    ];

    /// Returns the ngspice element letter, or `None` for ground.
    pub fn letter(self) -> Option<char> {
        match self {
            ComponentKind::Resistor => Some('R'),
            ComponentKind::Capacitor => Some('C'),
            ComponentKind::Inductor => Some('L'),
            ComponentKind::DcVoltageSource | ComponentKind::AcVoltageSource => Some('V'),
            ComponentKind::VoltageSwitch => Some('S'),
            ComponentKind::CurrentSwitch => Some('W'),
            ComponentKind::Ground => None,
        }
    }

    /// Returns a human-readable name.
    pub fn display_name(self) -> &'static str {
        match self {
            ComponentKind::Resistor => "Resistor",
            ComponentKind::Capacitor => "Capacitor",
            ComponentKind::Inductor => "Inductor",
            ComponentKind::DcVoltageSource => "DC Voltage Source",
            ComponentKind::AcVoltageSource => "AC Voltage Source",
            ComponentKind::VoltageSwitch => "Voltage-Controlled Switch",
            ComponentKind::CurrentSwitch => "Current-Controlled Switch",
            ComponentKind::Ground => "Ground",
        }
    }

    /// Returns the terminals in netlist order with their symbol-local offsets.
    pub fn terminals(self) -> &'static [Terminal] {
        const TWO_H: [Terminal; 2] = [Terminal::new("p", -2, 0), Terminal::new("n", 2, 0)];
        const TWO_V: [Terminal; 2] = [Terminal::new("p", 0, -2), Terminal::new("n", 0, 2)];
        const SWITCH: [Terminal; 4] = [
            Terminal::new("p", -2, 0),
            Terminal::new("n", 2, 0),
            Terminal::new("cp", -2, 2),
            Terminal::new("cn", 2, 2),
        ];
        const GROUND: [Terminal; 1] = [Terminal::new("g", 0, 0)];
        match self {
            ComponentKind::Resistor | ComponentKind::Capacitor | ComponentKind::Inductor => &TWO_H,
            ComponentKind::DcVoltageSource | ComponentKind::AcVoltageSource => &TWO_V,
            ComponentKind::VoltageSwitch => &SWITCH,
            ComponentKind::CurrentSwitch => &TWO_H,
            ComponentKind::Ground => &GROUND,
        }
    }
}

/// A component terminal: its name and symbol-local offset.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Terminal {
    /// Terminal name (`p`, `n`, `cp`, `cn`, `g`).
    pub name: &'static str,
    /// Offset from the symbol origin before orientation is applied.
    pub offset: GridPoint,
}

impl Terminal {
    const fn new(name: &'static str, x: i32, y: i32) -> Self {
        Self {
            name,
            offset: GridPoint::new(x, y),
        }
    }
}

/// Metadata describing one editable parameter, used by the parameter popup (FR-012).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ParamMeta {
    /// ngspice parameter key (for example `r`, `tc1`, `vt`).
    pub key: &'static str,
    /// Short label shown in the popup.
    pub label: &'static str,
    /// One-line description shown as a tooltip.
    pub description: &'static str,
    /// Whether an empty value is rejected.
    pub required: bool,
}

macro_rules! param_struct {
    (
        $(#[$meta:meta])*
        $name:ident {
            $( $field:ident : $key:literal, $label:literal, $default:literal, $required:literal, $desc:literal; )*
        }
    ) => {
        $(#[$meta])*
        #[derive(Clone, Debug, PartialEq, Eq)]
        pub struct $name {
            $( #[doc = $desc] pub $field: Value, )*
        }

        impl Default for $name {
            fn default() -> Self {
                Self { $( $field: Value::new($default), )* }
            }
        }

        impl $name {
            /// Parameter metadata in display order.
            pub const META: &'static [ParamMeta] = &[
                $( ParamMeta { key: $key, label: $label, description: $desc, required: $required }, )*
            ];

            /// Parameter values in the order of [`Self::META`].
            pub fn values(&self) -> Vec<&Value> {
                vec![ $( &self.$field ),* ]
            }

            /// Mutable parameter values in the order of [`Self::META`].
            pub fn values_mut(&mut self) -> Vec<&mut Value> {
                vec![ $( &mut self.$field ),* ]
            }
        }
    };
}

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
    /// DC voltage source parameters.
    DcSourceParams {
        dc: "dc", "DC value", "1", true, "DC voltage in volts";
    }
}

param_struct! {
    /// AC voltage source parameters: DC offset, AC small-signal specification and SIN waveform.
    AcSourceParams {
        dc: "dc", "DC value", "0", true, "DC value for operating point and DC analysis";
        ac_mag: "ac_mag", "AC magnitude", "1", true, "small-signal AC magnitude";
        ac_phase: "ac_phase", "AC phase", "0", true, "small-signal AC phase in degrees";
        sin_offset: "sin_offset", "SIN offset", "0", true, "transient sine offset voltage";
        sin_ampl: "sin_ampl", "SIN amplitude", "1", true, "transient sine amplitude";
        sin_freq: "sin_freq", "SIN frequency", "1k", true, "transient sine frequency in hertz";
        sin_delay: "sin_delay", "SIN delay", "0", true, "transient sine delay in seconds";
        sin_damping: "sin_damping", "SIN damping", "0", true, "transient sine damping factor in 1/s";
        sin_phase: "sin_phase", "SIN phase", "0", true, "transient sine phase in degrees";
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
        control: "control", "Control source", "", true, "designator of the voltage source whose current controls the switch";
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

/// Parameters of a component, one variant per [`ComponentKind`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ComponentParams {
    /// Resistor parameters.
    Resistor(ResistorParams),
    /// Capacitor parameters.
    Capacitor(CapacitorParams),
    /// Inductor parameters.
    Inductor(InductorParams),
    /// DC source parameters.
    DcVoltageSource(DcSourceParams),
    /// AC source parameters.
    AcVoltageSource(AcSourceParams),
    /// Voltage switch parameters and initial state.
    VoltageSwitch(VoltageSwitchParams, SwitchState),
    /// Current switch parameters and initial state.
    CurrentSwitch(CurrentSwitchParams, SwitchState),
    /// Ground has no parameters.
    Ground,
}

impl ComponentParams {
    /// Returns the default parameters for `kind` (FR-010).
    pub fn defaults(kind: ComponentKind) -> Self {
        match kind {
            ComponentKind::Resistor => Self::Resistor(ResistorParams::default()),
            ComponentKind::Capacitor => Self::Capacitor(CapacitorParams::default()),
            ComponentKind::Inductor => Self::Inductor(InductorParams::default()),
            ComponentKind::DcVoltageSource => Self::DcVoltageSource(DcSourceParams::default()),
            ComponentKind::AcVoltageSource => Self::AcVoltageSource(AcSourceParams::default()),
            ComponentKind::VoltageSwitch => {
                Self::VoltageSwitch(VoltageSwitchParams::default(), SwitchState::Off)
            }
            ComponentKind::CurrentSwitch => {
                Self::CurrentSwitch(CurrentSwitchParams::default(), SwitchState::Off)
            }
            ComponentKind::Ground => Self::Ground,
        }
    }

    /// Returns the kind these parameters belong to.
    pub fn kind(&self) -> ComponentKind {
        match self {
            Self::Resistor(_) => ComponentKind::Resistor,
            Self::Capacitor(_) => ComponentKind::Capacitor,
            Self::Inductor(_) => ComponentKind::Inductor,
            Self::DcVoltageSource(_) => ComponentKind::DcVoltageSource,
            Self::AcVoltageSource(_) => ComponentKind::AcVoltageSource,
            Self::VoltageSwitch(..) => ComponentKind::VoltageSwitch,
            Self::CurrentSwitch(..) => ComponentKind::CurrentSwitch,
            Self::Ground => ComponentKind::Ground,
        }
    }

    /// Parameter metadata in display order.
    pub fn meta(&self) -> &'static [ParamMeta] {
        match self {
            Self::Resistor(_) => ResistorParams::META,
            Self::Capacitor(_) => CapacitorParams::META,
            Self::Inductor(_) => InductorParams::META,
            Self::DcVoltageSource(_) => DcSourceParams::META,
            Self::AcVoltageSource(_) => AcSourceParams::META,
            Self::VoltageSwitch(..) => VoltageSwitchParams::META,
            Self::CurrentSwitch(..) => CurrentSwitchParams::META,
            Self::Ground => &[],
        }
    }

    /// Parameter values in the order of [`Self::meta`].
    pub fn values(&self) -> Vec<&Value> {
        match self {
            Self::Resistor(p) => p.values(),
            Self::Capacitor(p) => p.values(),
            Self::Inductor(p) => p.values(),
            Self::DcVoltageSource(p) => p.values(),
            Self::AcVoltageSource(p) => p.values(),
            Self::VoltageSwitch(p, _) => p.values(),
            Self::CurrentSwitch(p, _) => p.values(),
            Self::Ground => Vec::new(),
        }
    }

    /// Mutable parameter values in the order of [`Self::meta`].
    pub fn values_mut(&mut self) -> Vec<&mut Value> {
        match self {
            Self::Resistor(p) => p.values_mut(),
            Self::Capacitor(p) => p.values_mut(),
            Self::Inductor(p) => p.values_mut(),
            Self::DcVoltageSource(p) => p.values_mut(),
            Self::AcVoltageSource(p) => p.values_mut(),
            Self::VoltageSwitch(p, _) => p.values_mut(),
            Self::CurrentSwitch(p, _) => p.values_mut(),
            Self::Ground => Vec::new(),
        }
    }

    /// Returns the value of the parameter with `key`, if the kind has it.
    pub fn get(&self, key: &str) -> Option<&Value> {
        self.meta()
            .iter()
            .position(|m| m.key == key)
            .and_then(|i| self.values().into_iter().nth(i))
    }

    /// Sets the parameter with `key`. Returns `false` when the kind has no such parameter.
    pub fn set(&mut self, key: &str, value: Value) -> bool {
        let Some(index) = self.meta().iter().position(|m| m.key == key) else {
            return false;
        };
        match self.values_mut().into_iter().nth(index) {
            Some(slot) => {
                *slot = value;
                true
            }
            None => false,
        }
    }

    /// Returns the initial switch state for switches, `None` otherwise.
    pub fn switch_state(&self) -> Option<SwitchState> {
        match self {
            Self::VoltageSwitch(_, s) | Self::CurrentSwitch(_, s) => Some(*s),
            _ => None,
        }
    }

    /// Sets the initial switch state. Has no effect on non-switch kinds.
    pub fn set_switch_state(&mut self, state: SwitchState) {
        if let Self::VoltageSwitch(_, s) | Self::CurrentSwitch(_, s) = self {
            *s = state;
        }
    }

    /// Short text shown next to the symbol (FR-011).
    pub fn main_value(&self) -> String {
        match self {
            Self::Resistor(p) => p.r.to_string(),
            Self::Capacitor(p) => p.c.to_string(),
            Self::Inductor(p) => p.l.to_string(),
            Self::DcVoltageSource(p) => format!("DC {}", p.dc),
            Self::AcVoltageSource(p) => format!(
                "AC {} SIN({} {} {})",
                p.ac_mag, p.sin_offset, p.sin_ampl, p.sin_freq
            ),
            Self::VoltageSwitch(p, s) => format!("Vt={} {}", p.vt, s.keyword()),
            Self::CurrentSwitch(p, s) => format!("{} It={} {}", p.control, p.it, s.keyword()),
            Self::Ground => String::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_match_fr_010() {
        let r = ComponentParams::defaults(ComponentKind::Resistor);
        assert_eq!(r.get("r").unwrap().as_str(), "1k");
        assert!(r.get("tc1").unwrap().is_empty());
        let c = ComponentParams::defaults(ComponentKind::Capacitor);
        assert_eq!(c.get("c").unwrap().as_str(), "1u");
        let l = ComponentParams::defaults(ComponentKind::Inductor);
        assert_eq!(l.get("l").unwrap().as_str(), "1m");
        let dc = ComponentParams::defaults(ComponentKind::DcVoltageSource);
        assert_eq!(dc.get("dc").unwrap().as_str(), "1");
        let ac = ComponentParams::defaults(ComponentKind::AcVoltageSource);
        for (k, v) in [
            ("dc", "0"),
            ("ac_mag", "1"),
            ("ac_phase", "0"),
            ("sin_offset", "0"),
            ("sin_ampl", "1"),
            ("sin_freq", "1k"),
            ("sin_delay", "0"),
            ("sin_damping", "0"),
            ("sin_phase", "0"),
        ] {
            assert_eq!(ac.get(k).unwrap().as_str(), v, "{k}");
        }
        let s = ComponentParams::defaults(ComponentKind::VoltageSwitch);
        for (k, v) in [("ron", "1"), ("roff", "1meg"), ("vt", "0.5"), ("vh", "0")] {
            assert_eq!(s.get(k).unwrap().as_str(), v, "{k}");
        }
        assert_eq!(s.switch_state(), Some(SwitchState::Off));
        let w = ComponentParams::defaults(ComponentKind::CurrentSwitch);
        for (k, v) in [
            ("ron", "1"),
            ("roff", "1meg"),
            ("it", "1m"),
            ("ih", "0"),
            ("control", ""),
        ] {
            assert_eq!(w.get(k).unwrap().as_str(), v, "{k}");
        }
        assert_eq!(
            ComponentParams::defaults(ComponentKind::Ground)
                .meta()
                .len(),
            0
        );
    }

    #[test]
    fn terminal_counts() {
        for kind in ComponentKind::ALL {
            let expected = match kind {
                ComponentKind::VoltageSwitch => 4,
                ComponentKind::Ground => 1,
                _ => 2,
            };
            assert_eq!(kind.terminals().len(), expected, "{kind:?}");
        }
    }

    #[test]
    fn set_and_get_by_key() {
        let mut p = ComponentParams::defaults(ComponentKind::Resistor);
        assert!(p.set("r", Value::new("2k")));
        assert_eq!(p.get("r").unwrap().as_str(), "2k");
        assert!(!p.set("nope", Value::new("1")));
        assert_eq!(p.kind(), ComponentKind::Resistor);
    }
}
