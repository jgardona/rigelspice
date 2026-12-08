//! The grid of a logarithmic axis, as in Qucs-S: a strong line at every power of ten and lighter
//! lines at 2 to 9 times it, closing up toward the next power (spec 026, FR-001 to FR-004).
//!
//! `egui_plot` draws a logarithmic axis as `log10(value)`, so the powers of ten fall on whole
//! numbers. Qucs-S (`qucs/diagrams/diagram.cpp`, `calcAxisLogScale`) steps through the multiples
//! 1 to 9 of each power; the marks here follow that rule. The library weighs a line by the
//! `step_size` of its mark and drops lines and labels whose neighbours are too near, so the
//! weights below also decide what is dropped first.

use std::ops::RangeInclusive;

use egui_plot::{GridInput, GridMark};
use rigelspice_core::units::format_engineering;

/// The most powers of ten for which minor lines are made; a plot of more is a plot of no use.
const MAX_DECADES: f64 = 400.0;

/// The distance in points, between the spacing at which `egui_plot` hides a grid line and the
/// spacing at which it draws one at full strength, that a mark is weighed as. The library takes a
/// line's strength from the on-screen distance that its `step_size` stands for.
const FULL: f64 = 300.0;
/// The weight of the lightest and of the strongest minor line, in the same points.
const MINOR_LIGHTEST: f64 = 40.0;
const MINOR_STRONGEST: f64 = 80.0;
/// The distance in points between minor lines below which they are left out.
const MINOR_LEAST_GAP: f64 = 6.0;
/// The distance between minor lines that is wide enough for the strongest of them.
const MINOR_WIDE_GAP: f64 = 46.0;
/// The least distance in points between two powers of ten that are drawn: a label is about this
/// wide.
const DECADE_LEAST_GAP: f64 = 70.0;
/// The greatest power of ten, up and down, that a value can have: beyond it the value is 0 or
/// infinite, and a line or a label there would mean nothing.
pub(super) const LIMIT: f64 = 300.0;
/// The most marks made, whatever the range.
const MAX_MARKS: usize = 2_000;
/// The distance in points on which `GridInput::base_step_size` is based.
const BASE_POINTS: f64 = 8.0;

/// The grid marks of a logarithmic axis for the visible range of `input`, in plot coordinates
/// (the base 10 logarithm of the value). Returns no marks for a range that is not finite.
pub(super) fn log_marks(input: GridInput) -> Vec<GridMark> {
    let (a, b) = input.bounds;
    if !(a.is_finite() && b.is_finite()) || input.base_step_size <= 0.0 {
        return Vec::new();
    }
    let (lo, hi) = (a.min(b).max(-LIMIT), a.max(b).min(LIMIT));
    if lo > hi {
        return Vec::new();
    }
    // Plot units (decades) that stand for one point on the screen.
    let per_point = input.base_step_size / BASE_POINTS;
    let decade_points = 1.0 / per_point;
    // Powers of ten that are closer than a label is wide are thinned out to every 2nd, 5th, 10th,
    // and so on, so that neither the lines nor the labels run together when zoomed far out.
    let stride = nice_stride(DECADE_LEAST_GAP / decade_points);
    let first = (lo / stride).floor() * stride;
    let last = (hi / stride).ceil() * stride;
    let minors = stride == 1.0 && last - first <= MAX_DECADES;
    let mut marks = Vec::new();
    let mut n = first;
    while n <= last && marks.len() < MAX_MARKS {
        marks.push(GridMark {
            value: n,
            // The distance to the next line, as far as a line is weighed by it: from some
            // distance on, the line is at full strength.
            step_size: stride.min(FULL * per_point),
        });
        if minors {
            for k in 2..=9u8 {
                let k = f64::from(k);
                // The lines close up toward the next power: the nearer, the lighter, and those
                // that would run together are left out.
                let gap = ((k + 1.0) / k).log10() / per_point;
                if gap < MINOR_LEAST_GAP {
                    continue;
                }
                let wide = ((gap - MINOR_LEAST_GAP) / (MINOR_WIDE_GAP - MINOR_LEAST_GAP)).min(1.0);
                let weight = MINOR_LIGHTEST + (MINOR_STRONGEST - MINOR_LIGHTEST) * wide;
                marks.push(GridMark {
                    value: n + k.log10(),
                    step_size: weight * per_point,
                });
            }
        }
        n += stride;
    }
    marks.retain(|m| m.value >= lo && m.value <= hi);
    marks
}

/// The least whole number of decades, of the form 1, 2 or 5 times a power of ten, that is at least
/// `wanted`.
fn nice_stride(wanted: f64) -> f64 {
    if wanted <= 1.0 {
        return 1.0;
    }
    let power = 10f64.powf(wanted.log10().floor());
    [1.0, 2.0, 5.0, 10.0]
        .into_iter()
        .map(|m| m * power)
        .find(|s| *s >= wanted)
        .unwrap_or(10.0 * power)
}

/// The widest range in decades in which the lines at 2 to 9 times a power of ten are labelled too.
/// Over more decades their labels would run into those of the powers (spec 026, FR-004).
const MINOR_LABELS_UNDER: f64 = 1.2;

/// The greatest power of ten whose value is written with a unit prefix, as in `1000 THz`.
const MOST_NAMED_POWER: f64 = 15.0;

/// The label of a mark of a logarithmic frequency axis over `visible`: the value in engineering
/// notation at a power of ten, and nothing at the lines between powers unless less than about a
/// decade is in view.
pub(super) fn log_label(mark: f64, visible: &RangeInclusive<f64>) -> String {
    let power = (mark - mark.round()).abs() < 1e-9;
    if !power && visible.end() - visible.start() >= MINOR_LABELS_UNDER {
        return String::new();
    }
    // Beyond the prefixes of the units there is no name for the value: it is written as a power.
    if power && mark.abs() > MOST_NAMED_POWER {
        return format!("1e{} Hz", mark.round());
    }
    format_engineering(log_value(mark), "Hz")
}

/// The value at a mark of a logarithmic axis, with the rounding of the logarithm removed, so
/// that a mark at 2 × 10ⁿ reads exactly `2e<n>`.
pub(super) fn log_value(mark: f64) -> f64 {
    let power = mark.floor();
    let mantissa = 10f64.powf(mark - power);
    let snapped = (mantissa * 1e6).round() / 1e6;
    snapped * 10f64.powf(power)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn marks(lo: f64, hi: f64) -> Vec<GridMark> {
        marks_at(lo, hi, 0.01)
    }

    fn marks_at(lo: f64, hi: f64, base_step_size: f64) -> Vec<GridMark> {
        log_marks(GridInput {
            bounds: (lo, hi),
            base_step_size,
        })
    }

    #[test]
    fn a_decade_has_marks_at_one_to_nine_times_its_power() {
        // Source: Qucs-S calcAxisLogScale steps through 1..9 times each power of ten.
        let m = marks(0.0, 2.0);
        let values: Vec<f64> = m.iter().map(|m| 10f64.powf(m.value)).collect();
        for power in [1.0, 10.0] {
            for k in 1..=9 {
                let want = power * f64::from(k);
                assert!(
                    values.iter().any(|v| (v - want).abs() < 1e-9 * want),
                    "missing {want}"
                );
            }
        }
        assert!(values.iter().any(|v| (v - 100.0).abs() < 1e-9));
        assert_eq!(m.len(), 19, "1 to 9 twice and the top decade");
    }

    #[test]
    fn decade_lines_weigh_most_and_minor_lines_close_up() {
        // 160 points to the decade: the nearest minor lines are 7 points apart.
        let m = marks_at(0.0, 1.0, 0.05);
        let weight = |v: f64| {
            m.iter()
                .find(|m| (m.value - v).abs() < 1e-12)
                .map(|m| m.step_size)
                .expect("mark")
        };
        let minors: Vec<f64> = (2..=9).map(|k| weight(f64::from(k).log10())).collect();
        assert!(minors.iter().all(|&w| w < weight(0.0)));
        assert!(
            minors.windows(2).all(|w| w[0] > w[1]),
            "weights fall toward the next decade"
        );
    }

    #[test]
    fn less_than_a_decade_keeps_its_minor_marks() {
        // 2 (0.301), 3 (0.477), 4 (0.602) and 5 (0.699) lie in 0.2..0.7.
        let m = marks(0.2, 0.7);
        assert_eq!(m.len(), 4);
    }

    #[test]
    fn a_range_of_very_many_decades_keeps_every_nth_decade_only() {
        // 600 decades over 800 points: a decade is 1.3 points, so every 100th is kept (70 points
        // are wanted between lines; 100 decades are 133).
        let m = marks_at(-300.0, 300.0, 600.0 / 800.0 * 8.0);
        assert!(m.len() <= 8, "{} marks", m.len());
        assert!(
            m.windows(2)
                .all(|w| (w[1].value - w[0].value - 100.0).abs() < 1e-9)
        );
        // And the lines are weighed by the distance between them, which the library can judge.
        assert!(m.iter().all(|m| m.step_size == 100.0));
    }

    #[test]
    fn strides_are_one_two_or_five_times_a_power_of_ten() {
        for (wanted, stride) in [
            (0.2, 1.0),
            (1.0, 1.0),
            (1.5, 2.0),
            (3.0, 5.0),
            (6.0, 10.0),
            (120.0, 200.0),
        ] {
            assert_eq!(nice_stride(wanted), stride, "wanted {wanted}");
        }
    }

    #[test]
    fn minor_lines_that_would_run_together_are_left_out() {
        // 20 points to the decade: from 5 on the lines are under 6 points apart.
        let m = marks_at(0.0, 1.0, 0.4);
        let minors = m.iter().filter(|m| m.step_size < 300.0 * 0.4 / 8.0).count();
        assert!(minors < 8, "{minors} minor lines of 8 kept");
        assert!(m.iter().any(|m| m.value == 0.0), "the decades stay");
    }

    #[test]
    fn a_range_that_is_not_finite_has_no_marks() {
        assert!(marks(f64::NAN, 1.0).is_empty());
        assert!(marks(0.0, f64::INFINITY).is_empty());
    }

    #[test]
    fn only_the_powers_are_labelled_over_a_wide_range() {
        assert_eq!(log_label(3.0, &(0.0..=9.0)), "1 kHz");
        assert_eq!(log_label(3.0 + 2f64.log10(), &(0.0..=9.0)), "");
        // Under a decade, the lines between the powers are labelled too.
        assert_eq!(log_label(3.0 + 2f64.log10(), &(2.9..=3.6)), "2 kHz");
    }

    #[test]
    fn no_mark_lies_beyond_the_values_that_exist() {
        let m = marks_at(-1e6, 1e6, 1e4);
        assert!(m.iter().all(|m| m.value.abs() <= LIMIT), "{m:?}");
        assert!(marks_at(400.0, 500.0, 0.01).is_empty());
    }

    #[test]
    fn very_large_and_small_powers_are_written_as_powers() {
        assert_eq!(log_label(-100.0, &(-300.0..=300.0)), "1e-100 Hz");
        assert_eq!(log_label(200.0, &(-300.0..=300.0)), "1e200 Hz");
        assert_eq!(log_label(-9.0, &(-30.0..=30.0)), "1 nHz");
    }

    #[test]
    fn values_at_marks_are_exact() {
        assert_eq!(log_value(3.0 + 2f64.log10()), 2000.0);
        assert_eq!(log_value(-3.0), 1e-3);
        assert_eq!(log_value(0.0), 1.0);
    }
}
