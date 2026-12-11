# Quickstart: Validating RSpice-Style Cursors

## Automated

Run from the repository root. Builds are capped at two jobs (see the project's memory about OOM kills).

```bash
cargo test -j 2 --lib plot_pane::palette
```

```bash
cargo test -j 2 --lib plot_pane::cursor_marks
```

```bash
cargo test -j 2 --test plot_cursors
```

```bash
cargo test -j 2 --features render-tests --test plot_render
```

```bash
cargo test -j 2 --release --test plot_perf -- --include-ignored
```

What each one checks:

| Test | Checks |
|------|--------|
| `palette` | Cursor contrast ≥ 4.5 : 1; trace rules 1–6 of [contracts/trace-colors.md](contracts/trace-colors.md) |
| `cursor_marks` | Tab layout (centering, edges, overlap, off-view sides), Y label placement, centered window |
| `plot_cursors` | Colors per cursor, tabs, "Y1 …" labels, ΔY, off-view click, spectrum, stacked plots |
| `plot_render` | Lines exactly one device pixel at 1.0, 1.5 and 2.0 points per pixel, in both themes |
| `plot_perf` | 95th percentile ≤ 16.7 ms with four cursors at a million samples |

Then run the full quality gates of the constitution.

## Manual

1. Run `cargo run -j 2`, open an example with a transient analysis and simulate it.
2. Press **X1**, **X2**, **Y1** and **Y2**. Check against [contracts/cursor-marks.md](contracts/cursor-marks.md):
   - X1 and Y1 are amber, X2 and Y2 grey.
   - The tabs read X1 and X2 on the top edge.
   - Labels such as "Y1 2.5 V" sit at the left edge.
   - The ΔY mark is at the right edge.
3. Drag X2 next to X1. The X2 tab drops one row; both stay readable.
4. Zoom into the left part so X2 leaves the view. The tab "X2›" appears at the top right. Hover it for the hand pointer and tip, click it, and check that X2 is centered and the zoom width unchanged.
5. Switch to the light theme from the **Theme** menu. Check that X1 and Y1 turn gold and X2 and Y2 slate, and that no cursor moved.
6. Show at least seven signals. The third is violet in dark and teal in light, and the seventh is lime in dark; no trace is amber or yellow.
7. Stack a plot (signal list, plot choice). Check that the tabs appear only on the top plot, and that Y labels and ΔY are on the plot of their cursors.
8. Open the spectrum view and repeat steps 2 and 4.
9. Export the plot image and check that the marks appear as on screen.

## Manual and identity

- Regenerate the screenshots:

  ```bash
  RIGELSPICE_UPDATE_ASSETS=1 cargo test -j 2 --features render-tests --test manual_screenshots
  ```

- Review `docs/manual/measurements.md` against the new look.
- Record the icon and thumbnail review (expected: no change).
