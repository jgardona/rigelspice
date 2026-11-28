# Data Model: Oscilloscope and Measurement Tools

Core types live in `rigelspice-core` and hold no GUI types. View types live in the app crate.
Nothing here is written to circuit files; view state lasts for the session.

## Core

### Unit

`Volt`, `Ampere`, `Watt`, `Ohm`, `Siemens`, `Decibel`, `Degree`, `Second`, `Hertz`, `Percent`,
`None`.

- Declaration order of the Y units is the axis priority of research R4.
- `Percent` is used only by measurement values (duty cycle, overshoot).
- Products and quotients work on volt and ampere exponents; any result outside the table above
  is `None`. Expressions keep the exponents of every part and look the unit up at the end, so
  that an unknown combination stays unknown and V·V/V is volts again.
- Replaces the `&'static str` unit of a trace.

### XOrder

`Ascending`, `Descending`, `Unordered` (research R3). Derived from the scale vector. Equal
neighboring X values do not make data unordered.

### Series

A borrowed view `{ xs: &[f64], ys: &[f64] }` with equal lengths and ascending `xs`. The only input
of measurements, snapping and spectrum, so they cannot receive unordered data.

### Window

`{ start: f64, end: f64 }` in real X values with `start < end`. Built from two X cursors or the
visible range, then clipped to the data. Failure: `Unavailable::NoData` or
`Unavailable::EmptyWindow`.

### Measurement

`Result<Quantity { value: f64, unit }, Unavailable>`, computed per kind.

Kinds: `Minimum`, `Maximum`, `PeakToPeak`, `Mean`, `Rms`, `Period`, `Frequency`, `DutyCycle`,
`RiseTime`, `FallTime`, `Overshoot`, `SettlingTime`, `Delay`, `Phase`, `PeakGain`,
`PeakFrequency`, `LowerCutoff`, `UpperCutoff`, `Bandwidth`.

`Unavailable` reasons: `NoData`, `EmptyWindow`, `NoFullPeriod`, `NoEdge`, `Flat`, `NoStep`,
`NotSettled`, `PeriodsDiffer`, `NoCutoff`, `UnorderedX`, `NotForAnalysis`.

Each result also carries `skipped: usize`, the number of non-finite samples left out.

Which kinds apply: transient: amplitude, timing, step, pair. DC sweep: amplitude. AC: `Minimum`,
`Maximum`, `PeakToPeak`; frequency response on dB signals only. Definitions:
[contracts/measurements.md](contracts/measurements.md).

### Feature (snapping)

`Peak`, `Valley`, `ZeroCrossing`, found as X positions in a `Series`, given a significance
threshold.

### Expression

Parsed math expression: `Number`, `Signal(name)`, `Negate`, `Abs`, `Add`, `Subtract`, `Multiply`,
`Divide`.

- Parsing fails with a position and reason (`MathError`).
- Evaluation takes a plot and returns real or complex data of the plot's length with its unit, or
  `MathError::UnknownSignal`.
- Expressions refer to result signals only, so no cycles exist.

### Spectrum

`{ frequencies, amplitudes, resolution, max_frequency, window: Hann | Rectangular }`, from a
`Series`, a `Window` and a window function; fails with `TooFewSamples`.

## Application view state (`PlotView`)

| Field | Content | Rules |
|-------|---------|-------|
| `selected` | displayed signal names | as today |
| `layout` | `Combined` (default) or `Stacked` | |
| `mode` | `Waveform` (default) or `Spectrum` | spectrum only for transient; waveform state untouched while in it |
| `markers` | `bool`, default on | |
| `x_cursors` | two `Option<XCursor>`: `{ x, attach: Option<{ signal, snap }> }` | `snap`: `Free` (default) or `Samples` |
| `y_cursors` | two `Option<YCursor>`: `{ y, pane: Unit }` | removed when the pane's left unit changes or the pane disappears |
| `right_view` | right-axis zoom and offset | reset by **Reset view** and when the right units change |
| `measured` | signals with measurements, chosen kinds, optional pair | entries of vanished signals dropped on new results |
| `math` | list of `{ name, expression }` | names unique, also against result signals; kept when unavailable |
| `spectrum_view` | window function, frequency scale, own cursors | |

## State changes

- **New results**: caches cleared; selection and `measured` filtered to existing signals; math
  signals re-evaluated; attachments to vanished signals become free; cursors kept, then the Y cursor
  rule applied.
- **Signal hidden**: cursors attached to it keep their position and become free.
- **Selection or layout change**: axis units recomputed, then the Y cursor rule applied.

## Caches

Traces are rebuilt when results, selection, AC mode or math list change (as today). Reduced
drawing points are rebuilt when X range or pixel width change. Measurements are keyed by results,
signal and window. Spectra are keyed by results, signal, window and window function.
