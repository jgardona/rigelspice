# Quickstart: Validating Readable Fonts and Dialogs

## Prerequisites

- Rust stable 1.95 or later
- ngspice on `PATH`
- A Wayland or X11 desktop; a graphics adapter for the render tests

## Quality gates

From the repository root:

```sh
cargo fmt --all --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-features
cargo test --release --test plot_perf -- --include-ignored
```

The feature's own tests:

```sh
cargo test --test theme --test dialogs
```

Expected: everything passes.

## Font asset

```sh
sha256sum assets/fonts/noto-sans/NotoSans-Regular.ttf
```

Expected: the checksum in [research.md](research.md) (R1). `OFL.txt` lies beside the font.

## Manual scenarios

Start with `cargo run --release`. Expected sizes and behavior are in
[contracts/ui.md](contracts/ui.md).

| # | Steps | Expected |
|---|-------|----------|
| 1 | Look at the menus, component panel, status bar and a placed resistor | Noto Sans, visibly larger; the schematic text still follows the zoom |
| 2 | Edit a resistor, a MOSFET, a piecewise-linear source with 10 points, and a current-controlled switch | Dialog fits its content, large buttons, dimmed background, clear border; long content scrolls with OK and Cancel in view |
| 3 | Enter an invalid value in a parameter dialog | The error text wraps; the dialog grows without leaving the window |
| 4 | Change the circuit and choose File → New | Unsaved changes dialog with three large, separated buttons |
| 5 | Simulation → Show Netlist, then Show Output Log; resize the window | Both use most of the window and follow the resize |
| 6 | Simulation → Settings…; choose a very long path | Buttons below the field; nothing leaves the window |
| 7 | Open a hand-written netlist; open a file with load warnings; run a circuit without ground | Report and warning dialogs, readable, with working buttons |
| 8 | Save to a folder without write permission | Error dialog with a wrapped message |
| 9 | Place a node label near each window edge | The prompt stays inside the window; Enter and Escape work |
| 10 | Simulate, then open Math… and add several signals | Wide dialog; the list scrolls; Add and Close stay in view |
| 11 | Plot pane: cursors, measurements, spectrum, stacked plots, signal list | No clipped or overlapping text; axes of stacked plots line up |
| 12 | Shrink the window to its smallest size; repeat 2, 5, 6 and 10; try each dock side | Every dialog inside the window; every control reachable |
| 13 | Export the plot as PNG | The image uses Noto Sans |
| 14 | Switch the desktop between light and dark, and set 150% display scaling | Borders stay clear; text scales once |
| 15 | Type `µ`, `Ω` and an arrow `→` in a text block and a file name | No missing-character boxes |

Linux without Noto Sans installed needs no separate run: the application reads no system font, and
the theme tests check that the embedded file is the one in use.

On KDE:

| # | Steps | Expected |
|---|-------|----------|
| 16 | Start the application and compare its menus with those of a KDE application; then change the general font size in System Settings and start it again | The same text size; the new size after the restart; titles a third larger than body text |

## Maintainer review (SC-006)

Judge scenarios 1, 2, 5 and 11 at a normal viewing distance and record the result in
`checklists/quickstart-results.md`.
