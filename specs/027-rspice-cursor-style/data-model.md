# Data Model: RSpice-Style Cursor Appearance

There is no persistent data and no file format change. All values below live only for one frame, except `SpectrumView::zoom_request`, which lives from a click to the next frame.

## CursorColors (`palette.rs`)

| Field | Type | Meaning |
|-------|------|---------|
| `first` | `Color32` | Color of X1 and Y1 |
| `second` | `Color32` | Color of X2 and Y2 |

- `palette::cursor_colors(dark_mode: bool) -> CursorColors` returns the values in [contracts/trace-colors.md](contracts/trace-colors.md).
- `CursorColors::of(index: usize) -> Color32` returns `first` for 0 and `second` for 1.
- **Validation**: both colors are opaque, and each has a contrast of at least 4.5 : 1 against its theme's plot background (unit test).
- **Replaces**: `palette::cursor(dark_mode)` and `CURSOR_OPACITY`.

## Trace palettes (`palette.rs`)

`DARK` and `LIGHT` keep 10 slots each. Dark slots 2 and 6 and light slot 2 change (see the contract).

**Validation** (unit tests, FR-014/FR-015, SC-007):
- Every trace has contrast ≥ 3 : 1 against the background.
- No two traces in a palette are equal.
- Every trace hue is ≥ 30° (OKLCh) from `first`.
- Every trace has chroma ≥ 0.06.
- Each replaced slot is ≥ 0.1 OKLab from every other slot.

The OKLab conversion is test-only code.

## CursorMarks (`cursor_marks.rs`, input to painting)

| Field | Type | Meaning |
|-------|------|---------|
| `x` | `[Option<f64>; 2]` | X1, X2 in plot coordinates (log10 on a log axis); non-finite values are dropped |
| `y` | `[Option<YMark>; 2]` | Y1, Y2 of this plot |
| `delta_y` | `Option<String>` | ΔY text, present only when both Y cursors belong to this plot |
| `x_tabs` | `bool` | Draw X tabs (in view and off view): true on a single plot or the topmost of a stack |
| `colors` | `CursorColors` | |

**YMark**: `level: f64` (plot coordinate) and `label: String` (for example "Y1 2.5 V").

## TabPlacement (`cursor_marks.rs`, layout output)

```text
enum TabPlacement {
    OnLine { index: usize, rect: Rect },               // centered on the line, maybe lowered (R5)
    OffView { index: usize, side: Side, rect: Rect },   // at the left or right top corner (R6)
}
```

The layout functions are pure and unit-tested:

| Function | Purpose |
|----------|---------|
| `tab_layout(frame, line_xs: [Option<f32>; 2], off: [Option<Side>; 2], tab_sizes) -> Vec<TabPlacement>` | Places the in-view and off-view tabs |
| `y_label_top(line_y, label_height, frame) -> f32` | Where a Y label goes: above its line, or below it near the top |
| `centered_window(x, (lo, hi)) -> (f64, f64)` | The view centered on `x` with the same width |

## Painting output

`paint_cursor_marks(ui, transform, &marks, id) -> Option<(f64, f64)>`: paints everything and returns the X window to show when an off-view tab was clicked. Callers apply the window:
- **Main plots**: `PlotView::zoom_x`.
- **Spectrum**: `SpectrumView::zoom_request`.

## SpectrumView (changed)

| New field | Type | Meaning |
|-----------|------|---------|
| `zoom_request` | `Option<(f64, f64)>` | X window to apply on the next draw; taken when applied |

## Plot frame in `draw.rs` (changed)

| New field | Type | Meaning |
|-----------|------|---------|
| `topmost` | `bool` | First plot of the stack (or the only plot); its marks have `x_tabs = true` |
