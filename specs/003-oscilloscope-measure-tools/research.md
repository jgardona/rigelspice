# Research: Oscilloscope and Measurement Tools

**Date**: 2026-11-28 | **Spec**: [spec.md](spec.md)

Measurements below were made with scratch programs that are not part of the repository. They use
the locked versions (`egui` 0.37, `egui_plot` 0.38), the offscreen renderer of `egui_kittest`, and
ngspice-47 results of the reported rectifier (`SIN(0 1 1k)`, `.tran 1u 10m`, 10 008 samples). Test
tasks must reproduce R1, R2, R3 and R4 inside the repository.

## R1. Cause of the uneven waveform

**Decision**: turn off the band mode of `egui_plot` lines (`Line::allow_band(false)`) and draw
traces `max(1.5 points, 2 physical pixels)` wide.

**Finding**: the reported defect reproduces offscreen. When a line is x-monotonic and has more
points than about one per screen point, `egui_plot` 0.38 replaces the stroked line by a filled
"band": it groups points into one-point-wide buckets and draws their vertical extent
(`items/series.rs`, `band_points`). `allow_band` is `true` by default. On steep edges this produces
the bright dashes of the report.

Peak brightness along the steep edges of the rectifier (SC-001 allows 20 % variation):

| Screen scale | Band on, 1.5 pt (today) | Band off, 1.5 pt | Band off, ≥ 2 px |
|--------------|-------------------------|------------------|------------------|
| 100 % | 85 % | 24 % | 0 % |
| 125 % | 41 % | 6 % | 0 % |
| 200 % | 35 % | 0 % | 0 % |

The "≥ 2 px" width also gave 0 % at 150 % and 300 %.

Band mode also draws noise inaccurately. Vertical extent per pixel column, compared with the line
through every sample (noisy sine with single-sample spikes, 5 000 to 1 000 000 samples):

| Drawing | Samples not covered | Drawn beyond the samples | Columns off by more than 1 px |
|---------|---------------------|--------------------------|-------------------------------|
| Band on (today), 100 % and 125 % | 4–11 px | 11–18 px | 10–58 |
| Band on (today), 200 % | some columns empty | 16–20 px | 9–25 |
| Band off, ≥ 2 px | ≤ 0.1 px | ≤ 0.5 px | 0 |

Over a wider sweep (100 % to 300 %, 300 to 200 000 samples, three noise levels) the worst case with
band mode off was one column 1.2 px beyond the samples, at 300 % with 300 samples (a line join).

**Alternatives considered**:

- *Wider line only*: does not help; the band is drawn at any width.
- *Multisampling*: acts on triangle edges and leaves the band geometry unchanged.
- *A custom plot item or own tessellation*: not needed; the standard stroked line meets SC-001 to
  SC-003 once band mode is off.
- *Earlier hypothesis (thin lines on the pixel grid)*: explains only the smaller 24 % variation
  that remains with band mode off.

## R2. Decimation

**Decision**: keep first, minimum, maximum and last sample of every physical pixel column (M4),
in index order, without duplicates. Columns = plot area width in points × pixels per point. The
overview for traces above 200 000 samples stores M4 points too, and is used only while at least two
overview columns fall in each screen column.

**Rationale**: FR-003 requires the first and last sample. FR-004 requires physical pixels; today
the column count is the widget width in points. The current min/max reduction already met SC-003 in
the tests of R1, so M4 is a refinement and not the fix for the report.

**Alternatives considered**: handing every sample to the plot (too slow at 1 000 000 samples);
smoothing or averaging (forbidden by FR-002).

## R3. X order of results

**Finding** (code reading and one experiment): `decimate_min_max` uses binary searches that require
ascending X. A DC sweep from high to low has descending X: in a zoomed range the function returned
all 101 points of a test sweep, where the same data ascending returned 63. Its result for
descending data is not defined. A sweep over two sources has X that restarts. `interpolate` handles
descending X but not restarts.

**Decision**: classify each result as `Ascending`, `Descending` or `Unordered`. Plot traces are
stored ascending (descending data is reversed once when traces are built). Unordered data is split
into monotonic runs for drawing, descending ones reversed, so that sweeps from high to low over two
sources stay whole; cursor values, snapping and order-dependent measurements read
"not available". Export keeps the simulator's order.

## R4. Y unit and axis assignment

**Finding** (code reading): the Y readout takes the unit of the first trace
(`plot_pane.rs`, `readout`), while the cursor lives on the left axis, which is volts whenever a
voltage is shown. All other units share the right axis under the label of the first one. ngspice
normally lists voltages before currents, so the first symptom needs an unusual vector order; a test
builds such a result.

**Decision**: order units by a fixed priority: V, A, W, Ω, S, dB, °, no unit. The highest present
unit takes the left axis; all others share the right axis, labeled with all of them. A cursor value
carries a unit only when its axis holds exactly one. Each Y cursor records the pane and the left
unit it was placed on, and is removed when that unit changes (FR-007b).

## R5. Axis zoom and stacked plots

**Decision**: stacked view is one plot per unit, joined with `link_axis` and `link_cursor` on X,
with equal Y axis widths and the X label on the lowest plot. X-axis drag zoom stays the library's.
Y-axis drag and scroll zoom is handled by RigelSpice (library Y-axis drag disabled), because the
library applies a drag on either Y axis to the same bounds. Zooming the right axis changes the
map from right-axis values to plot coordinates and leaves the left bounds unchanged.

**Alternatives considered**: the library's axis drag for the right axis (cannot zoom it alone);
always stacking units (spec keeps two axes as the default).

## R6. Settling time and an unsettled signal

**Finding**: FR-019 defines the final value as the value at the window end, so the signal always
ends inside the band, and "has not settled" needs a rule.

**Decision**: settling time is "not available" unless the signal stays inside the 2 % band for at
least the last 10 % of the window. FR-019 of the spec states this.

## R7. Spectrum

**Decision**: resample the window by linear interpolation onto a uniform grid of N points, N the
next power of two at or above the sample count (limits 1 024 and 2^20); apply Hann or no window;
zero-pad to 4 N; transform with an in-house radix-2 FFT; scale by the sum of the window weights so
that a sine of amplitude A reads A. Fewer than 16 samples in the window: no spectrum. The view
states resolution 1 / window length and highest frequency N / (2 × window length). The result is
computed once per signal, window and window function.

**Rationale**: without zero padding a Hann window can read a sine between bins up to 1.4 dB low,
beyond SC-007 (0.5 dB); four-fold padding reduces this to about 0.1 dB. Linear interpolation lowers
amplitude by less than 0.1 dB with 20 or more samples per period. A radix-2 transform is small and
testable against a direct DFT.

**Alternatives considered**: the `rustfft`/`realfft` crates (new dependencies for one call);
non-uniform DFT (too slow for 1 000 000 samples).

**Check during implementation**: SC-007 (2 s) in the release performance test at 2^22 points.

## R8. Math expressions

**Decision**: an in-house recursive descent parser in the core, with the grammar of
[contracts/math-expressions.md](contracts/math-expressions.md). Units are exponent pairs over volt
and ampere. Numbers reuse `units::parse_spice_number`. Complex arithmetic extends the existing
`Complex64`.

**Alternatives considered**: an expression crate (new dependency, no unit algebra, no complex SPICE
suffix handling); passing expressions to ngspice (requires a new simulation per edit).

## R9. Export

**Decision**: CSV is written by the core to any `io::Write`, using Rust's shortest round-trip float
formatting (SC-008). The image comes from `Context::request_screenshot`, cropped to the plot area
and encoded with the `png` crate. The app crate adds `png = "0.18"` (MIT OR Apache-2.0); it is
already in the dependency tree through `epaint`, so nothing new is compiled.

**Alternatives considered**: rendering the plot offscreen at a chosen size (a second renderer in
the application); the `image` crate (much larger than needed).

## R10. Testing the drawing

**Decision**: render tests use the offscreen renderer (`egui_kittest` feature `wgpu`, added to the
dev-dependency) behind the crate feature `render-tests`, and measure SC-001 and SC-003 on pixels.
They need a graphics adapter (hardware or software), as the quality gate with `--all-features`
runs them.

**Alternatives considered**: comparing stored screenshots (breaks on renderer updates and does not
measure the criteria); testing the shapes only (would not have caught R1).

## R11. Pointer values, cursor labels, markers

**Decision**: library item hovering is disabled for traces, because it reports reduced drawing
points; RigelSpice shows its own pointer readout (FR-006, FR-011). Cursor names are painted over
the plot from its transform, so they do not enter the legend or change automatic bounds. A sample
marker is drawn when both neighboring samples are at least 8 points away on screen.
