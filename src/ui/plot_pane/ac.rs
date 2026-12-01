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

    /// The unit of this quantity of a signal in `signal`.
    pub(super) fn unit(self, signal: Unit) -> Unit {
        match self {
            AcQuantity::Db => Unit::Decibel,
            AcQuantity::Magnitude => signal,
            AcQuantity::Phase => Unit::Degree,
        }
    }

    /// This quantity of one complex value.
    pub(super) fn value(self, value: Complex64) -> f64 {
        match self {
            AcQuantity::Db => to_db(value),
            AcQuantity::Magnitude => value.abs(),
            AcQuantity::Phase => to_phase_deg(value),
        }
    }

    /// The heading of the exported column of this quantity of `signal`, a signal in `unit`.
    pub(super) fn heading(self, signal: &str, unit: Unit) -> String {
        let what = match self {
            AcQuantity::Db | AcQuantity::Magnitude => "magnitude",
            AcQuantity::Phase => "phase",
        };
        match self.unit(unit).symbol() {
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
    // The key that closed the open list does nothing else, as with the signal list.
    if list.inner.is_some() {
        ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
            assert_eq!(quantity.unit(Unit::Volt), unit);
            assert!((quantity.value(v) - value).abs() < 1e-12, "{quantity:?}");
            assert_eq!(quantity.heading("v(out)", Unit::Volt), heading);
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
            let value = magnitude.value(Complex64::new(re, im));
            assert!((value - expected).abs() < 1e-12, "{re} {im}: {value}");
        }
        for unit in [Unit::Volt, Unit::Ampere, Unit::None] {
            assert_eq!(magnitude.unit(unit), unit);
        }
        assert_eq!(magnitude.trace_name("v(out)"), "v(out) mag");
        assert_eq!(AcQuantity::strip("v(out) mag"), Some("v(out)"));
        for (signal, unit, heading) in [
            ("v(out)", Unit::Volt, "v(out) magnitude (V)"),
            ("i(v1)", Unit::Ampere, "i(v1) magnitude (A)"),
            ("gain", Unit::None, "gain magnitude"),
        ] {
            assert_eq!(magnitude.heading(signal, unit), heading);
        }
    }
}
