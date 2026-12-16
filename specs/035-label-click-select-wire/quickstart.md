# Quickstart: validating label click selection

Prerequisites: build capped, per the project rule (`cargo build -j2`).

1. Automated: `RUST_TEST_THREADS=2 cargo test -j2 --test label_probe` and then the full capped `cargo test`.
2. Manual: open an example with a labeled output net (for example one with an "Out" label), run a transient.
   - Click the "Out" label: `v(out)` appears in the plot, the net glows, and the label turns the glow color with a translucent fill.
   - Click the same wire instead: identical result.
   - Click the label again, press `Esc`, or click empty canvas: glow, fill and the added trace go away.
   - Without a run, click a label: the same status message as for a wire, no error.
   - Drag a label: it still moves and does not probe.
   - Check both light and dark themes for legible label text.
3. Capture the highlighted label for `docs/manual/probes.md`.

No external interface changes, so there is no `contracts/` directory.
