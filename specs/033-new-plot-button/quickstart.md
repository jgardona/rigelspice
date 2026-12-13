# Quickstart

Prerequisites: a simulation with two or more signals. Cap builds: `cargo test -j2` with `RUST_TEST_THREADS=2`.

1. `cargo test -j2 --test plot_axes_and_cursors` (updated: uses the action-row button, then sends a signal in).
2. `cargo test -j2 --lib plot_pane::placement` (empty plot state tests).
3. Manual: open Signals; see **New plot** after **Hide all**; click it, a blank plot appears and the button dims; open a signal's plot menu, pick the new plot; no "New plot" entry in the menu.
4. `cargo fmt --check`, `cargo clippy -- -D warnings`.
