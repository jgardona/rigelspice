//! Component kinds, their ngspice parameters with defaults (FR-010), and terminal layout.
//!
//! The parameter sets were checked against the Qucs-S component definitions in
//! `../qucs_s/qucs/components/{resistor,capacitor,inductor,volt_dc,volt_ac,switch,ground}.cpp`;
//! names and syntax follow the ngspice manual.

use std::borrow::Cow;
use std::sync::Arc;

use crate::geometry::GridPoint;
use crate::schematic::Designator;
use crate::units::Value;

/// The closed set of component kinds offered by the component bar.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ComponentKind {
    /// Resistor (`R`).
    Resistor,
    /// Capacitor (`C`).
    Capacitor,
    /// Polarized capacitor (`C`): drawn with a curved plate and a `+` at pin 1, and written as
    /// the same element line as a plain capacitor.
    PolarizedCapacitor,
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
    /// Chassis ground symbol; electrically the same node `0` as `Ground`.
    ChassisGround,
    /// Digital ground symbol; electrically the same node `0` as `Ground`.
    DigitalGround,
    /// General-purpose diode (`D`).
    Diode,
    /// Zener diode (`D`).
    ZenerDiode,
    /// Schottky diode (`D`).
    SchottkyDiode,
    /// Light-emitting diode (`D`).
    Led,
    /// NPN bipolar transistor (`Q`).
    Npn,
    /// PNP bipolar transistor (`Q`).
    Pnp,
    /// N-channel MOS transistor (`M`).
    Nmos,
    /// P-channel MOS transistor (`M`).
    Pmos,
    /// Pulse voltage source (`V`).
    PulseVoltageSource,
    /// Piecewise-linear voltage source (`V`).
    PwlVoltageSource,
    /// Independent DC current source (`I`).
    DcCurrentSource,
    /// Independent current source with AC and SIN specifications (`I`).
    AcCurrentSource,
    /// Pulse current source (`I`).
    PulseCurrentSource,
    /// Piecewise-linear current source (`I`).
    PwlCurrentSource,
    /// Voltage-controlled voltage source (`E`).
    Vcvs,
    /// Voltage-controlled current source (`G`).
    Vccs,
    /// Current-controlled current source (`F`).
    Cccs,
    /// Current-controlled voltage source (`H`).
    Ccvs,
    /// Ideal op-amp (`X`).
    OpAmp,
    /// Behavioral voltage source (`B`).
    BehavioralVoltageSource,
    /// Behavioral current source (`B`).
    BehavioralCurrentSource,
    /// Voltmeter (`VM`): reads the voltage between its pins.
    Voltmeter,
    /// Ammeter (`AM`): reads the current from its first pin to its second.
    Ammeter,
    /// SPICE library device (`X`): a part of a model file.
    SpiceLibrary,
    /// SPICE netlist file as one block (`X`).
    SpiceNetlist,
    /// SPICE generic device (`GD`): any element letter.
    SpiceGeneric,
    /// XSPICE generic device (`A`).
    XspiceGeneric,
    /// Ideal transformer (`X`, the `rigel_xfmr` subcircuit).
    Transformer,
    /// Ideal symmetrical transformer with two secondary windings (`X`).
    SymmetricTransformer,
    /// Two mutually coupled inductors (`K`).
    MutualInductors,
    /// Three mutually coupled inductors (`K`).
    MutualInductors3,
    /// N-channel junction field-effect transistor (`J`).
    Njfet,
    /// P-channel junction field-effect transistor (`J`).
    Pjfet,
    /// Ideal transmission line with two terminals (`T`).
    TransmissionLine,
    /// Ideal transmission line with four terminals (`T`).
    TransmissionLine4,
}

impl ComponentKind {
    /// Every kind, in component bar order.
    pub const ALL: [ComponentKind; 46] = [
        ComponentKind::Resistor,
        ComponentKind::Capacitor,
        ComponentKind::PolarizedCapacitor,
        ComponentKind::Inductor,
        ComponentKind::DcVoltageSource,
        ComponentKind::AcVoltageSource,
        ComponentKind::VoltageSwitch,
        ComponentKind::CurrentSwitch,
        ComponentKind::Ground,
        ComponentKind::ChassisGround,
        ComponentKind::DigitalGround,
        ComponentKind::Diode,
        ComponentKind::ZenerDiode,
        ComponentKind::SchottkyDiode,
        ComponentKind::Led,
        ComponentKind::Npn,
        ComponentKind::Pnp,
        ComponentKind::Nmos,
        ComponentKind::Pmos,
        ComponentKind::PulseVoltageSource,
        ComponentKind::PwlVoltageSource,
        ComponentKind::DcCurrentSource,
        ComponentKind::AcCurrentSource,
        ComponentKind::PulseCurrentSource,
        ComponentKind::PwlCurrentSource,
        ComponentKind::Vcvs,
        ComponentKind::Vccs,
        ComponentKind::Cccs,
        ComponentKind::Ccvs,
        ComponentKind::OpAmp,
        ComponentKind::BehavioralVoltageSource,
        ComponentKind::BehavioralCurrentSource,
        ComponentKind::Voltmeter,
        ComponentKind::Ammeter,
        ComponentKind::SpiceLibrary,
        ComponentKind::SpiceNetlist,
        ComponentKind::SpiceGeneric,
        ComponentKind::XspiceGeneric,
        ComponentKind::Transformer,
        ComponentKind::SymmetricTransformer,
        ComponentKind::MutualInductors,
        ComponentKind::MutualInductors3,
        ComponentKind::Njfet,
        ComponentKind::Pjfet,
        ComponentKind::TransmissionLine,
        ComponentKind::TransmissionLine4,
    ];

    /// The text that starts the designators of this kind: the element letter, or `VM` and `AM`
    /// for the meters; `None` for ground.
    pub fn prefix(self) -> Option<&'static str> {
        const LETTERS: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZ";
        match self {
            ComponentKind::Voltmeter => Some("VM"),
            ComponentKind::Ammeter => Some("AM"),
            // Its element letter is chosen by the user and written before this name.
            ComponentKind::SpiceGeneric => Some("GD"),
            _ => {
                let letter = self.letter()?;
                let at = LETTERS.find(letter)?;
                LETTERS.get(at..=at)
            }
        }
    }

    /// Whether a file with this kind needs format version 8: a polarized capacitor, which
    /// earlier versions would show as a plain one.
    pub fn needs_format_8(self) -> bool {
        self == ComponentKind::PolarizedCapacitor
    }

    /// Whether this is one of the parts of feature 024, which only file format version 7 can
    /// hold: a transformer, mutual inductors, a JFET or a transmission line.
    pub fn needs_format_7(self) -> bool {
        matches!(
            self,
            ComponentKind::Transformer
                | ComponentKind::SymmetricTransformer
                | ComponentKind::MutualInductors
                | ComponentKind::MutualInductors3
                | ComponentKind::Njfet
                | ComponentKind::Pjfet
                | ComponentKind::TransmissionLine
                | ComponentKind::TransmissionLine4
        )
    }

    /// Whether this is a voltmeter or an ammeter.
    pub fn is_meter(self) -> bool {
        matches!(self, ComponentKind::Voltmeter | ComponentKind::Ammeter)
    }

    /// Whether the behavior comes from a model file or from typed entries.
    pub fn is_file_component(self) -> bool {
        matches!(
            self,
            ComponentKind::SpiceLibrary
                | ComponentKind::SpiceNetlist
                | ComponentKind::SpiceGeneric
                | ComponentKind::XspiceGeneric
        )
    }

    /// Returns the ngspice element letter, or `None` for ground and the meters, which no other
    /// element can refer to.
    pub fn letter(self) -> Option<char> {
        match self {
            ComponentKind::Resistor => Some('R'),
            ComponentKind::Capacitor | ComponentKind::PolarizedCapacitor => Some('C'),
            ComponentKind::Inductor => Some('L'),
            ComponentKind::DcVoltageSource
            | ComponentKind::AcVoltageSource
            | ComponentKind::PulseVoltageSource
            | ComponentKind::PwlVoltageSource => Some('V'),
            ComponentKind::DcCurrentSource
            | ComponentKind::AcCurrentSource
            | ComponentKind::PulseCurrentSource
            | ComponentKind::PwlCurrentSource => Some('I'),
            ComponentKind::Vcvs => Some('E'),
            ComponentKind::Vccs => Some('G'),
            ComponentKind::Cccs => Some('F'),
            ComponentKind::Ccvs => Some('H'),
            ComponentKind::OpAmp | ComponentKind::SpiceLibrary | ComponentKind::SpiceNetlist => {
                Some('X')
            }
            ComponentKind::SpiceGeneric => Some('G'),
            ComponentKind::XspiceGeneric => Some('A'),
            ComponentKind::BehavioralVoltageSource | ComponentKind::BehavioralCurrentSource => {
                Some('B')
            }
            ComponentKind::VoltageSwitch => Some('S'),
            ComponentKind::CurrentSwitch => Some('W'),
            ComponentKind::Ground
            | ComponentKind::ChassisGround
            | ComponentKind::DigitalGround
            | ComponentKind::Voltmeter
            | ComponentKind::Ammeter => None,
            ComponentKind::Diode
            | ComponentKind::ZenerDiode
            | ComponentKind::SchottkyDiode
            | ComponentKind::Led => Some('D'),
            ComponentKind::Npn | ComponentKind::Pnp => Some('Q'),
            ComponentKind::Nmos | ComponentKind::Pmos => Some('M'),
            ComponentKind::Transformer | ComponentKind::SymmetricTransformer => Some('X'),
            ComponentKind::MutualInductors | ComponentKind::MutualInductors3 => Some('K'),
            ComponentKind::Njfet | ComponentKind::Pjfet => Some('J'),
            ComponentKind::TransmissionLine | ComponentKind::TransmissionLine4 => Some('T'),
        }
    }

    /// The symbol of the library parts that describe this kind, if there are any.
    pub fn part_symbol(self) -> Option<PartSymbol> {
        match self {
            ComponentKind::Diode => Some(PartSymbol::Diode),
            ComponentKind::ZenerDiode => Some(PartSymbol::Zener),
            ComponentKind::SchottkyDiode => Some(PartSymbol::Schottky),
            ComponentKind::Led => Some(PartSymbol::Led),
            ComponentKind::Npn => Some(PartSymbol::Npn),
            ComponentKind::Pnp => Some(PartSymbol::Pnp),
            ComponentKind::Nmos => Some(PartSymbol::Nmos),
            ComponentKind::Pmos => Some(PartSymbol::Pmos),
            // The JFET symbols exist, but the library has no JFET parts yet (task T028 of feature
            // 024), so the popup offers none.
            ComponentKind::Njfet | ComponentKind::Pjfet => None,
            ComponentKind::OpAmp => Some(PartSymbol::OpAmp),
            _ => None,
        }
    }

    /// Whether the parameter popup offers library parts for this kind.
    pub fn offers_library_parts(self) -> bool {
        self.part_symbol().is_some()
    }

    /// Whether this is a ground symbol of any kind: all of them are node `0`.
    pub fn is_ground(self) -> bool {
        matches!(
            self,
            ComponentKind::Ground | ComponentKind::ChassisGround | ComponentKind::DigitalGround
        )
    }

    /// Returns a human-readable name.
    pub fn display_name(self) -> &'static str {
        match self {
            ComponentKind::Resistor => "Resistor",
            ComponentKind::Capacitor => "Capacitor",
            ComponentKind::PolarizedCapacitor => "Polarized Capacitor",
            ComponentKind::Inductor => "Inductor",
            ComponentKind::DcVoltageSource => "DC Voltage Source",
            ComponentKind::AcVoltageSource => "AC Voltage Source",
            ComponentKind::VoltageSwitch => "Voltage-Controlled Switch",
            ComponentKind::CurrentSwitch => "Current-Controlled Switch",
            ComponentKind::Ground => "Ground",
            ComponentKind::ChassisGround => "Chassis Ground",
            ComponentKind::DigitalGround => "Digital Ground",
            ComponentKind::Diode => "Diode",
            ComponentKind::ZenerDiode => "Zener Diode",
            ComponentKind::SchottkyDiode => "Schottky Diode",
            ComponentKind::Led => "LED",
            ComponentKind::Npn => "NPN Transistor",
            ComponentKind::Pnp => "PNP Transistor",
            ComponentKind::Nmos => "N-Channel MOSFET",
            ComponentKind::Pmos => "P-Channel MOSFET",
            ComponentKind::PulseVoltageSource => "Pulse Voltage Source",
            ComponentKind::PwlVoltageSource => "PWL Voltage Source",
            ComponentKind::DcCurrentSource => "DC Current Source",
            ComponentKind::AcCurrentSource => "AC Current Source",
            ComponentKind::PulseCurrentSource => "Pulse Current Source",
            ComponentKind::PwlCurrentSource => "PWL Current Source",
            ComponentKind::Vcvs => "Voltage-Controlled Voltage Source",
            ComponentKind::Vccs => "Voltage-Controlled Current Source",
            ComponentKind::Cccs => "Current-Controlled Current Source",
            ComponentKind::Ccvs => "Current-Controlled Voltage Source",
            ComponentKind::OpAmp => "Op-Amp",
            ComponentKind::BehavioralVoltageSource => "Behavioral Voltage Source",
            ComponentKind::BehavioralCurrentSource => "Behavioral Current Source",
            ComponentKind::Voltmeter => "Voltmeter",
            ComponentKind::Ammeter => "Ammeter",
            ComponentKind::SpiceLibrary => "SPICE Library Device",
            ComponentKind::SpiceNetlist => "SPICE Netlist File",
            ComponentKind::SpiceGeneric => "SPICE Generic Device",
            ComponentKind::XspiceGeneric => "XSPICE Generic Device",
            ComponentKind::Transformer => "Ideal Transformer",
            ComponentKind::SymmetricTransformer => "Symmetric Transformer",
            ComponentKind::MutualInductors => "Mutual Inductors",
            ComponentKind::MutualInductors3 => "Three Mutual Inductors",
            ComponentKind::Njfet => "N-Channel JFET",
            ComponentKind::Pjfet => "P-Channel JFET",
            ComponentKind::TransmissionLine => "Transmission Line",
            ComponentKind::TransmissionLine4 => "4-Terminal Transmission Line",
        }
    }
}

/// A component terminal: its name and symbol-local offset.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Terminal {
    /// Terminal name (`p`, `n`, `cp`, `cn`, `g`), or the pin name read from a file.
    pub name: Cow<'static, str>,
    /// Offset from the symbol origin before orientation is applied.
    pub offset: GridPoint,
}

impl Terminal {
    const fn new(name: &'static str, x: i32, y: i32) -> Self {
        Self {
            name: Cow::Borrowed(name),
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
    /// What the field holds, which decides its validation and its popup control.
    pub field: FieldKind,
}

/// A set of editable parameters, shared by the built-in device models.
pub trait ParamSet {
    /// Parameter metadata in display order.
    fn param_meta() -> &'static [ParamMeta];
    /// Parameter values in the order of the metadata.
    fn param_values(&self) -> Vec<&Value>;
    /// Mutable parameter values in the order of the metadata.
    fn param_values_mut(&mut self) -> Vec<&mut Value>;
}

/// What a parameter field holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FieldKind {
    /// A number, a brace expression or a parameter name.
    Value,
    /// The designator of a voltage source.
    ControlSource,
    /// An ngspice behavioral expression.
    Expression,
}

macro_rules! param_struct {
    (@field) => {
        FieldKind::Value
    };
    (@field $kind:ident) => {
        FieldKind::$kind
    };
    (
        $(#[$meta:meta])*
        $name:ident {
            $( $field:ident : $key:literal, $label:literal, $default:literal, $required:literal, $desc:literal $(, $kind:ident)?; )*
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
                $(
                    ParamMeta {
                        key: $key,
                        label: $label,
                        description: $desc,
                        required: $required,
                        field: param_struct!(@field $($kind)?),
                    },
                )*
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

        impl $crate::schematic::component::ParamSet for $name {
            fn param_meta() -> &'static [ParamMeta] {
                Self::META
            }

            fn param_values(&self) -> Vec<&Value> {
                self.values()
            }

            fn param_values_mut(&mut self) -> Vec<&mut Value> {
                self.values_mut()
            }
        }
    };
}

mod controlled;
mod file;
mod library_part;
mod line;
mod magnetic;
mod passive;
mod semiconductor;
mod source;

pub use controlled::{
    CurrentGain, OpAmpModel, OpAmpParams, SensedParams, Transresistance, VccsParams, VcvsParams,
};
pub use file::{
    BOX_HALF_WIDTH, FileParamError, GenericDevice, LibraryDevice, MAX_GENERIC_PINS, NetlistBlock,
    SymbolChoice, XspiceDevice, XspiceError, default_assignment,
};
pub use library_part::{LibraryPart, PartError, PartFields, PartForm, PartNode, PartSymbol};
pub use line::LineParams;
pub use magnetic::{Mutual3Params, MutualParams, SymTransformerParams, TransformerParams};
pub use passive::{
    CapacitorParams, CurrentSwitchParams, InductorParams, ResistorParams, SwitchState,
    VoltageSwitchParams,
};
pub use semiconductor::{
    BjtParams, DeviceModel, DiodeParams, JfetParams, ModelName, MosInstanceParams, MosModelParams,
    MosfetParams, ZenerParams,
};
pub use source::{
    AcSourceParams, BehavioralParams, DcSourceParams, PulseParams, PwlParams, PwlPoint,
    PwlSpecParams,
};

/// Parameters of a component, one variant per [`ComponentKind`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ComponentParams {
    /// Resistor parameters.
    Resistor(ResistorParams),
    /// Capacitor parameters.
    Capacitor(CapacitorParams),
    /// Polarized capacitor parameters, the same as a plain capacitor's.
    PolarizedCapacitor(CapacitorParams),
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
    /// Chassis ground has no parameters.
    ChassisGround,
    /// Digital ground has no parameters.
    DigitalGround,
    /// General-purpose diode model.
    Diode(DeviceModel<DiodeParams>),
    /// Zener diode model.
    ZenerDiode(DeviceModel<ZenerParams>),
    /// Schottky diode model.
    SchottkyDiode(DeviceModel<DiodeParams>),
    /// LED model.
    Led(DeviceModel<DiodeParams>),
    /// NPN transistor model.
    Npn(DeviceModel<BjtParams>),
    /// PNP transistor model.
    Pnp(DeviceModel<BjtParams>),
    /// N-channel MOS transistor.
    Nmos(MosfetParams),
    /// P-channel MOS transistor.
    Pmos(MosfetParams),
    /// Pulse voltage source parameters.
    PulseVoltageSource(PulseParams),
    /// Piecewise-linear voltage source parameters.
    PwlVoltageSource(PwlParams),
    /// DC current source parameters.
    DcCurrentSource(DcSourceParams),
    /// AC current source parameters.
    AcCurrentSource(AcSourceParams),
    /// Pulse current source parameters.
    PulseCurrentSource(PulseParams),
    /// Piecewise-linear current source parameters.
    PwlCurrentSource(PwlParams),
    /// Voltage-controlled voltage source parameters.
    Vcvs(VcvsParams),
    /// Voltage-controlled current source parameters.
    Vccs(VccsParams),
    /// Current-controlled current source parameters.
    Cccs(SensedParams<CurrentGain>),
    /// Current-controlled voltage source parameters.
    Ccvs(SensedParams<Transresistance>),
    /// Op-amp model.
    OpAmp(OpAmpModel),
    /// Behavioral voltage source parameters.
    BehavioralVoltageSource(BehavioralParams),
    /// Behavioral current source parameters.
    BehavioralCurrentSource(BehavioralParams),
    /// A voltmeter has no parameters.
    Voltmeter,
    /// An ammeter has no parameters.
    Ammeter,
    /// SPICE library device.
    SpiceLibrary(LibraryDevice),
    /// SPICE netlist file.
    SpiceNetlist(NetlistBlock),
    /// SPICE generic device.
    SpiceGeneric(GenericDevice),
    /// XSPICE generic device.
    XspiceGeneric(XspiceDevice),
    /// Ideal transformer.
    Transformer(TransformerParams),
    /// Ideal symmetrical transformer.
    SymmetricTransformer(SymTransformerParams),
    /// Two mutual inductors.
    MutualInductors(MutualParams),
    /// Three mutual inductors.
    MutualInductors3(Mutual3Params),
    /// N-channel JFET model.
    Njfet(DeviceModel<JfetParams>),
    /// P-channel JFET model.
    Pjfet(DeviceModel<JfetParams>),
    /// Ideal transmission line with two terminals.
    TransmissionLine(LineParams),
    /// Ideal transmission line with four terminals.
    TransmissionLine4(LineParams),
}

impl ComponentParams {
    /// Returns the default parameters for `kind` (FR-010).
    pub fn defaults(kind: ComponentKind) -> Self {
        match kind {
            ComponentKind::Resistor => Self::Resistor(ResistorParams::default()),
            ComponentKind::Capacitor => Self::Capacitor(CapacitorParams::default()),
            ComponentKind::PolarizedCapacitor => {
                Self::PolarizedCapacitor(CapacitorParams::default())
            }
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
            ComponentKind::ChassisGround => Self::ChassisGround,
            ComponentKind::DigitalGround => Self::DigitalGround,
            ComponentKind::Diode => Self::Diode(DeviceModel::default()),
            ComponentKind::ZenerDiode => Self::ZenerDiode(DeviceModel::default()),
            ComponentKind::SchottkyDiode => {
                Self::SchottkyDiode(DeviceModel::Builtin(DiodeParams::schottky()))
            }
            ComponentKind::Led => Self::Led(DeviceModel::Builtin(DiodeParams::led())),
            ComponentKind::Npn => Self::Npn(DeviceModel::default()),
            ComponentKind::Pnp => Self::Pnp(DeviceModel::default()),
            ComponentKind::Nmos => Self::Nmos(MosfetParams::new(MosModelParams::default())),
            ComponentKind::Pmos => Self::Pmos(MosfetParams::new(MosModelParams::pmos())),
            ComponentKind::PulseVoltageSource => Self::PulseVoltageSource(PulseParams::default()),
            ComponentKind::PwlVoltageSource => Self::PwlVoltageSource(PwlParams::ramp_to("5")),
            ComponentKind::DcCurrentSource => Self::DcCurrentSource(DcSourceParams::current()),
            ComponentKind::AcCurrentSource => Self::AcCurrentSource(AcSourceParams::current()),
            ComponentKind::PulseCurrentSource => Self::PulseCurrentSource(PulseParams::current()),
            ComponentKind::PwlCurrentSource => Self::PwlCurrentSource(PwlParams::ramp_to("1m")),
            ComponentKind::Vcvs => Self::Vcvs(VcvsParams::default()),
            ComponentKind::Vccs => Self::Vccs(VccsParams::default()),
            ComponentKind::Cccs => Self::Cccs(SensedParams::default()),
            ComponentKind::Ccvs => Self::Ccvs(SensedParams::default()),
            ComponentKind::OpAmp => Self::OpAmp(OpAmpModel::default()),
            ComponentKind::BehavioralVoltageSource => {
                Self::BehavioralVoltageSource(BehavioralParams::default())
            }
            ComponentKind::BehavioralCurrentSource => {
                Self::BehavioralCurrentSource(BehavioralParams::default())
            }
            ComponentKind::Voltmeter => Self::Voltmeter,
            ComponentKind::Ammeter => Self::Ammeter,
            ComponentKind::SpiceLibrary => Self::SpiceLibrary(LibraryDevice::default()),
            ComponentKind::SpiceNetlist => Self::SpiceNetlist(NetlistBlock::default()),
            ComponentKind::SpiceGeneric => Self::SpiceGeneric(GenericDevice::default()),
            ComponentKind::XspiceGeneric => Self::XspiceGeneric(XspiceDevice::default()),
            ComponentKind::Transformer => Self::Transformer(TransformerParams::default()),
            ComponentKind::SymmetricTransformer => {
                Self::SymmetricTransformer(SymTransformerParams::default())
            }
            ComponentKind::MutualInductors => Self::MutualInductors(MutualParams::default()),
            ComponentKind::MutualInductors3 => Self::MutualInductors3(Mutual3Params::default()),
            ComponentKind::Njfet => Self::Njfet(DeviceModel::default()),
            ComponentKind::Pjfet => Self::Pjfet(DeviceModel::default()),
            ComponentKind::TransmissionLine => Self::TransmissionLine(LineParams::default()),
            ComponentKind::TransmissionLine4 => Self::TransmissionLine4(LineParams::default()),
        }
    }

    /// Returns the kind these parameters belong to.
    pub fn kind(&self) -> ComponentKind {
        match self {
            Self::Resistor(_) => ComponentKind::Resistor,
            Self::Capacitor(_) => ComponentKind::Capacitor,
            Self::PolarizedCapacitor(_) => ComponentKind::PolarizedCapacitor,
            Self::Inductor(_) => ComponentKind::Inductor,
            Self::DcVoltageSource(_) => ComponentKind::DcVoltageSource,
            Self::AcVoltageSource(_) => ComponentKind::AcVoltageSource,
            Self::VoltageSwitch(..) => ComponentKind::VoltageSwitch,
            Self::CurrentSwitch(..) => ComponentKind::CurrentSwitch,
            Self::Ground => ComponentKind::Ground,
            Self::ChassisGround => ComponentKind::ChassisGround,
            Self::DigitalGround => ComponentKind::DigitalGround,
            Self::Diode(_) => ComponentKind::Diode,
            Self::ZenerDiode(_) => ComponentKind::ZenerDiode,
            Self::SchottkyDiode(_) => ComponentKind::SchottkyDiode,
            Self::Led(_) => ComponentKind::Led,
            Self::Npn(_) => ComponentKind::Npn,
            Self::Pnp(_) => ComponentKind::Pnp,
            Self::Nmos(_) => ComponentKind::Nmos,
            Self::Pmos(_) => ComponentKind::Pmos,
            Self::PulseVoltageSource(_) => ComponentKind::PulseVoltageSource,
            Self::PwlVoltageSource(_) => ComponentKind::PwlVoltageSource,
            Self::DcCurrentSource(_) => ComponentKind::DcCurrentSource,
            Self::AcCurrentSource(_) => ComponentKind::AcCurrentSource,
            Self::PulseCurrentSource(_) => ComponentKind::PulseCurrentSource,
            Self::PwlCurrentSource(_) => ComponentKind::PwlCurrentSource,
            Self::Vcvs(_) => ComponentKind::Vcvs,
            Self::Vccs(_) => ComponentKind::Vccs,
            Self::Cccs(_) => ComponentKind::Cccs,
            Self::Ccvs(_) => ComponentKind::Ccvs,
            Self::OpAmp(_) => ComponentKind::OpAmp,
            Self::BehavioralVoltageSource(_) => ComponentKind::BehavioralVoltageSource,
            Self::BehavioralCurrentSource(_) => ComponentKind::BehavioralCurrentSource,
            Self::Voltmeter => ComponentKind::Voltmeter,
            Self::Ammeter => ComponentKind::Ammeter,
            Self::SpiceLibrary(_) => ComponentKind::SpiceLibrary,
            Self::SpiceNetlist(_) => ComponentKind::SpiceNetlist,
            Self::SpiceGeneric(_) => ComponentKind::SpiceGeneric,
            Self::XspiceGeneric(_) => ComponentKind::XspiceGeneric,
            Self::Transformer(_) => ComponentKind::Transformer,
            Self::SymmetricTransformer(_) => ComponentKind::SymmetricTransformer,
            Self::MutualInductors(_) => ComponentKind::MutualInductors,
            Self::MutualInductors3(_) => ComponentKind::MutualInductors3,
            Self::Njfet(_) => ComponentKind::Njfet,
            Self::Pjfet(_) => ComponentKind::Pjfet,
            Self::TransmissionLine(_) => ComponentKind::TransmissionLine,
            Self::TransmissionLine4(_) => ComponentKind::TransmissionLine4,
        }
    }

    /// Returns the terminals in netlist order with their symbol-local offsets.
    pub fn terminals(&self) -> &[Terminal] {
        static TWO_H: [Terminal; 2] = [Terminal::new("p", -2, 0), Terminal::new("n", 2, 0)];
        static TWO_V: [Terminal; 2] = [Terminal::new("p", 0, -2), Terminal::new("n", 0, 2)];
        static SWITCH: [Terminal; 4] = [
            Terminal::new("p", -2, 0),
            Terminal::new("n", 2, 0),
            Terminal::new("cp", -2, 2),
            Terminal::new("cn", 2, 2),
        ];
        static METER: [Terminal; 2] = [Terminal::new("p", -2, 0), Terminal::new("n", 2, 0)];
        static GROUND: [Terminal; 1] = [Terminal::new("g", 0, 0)];
        static DIODE: [Terminal; 2] = [Terminal::new("a", -2, 0), Terminal::new("k", 2, 0)];
        static BJT: [Terminal; 3] = [
            Terminal::new("c", 0, -2),
            Terminal::new("b", -2, 0),
            Terminal::new("e", 0, 2),
        ];
        static CONTROLLED: [Terminal; 4] = [
            Terminal::new("p", 2, -2),
            Terminal::new("n", 2, 2),
            Terminal::new("cp", -2, -2),
            Terminal::new("cn", -2, 2),
        ];
        static OPAMP: [Terminal; 3] = [
            Terminal::new("inp", -2, 1),
            Terminal::new("inn", -2, -1),
            Terminal::new("out", 2, 0),
        ];
        // The supplies come after the other terminals, whose order a part does not change.
        static SUPPLIED_OPAMP: [Terminal; 5] = [
            Terminal::new("inp", -2, 1),
            Terminal::new("inn", -2, -1),
            Terminal::new("out", 2, 0),
            Terminal::new("vp", 0, -2),
            Terminal::new("vn", 0, 2),
        ];
        static MOSFET: [Terminal; 4] = [
            Terminal::new("d", 0, -2),
            Terminal::new("g", -2, 0),
            Terminal::new("s", 0, 2),
            Terminal::new("b", 2, 0),
        ];
        // Grid points follow the order of the Qucs-S ports (`transformer.cpp`, `symtrafo.cpp`,
        // `mutual.cpp`, `mutual2.cpp`, `jfet.cpp`, `tline.cpp`, `tline_4port.cpp`).
        static TRANSFORMER: [Terminal; 4] = [
            Terminal::new("p1", -2, -2),
            Terminal::new("p2", -2, 2),
            Terminal::new("s1", 2, -2),
            Terminal::new("s2", 2, 2),
        ];
        static SYM_TRANSFORMER: [Terminal; 6] = [
            Terminal::new("p1", 2, -2),
            Terminal::new("p2", 2, 2),
            Terminal::new("sa", -2, 1),
            Terminal::new("sb", -2, 4),
            Terminal::new("sc", -2, -4),
            Terminal::new("sd", -2, -1),
        ];
        static MUTUAL: [Terminal; 4] = [
            Terminal::new("a1", -2, -2),
            Terminal::new("a2", -2, 2),
            Terminal::new("b1", 2, -2),
            Terminal::new("b2", 2, 2),
        ];
        static MUTUAL3: [Terminal; 6] = [
            Terminal::new("a1", -2, -4),
            Terminal::new("a2", -2, -1),
            Terminal::new("b1", -2, 1),
            Terminal::new("b2", -2, 4),
            Terminal::new("c1", 2, -2),
            Terminal::new("c2", 2, 2),
        ];
        static JFET: [Terminal; 3] = [
            Terminal::new("d", 0, -2),
            Terminal::new("g", -2, 0),
            Terminal::new("s", 0, 2),
        ];
        static LINE: [Terminal; 2] = [Terminal::new("in", -2, 0), Terminal::new("out", 2, 0)];
        static LINE4: [Terminal; 4] = [
            Terminal::new("in", -2, -1),
            Terminal::new("inr", -2, 1),
            Terminal::new("out", 2, -1),
            Terminal::new("outr", 2, 1),
        ];
        match self {
            Self::Transformer(_) => &TRANSFORMER,
            Self::SymmetricTransformer(_) => &SYM_TRANSFORMER,
            Self::MutualInductors(_) => &MUTUAL,
            Self::MutualInductors3(_) => &MUTUAL3,
            Self::Njfet(_) | Self::Pjfet(_) => &JFET,
            Self::TransmissionLine(_) => &LINE,
            Self::TransmissionLine4(_) => &LINE4,
            Self::Resistor(_)
            | Self::Capacitor(_)
            | Self::PolarizedCapacitor(_)
            | Self::Inductor(_) => &TWO_H,
            Self::DcVoltageSource(_)
            | Self::AcVoltageSource(_)
            | Self::PulseVoltageSource(_)
            | Self::PwlVoltageSource(_)
            | Self::DcCurrentSource(_)
            | Self::AcCurrentSource(_)
            | Self::PulseCurrentSource(_)
            | Self::PwlCurrentSource(_)
            | Self::BehavioralVoltageSource(_)
            | Self::BehavioralCurrentSource(_) => &TWO_V,
            Self::Vcvs(_) | Self::Vccs(_) | Self::Cccs(_) | Self::Ccvs(_) => &CONTROLLED,
            Self::OpAmp(OpAmpModel::Ideal(_)) => &OPAMP,
            Self::OpAmp(OpAmpModel::Library(_)) => &SUPPLIED_OPAMP,
            Self::VoltageSwitch(..) => &SWITCH,
            Self::CurrentSwitch(..) => &TWO_H,
            Self::Ground | Self::ChassisGround | Self::DigitalGround => &GROUND,
            Self::Voltmeter | Self::Ammeter => &METER,
            Self::SpiceLibrary(d) => d.terminals(),
            Self::SpiceNetlist(d) => d.terminals(),
            Self::SpiceGeneric(d) => d.terminals(),
            Self::XspiceGeneric(d) => d.terminals(),
            Self::Diode(_) | Self::ZenerDiode(_) | Self::SchottkyDiode(_) | Self::Led(_) => &DIODE,
            Self::Npn(_) | Self::Pnp(_) => &BJT,
            Self::Nmos(p) | Self::Pmos(p) => &MOSFET[..if p.bulk_exposed { 4 } else { 3 }],
        }
    }

    /// Parameter metadata in display order, for the fields that apply to these parameters.
    pub fn meta(&self) -> Vec<ParamMeta> {
        let meta: &[ParamMeta] = match self {
            Self::Resistor(_) => ResistorParams::META,
            Self::Capacitor(_) | Self::PolarizedCapacitor(_) => CapacitorParams::META,
            Self::Inductor(_) => InductorParams::META,
            Self::DcVoltageSource(_) | Self::DcCurrentSource(_) => DcSourceParams::META,
            Self::AcVoltageSource(_) | Self::AcCurrentSource(_) => AcSourceParams::META,
            Self::PulseVoltageSource(_) | Self::PulseCurrentSource(_) => PulseParams::META,
            Self::PwlVoltageSource(_) | Self::PwlCurrentSource(_) => PwlSpecParams::META,
            Self::Vcvs(_) => VcvsParams::META,
            Self::Vccs(_) => VccsParams::META,
            Self::Cccs(_) => CurrentGain::META,
            Self::Ccvs(_) => Transresistance::META,
            Self::OpAmp(OpAmpModel::Ideal(_)) => OpAmpParams::META,
            Self::OpAmp(OpAmpModel::Library(_)) => &[],
            Self::BehavioralVoltageSource(_) | Self::BehavioralCurrentSource(_) => {
                BehavioralParams::META
            }
            Self::VoltageSwitch(..) => VoltageSwitchParams::META,
            Self::CurrentSwitch(..) => CurrentSwitchParams::META,
            Self::Ground
            | Self::ChassisGround
            | Self::DigitalGround
            | Self::Voltmeter
            | Self::Ammeter => &[],
            Self::SpiceLibrary(_)
            | Self::SpiceNetlist(_)
            | Self::SpiceGeneric(_)
            | Self::XspiceGeneric(_) => &[],
            Self::Diode(m) | Self::SchottkyDiode(m) | Self::Led(m) => m.meta(),
            Self::ZenerDiode(m) => m.meta(),
            Self::Npn(m) | Self::Pnp(m) => m.meta(),
            Self::Njfet(m) | Self::Pjfet(m) => m.meta(),
            Self::Transformer(_) => TransformerParams::META,
            Self::SymmetricTransformer(_) => SymTransformerParams::META,
            Self::MutualInductors(_) => MutualParams::META,
            Self::MutualInductors3(_) => Mutual3Params::META,
            Self::TransmissionLine(_) | Self::TransmissionLine4(_) => LineParams::META,
            Self::Nmos(p) | Self::Pmos(p) => {
                // A library part fixes the geometry.
                return match p.model {
                    DeviceModel::Library(_) => Vec::new(),
                    _ => [MosInstanceParams::META, p.model.meta()].concat(),
                };
            }
        };
        meta.to_vec()
    }

    /// Parameter values in the order of [`Self::meta`].
    pub fn values(&self) -> Vec<&Value> {
        match self {
            Self::Resistor(p) => p.values(),
            Self::Capacitor(p) | Self::PolarizedCapacitor(p) => p.values(),
            Self::Inductor(p) => p.values(),
            Self::DcVoltageSource(p) | Self::DcCurrentSource(p) => p.values(),
            Self::AcVoltageSource(p) | Self::AcCurrentSource(p) => p.values(),
            Self::PulseVoltageSource(p) | Self::PulseCurrentSource(p) => p.values(),
            Self::PwlVoltageSource(p) | Self::PwlCurrentSource(p) => p.spec.values(),
            Self::Vcvs(p) => p.values(),
            Self::Vccs(p) => p.values(),
            Self::Cccs(p) => p.gain.values(),
            Self::Ccvs(p) => p.gain.values(),
            Self::OpAmp(OpAmpModel::Ideal(p)) => p.values(),
            Self::OpAmp(OpAmpModel::Library(_)) => Vec::new(),
            Self::BehavioralVoltageSource(p) | Self::BehavioralCurrentSource(p) => p.values(),
            Self::VoltageSwitch(p, _) => p.values(),
            Self::CurrentSwitch(p, _) => p.values(),
            Self::Ground
            | Self::ChassisGround
            | Self::DigitalGround
            | Self::Voltmeter
            | Self::Ammeter => Vec::new(),
            Self::SpiceLibrary(_)
            | Self::SpiceNetlist(_)
            | Self::SpiceGeneric(_)
            | Self::XspiceGeneric(_) => Vec::new(),
            Self::Diode(m) | Self::SchottkyDiode(m) | Self::Led(m) => m.values(),
            Self::ZenerDiode(m) => m.values(),
            Self::Npn(m) | Self::Pnp(m) => m.values(),
            Self::Njfet(m) | Self::Pjfet(m) => m.values(),
            Self::Transformer(p) => p.values(),
            Self::SymmetricTransformer(p) => p.values(),
            Self::MutualInductors(p) => p.values(),
            Self::MutualInductors3(p) => p.values(),
            Self::TransmissionLine(p) | Self::TransmissionLine4(p) => p.values(),
            Self::Nmos(p) | Self::Pmos(p) => {
                if p.model.library_part().is_some() {
                    return Vec::new();
                }
                let mut values = p.instance.values();
                values.extend(p.model.values());
                values
            }
        }
    }

    /// Mutable parameter values in the order of [`Self::meta`].
    pub fn values_mut(&mut self) -> Vec<&mut Value> {
        match self {
            Self::Resistor(p) => p.values_mut(),
            Self::Capacitor(p) | Self::PolarizedCapacitor(p) => p.values_mut(),
            Self::Inductor(p) => p.values_mut(),
            Self::DcVoltageSource(p) | Self::DcCurrentSource(p) => p.values_mut(),
            Self::AcVoltageSource(p) | Self::AcCurrentSource(p) => p.values_mut(),
            Self::PulseVoltageSource(p) | Self::PulseCurrentSource(p) => p.values_mut(),
            Self::PwlVoltageSource(p) | Self::PwlCurrentSource(p) => p.spec.values_mut(),
            Self::Vcvs(p) => p.values_mut(),
            Self::Vccs(p) => p.values_mut(),
            Self::Cccs(p) => p.gain.values_mut(),
            Self::Ccvs(p) => p.gain.values_mut(),
            Self::OpAmp(OpAmpModel::Ideal(p)) => p.values_mut(),
            Self::OpAmp(OpAmpModel::Library(_)) => Vec::new(),
            Self::BehavioralVoltageSource(p) | Self::BehavioralCurrentSource(p) => p.values_mut(),
            Self::VoltageSwitch(p, _) => p.values_mut(),
            Self::CurrentSwitch(p, _) => p.values_mut(),
            Self::Ground
            | Self::ChassisGround
            | Self::DigitalGround
            | Self::Voltmeter
            | Self::Ammeter => Vec::new(),
            Self::SpiceLibrary(_)
            | Self::SpiceNetlist(_)
            | Self::SpiceGeneric(_)
            | Self::XspiceGeneric(_) => Vec::new(),
            Self::Diode(m) | Self::SchottkyDiode(m) | Self::Led(m) => m.values_mut(),
            Self::ZenerDiode(m) => m.values_mut(),
            Self::Npn(m) | Self::Pnp(m) => m.values_mut(),
            Self::Njfet(m) | Self::Pjfet(m) => m.values_mut(),
            Self::Transformer(p) => p.values_mut(),
            Self::SymmetricTransformer(p) => p.values_mut(),
            Self::MutualInductors(p) => p.values_mut(),
            Self::MutualInductors3(p) => p.values_mut(),
            Self::TransmissionLine(p) | Self::TransmissionLine4(p) => p.values_mut(),
            Self::Nmos(p) | Self::Pmos(p) => {
                if p.model.library_part().is_some() {
                    return Vec::new();
                }
                let mut values = p.instance.values_mut();
                values.extend(p.model.values_mut());
                values
            }
        }
    }

    /// The ngspice model type of a semiconductor (`D`, `NPN`, `PNP`, `NMOS`, `PMOS`).
    pub fn model_type(&self) -> Option<&'static str> {
        match self {
            Self::Diode(_) | Self::ZenerDiode(_) | Self::SchottkyDiode(_) | Self::Led(_) => {
                Some("D")
            }
            Self::Npn(_) => Some("NPN"),
            Self::Pnp(_) => Some("PNP"),
            Self::Nmos(_) => Some("NMOS"),
            Self::Pmos(_) => Some("PMOS"),
            Self::Njfet(_) => Some("NJF"),
            Self::Pjfet(_) => Some("PJF"),
            _ => None,
        }
    }

    /// The name of the external model a semiconductor refers to.
    pub fn external_model(&self) -> Option<&ModelName> {
        match self {
            Self::Diode(m) | Self::SchottkyDiode(m) | Self::Led(m) => m.external(),
            Self::ZenerDiode(m) => m.external(),
            Self::Npn(m) | Self::Pnp(m) => m.external(),
            Self::Njfet(m) | Self::Pjfet(m) => m.external(),
            Self::Nmos(p) | Self::Pmos(p) => p.model.external(),
            _ => None,
        }
    }

    /// The definition a file component copies from its file.
    pub fn external_definition(&self) -> Option<&Arc<crate::external::ExternalDefinition>> {
        match self {
            Self::SpiceLibrary(d) => d.definition(),
            Self::SpiceNetlist(d) => d.definition(),
            _ => None,
        }
    }

    /// The library part a component uses.
    pub fn library_part(&self) -> Option<&Arc<LibraryPart>> {
        match self {
            Self::Diode(m) | Self::SchottkyDiode(m) | Self::Led(m) => m.library_part(),
            Self::ZenerDiode(m) => m.library_part(),
            Self::Npn(m) | Self::Pnp(m) => m.library_part(),
            Self::Njfet(m) | Self::Pjfet(m) => m.library_part(),
            Self::Nmos(p) | Self::Pmos(p) => p.model.library_part(),
            Self::OpAmp(OpAmpModel::Library(part)) => Some(part),
            _ => None,
        }
    }

    /// Gives a semiconductor or an op-amp a part of the model library. A MOS transistor then has
    /// no bulk terminal, and an op-amp gains its supply terminals.
    ///
    /// # Errors
    ///
    /// Returns [`PartError::WrongSymbol`] when the part is not of this kind's symbol; the
    /// parameters are then unchanged.
    pub fn set_library_part(&mut self, part: Arc<LibraryPart>) -> Result<(), PartError> {
        let kind = self.kind();
        let wrong = PartError::WrongSymbol {
            part: part.symbol().as_str(),
            component: kind.display_name(),
        };
        if kind.part_symbol() != Some(part.symbol()) {
            return Err(wrong);
        }
        match self {
            Self::Diode(m) | Self::SchottkyDiode(m) | Self::Led(m) => {
                *m = DeviceModel::Library(part);
            }
            Self::ZenerDiode(m) => *m = DeviceModel::Library(part),
            Self::Npn(m) | Self::Pnp(m) => *m = DeviceModel::Library(part),
            Self::Njfet(m) | Self::Pjfet(m) => *m = DeviceModel::Library(part),
            Self::Nmos(p) | Self::Pmos(p) => {
                p.model = DeviceModel::Library(part);
                p.bulk_exposed = false;
            }
            Self::OpAmp(m) => *m = OpAmpModel::Library(part),
            _ => return Err(wrong),
        }
        Ok(())
    }

    /// Makes a semiconductor refer to an external model, or returns it to the default built-in
    /// model with `None`. A built-in model is kept by `None`. `None` also returns an op-amp with
    /// a library part to the default ideal one. Other kinds are not affected.
    pub fn set_external_model(&mut self, name: Option<ModelName>) {
        let default = Self::defaults(self.kind());
        match (self, default) {
            (Self::Diode(m), Self::Diode(d))
            | (Self::SchottkyDiode(m), Self::SchottkyDiode(d))
            | (Self::Led(m), Self::Led(d)) => m.choose(name, d),
            (Self::ZenerDiode(m), Self::ZenerDiode(d)) => m.choose(name, d),
            (Self::Npn(m), Self::Npn(d)) | (Self::Pnp(m), Self::Pnp(d)) => m.choose(name, d),
            (Self::Njfet(m), Self::Njfet(d)) | (Self::Pjfet(m), Self::Pjfet(d)) => {
                m.choose(name, d);
            }
            (Self::Nmos(p), Self::Nmos(d)) | (Self::Pmos(p), Self::Pmos(d)) => {
                p.model.choose(name, d.model);
            }
            (Self::OpAmp(m @ OpAmpModel::Library(_)), Self::OpAmp(d)) if name.is_none() => *m = d,
            _ => {}
        }
    }

    /// The number of built-in model fields at the end of [`Self::meta`].
    pub fn model_field_count(&self) -> usize {
        match self {
            Self::Diode(m) | Self::SchottkyDiode(m) | Self::Led(m) => m.meta().len(),
            Self::ZenerDiode(m) => m.meta().len(),
            Self::Npn(m) | Self::Pnp(m) => m.meta().len(),
            Self::Njfet(m) | Self::Pjfet(m) => m.meta().len(),
            Self::Nmos(p) | Self::Pmos(p) => p.model.meta().len(),
            _ => 0,
        }
    }

    /// Whether a MOS transistor shows its bulk terminal; `None` for other kinds and for a
    /// transistor with a library part, which has no such terminal.
    pub fn bulk_exposed(&self) -> Option<bool> {
        match self {
            Self::Nmos(p) | Self::Pmos(p) if p.model.library_part().is_none() => {
                Some(p.bulk_exposed)
            }
            _ => None,
        }
    }

    /// Shows or hides the bulk terminal. Has no effect on other kinds, nor on a transistor with
    /// a library part.
    pub fn set_bulk_exposed(&mut self, exposed: bool) {
        if let Self::Nmos(p) | Self::Pmos(p) = self
            && p.model.library_part().is_none()
        {
            p.bulk_exposed = exposed;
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

    /// The sense source name a current-controlled source keeps from an imported netlist.
    pub fn sense_name(&self) -> Option<&Designator> {
        match self {
            Self::Cccs(p) => p.sense.as_ref(),
            Self::Ccvs(p) => p.sense.as_ref(),
            _ => None,
        }
    }

    /// Sets or clears the kept sense source name. Has no effect on other kinds.
    pub fn set_sense(&mut self, sense: Option<Designator>) {
        match self {
            Self::Cccs(p) => p.sense = sense,
            Self::Ccvs(p) => p.sense = sense,
            _ => {}
        }
    }

    /// The expression of a behavioral source.
    pub fn expression(&self) -> Option<&Value> {
        match self {
            Self::BehavioralVoltageSource(p) | Self::BehavioralCurrentSource(p) => Some(&p.expr),
            _ => None,
        }
    }

    /// The points of a piecewise-linear source; `None` for other kinds.
    pub fn points(&self) -> Option<&[PwlPoint]> {
        match self {
            Self::PwlVoltageSource(p) | Self::PwlCurrentSource(p) => Some(&p.points),
            _ => None,
        }
    }

    /// The points of a piecewise-linear source, mutably.
    pub fn points_mut(&mut self) -> Option<&mut Vec<PwlPoint>> {
        match self {
            Self::PwlVoltageSource(p) | Self::PwlCurrentSource(p) => Some(&mut p.points),
            _ => None,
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
            Self::Capacitor(p) | Self::PolarizedCapacitor(p) => p.c.to_string(),
            Self::Inductor(p) => p.l.to_string(),
            Self::DcVoltageSource(p) | Self::DcCurrentSource(p) => format!("DC {}", p.dc),
            Self::AcVoltageSource(p) | Self::AcCurrentSource(p) => format!(
                "AC {} SIN({} {} {})",
                p.ac_mag, p.sin_offset, p.sin_ampl, p.sin_freq
            ),
            Self::PulseVoltageSource(p) | Self::PulseCurrentSource(p) => {
                format!("PULSE({} {})", p.initial, p.pulsed)
            }
            Self::PwlVoltageSource(p) | Self::PwlCurrentSource(p) => {
                format!("PWL {} points", p.points.len())
            }
            Self::Vcvs(p) => format!("Gain {}", p.gain),
            Self::Vccs(p) => format!("Gain {}", p.gain),
            Self::Cccs(p) => format!("Gain {}", p.gain.gain),
            Self::Ccvs(p) => format!("Gain {}", p.gain.gain),
            Self::OpAmp(OpAmpModel::Ideal(p)) => format!("A={}", p.gain),
            Self::OpAmp(OpAmpModel::Library(part)) => part.name().to_owned(),
            Self::BehavioralVoltageSource(p) => shorten(&format!("V={}", p.expr)),
            Self::BehavioralCurrentSource(p) => shorten(&format!("I={}", p.expr)),
            Self::VoltageSwitch(p, s) => format!("Vt={} {}", p.vt, s.keyword()),
            Self::CurrentSwitch(p, s) => format!("{} It={} {}", p.control, p.it, s.keyword()),
            Self::Ground
            | Self::ChassisGround
            | Self::DigitalGround
            | Self::Voltmeter
            | Self::Ammeter => String::new(),
            Self::SpiceLibrary(d) => d
                .definition()
                .map_or_else(|| "no part".to_owned(), |d| d.part().to_owned()),
            Self::SpiceNetlist(d) => d
                .definition()
                .map_or_else(|| "no file".to_owned(), |d| d.part().to_owned()),
            Self::SpiceGeneric(d) if d.model().is_empty() => d.letter().to_string(),
            Self::SpiceGeneric(d) => shorten(d.model()),
            Self::XspiceGeneric(d) => shorten(d.model()),
            Self::Diode(_) => self.model_label("D"),
            Self::ZenerDiode(_) => self.model_label("Zener"),
            Self::SchottkyDiode(_) => self.model_label("Schottky"),
            Self::Led(_) => self.model_label("LED"),
            Self::Npn(_) => self.model_label("NPN"),
            Self::Pnp(_) => self.model_label("PNP"),
            Self::Nmos(_) => self.model_label("NMOS"),
            Self::Pmos(_) => self.model_label("PMOS"),
            Self::Njfet(_) => self.model_label("NJF"),
            Self::Pjfet(_) => self.model_label("PJF"),
            Self::Transformer(p) => format!("{}:1", p.ratio),
            Self::SymmetricTransformer(p) => format!("{}:1 {}:1", p.ratio1, p.ratio2),
            Self::MutualInductors(p) => format!("k={}", p.k),
            Self::MutualInductors3(p) => format!("k={} {} {}", p.k12, p.k13, p.k23),
            Self::TransmissionLine(p) | Self::TransmissionLine4(p) => format!("Z0={}", p.z),
        }
    }

    /// The library part's name or the external model name, or `short` for a built-in model.
    fn model_label(&self, short: &str) -> String {
        if let Some(part) = self.library_part() {
            return part.name().to_owned();
        }
        self.external_model()
            .map_or_else(|| short.to_owned(), ToString::to_string)
    }
}

/// Longest value text shown beside a behavioral source, in characters.
const MAX_VALUE_TEXT: usize = 24;

/// Cuts `text` to [`MAX_VALUE_TEXT`] characters, ending in `…` when something was cut.
fn shorten(text: &str) -> String {
    if text.chars().count() <= MAX_VALUE_TEXT {
        return text.to_owned();
    }
    let mut out: String = text.chars().take(MAX_VALUE_TEXT - 1).collect();
    out.push('…');
    out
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
                ComponentKind::VoltageSwitch
                | ComponentKind::Vcvs
                | ComponentKind::Vccs
                | ComponentKind::Cccs
                | ComponentKind::Ccvs
                | ComponentKind::Transformer
                | ComponentKind::MutualInductors
                | ComponentKind::TransmissionLine4 => 4,
                ComponentKind::SymmetricTransformer | ComponentKind::MutualInductors3 => 6,
                ComponentKind::OpAmp | ComponentKind::Njfet | ComponentKind::Pjfet => 3,
                ComponentKind::Ground
                | ComponentKind::ChassisGround
                | ComponentKind::DigitalGround => 1,
                // Without a file there are no pins.
                ComponentKind::SpiceLibrary | ComponentKind::SpiceNetlist => 0,
                ComponentKind::SpiceGeneric
                | ComponentKind::Npn
                | ComponentKind::Pnp
                | ComponentKind::Nmos
                | ComponentKind::Pmos => 3,
                _ => 2,
            };
            assert_eq!(
                ComponentParams::defaults(kind).terminals().len(),
                expected,
                "{kind:?}"
            );
        }
    }

    #[test]
    fn semiconductor_defaults_match_fr_011() {
        let values = |kind: ComponentKind| -> Vec<String> {
            let p = ComponentParams::defaults(kind);
            p.meta()
                .iter()
                .zip(p.values())
                .map(|(m, v)| format!("{}={v}", m.key))
                .collect()
        };
        use ComponentKind::*;
        assert_eq!(values(Diode), ["is=10f", "rs=0", "n=1", "cjo=0", "tt=0"]);
        assert_eq!(
            values(ZenerDiode),
            ["is=10f", "rs=0", "n=1", "cjo=0", "tt=0", "bv=5.1", "ibv=1m"]
        );
        assert_eq!(
            values(SchottkyDiode),
            ["is=1u", "rs=0.5", "n=1.05", "cjo=0", "tt=0"]
        );
        assert_eq!(values(Led), ["is=1e-20", "rs=2", "n=2", "cjo=0", "tt=0"]);
        assert_eq!(
            values(Pnp),
            ["is=10f", "bf=100", "br=1", "vaf=", "cje=", "cjc=", "tf="]
        );
        assert_eq!(
            values(Nmos),
            ["w=10u", "l=1u", "vto=1", "kp=200u", "lambda=0"]
        );
        assert_eq!(
            values(Pmos),
            ["w=10u", "l=1u", "vto=-1", "kp=100u", "lambda=0"]
        );
        for kind in [Diode, ZenerDiode, SchottkyDiode, Led, Npn, Pnp, Nmos, Pmos] {
            let p = ComponentParams::defaults(kind);
            assert!(p.meta().iter().all(|m| !m.required), "{kind:?}");
        }
    }

    #[test]
    fn exposing_the_bulk_adds_a_terminal() {
        let mut m = ComponentParams::defaults(ComponentKind::Nmos);
        assert_eq!(m.terminals().len(), 3);
        m.set_bulk_exposed(true);
        assert_eq!(m.terminals().len(), 4);
        assert_eq!(m.terminals()[3].name, "b");
    }

    #[test]
    fn source_defaults_match_fr_010() {
        use ComponentKind::*;
        let get = |kind: ComponentKind, key: &str| {
            ComponentParams::defaults(kind)
                .get(key)
                .unwrap()
                .to_string()
        };
        assert_eq!(get(DcCurrentSource, "dc"), "1m");
        for (key, value) in [
            ("dc", "0"),
            ("ac_mag", "1"),
            ("sin_ampl", "1m"),
            ("sin_freq", "1k"),
        ] {
            assert_eq!(get(AcCurrentSource, key), value, "{key}");
        }
        for (kind, v2) in [(PulseVoltageSource, "5"), (PulseCurrentSource, "1m")] {
            for (key, value) in [
                ("v1", "0"),
                ("v2", v2),
                ("td", "0"),
                ("tr", "1n"),
                ("tf", "1n"),
                ("pw", "500u"),
                ("per", "1m"),
                ("dc", ""),
                ("ac_mag", ""),
                ("ac_phase", ""),
            ] {
                assert_eq!(get(kind, key), value, "{kind:?} {key}");
            }
        }
        for (kind, end) in [(PwlVoltageSource, "5"), (PwlCurrentSource, "1m")] {
            let p = ComponentParams::defaults(kind);
            assert_eq!(
                p.points().unwrap(),
                [PwlPoint::new("0", "0"), PwlPoint::new("1m", end)]
            );
        }
    }

    #[test]
    fn controlled_and_behavioral_defaults() {
        use ComponentKind::*;
        let get = |kind: ComponentKind, key: &str| {
            ComponentParams::defaults(kind)
                .get(key)
                .unwrap()
                .to_string()
        };
        for (kind, gain) in [(Vcvs, "1"), (Vccs, "1m"), (Cccs, "1"), (Ccvs, "1k")] {
            assert_eq!(get(kind, "gain"), gain, "{kind:?}");
        }
        for (key, value) in [("gain", "100k"), ("rin", "10meg"), ("rout", "10")] {
            assert_eq!(get(OpAmp, key), value);
        }
        assert_eq!(get(BehavioralVoltageSource, "expr"), "0");
        let mut b = ComponentParams::defaults(BehavioralCurrentSource);
        b.set("expr", Value::new("v(alpha) * v(beta) + v(gamma)"));
        assert_eq!(b.main_value(), "I=v(alpha) * v(beta) + …");
        assert_eq!(b.main_value().chars().count(), 24);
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
