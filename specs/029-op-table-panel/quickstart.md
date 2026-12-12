# Quickstart: validating the operating-point tab

Prerequisites: ngspice on `PATH` (or the path set in Settings); the repository built. Cap heavy builds (`-j2`, `RUST_TEST_THREADS=2`).

## Automated

```text
cargo test -j2 --test op_table                  # tab, retraction, row click, filter, order, reference
cargo test -j2 -p rigelspice --lib op_table     # pure model: parts, filter, order, diff
cargo test -j2 --release --test op_table_performance -- --include-ignored   # 300 rows, 16.7 ms p95
cargo fmt --check && cargo clippy -j2 --all-targets -- -D warnings
```

Expected: all pass; the performance test reports a 95th percentile frame time at most 16.7 ms.

## By hand (the circuit of the request's screenshots)

1. Open the circuit with `V1`, `R1` to `R4`, `VR1`, `VR3`, and `.tran 1u 10m` plus `.op`.
2. Press `F5`. **Expect**: the bottom panel shows **Operating Point** selected; three rows (`i(v1)`, `v(vr1)`, `v(vr3)`) in two sections, no title above them; the top pane is only the selector row and the schematic fills the window.
3. In the selector choose the transient plot. **Expect**: the pane returns to its previous size. Choose **Operating Point** again: it retracts again.
4. Drag the pane larger, show `.op`, show the plot: **Expect** the larger size is back.
5. Click the row `v(vr1)`. **Expect**: readout `v(vr1) = 250 mV` (up to 12 significant digits, trailing zeros trimmed); the net of `VR1`'s plus pin glows. Press `Esc`: the glow and the readout selection go.
6. Click `i(v1)`: `V1` glows. Click a section title: it collapses.
7. Type `vr` in the filter: two rows stay, the current section disappears. Click **Value**: ascending, then descending, then circuit order.
8. Click **Set as reference**, change `R2` to `2k`, press `F5`. **Expect**: Reference and Difference columns; `v(vr1)`, `v(vr3)` and `i(v1)` are marked.
9. Click **Clear reference**: the two columns go.
10. Retract the bottom panel and run again: it stays retracted and the status bar says the operating point is ready.

## Manual and identity

- `docs/manual/simulation.md` and `docs/manual/plot-pane.md` describe the tab and the retracted pane; the illustration `docs/manual/images/operating-point-tab.png` is produced by `tests/manual_screenshots.rs` and has alt text.
- Icon and thumbnail reviewed: no change (plan, Constitution IX).
