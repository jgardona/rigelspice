//! The measurements that can be chosen, and their evaluation.

use crate::signal::unit::Unit;
use crate::sim::AnalysisKind;

use super::{
    Amplitude, Measured, Reading, Response, Series, Step, Timing, Unavailable, Window, amplitude,
    delay_phase, response, step, timing,
};

/// A measurement of one signal over a window.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Kind {
    /// Smallest value.
    Minimum,
    /// Largest value.
    Maximum,
    /// Largest minus smallest value.
    PeakToPeak,
    /// Mean over X.
    Mean,
    /// Root of the mean square over X.
    Rms,
    /// Time of one period.
    Period,
    /// Inverse of the period.
    Frequency,
    /// Share of time above the middle level.
    DutyCycle,
    /// Time from 10 % to 90 %.
    RiseTime,
    /// Time from 90 % to 10 %.
    FallTime,
    /// How far a step goes beyond its final value.
    Overshoot,
    /// Time until a step stays near its final value.
    SettlingTime,
    /// Time between the rising crossings of two signals.
    Delay,
    /// The delay as an angle of the period.
    Phase,
    /// Largest gain of a frequency response.
    PeakGain,
    /// Frequency of the largest gain.
    PeakFrequency,
    /// Frequency below the peak at which the gain is 3.01 dB under it.
    LowerCutoff,
    /// Frequency above the peak at which the gain is 3.01 dB under it.
    UpperCutoff,
    /// Distance between the cutoffs.
    Bandwidth,
}

impl Kind {
    /// Every measurement, in the order in which they are listed.
    pub const ALL: [Kind; 19] = [
        Kind::Minimum,
        Kind::Maximum,
        Kind::PeakToPeak,
        Kind::Mean,
        Kind::Rms,
        Kind::Period,
        Kind::Frequency,
        Kind::DutyCycle,
        Kind::RiseTime,
        Kind::FallTime,
        Kind::Overshoot,
        Kind::SettlingTime,
        Kind::Delay,
        Kind::Phase,
        Kind::PeakGain,
        Kind::PeakFrequency,
        Kind::LowerCutoff,
        Kind::UpperCutoff,
        Kind::Bandwidth,
    ];

    /// Those shown for a signal until the user chooses otherwise, as far as they apply.
    pub const DEFAULT: [Kind; 6] = [
        Kind::Minimum,
        Kind::Maximum,
        Kind::PeakToPeak,
        Kind::Mean,
        Kind::Rms,
        Kind::Frequency,
    ];

    /// The name shown to the user.
    pub fn label(self) -> &'static str {
        match self {
            Kind::Minimum => "Minimum",
            Kind::Maximum => "Maximum",
            Kind::PeakToPeak => "Peak-to-peak",
            Kind::Mean => "Mean",
            Kind::Rms => "RMS",
            Kind::Period => "Period",
            Kind::Frequency => "Frequency",
            Kind::DutyCycle => "Duty cycle",
            Kind::RiseTime => "Rise time",
            Kind::FallTime => "Fall time",
            Kind::Overshoot => "Overshoot",
            Kind::SettlingTime => "Settling time",
            Kind::Delay => "Delay",
            Kind::Phase => "Phase",
            Kind::PeakGain => "Peak gain",
            Kind::PeakFrequency => "Peak frequency",
            Kind::LowerCutoff => "Lower cutoff",
            Kind::UpperCutoff => "Upper cutoff",
            Kind::Bandwidth => "Bandwidth",
        }
    }

    /// Whether the measurement compares two signals, and so is evaluated by [`evaluate_pair`].
    pub fn is_pair(self) -> bool {
        matches!(self, Kind::Delay | Kind::Phase)
    }

    /// Whether the measurement means something for a signal in `unit` of a result of this
    /// analysis (spec 003, FR-016 to FR-021): timing, step and pair measurements need a
    /// transient result, and the frequency response a gain in decibels of an AC result.
    /// Operating points have no waveform to measure.
    pub fn applies_to(self, analysis: &AnalysisKind, unit: Unit) -> bool {
        let extremes = matches!(self, Kind::Minimum | Kind::Maximum | Kind::PeakToPeak);
        let frequency_response = matches!(
            self,
            Kind::PeakGain
                | Kind::PeakFrequency
                | Kind::LowerCutoff
                | Kind::UpperCutoff
                | Kind::Bandwidth
        );
        match analysis {
            AnalysisKind::Transient => !frequency_response,
            AnalysisKind::DcSweep | AnalysisKind::Other(_) => {
                extremes || matches!(self, Kind::Mean | Kind::Rms)
            }
            AnalysisKind::Ac | AnalysisKind::Spectrum => {
                extremes || (frequency_response && unit == Unit::Decibel)
            }
            AnalysisKind::Op => false,
        }
    }
}

/// Evaluates `kinds` for a signal in `unit` over `window`, each family of measurements once.
pub fn evaluate(
    kinds: &[Kind],
    series: &Series<'_>,
    window: Window,
    unit: Unit,
    analysis: &AnalysisKind,
) -> Vec<(Kind, Reading)> {
    let mut amplitudes: Option<Result<Amplitude, Unavailable>> = None;
    let mut timings: Option<Result<Timing, Unavailable>> = None;
    let mut steps: Option<Result<Step, Unavailable>> = None;
    let mut responses: Option<Result<Response, Unavailable>> = None;
    kinds
        .iter()
        .map(|&kind| {
            let reading = if !kind.applies_to(analysis, unit) || kind.is_pair() {
                Reading {
                    result: Err(Unavailable::NotForAnalysis),
                    skipped: 0,
                }
            } else {
                match kind {
                    Kind::Minimum | Kind::Maximum | Kind::PeakToPeak | Kind::Mean | Kind::Rms => {
                        let a = *amplitudes.get_or_insert_with(|| amplitude(series, window));
                        let value = a.map(|a| match kind {
                            Kind::Minimum => a.minimum,
                            Kind::Maximum => a.maximum,
                            Kind::PeakToPeak => a.peak_to_peak,
                            Kind::Mean => a.mean,
                            _ => a.rms,
                        });
                        Reading {
                            result: value.map(|value| Measured { value, unit }),
                            skipped: a.map_or(0, |a| a.skipped),
                        }
                    }
                    Kind::Period
                    | Kind::Frequency
                    | Kind::DutyCycle
                    | Kind::RiseTime
                    | Kind::FallTime => {
                        let t = *timings.get_or_insert_with(|| timing(series, window));
                        let (value, unit) = match kind {
                            Kind::Period => (t.and_then(|t| t.period), Unit::Second),
                            Kind::Frequency => (t.and_then(|t| t.frequency), Unit::Hertz),
                            Kind::DutyCycle => (
                                t.and_then(|t| t.duty_cycle).map(|d| 100.0 * d),
                                Unit::Percent,
                            ),
                            Kind::RiseTime => (t.and_then(|t| t.rise_time), Unit::Second),
                            _ => (t.and_then(|t| t.fall_time), Unit::Second),
                        };
                        Reading {
                            result: value.map(|value| Measured { value, unit }),
                            skipped: t.map_or(0, |t| t.skipped),
                        }
                    }
                    Kind::Overshoot | Kind::SettlingTime => {
                        let s = *steps.get_or_insert_with(|| step(series, window));
                        let (value, unit) = if kind == Kind::Overshoot {
                            (s.map(|s| 100.0 * s.overshoot), Unit::Percent)
                        } else {
                            (s.and_then(|s| s.settling_time), Unit::Second)
                        };
                        Reading {
                            result: value.map(|value| Measured { value, unit }),
                            skipped: s.map_or(0, |s| s.skipped),
                        }
                    }
                    Kind::PeakGain
                    | Kind::PeakFrequency
                    | Kind::LowerCutoff
                    | Kind::UpperCutoff
                    | Kind::Bandwidth => {
                        let r = *responses.get_or_insert_with(|| response(series, window));
                        let (value, unit) = match kind {
                            Kind::PeakGain => (r.map(|r| r.peak_gain), unit),
                            Kind::PeakFrequency => (r.map(|r| r.peak_frequency), Unit::Hertz),
                            Kind::LowerCutoff => (r.and_then(|r| r.lower_cutoff), Unit::Hertz),
                            Kind::UpperCutoff => (r.and_then(|r| r.upper_cutoff), Unit::Hertz),
                            _ => (r.and_then(|r| r.bandwidth), Unit::Hertz),
                        };
                        Reading {
                            result: value.map(|value| Measured { value, unit }),
                            skipped: r.map_or(0, |r| r.skipped),
                        }
                    }
                    // Handled above: a single signal has neither.
                    Kind::Delay | Kind::Phase => Reading {
                        result: Err(Unavailable::NotForAnalysis),
                        skipped: 0,
                    },
                }
            };
            (kind, reading)
        })
        .collect()
}

/// Compares two signals of a transient result over `window`: delay and phase.
pub fn evaluate_pair(
    first: &Series<'_>,
    second: &Series<'_>,
    window: Window,
) -> [(Kind, Reading); 2] {
    let pair = delay_phase(first, second, window);
    let skipped = pair.map_or(0, |p| p.skipped);
    let reading = |value: Result<f64, Unavailable>, unit| Reading {
        result: value.map(|value| Measured { value, unit }),
        skipped,
    };
    [
        (Kind::Delay, reading(pair.map(|p| p.delay), Unit::Second)),
        (
            Kind::Phase,
            reading(pair.and_then(|p| p.phase), Unit::Degree),
        ),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn which_measurements_apply_to_which_analysis() {
        let in_unit = |a: &AnalysisKind, unit| {
            Kind::ALL
                .iter()
                .filter(|k| k.applies_to(a, unit))
                .map(|k| k.label())
                .collect::<Vec<_>>()
        };
        let applying = |a: &AnalysisKind| in_unit(a, Unit::Volt);
        // Everything but the five of a frequency response.
        assert_eq!(applying(&AnalysisKind::Transient).len(), 14);
        assert_eq!(
            in_unit(&AnalysisKind::Ac, Unit::Decibel),
            [
                "Minimum",
                "Maximum",
                "Peak-to-peak",
                "Peak gain",
                "Peak frequency",
                "Lower cutoff",
                "Upper cutoff",
                "Bandwidth"
            ]
        );
        assert_eq!(in_unit(&AnalysisKind::Ac, Unit::Degree).len(), 3);
        assert_eq!(
            applying(&AnalysisKind::DcSweep),
            ["Minimum", "Maximum", "Peak-to-peak", "Mean", "RMS"]
        );
        assert_eq!(
            applying(&AnalysisKind::Ac),
            ["Minimum", "Maximum", "Peak-to-peak"]
        );
        assert!(applying(&AnalysisKind::Op).is_empty());
    }

    #[test]
    fn values_carry_their_units() {
        // A square wave: 2 V for a quarter of every second.
        let xs = [0.0, 0.0, 0.25, 0.25, 1.0, 1.0, 1.25, 1.25, 2.0, 2.0, 2.25];
        let ys = [0.0, 2.0, 2.0, 0.0, 0.0, 2.0, 2.0, 0.0, 0.0, 2.0, 2.0];
        let series = Series::new(&xs, &ys).unwrap();
        let window = Window::new(0.0, 2.25, &series).unwrap();
        let kinds = [
            Kind::Maximum,
            Kind::Frequency,
            Kind::DutyCycle,
            Kind::Period,
        ];
        let out = evaluate(
            &kinds,
            &series,
            window,
            Unit::Ampere,
            &AnalysisKind::Transient,
        );
        let values: Vec<(f64, Unit)> = out
            .iter()
            .map(|(_, r)| {
                let m = r.result.expect("available");
                (m.value, m.unit)
            })
            .collect();
        assert_eq!(
            values,
            [
                (2.0, Unit::Ampere),
                (1.0, Unit::Hertz),
                (25.0, Unit::Percent),
                (1.0, Unit::Second),
            ]
        );
        let ac = evaluate(&kinds, &series, window, Unit::Decibel, &AnalysisKind::Ac);
        assert_eq!(ac[1].1.result, Err(Unavailable::NotForAnalysis));
    }
}
