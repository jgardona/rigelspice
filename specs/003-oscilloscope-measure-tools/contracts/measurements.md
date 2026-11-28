# Contract: Measurement Definitions

Inputs are a series with ascending X and a window `[a, b]`. The signal is the straight lines
between samples. Values at `a` and `b` are interpolated and included. Non-finite samples break the
line, are left out, and are counted.

`min`, `max` are over the window; `pp = max − min`.

## Amplitude

| Name | Definition |
|------|------------|
| Minimum, Maximum, Peak-to-peak | `min`, `max`, `pp` |
| Mean | ∫y dx / L, with L the length covered by finite segments |
| RMS | √(∫y² dx / L); one segment of width h contributes h·(y0² + y0·y1 + y1²)/3 |

## Timing (transient)

`mid = (min + max)/2`, `h = 0.05·pp`.

- A **rising crossing** is armed when y ≤ mid − h. Its time is the first upward crossing of `mid`
  after arming, accepted when y then reaches mid + h. Falling crossings mirror this.
- **Period** = (last − first rising crossing) / (count − 1); needs two. **Frequency** = 1/period.
- **Duty cycle** = time above `mid` between the first and last rising crossing / that time span.
- **Rise time**: levels `lo = min + 0.1·pp`, `hi = min + 0.9·pp`. First time y reaches `hi` after
  having been at or below `lo`, minus the last upward crossing of `lo` before it (or the sample at
  or below `lo` that starts the edge). **Fall time** mirrors this.
- `pp = 0`: all timing values are `Flat`.

## Step response (transient)

`initial = y(a)`, `final = y(b)`, `step = final − initial`; `step = 0` is `NoStep`.

- **Overshoot** = max(0, largest excursion past `final` in the direction of the step) / |step|,
  as a percentage.
- **Settling time** = time of the last entry into `final ± 0.02·|step|`, minus `a`. `NotSettled`
  when that time lies in the last 10 % of the window.

## Two signals (transient)

- **Delay** = (rising crossing of B nearest to the first rising crossing of A) − (that crossing of
  A). Each signal uses its own `mid` and `h`.
- **Phase** = −360 · delay / period of A, wrapped into (−180, 180]. `PeriodsDiffer` when the
  periods differ by more than 1 %.

## Frequency response (AC, dB signals)

X is frequency; interpolation is linear in dB against log10 frequency.

- **Peak gain**, **Peak frequency**: the largest sample in the window.
- **Lower / Upper cutoff**: first frequency below / above the peak where the gain reaches
  peak − 3.01 dB; otherwise `NoCutoff`.
- **Bandwidth** = upper − lower, when both exist.

## Cursor slopes

Per displayed signal: `Δ = y(X2) − y(X1)`; slope `Δ / ΔX` in unit per X unit. AC: `Δ` divided by
log10(f2) − log10(f1), per decade. `ΔX = 0`: not available.

## Snapping features

- **Peak**: a sample (the middle one of a flat top) from which the signal falls on both sides by at
  least 1 % of the visible peak-to-peak before rising higher. **Valley** mirrors this. End samples
  are neither.
- **Zero crossing**: interpolated position where the signal changes sign. A stretch at exactly
  zero between two signs counts once, at its middle.

## Reference values for tests

| Signal | Expected | Source |
|--------|----------|--------|
| sine, amplitude A, whole periods | mean 0, RMS A/√2 | analytical |
| pulse with duty D between 0 and V | mean D·V, RMS V·√D (ideal edges) | analytical |
| RC step, time constant τ, window ≥ 10 τ | rise time τ·ln 9 | analytical |
| series RLC step, damping ζ < 1 | overshoot exp(−πζ/√(1 − ζ²)) | analytical |
| RLC step, 2 % settling | computed from the analytical response on a fine grid | analytical |
| RC low-pass AC | upper cutoff 1/(2πRC) | analytical |

Tolerances are those of SC-004.
