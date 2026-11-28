# Contract: Plot Pane UI

Changes to the plot pane of 001. Control names are the accessible labels that UI tests use.

## Header, left to right

1. Plot selector (several plots only), signal check boxes, AC mode (AC only): unchanged.
2. **Math…**: dialog listing math signals with **Add**, **Edit**, **Remove**; fields **Name**
   (default: the expression) and **Expression**; errors shown in the dialog.
3. **Reset view**, **Clear cursors**, **X1**, **X2**, **Y1**, **Y2**: unchanged.
4. **View** menu: **Stacked plots**, **Sample markers**.
5. **Measure** menu: per displayed signal, a check box to show its measurements; **Choose
   measurements**; **Compare** with two signal choices.
6. **Spectrum** toggle (transient only); in spectrum view: **Window** (Hann, None) and
   **Log frequency**.
7. **Export** menu: **Data (whole result)…**, **Data (measurement window)…**, **Image…**.

The header wraps on narrow panes. Operating-point results show only the table, as today.

## Readout panel

Beside the plot when the plot keeps at least 400 points, else below it. Cursors and measurements
get a column each when there is room for both. Sections, each shown only
when it has content:

- **Cursors**: `X1`, `X2`, `ΔX`, `1/ΔX`; per signal its value at each cursor, `Δ <signal>` and
  `slope <signal>`. `Y1`, `Y2`, `ΔY` with left value, and `Y1 right` and so on when a right axis
  exists. `ΔY/ΔX` with all four cursors.
- **Snap cursors**: a section, folded by default, shown once an X cursor is placed. Per X cursor
  `n`: **Attach Xn** (none or a signal); once attached, **Snap to samples Xn**, **Feature Xn**
  (**Peak / Valley / Zero**), **Previous Xn** and **Next Xn**.
- **Measurements**: heading with signal and window ("between X1 and X2" or "visible range"), one
  row per chosen kind with the value or "not available: <reason>", a note when samples were left
  out, and **Copy**.

Default measurements for a newly measured signal: minimum, maximum, peak-to-peak, mean, RMS,
frequency (those that apply to the analysis).

## Plot

- Cursor names are drawn at the top edge (X) and left edge (Y).
- The pointer readout is drawn in a corner of the hovered plot: X, left value, right value.
- Stacked view: one plot per unit, highest priority on top.

## Mouse and keys

| Action | Effect |
|--------|--------|
| `1`, `2` / `Shift+1`, `Shift+2` over a plot | place X / Y cursors (unchanged) |
| drag a cursor | move it; snaps if attached with sample snapping |
| drag the plot, scroll, secondary-drag box, double click | pan, zoom, box zoom, reset (unchanged) |
| drag or scroll on the X axis | zoom X only |
| drag or scroll on a Y axis | zoom that axis only |

## Messages

Shown in the status bar: "No further peak in this direction" (likewise valley, zero crossing),
export success and failure.
