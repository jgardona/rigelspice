# Feature Specification: Oscilloscope and Measurement Tools

**Feature Branch**: `feature/enhance-osciloscope-measure-tools`

**Created**: 2026-11-28

**Status**: Draft

**Input**: User description: "We can use all that you wrote above." The text referred to is the proposal made in answer to "We need to enhance the oscope and measure tools. [...] I think we can add antialiasing for the waveform that does not affect the detection of noise." Agreed scope: cleaner waveform drawing that never hides noise; better cursors; automatic measurements (amplitude, timing, step response, two signals, AC analysis); separate stacked plots; zoom on one axis; math signals; frequency spectrum; data and image export; and the fix for the Y cursor unit.

This feature extends [001-ngspice-circuit-editor](../001-ngspice-circuit-editor/spec.md).
References written as "001 FR-xxx" point to that specification. Everything it requires stays in
force unless this document says otherwise.

## Terms

- **Signal**: a named series of values in a result, or a math signal derived from such series.
- **Sample**: one value of a signal as produced by the simulator. Samples of a transient result are not evenly spaced in time.
- **Measurement window**: the range between the two X cursors when both are placed, otherwise the visible X range.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Read a clean waveform that hides nothing (Priority: P1)

A designer looks at a waveform and sees a smooth line of even brightness, also on steep edges. Every spike, glitch and burst of noise present in the results is still visible, and when zoomed in the designer can tell real samples from the lines drawn between them.

**Why this priority**: this is the defect the user reported, and every measurement is judged against what the waveform shows.

**Independent Test**: plot the half-wave rectifier of the report and a result containing single-sample spikes, then check the look of steep edges, the visibility of each spike at several zoom levels, and the sample markers when zoomed in.

**Acceptance Scenarios**:

1. **Given** a transient result with steep edges, **When** it is plotted, **Then** each edge is drawn as a continuous line without visible dashes or alternating bright and dim stretches.
2. **Given** a result of 1,000,000 samples with one single-sample spike, **When** the whole result is shown, **Then** the spike is visible at its position and full height.
3. **Given** the same result, **When** the user zooms and pans so that the spike stays in view, **Then** it remains visible at every zoom level.
4. **Given** a plot zoomed in until neighboring samples are clearly separated, **When** it is shown, **Then** each sample is marked, and the markers disappear again when zoomed out.
5. **Given** a high-density screen, **When** a waveform is plotted, **Then** it shows detail at the resolution of the screen's physical pixels.
6. **Given** any drawing setting, **When** the user takes a cursor reading or a measurement, **Then** the value is the same.

---

### User Story 2 - Read correct and complete values with cursors (Priority: P1)

The designer places cursors and sees them labeled on the plot. Readouts carry the right units for both vertical axes, include the change and slope of each signal between the X cursors, and the position under the mouse pointer is shown live.

**Why this priority**: it corrects a readout that can state the wrong unit, and improves the tool the designer already uses for every measurement.

**Independent Test**: plot a voltage and a current together, place all four cursors, and compare each readout with values computed by hand from the result.

**Acceptance Scenarios**:

1. **Given** a voltage and a current plotted together, with the current listed first, **When** the user places a Y cursor, **Then** its left-axis value is given in volts and its right-axis value in amperes.
2. **Given** placed cursors, **When** the plot is shown, **Then** each cursor line carries its name (X1, X2, Y1, Y2) at an edge of the plot.
3. **Given** both X cursors on a signal that is a straight ramp, **When** the readout is shown, **Then** it gives the signal's change between the cursors and a slope equal to the ramp's rate.
4. **Given** the mouse pointer over the plot, **When** it moves, **Then** the X value and the value on each vertical axis under the pointer are shown and follow it.
5. **Given** an AC result and both X cursors, **When** the readout is shown, **Then** the slope of each dB signal is given in dB per decade.
6. **Given** two Y cursors on a plot with voltages on the left axis and currents on the right, **When** the readout is shown, **Then** ΔY is given in volts for the left axis and in amperes for the right axis.
7. **Given** signals of two different units sharing the right axis, **When** a Y cursor is read, **Then** the axis label names both units and the right-axis value carries no unit.
8. **Given** a Y cursor on a plot with voltages and currents, **When** the user hides all voltages, so that the left axis changes to amperes, **Then** the Y cursor is removed.

---

### User Story 3 - Get amplitude and timing measurements automatically (Priority: P2)

The designer chooses a signal and reads its minimum, maximum, peak-to-peak value, mean, RMS value, period, frequency, duty cycle, rise time and fall time without placing cursors point by point. Placing both X cursors restricts the measurements to the range between them.

**Why this priority**: these are the measurements taken most often, and doing them by hand with cursors is slow and imprecise.

**Independent Test**: simulate a sine source, a pulse source and an RC step, and compare each measurement with its analytical value.

**Acceptance Scenarios**:

1. **Given** a sine of 1 V amplitude and 1 kHz over ten whole periods, **When** measured, **Then** the results are: minimum −1 V, maximum 1 V, peak-to-peak 2 V, mean 0 V, RMS 707 mV, period 1 ms, frequency 1 kHz.
2. **Given** a pulse train with a 25 % duty cycle, **When** measured, **Then** the duty cycle reads 25 %.
3. **Given** a result whose samples are much denser in some parts than in others, **When** mean and RMS are measured, **Then** they match the values of the waveform over time and not a plain average of the samples.
4. **Given** both X cursors placed around one part of the waveform, **When** measurements are shown, **Then** they describe only that part, and they update while a cursor is dragged.
5. **Given** a window holding less than one full period, **When** timing measurements are shown, **Then** period, frequency and duty cycle read "not available" with the reason, while amplitude measurements still have values.

---

### User Story 4 - Snap cursors to features of a signal (Priority: P2)

The designer attaches a cursor to a signal and moves it exactly to a sample, to the next or previous peak or valley, or to a zero crossing.

**Why this priority**: it removes the error of aiming by hand, but manual cursors already give a usable result.

**Independent Test**: on a sine of known frequency, jump X1 to a peak and X2 to the following peak and read ΔX.

**Acceptance Scenarios**:

1. **Given** an X cursor attached to a signal with sample snapping, **When** the user drags it, **Then** it rests only on sample positions and shows the exact sample value.
2. **Given** a sine, **When** the user jumps X1 to the next peak and X2 to the one after, **Then** ΔX equals the period within the spacing of the samples.
3. **Given** a signal crossing zero between two samples, **When** the user jumps to the next zero crossing, **Then** the cursor lands on the crossing found between those samples.
4. **Given** no further peak in the chosen direction, **When** the user asks for one, **Then** the cursor stays where it is and a message says none was found.
5. **Given** snapping turned off, **When** the user drags a cursor, **Then** it moves freely, as before.

---

### User Story 5 - Measure step responses, signal pairs and frequency responses (Priority: P3)

The designer reads overshoot and settling time of a step response, the delay and phase difference between two signals, and the peak gain, cutoff frequencies and bandwidth of an AC result.

**Why this priority**: valuable for amplifier, filter and control work, and builds on the measurements of Story 3.

**Independent Test**: simulate a series RLC step, two sines with a known phase offset, and an RC low-pass AC sweep, and compare with analytical values.

**Acceptance Scenarios**:

1. **Given** an underdamped RLC step response, **When** measured, **Then** overshoot and settling time match the analytical values.
2. **Given** two sines of the same frequency with the second delayed by a quarter period, **When** both are selected for comparison, **Then** the delay reads a quarter period and the phase reads −90°.
3. **Given** an RC low-pass AC result, **When** measured, **Then** the upper cutoff reads 1/(2πRC) and the lower cutoff reads "not available".
4. **Given** a band-pass AC result, **When** measured, **Then** peak gain, its frequency, both cutoffs and the bandwidth are shown.

---

### User Story 6 - Arrange and zoom the view (Priority: P3)

The designer shows voltages and currents in separate plots stacked over one shared X axis, and zooms the X or the Y axis alone.

**Why this priority**: it improves reading of crowded plots; the current single plot with two axes remains usable.

**Independent Test**: plot a voltage and a current, switch to stacked view, zoom each axis separately, and place cursors.

**Acceptance Scenarios**:

1. **Given** signals of two units, **When** the user chooses stacked view, **Then** each unit has its own plot with its own vertical axis, and all share one X axis.
2. **Given** stacked view, **When** the user zooms or pans X in one plot, **Then** all plots follow, and X cursors cross all of them.
3. **Given** any plot, **When** the user zooms only the Y axis, **Then** the X range does not change, and the reverse holds for X.
4. **Given** a zoomed view, **When** the user selects **Reset view**, **Then** all plots show all data again.

---

### User Story 7 - Derive signals with math (Priority: P4)

The designer defines new signals from existing ones, such as the voltage across a component, or its power.

**Why this priority**: useful, but can partly be achieved by editing the circuit.

**Independent Test**: define a difference and a product of simulated signals and compare sample by sample with hand calculation.

**Acceptance Scenarios**:

1. **Given** results containing `v(a)` and `v(b)`, **When** the user defines `v(a) - v(b)`, **Then** a new signal in volts appears and can be plotted, read with cursors and measured like any other.
2. **Given** a voltage and a current, **When** the user multiplies them, **Then** the result is shown in watts.
3. **Given** an expression with a syntax error or an unknown signal, **When** the user confirms it, **Then** a message names the problem and no signal is added.
4. **Given** a defined math signal, **When** a new simulation completes, **Then** the signal is recalculated from the new results.

---

### User Story 8 - See the frequency spectrum of a transient signal (Priority: P4)

The designer views the frequency content of a transient signal to find harmonics and noise frequencies.

**Why this priority**: an advanced analysis used less often than the measurements above.

**Independent Test**: take the spectrum of a signal made of two sines of known amplitude and frequency.

**Acceptance Scenarios**:

1. **Given** a signal made of a 1 V sine at 1 kHz and a 0.1 V sine at 5 kHz, **When** its spectrum is shown, **Then** two peaks appear at those frequencies with amplitudes 0 dB and −20 dB relative to 1 V.
2. **Given** both X cursors placed, **When** the spectrum is shown, **Then** it is calculated from the range between them only.
3. **Given** a spectrum, **When** the user places X cursors on it, **Then** they read frequencies and amplitudes.
4. **Given** the spectrum view, **When** the user returns to the waveform, **Then** the earlier zoom, cursors and signal selection are unchanged.

---

### User Story 9 - Export data and images (Priority: P4)

The designer saves the plotted data to a table file for other tools, and the plot as an image for a report.

**Why this priority**: it serves sharing results, after the results can be read and measured.

**Independent Test**: export a plot both ways, open the table in a spreadsheet and the image in a viewer, and compare with the screen.

**Acceptance Scenarios**:

1. **Given** displayed signals, **When** the user exports data, **Then** the file has one column for the X values and one per signal, with names and units in the header and every sample of the chosen range.
2. **Given** a plot, **When** the user exports an image, **Then** the image shows the traces, axes, legend and cursors as on screen.
3. **Given** a location that cannot be written, **When** the user exports, **Then** a message names the file and the reason.

---

### Edge Cases

- A flat signal (minimum equals maximum): timing measurements read "not available"; amplitude measurements still have values.
- A noisy signal that crosses a threshold several times on one edge: the extra crossings are not counted as extra periods, and the noise stays visible in the plot.
- A step response whose final value equals its initial value: overshoot and settling time read "not available".
- A signal that has not settled by the end of the window: settling time reads "not available".
- Two compared signals with different frequencies: delay is shown, phase reads "not available" with the reason.
- A window that starts or ends between samples: the values at the window edges are interpolated and included.
- A window partly outside the data: only the part with data is measured. A window wholly outside the data reads "no data".
- Both X cursors at the same position: slope, mean, RMS and timing measurements read "not available".
- A result with a single sample, or an operating point: no waveform measurements are offered; the table of 001 FR-036 is unchanged.
- An X axis that does not run in one direction, such as a DC sweep over two sources: measurements that depend on order read "not available" with the reason.
- Values that are not finite, such as a division by zero in a math signal or the dB value of zero magnitude: they leave a gap in the trace and are left out of measurements, which say that points were left out.
- A measured or displayed signal that no longer exists after a new run: it is dropped from the measurements; math signals depending on it are kept, marked as unavailable.
- Cursor snapping on a signal that is then hidden: the cursor stays at its position and moves freely.
- A spectrum requested for a window holding too few samples: a message explains why none is shown.

## Requirements *(mandatory)*

### Functional Requirements

**Waveform drawing**

- **FR-001**: Traces MUST be drawn with smoothed edges and even apparent brightness along their whole length, at every slope.
- **FR-002**: Drawing MUST NOT smooth, average, filter or curve-fit signal values. Lines between samples MUST be straight.
- **FR-003**: When there are more samples than the plot can show separately, each column of screen pixels MUST show the full vertical extent of its samples, and the trace MUST enter and leave the column at its first and last sample.
- **FR-004**: Waveform detail MUST follow the screen's physical pixel resolution.
- **FR-005**: When neighboring samples are at least 8 screen points apart, each sample MUST be marked. The user MUST be able to turn markers off.
- **FR-006**: Cursor readouts, measurements, spectra and exports MUST use the samples of the result, never the reduced set used for drawing.

**Cursors**

- **FR-007**: Each Y cursor and ΔY MUST be given in the unit of the vertical axis it is read on; when a right axis exists, values MUST be given for both axes. The unit MUST depend only on the axis, never on the order in which signals are listed or selected. This extends 001 FR-039.
- **FR-007a**: When signals of different units share one vertical axis, its label MUST name all of those units, and cursor values and differences read on it MUST be shown without a unit.
- **FR-007b**: When the unit of the left axis (in stacked view, of a plot's axis) changes, the Y cursors on it MUST be removed. They MUST NOT be kept and read in the new unit.
- **FR-008**: Each placed cursor MUST be labeled with its name on the plot.
- **FR-009**: With both X cursors placed, the readout MUST give, for each displayed signal, its change from X1 to X2 and its slope (change divided by ΔX). For AC results the slope MUST be per decade of frequency. When ΔX is zero, the slope MUST read "not available".
- **FR-010**: With all four cursors placed, the readout MUST also give ΔY/ΔX for each vertical axis.
- **FR-011**: While the pointer is over a plot, its X value and its value on each vertical axis MUST be shown.
- **FR-012**: Users MUST be able to attach an X cursor to a displayed signal and choose free movement (default) or snapping to samples.
- **FR-013**: Users MUST be able to move an attached cursor to the next or previous peak, valley or zero crossing of its signal. A peak or valley counts only when the signal moves away from it on both sides by at least 1 % of its peak-to-peak value in the visible range. Zero crossings MUST be located between samples by straight-line interpolation. If the target is outside the visible range, the view MUST move to show it.

**Measurements**

- **FR-014**: Users MUST be able to show measurements for any displayed signal, choose which measurements appear, and see the signal and the measurement window they describe.
- **FR-015**: Measurements MUST apply to the measurement window and MUST update when the window or the results change, including while a cursor is dragged.
- **FR-016**: Amplitude measurements: minimum, maximum, peak-to-peak, mean and RMS. Mean and RMS MUST be weighted by X distance, treating the signal as straight lines between samples. They apply to transient and DC sweep results; for AC results only minimum, maximum and peak-to-peak are offered.
- **FR-017**: Timing measurements, for transient results, use the middle level halfway between the window's minimum and maximum. Period is the mean time between successive rising crossings of the middle level; frequency is its inverse; duty cycle is the share of time above the middle level over the whole periods. A new crossing counts only after the signal has moved away from the middle level by at least 5 % of the peak-to-peak value.
- **FR-018**: Rise time is the time from 10 % to 90 % of the span between the window's minimum and maximum on the first complete rising edge; fall time is the reverse on the first complete falling edge.
- **FR-019**: Step response measurements take the initial value at the start of the window and the final value at its end. Overshoot is how far the signal goes beyond the final value, as a percentage of the step between the two. Settling time is the time from the window start until the signal stays within 2 % of the step around the final value; it is not available unless the signal stays there for at least the last 10 % of the window.
- **FR-020**: For two chosen signals of a transient result, delay is the time from the first rising middle-level crossing of the first signal to the nearest rising crossing of the second, positive when the second is later. Phase is the delay as a fraction of the period in degrees, negative when the second signal lags, within −180° to +180°. Phase requires periods that agree within 1 %.
- **FR-021**: For a dB signal of an AC result: peak gain and its frequency; the lower and upper cutoff frequencies where the gain first falls 3.01 dB below the peak on each side; and the bandwidth between them when both exist.
- **FR-022**: A measurement that cannot be determined MUST read "not available" or "no data" with the reason, and MUST NOT show an estimate.
- **FR-023**: Measurement values MUST be shown with engineering notation and units, and the user MUST be able to copy them as text.

**View**

- **FR-024**: Users MUST be able to switch between one plot with up to two vertical axes (default) and stacked plots, one per unit, sharing the X axis, zoom range and X cursors. In stacked view each Y cursor belongs to the plot in which it was placed.
- **FR-025**: Users MUST be able to zoom the X axis alone and each vertical axis alone, in addition to zooming both.
- **FR-025a**: The X axis of a DC sweep MUST be labeled with what its `.dc` line sweeps and the unit, such as `V1 sweep (V)`. When that is not known, the label MUST name the quantity, such as `Voltage sweep (V)`.

**Math signals**

- **FR-026**: Users MUST be able to add, edit and remove math signals defined by expressions over result signals, using addition, subtraction, multiplication, division, negation, parentheses, absolute value and numbers with SPICE suffixes.
- **FR-027**: A math signal MUST carry the unit that follows from its expression (V, A, W, Ω, or a number without unit). Combinations with no known unit MUST be allowed and shown without a unit.
- **FR-028**: Math signals MUST work with display, cursors, measurements, spectrum and export like result signals. For AC results the expression MUST be evaluated on the complex values.
- **FR-029**: An invalid expression MUST be rejected with a message naming the problem.

**Spectrum**

- **FR-030**: Users MUST be able to view the amplitude spectrum of one or more transient signals over the measurement window, in dB relative to one unit of the signal (peak amplitude), against a linear (default) or logarithmic frequency axis.
- **FR-031**: The spectrum MUST account for uneven sample spacing. Users MUST be able to choose between a leakage-reducing window function (default) and none.
- **FR-032**: The spectrum MUST state the frequency resolution and the highest frequency it shows.

**Export**

- **FR-033**: Users MUST be able to export the displayed signals as a comma-separated text file, choosing the whole result or the measurement window, with full numeric precision and every sample. AC signals MUST be exported as the columns shown (magnitude and phase).
- **FR-034**: Users MUST be able to export the plot as a PNG image.
- **FR-035**: Export failures MUST be reported with the file name and reason.

**Continuity**

- **FR-036**: Cursors, snapping, chosen measurements, view layout, markers setting and math signals MUST be kept when a new simulation completes, for the signals that still exist.

### Key Entities

- **Signal**: a name, a unit and a series of samples over the X axis of a result. Comes from the simulator or from a math expression.
- **Math Signal**: a name and an expression over other signals; recalculated for each new result.
- **Cursor**: a marker on one axis, with a position, a name, and for X cursors an optional attached signal and snapping choice.
- **Measurement Window**: the X range that measurements, spectra and optional exports apply to.
- **Measurement**: a named quantity of one signal or a pair of signals over a window, with a value and unit, or the reason it is not available.
- **Spectrum**: amplitude against frequency of a signal over a window, with its window function and resolution.
- **Plot View**: the displayed signals, layout, axis ranges, cursors and chosen measurements.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Along any steady edge of a trace, the peak brightness of the line varies by no more than 20 %, measured on screen captures of the reported rectifier at 100 % and 200 % screen scale.
- **SC-002**: In a result of 1,000,000 samples, 100 % of single-sample spikes taller than 2 screen pixels are visible at every zoom level that includes their position.
- **SC-003**: At any zoom level, the vertical extent drawn in each pixel column differs from that of drawing every sample by no more than 1 pixel.
- **SC-004**: Amplitude measurements of the reference sine, pulse and RC circuits are within 0.5 % of analytical values (or 0.5 % of peak-to-peak when the expected value is zero), and timing and step response measurements within 1 %, given at least 200 samples per period.
- **SC-005**: A designer can read the frequency and RMS value of a displayed signal in under 10 seconds with no more than 2 actions.
- **SC-006**: With 1,000,000 samples, the application reacts within 100 ms while panning, zooming, dragging cursors and showing measurements.
- **SC-007**: A spectrum of 1,000,000 samples appears within 2 seconds, and a sine's amplitude is read from it within 0.5 dB.
- **SC-008**: Exported values read back are identical to the simulation's samples.
- **SC-009**: No readout in any tested combination of signals shows a value with the unit of a different axis or signal.

## Assumptions

- Target users are those of feature 001: engineers, students and hobbyists who know basic oscilloscope and SPICE concepts.
- The plot remains static (001 FR-037): it shows completed results, with no live updating.
- The cause of the reported unevenness was confirmed during planning; see [research.md](research.md), R1.
- The Y cursor unit problem was found by reading the program and has not been reproduced; a test must reproduce it before it is fixed.
- Cursors, measurement choices, view layout and math signals last for the running session. Saving them in the circuit file or restoring them after a restart is out of scope.
- The thresholds used here (8 points for markers, 1 % for peaks, 5 % for crossings, 10–90 % for edges, 2 % for settling, 3.01 dB for cutoffs) are common instrument defaults and are fixed in this feature.
- Rise and fall times use the window's minimum and maximum. For a signal with overshoot, the user narrows the window to choose the levels.
- Math signals do not include derivatives, integrals or other functions; these may come later.
- Spectrum analysis covers amplitude only; phase spectrum, distortion figures and noise analysis (`.noise`) are out of scope.
- Several runs shown together, such as parameter sweeps or comparison with an earlier run, remain out of scope.
- The feature is delivered story by story in priority order; each story is usable on its own, except that Story 5 builds on the measurements of Story 3.
