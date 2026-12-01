# Research: Linear Option and Compact View List for AC Results

Date: 2026-11-30. Code references are to version 0.4.4. No unknown remains open.

## R1. One place describes the AC views

**Decision**: a new module `src/ui/plot_pane/ac.rs` holds `AcMode` (moved from `view.rs`, with the
variants `MagDb`, `Linear`, `Phase`, `DbPhase`, `LinearPhase`) and a new `AcQuantity` (`Db`,
`Magnitude`, `Phase`). A view lists its quantities; a quantity knows its trace suffix, unit, value
and export heading.

**Rationale**: today `traces.rs` and `export.rs` repeat the same `matches!` on the mode and the
same conversion, and `view.rs` and `math.rs` repeat the suffixes `" dB"` and `" phase"`. A third
quantity would have to be added in four places.

**Alternatives considered**: adding a third branch in each place (four chances to forget one);
moving the types to the core crate (they describe what the plot pane shows, and nothing in the core
needs them).

## R2. Names, units and values of linear traces

**Decision**: the trace of a linear magnitude is named `<signal> mag`, has the unit of its signal
and holds `|v|`. Its export heading is `<signal> magnitude (<unit>)`, without parentheses when the
signal has no unit.

**Rationale**: `v(out) mag` differs from `v(out) dB` and `v(out) phase` in legends, readouts and
measurement rows (FR-003). The heading follows the existing `v(out) magnitude (dB)`. Axis
assignment, cursors, slopes and measurements already work from the unit of a trace
(`secondary_axis`, `Kind::applies_to`), so volts, amperes and plain ratios need no new code, and
frequency response measurements stay on dB traces (FR-009).

**Alternatives considered**: the bare signal name (not distinguishable, and equal to the name of a
real trace); `<signal> magnitude` (long in a legend).

## R3. Linear traces must be known to rename and rerun rules

**Decision**: the two lists of suffixes are replaced by one that comes from `AcQuantity::ALL`. A
measured or compared trace is also kept on a new run when its whole name is a signal name.

**Rationale**: `PlotView::on_new_results` drops measurements whose signal no longer exists, found by
stripping a suffix. Without `" mag"` in that list, every measurement of a linear trace would vanish
on the next run. `renamed` in `math.rs` has the same list for renaming and removing a math signal.
A math signal may itself be named such as `gain mag`; checking the whole name first keeps it.

**Alternatives considered**: storing the signal and the quantity separately in each measurement and
cursor attachment (a larger change with no user-visible benefit).

## R4. The Y axes fit the new values

**Decision**: the list calls a new `PlotView::set_ac_mode`. On a change it discards a pending Y
zoom, resets the right-axis zoom and, in the next frame, switches every plot back to automatic
bounds and then sets the X range that was on screen again, as `set_layout` does.

**Rationale**: the spec keeps the frequency range and the X cursors and fits the Y axes. Today a Y
axis that the user zoomed keeps its range through a view change, so after dB → Linear the traces
could lie outside the plot. The right-axis zoom is reset today only when the set of right units
changes, which it does not between dB + Phase and Linear + Phase. `egui_plot` applies bound
changes in order, so automatic bounds followed by an X range leaves the Y axis automatic and the X
range as it was. Before the first drawing there is no range to restore and everything is
automatic.

Y cursors need nothing new: `retain_y_cursors` removes those whose unit is gone. An X cursor
attached to a trace that disappears keeps its position and loses the attachment, as today.

**Alternatives considered**: setting only the Y axis to automatic and handing the X setting back
from `PlotUi::auto_bounds` (for a newly created stacked plot it reports the default, which would
override the linked X range); detecting the change inside the trace cache (it cannot tell a view
change from other rebuilds without more state); resetting the whole view (loses the X range).

## R5. The list

**Decision**: an `egui::ComboBox` where the three buttons were, with the hover text `AC view`, no
visible label, and a fixed width that fits the longest entry at the current text size. `Escape`
that closes the open list is consumed.

**Rationale**: it matches the analysis selector beside it and closes on a choice, an outside click
or `Escape` without extra code. A fixed width keeps the following controls still (spec, edge
cases). Consuming `Escape` follows the signal list (spec 004, research R3), so that closing the
list does not also cancel an operation on the schematic.

**Measured** at the default text size, in a 1280 × 820 window: the three buttons take 159 points
from the left of **dB** to the right of **Both**. The longest entry, **Linear + Phase**, is 103
points of text, so the closed list takes about 143 points with padding and arrow: **16 points, or
10 %, narrower**. Text widths are 19, 44, 42 and 78 points for the other entries. Both widths grow
with the text size; the list stays narrower up to the largest size, 32 points, by calculation, and
a test checks it.

**Alternatives considered**: a width that follows the chosen entry (about 59 points for **dB**, but
the controls after it would move); shorter entry names such as `Lin + Phase` (about 118 points,
26 % narrower, but the maintainer chose the names).

## R6. Frame times

**Measured** with a temporary release test on the current **Both** view, which costs about what
**Linear + Phase** will cost (two traces per signal):

| Content (complex signals × samples) | Pan, p95 | Cursor-free drag, p95 | First frame after a view change |
|-------------------------------------|----------|-----------------------|---------------------------------|
| 4 × 100 000 | 6.1 ms | 6.4 ms | 18 ms |
| 8 × 100 000 | 14.4 ms | 15.1 ms | 38 ms |
| 2 × 1 000 000 | 14.4 ms | 14.6 ms | 105 ms |

**Decision**: panning, zooming and cursor dragging meet 16.7 ms as they are. The one frame that
rebuilds the traces after a view change does not, on very large results; it already behaves so
today when the view changes or a signal is shown. The new performance test uses 8 signals of
20 000 samples for opening the list and changing views, and 4 signals of 100 000 samples for
panning and dragging in **Linear + Phase**. The limit for large results is recorded in the plan's
Complexity Tracking.

**Confirmed** (2026-11-30, release build, one test thread): opening the list and changing views
with 8 × 20 000 samples, 95th percentile 7.9 ms, slowest frame 13.0 ms; in **Linear + Phase** with
4 × 100 000 samples, panning 5.8 ms and cursor dragging 5.5 ms.

**Rationale**: an AC analysis normally gives hundreds to thousands of points (`.ac dec 100 10 1meg`
gives 501), so 160 000 samples is already demanding. Making the rebuild fit a frame at any size
means building traces off the interface thread, which touches signal selection and math as much as
this feature.

**Alternatives considered**: building in the background now (out of scope); keeping the traces of
every view in memory (the first change is still slow, and large results take several times the
memory).

## R7. Known limit of Linear + Phase with currents

With voltages, currents and phases on show in one plot, amperes and degrees share the right axis
and one map (`secondary_axis`). Currents of milliamperes next to phases of ±180 degrees then look
flat. This is today's rule for three units (FR-002). **View → Stacked plots** gives each unit its
own plot, and the manual says so.

A ratio without a unit sorts after degrees, so in **Linear + Phase** a lone ratio takes the right
axis and the phase the left. This also follows today's rule.

## R8. Version

**Decision**: each commit increments the patch version, starting from 0.4.4.

**Rationale**: saved files and settings stay compatible, and spec 011 treated an addition of this
kind so. The `AcMode` enum is public in the library crate, and adding variants and renaming `Both`
changes it. Nothing outside this repository is known to use it. If the maintainer counts that as an
incompatible change, Principle VII asks for 0.5.0 instead.

## R9. Documents outside the user manual

`docs/guide/simulation-techniques.md` says that AC results are shown in decibels or as a phase and
tells the reader to choose **Both**. Both sentences change. Its pictures of AC plots
(`source-ac.png`, `loop-gain.png`, `sweep-ac.png`) show the three buttons, and its PDF was printed
with a headless Chrome. No script in the repository produces either, and no Chrome was found on
this machine's `PATH`.

**Decision**: update the Markdown text. Retake the pictures and print the PDF only if a way to do
so is available; otherwise report both to the maintainer as outdated.

**Outcome** (2026-11-30): Chrome is installed as `google-chrome`, which the first search missed.
The pictures were retaken with a temporary screenshot test (light theme, the manual's window and
pane size) from the guide's example files. The PDF was printed with headless Chrome from a
temporary script whose style follows the earlier print: 17 pages as before, and the same words
apart from the two edited sentences and the places where pages break. Neither the test nor the
script is kept in the repository.
