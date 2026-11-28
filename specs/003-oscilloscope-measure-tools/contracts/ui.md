# Contract: Plot Pane UI

Changes to the plot pane of 001. Control names are the accessible labels that UI tests use.

## Header, left to right

1. Plot selector (several plots only), a check box per result signal and per math signal
   (`<name> (unavailable)` when its signals are missing).
2. **Math…**: a dialog 440 points wide (narrower only in a narrower window) that says what a
   math signal is; lists math signals with **Edit <name>** and **Remove <name>**; has the fields
   **Expression** and **Name** (default: the expression) over its whole width; a button
   **+ <signal>** per result signal that appends it to the expression; the operators and number
   suffixes; examples written with the result's own signals; **Add** (**Apply** while editing)
   and **Close**; errors shown in the dialog.
3. AC mode (AC only). **Spectrum** toggle (transient only).
4. **Reset view**, **Clear cursors**, **X1**, **X2**, **Y1**, **Y2**.
5. **View** menu: **Stacked plots**, **Sample markers**.
6. **Measure** menu: **Measure <signal>** per displayed signal; **Choose measurements** (per
   measured signal when there are several); **Compare** (transient, two or more signals) with
   **Compare A** and **Compare B**, each a choice of **A: none** or **A: <signal>**.
7. **Export** menu: **Data (whole result)…**, **Data (measurement window)…**, **Image…**.

In the spectrum view items 4 to 7 are replaced by **Window** (**Hann**, **None**), **Log
frequency**, **Reset view**, **Clear cursors**, the cursor buttons for the spectrum's own
cursors, and **Export** with **Image…** only.

The header wraps on narrow panes. Operating-point results show only the table, as today.

## Readout panel

Beside the plot when the plot keeps at least 400 points, else below it. Cursors and measurements
get a column each when there is room for both. Sections, each shown only when it has content:

- **Cursors**: `X1`, `X2`, `ΔX`, `1/ΔX`; per signal its value at each cursor, `Δ <signal>` and
  `slope <signal>`. `Y1`, `Y2`, `ΔY` with left value, and `Y1 right` and so on when a right axis
  exists. `ΔY/ΔX` with all four cursors.
- **Snap cursors**: a section, folded by default, shown once an X cursor is placed. Per X cursor
  `n`: **Attach Xn** (none or a signal); once attached, **Snap to samples Xn**, **Feature Xn**
  (**Peak / Valley / Zero**), **Previous Xn** and **Next Xn**.
- **Measurements**: heading with signal (or `A → B`) and window ("between X1 and X2" or "visible
  range"), one row per chosen kind with the value or "not available: <reason>", a note when
  samples were left out, and **Copy**.

Spectrum readout: `Resolution`, `Maximum frequency`, `X1`, `X2` with each signal's level in dB,
`ΔX`, `Y1`, `Y2`, `ΔY`. A message takes the place of the plot when there are too few samples.

Default measurements for a newly measured signal: minimum, maximum, peak-to-peak, mean, RMS,
frequency (those that apply to the analysis).

## Plot

- Cursor names are drawn at the top edge (X) and left edge (Y).
- The pointer readout is drawn in a corner of the hovered plot: X, left value, right value.
- Stacked view: one plot per unit, highest priority on top.
- A DC sweep names its X axis after what is swept, such as `V1 sweep (V)`.
- An exported image leaves out the menu, the pointer readout and the pointer's rulers.

## Mouse and keys

| Action | Effect |
|--------|--------|
| `1`, `2` / `Shift+1`, `Shift+2` over a plot | place X / Y cursors (not while typing in a field) |
| drag a cursor | move it; snaps if attached with sample snapping |
| drag the plot, scroll, secondary-drag box, double click | pan, zoom, box zoom, reset (unchanged) |
| drag or scroll on the X axis | zoom X only |
| drag or scroll on a Y axis | zoom that axis only |

## Messages

Shown in the status bar: "No further peak in this direction" (likewise valley, zero crossing)
and export success. Export failures open an error dialog with the file name and reason.
