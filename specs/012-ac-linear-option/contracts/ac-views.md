# UI Contract: AC Views

What the user, and a test that drives the interface, can rely on.

## The AC view list

| Property | Value |
|----------|-------|
| Place | plot pane header, between **Math…** and **Reset view**, spaced like the buttons, with no separator line |
| Present | only when the result on show is of an AC analysis |
| Kind | drop-down list (accessibility role combo box); its value is the entry in use |
| Hover text | `AC view` |
| Entries | `dB`, `Linear`, `Phase`, `dB + Phase`, `Linear + Phase`, in this order |
| Width when closed | the same for every entry, and less than the three buttons took (159 points at the default text size) |
| Open | click; the entry in use is marked |
| Choose | click an entry: the list closes and the plot changes |
| Dismiss | click outside or `Escape`: the list closes, nothing else changes |

No control named `Both` and no separate view buttons remain.

## What each view shows

For a complex signal `v(out)` in volts:

| View | Legend entries | Y axes |
|------|----------------|--------|
| dB | `v(out) dB` | dB |
| Linear | `v(out) mag` | V |
| Phase | `v(out) phase` | ° |
| dB + Phase | `v(out) dB`, `v(out) phase (right)` | dB, ° |
| Linear + Phase | `v(out) mag`, `v(out) phase (right)` | V, ° |

With several units, the axis rules of today apply. In **Linear** and **Linear + Phase** the order is
V, A, W, Ω, S, then °, then no unit: the first takes the left axis and the others share the right
one.

## Measurements

| Trace | Offered |
|-------|---------|
| `… mag` | Minimum, Maximum, Peak to peak, in the unit of the signal |
| `… dB` | those, and the frequency response measurements |
| `… phase` | Minimum, Maximum, Peak to peak |

## Data export

First column `frequency (Hz)`, then per shown complex signal:

| View | Columns |
|------|---------|
| Linear | `v(out) magnitude (V)` |
| Linear + Phase | `v(out) magnitude (V)`, `v(out) phase (°)` |
| dB, Phase, dB + Phase | as today |
