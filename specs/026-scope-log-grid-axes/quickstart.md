# Quickstart: Validation

Prerequisites: `cargo build`, ngspice installed (as for the other features).

## Automated

```sh
cargo test --test plot_axes_and_cursors
cargo test -p rigelspice --lib plot_pane
cargo test --release --test plot_perf -- --include-ignored
```

Expected: all pass; the performance test reports 95th percentile frame times ≤ 16.7 ms for the log-axis plot, the two-axis plot and the cursor drag.

## By hand

1. Open an example with an AC analysis, run it, open **Signals**, show one signal. The X axis is logarithmic: decade lines strong, 2–9 lines light and closing up toward the next decade (spec US1; compare with Qucs-S).
2. Zoom in to under one decade and out to nine: labels stay readable, crowded minor lines drop out.
3. Show two voltages of very different size; set one to **R**. Each fills its axis, the right axis appears with a label. Set it back to **L**: the right axis goes. Hide and show the signal: the choice is kept (US2).
4. With a voltage on the left and a current on the right, open the list for another voltage: its **R** is disabled with a tip naming the amperes (US2). Choose *New plot* for it: a plot appears below with its own axes, sharing the X axis. Set it to **R** there: the plot shows a right axis (US3).
5. Choose *Main* for it: it returns and the plot goes. Hide the last signal of a stacked plot: the plot goes; show it: the plot returns (US3).
6. Place X1 and drag it to the first and last sample, then Shift+1 for a Y cursor at the peak, in the main and in a stacked plot. The axis ranges stay as they were all the time (US4). Double click still refits.
7. Switch to the one-plot-per-unit layout: unplaced signals are split by unit, placed ones stay where you put them.
