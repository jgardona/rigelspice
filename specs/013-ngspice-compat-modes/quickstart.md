# Quickstart: Validating the Compatibility Modes

Expected behavior: [UI and simulator contract](contracts/compatibility-mode.md) and
[data model](data-model.md).

## Prerequisites

- ngspice 47 on `PATH`; a graphics adapter for the screenshot scenes.
- On the development machine, run heavy cargo commands in a memory-capped scope:

```sh
alias capped='systemd-run --user --scope --quiet -p MemoryMax=4G -p MemorySwapMax=512M \
    -p OOMPolicy=continue env CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=4 nice -n 10'
```

## Manual run

1. `capped cargo run --release`
2. Draw a DC voltage source of 1 V and ground. Label its upper terminal `a`. Add a text block with
   the lines `R9 a 0 4K7` and `.op`. Save the circuit in an empty folder and simulate. Each run
   warns that a terminal of `V1` is not connected, because only the text block uses node `a`;
   choose **Run anyway**.

| Step | Expected |
|------|----------|
| simulate with **Not set** | current of `v1` is 250 µA in magnitude |
| **Simulation → Settings…** | list **Compatibility mode** shows **Not set** under the path controls |
| open the list | twelve entries in the order of the spec |
| press `Escape` | the list closes, the dialog stays |
| choose **LTspice netlist (lta)** | description changes |
| **Cancel**, reopen | **Not set** |
| choose **LTspice netlist (lta)**, **OK**, simulate | current 212.766 µA; the log says `lt a` |
| restart the application, open the settings | **LTspice netlist (lta)** |
| put a file `.spiceinit` with `set ngbehavior=ps` beside the circuit, simulate | the log still says `lt a` for the circuit |
| choose **Not set**, **OK**, simulate | the log says `ps`: the configuration decides again |
| **Simulation → Show Netlist** in any mode | the same text |

3. Shrink the window to 640 × 420, open the settings and the list: every entry is reachable and
   **OK** stays in view.

## Automated checks

```sh
capped cargo test --all-features compat
capped cargo test --all-features --test dialogs
capped cargo test --release --test dialogs -- --include-ignored
capped env RIGELSPICE_UPDATE_ASSETS=1 cargo test --features render-tests --test manual_screenshots
```

Look at every changed picture in `git diff`. Then run the commit gates of the constitution.
