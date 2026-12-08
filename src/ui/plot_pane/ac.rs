//! The AC views: which quantities of a complex signal the pane shows, the name, unit, value and
//! export heading of each, and the list that chooses a view (spec 012). Trace building, export
//! and the rules about trace names all ask here.

use eframe::egui::{Color32, ComboBox, Key, Modifiers, TextStyle, Ui};
use rigelspice_core::measure::{to_db, to_phase_deg};
use rigelspice_core::signal::unit::Unit;
use rigelspice_core::sim::Complex64;

use super::view::PlotView;

/// How AC data is shown.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AcMode {
    /// Magnitude in dB.
    #[default]
    MagDb,
    /// Magnitude in the unit of each signal.
    Linear,
    /// Phase in degrees.
    Phase,
    /// Magnitude in dB, and phase.
    DbPhase,
    /// Magnitude in the unit of each signal, and phase.
    LinearPhase,
}

impl AcMode {
    /// Every view, in the order in which they are offered.
    pub const ALL: [AcMode; 5] = [
        AcMode::MagDb,
        AcMode::Linear,
        AcMode::Phase,
        AcMode::DbPhase,
        AcMode::LinearPhase,
    ];

    /// The name shown to the user.
    pub fn label(self) -> &'static str {
        match self {
            AcMode::MagDb => "dB",
            AcMode::Linear => "Linear",
            AcMode::Phase => "Phase",
            AcMode::DbPhase => "dB + Phase",
            AcMode::LinearPhase => "Linear + Phase",
        }
    }

    /// The quantities that the view draws of every complex signal, in the order of their traces.
    pub(super) fn quantities(self) -> &'static [AcQuantity] {
        match self {
            AcMode::MagDb => &[AcQuantity::Db],
            AcMode::Linear => &[AcQuantity::Magnitude],
            AcMode::Phase => &[AcQuantity::Phase],
            AcMode::DbPhase => &[AcQuantity::Db, AcQuantity::Phase],
            AcMode::LinearPhase => &[AcQuantity::Magnitude, AcQuantity::Phase],
        }
    }
}

/// The unit in which phases are shown. Degrees by default; radians on request.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PhaseUnit {
    /// Degrees of angle.
    #[default]
    Degrees,
    /// Radians.
    Radians,
}

impl PhaseUnit {
    /// The name shown to the user.
    pub fn label(self) -> &'static str {
        match self {
            PhaseUnit::Degrees => "Degrees",
            PhaseUnit::Radians => "Radians",
        }
    }

    /// The unit of the values that this shows.
    fn unit(self) -> Unit {
        match self {
            PhaseUnit::Degrees => Unit::Degree,
            PhaseUnit::Radians => Unit::Radian,
        }
    }

    /// An angle in radians, in this unit.
    fn convert_radians(self, radians: f64) -> f64 {
        match self {
            PhaseUnit::Degrees => radians.to_degrees(),
            PhaseUnit::Radians => radians,
        }
    }

    /// An angle in degrees, in this unit.
    fn convert_degrees(self, degrees: f64) -> f64 {
        match self {
            PhaseUnit::Degrees => degrees,
            PhaseUnit::Radians => degrees.to_radians(),
        }
    }
}

/// One real quantity derived from the complex values of a signal.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum AcQuantity {
    /// The magnitude in decibels.
    Db,
    /// The magnitude as it is.
    Magnitude,
    /// The phase in degrees.
    Phase,
}

impl AcQuantity {
    /// Every quantity.
    const ALL: [AcQuantity; 3] = [AcQuantity::Db, AcQuantity::Magnitude, AcQuantity::Phase];

    /// What follows the name of a signal in the name of its trace.
    fn suffix(self) -> &'static str {
        match self {
            AcQuantity::Db => " dB",
            AcQuantity::Magnitude => " mag",
            AcQuantity::Phase => " phase",
        }
    }

    /// The name of the trace of this quantity of `signal`.
    pub(super) fn trace_name(self, signal: &str) -> String {
        format!("{signal}{}", self.suffix())
    }

    /// The signal name in a trace name, when the name is that of a trace of some quantity.
    pub(super) fn strip(trace: &str) -> Option<&str> {
        Self::ALL
            .iter()
            .find_map(|quantity| trace.strip_suffix(quantity.suffix()))
    }

    /// The unit of this quantity of a signal in `signal`, or `None` when the quantity means
    /// nothing for such a signal.
    ///
    /// The unit of the signal decides what the values are. A signal that ngspice typed as
    /// decibels (`let av = db(...)`) already is a level: it is drawn as it is in the dB views,
    /// the linear view undoes the decibels, and it has no phase. A signal in angle units is only
    /// a phase. Every other signal is a complex value that these views convert.
    pub(super) fn unit(self, signal: Unit, phase: PhaseUnit) -> Option<Unit> {
        match (signal, self) {
            (Unit::Decibel, AcQuantity::Db) => Some(Unit::Decibel),
            (Unit::Decibel, AcQuantity::Magnitude) => Some(Unit::None),
            (Unit::Decibel, AcQuantity::Phase) => None,
            (Unit::Degree | Unit::Radian, AcQuantity::Phase) => Some(phase.unit()),
            (Unit::Degree | Unit::Radian, _) => None,
            (_, AcQuantity::Db) => Some(Unit::Decibel),
            (_, AcQuantity::Magnitude) => Some(signal),
            (_, AcQuantity::Phase) => Some(phase.unit()),
        }
    }

    /// This quantity of one complex value of a signal in `signal`. Call it only when
    /// [`AcQuantity::unit`] gives a unit for the signal.
    pub(super) fn value(self, signal: Unit, phase: PhaseUnit, value: Complex64) -> f64 {
        match (signal, self) {
            (Unit::Decibel, AcQuantity::Db) => value.re,
            (Unit::Decibel, AcQuantity::Magnitude) => 10f64.powf(value.re / 20.0),
            (Unit::Radian, AcQuantity::Phase) => phase.convert_radians(value.re),
            (Unit::Degree, AcQuantity::Phase) => phase.convert_degrees(value.re),
            (_, AcQuantity::Db) => to_db(value),
            (_, AcQuantity::Magnitude) => value.abs(),
            (_, AcQuantity::Phase) => phase.convert_degrees(to_phase_deg(value)),
        }
    }

    /// The heading of the exported column of this quantity of `signal`, a signal in `unit`.
    pub(super) fn heading(self, signal: &str, unit: Unit, phase: PhaseUnit) -> String {
        let what = match self {
            AcQuantity::Db | AcQuantity::Magnitude => "magnitude",
            AcQuantity::Phase => "phase",
        };
        match self.unit(unit, phase).unwrap_or(Unit::None).symbol() {
            "" => format!("{signal} {what}"),
            symbol => format!("{signal} {what} ({symbol})"),
        }
    }
}

/// The drop-down list of the plot header that chooses the AC view.
pub(super) fn selector(ui: &mut Ui, view: &mut PlotView) {
    // One width for every entry, so that the controls after the list stay where they are.
    let font = TextStyle::Button.resolve(ui.style());
    let widest = AcMode::ALL
        .into_iter()
        .map(|mode| {
            let label = mode.label().to_owned();
            let text = ui
                .painter()
                .layout_no_wrap(label, font.clone(), Color32::PLACEHOLDER);
            text.size().x
        })
        .fold(0.0, f32::max);
    let spacing = ui.spacing();
    let width = widest + spacing.icon_spacing + spacing.icon_width + 2.0 * spacing.button_padding.x;
    let list = ComboBox::from_id_salt("ac_view")
        .width(width)
        .selected_text(view.ac_mode.label())
        .show_ui(ui, |ui| {
            for mode in AcMode::ALL {
                if ui
                    .selectable_label(view.ac_mode == mode, mode.label())
                    .clicked()
                {
                    view.set_ac_mode(mode);
                }
            }
        });
    list.response.on_hover_text("AC view");
    if view.ac_mode.quantities().contains(&AcQuantity::Phase) {
        let mut radians = view.phase_unit == PhaseUnit::Radians;
        if ui
            .checkbox(&mut radians, "rad")
            .on_hover_text("Show phases in radians instead of degrees")
            .changed()
        {
            view.set_phase_unit(if radians {
                PhaseUnit::Radians
            } else {
                PhaseUnit::Degrees
            });
        }
    }
    // The key that closed the open list does nothing else, as with the signal list.
    if list.inner.is_some() {
        ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const D: PhaseUnit = PhaseUnit::Degrees;

    #[test]
    fn every_view_says_what_it_draws() {
        assert_eq!(AcMode::default(), AcMode::MagDb);
        assert_eq!(AcMode::MagDb.quantities(), [AcQuantity::Db]);
        assert_eq!(AcMode::Phase.quantities(), [AcQuantity::Phase]);
        assert_eq!(
            AcMode::DbPhase.quantities(),
            [AcQuantity::Db, AcQuantity::Phase]
        );
    }

    #[test]
    fn decibels_and_phase_of_ten_j() {
        // Analytical: |10j| = 10, so 20 dB, at 90 degrees.
        let v = Complex64::new(0.0, 10.0);
        for (quantity, name, unit, value, heading) in [
            (
                AcQuantity::Db,
                "v(out) dB",
                Unit::Decibel,
                20.0,
                "v(out) magnitude (dB)",
            ),
            (
                AcQuantity::Phase,
                "v(out) phase",
                Unit::Degree,
                90.0,
                "v(out) phase (°)",
            ),
        ] {
            assert_eq!(quantity.trace_name("v(out)"), name);
            assert_eq!(quantity.unit(Unit::Volt, D), Some(unit));
            assert!(
                (quantity.value(Unit::Volt, D, v) - value).abs() < 1e-12,
                "{quantity:?}"
            );
            assert_eq!(quantity.heading("v(out)", Unit::Volt, D), heading);
            assert_eq!(AcQuantity::strip(name), Some("v(out)"));
        }
        assert_eq!(AcQuantity::strip("v(out)"), None);
    }

    #[test]
    fn the_views_are_listed_in_order_with_their_names() {
        let listed = AcMode::ALL.map(|mode| (mode, mode.label()));
        assert_eq!(
            listed,
            [
                (AcMode::MagDb, "dB"),
                (AcMode::Linear, "Linear"),
                (AcMode::Phase, "Phase"),
                (AcMode::DbPhase, "dB + Phase"),
                (AcMode::LinearPhase, "Linear + Phase"),
            ]
        );
        assert_eq!(AcMode::Linear.quantities(), [AcQuantity::Magnitude]);
        assert_eq!(
            AcMode::LinearPhase.quantities(),
            [AcQuantity::Magnitude, AcQuantity::Phase]
        );
    }

    #[test]
    fn a_linear_magnitude_keeps_the_unit_of_its_signal() {
        let magnitude = AcQuantity::Magnitude;
        // Analytical: |3 + 4j| = 5, |10j| = 10, |0| = 0.
        for (re, im, expected) in [(3.0, 4.0, 5.0), (0.0, 10.0, 10.0), (0.0, 0.0, 0.0)] {
            let value = magnitude.value(Unit::Volt, D, Complex64::new(re, im));
            assert!((value - expected).abs() < 1e-12, "{re} {im}: {value}");
        }
        for unit in [Unit::Volt, Unit::Ampere, Unit::None] {
            assert_eq!(magnitude.unit(unit, D), Some(unit));
        }
        assert_eq!(magnitude.trace_name("v(out)"), "v(out) mag");
        assert_eq!(AcQuantity::strip("v(out) mag"), Some("v(out)"));
        for (signal, unit, heading) in [
            ("v(out)", Unit::Volt, "v(out) magnitude (V)"),
            ("i(v1)", Unit::Ampere, "i(v1) magnitude (A)"),
            ("gain", Unit::None, "gain magnitude"),
        ] {
            assert_eq!(magnitude.heading(signal, unit, D), heading);
        }
    }

    #[test]
    fn a_signal_in_decibels_is_not_converted_to_decibels_again() {
        // Regression: `let av = db(out/in)` was drawn as 20*log10(|av|). ngspice gives
        // -13.88 dB at 1 Hz in the 2N3904 follower; that is what has to be drawn.
        let av = Complex64::new(-13.88, 0.0);
        let db = AcQuantity::Db;
        assert_eq!(db.unit(Unit::Decibel, D), Some(Unit::Decibel));
        assert_eq!(db.value(Unit::Decibel, D, av), -13.88);
        // The same number as a plain complex signal is a magnitude, and gets the conversion.
        assert!((db.value(Unit::None, D, av) - 20.0 * 13.88_f64.log10()).abs() < 1e-12);
    }

    #[test]
    fn linear_undoes_the_decibels_of_a_level() {
        let lin = AcQuantity::Magnitude;
        assert_eq!(lin.unit(Unit::Decibel, D), Some(Unit::None));
        // Analytical: -3.0103 dB is a gain of 1/sqrt(2); 20 dB is 10; 0 dB is 1.
        for (db, gain) in [
            (-3.010_299_956_639_812, 0.5_f64.sqrt()),
            (20.0, 10.0),
            (0.0, 1.0),
        ] {
            let got = lin.value(Unit::Decibel, D, Complex64::new(db, 0.0));
            assert!((got - gain).abs() < 1e-12, "{db}: {got}");
            // Round trip: back through the dB view's formula.
            assert!((20.0 * got.log10() - db).abs() < 1e-9);
        }
    }

    #[test]
    fn a_level_has_no_phase_and_an_angle_has_only_a_phase() {
        assert_eq!(AcQuantity::Phase.unit(Unit::Decibel, D), None);
        for angle in [Unit::Radian, Unit::Degree] {
            assert_eq!(AcQuantity::Db.unit(angle, D), None);
            assert_eq!(AcQuantity::Magnitude.unit(angle, D), None);
            assert_eq!(AcQuantity::Phase.unit(angle, D), Some(Unit::Degree));
        }
    }

    #[test]
    fn phases_are_shown_in_degrees_or_in_radians_on_request() {
        // ngspice ph() gives radians: -pi/4 is -45 degrees (the RC low-pass at its corner).
        let ph = Complex64::new(-std::f64::consts::FRAC_PI_4, 0.0);
        let q = AcQuantity::Phase;
        assert!((q.value(Unit::Radian, D, ph) + 45.0).abs() < 1e-12);
        assert!((q.value(Unit::Radian, PhaseUnit::Radians, ph) - ph.re).abs() < 1e-15);
        assert_eq!(q.unit(Unit::Radian, PhaseUnit::Radians), Some(Unit::Radian));
        // A complex signal's phase follows the same choice: arg(10j) = 90 degrees = pi/2.
        let j = Complex64::new(0.0, 10.0);
        assert!((q.value(Unit::Volt, D, j) - 90.0).abs() < 1e-12);
        let rad = q.value(Unit::Volt, PhaseUnit::Radians, j);
        assert!((rad - std::f64::consts::FRAC_PI_2).abs() < 1e-12);
    }
}
