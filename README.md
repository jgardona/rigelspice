# RigelSpice

RigelSpice is a desktop schematic editor and frontend for the
[ngspice](https://ngspice.sourceforge.io/) circuit simulator, written in Rust with
[egui](https://github.com/emilk/egui).

You draw a circuit, set component values, add simulation commands in text blocks, and run
ngspice. The results appear in an oscilloscope-style plot pane with X and Y cursors for
measurements.

## Features

- **Components**: resistor, capacitor, inductor, DC and AC voltage sources, voltage- and
  current-controlled switches, and ground. Each has its ngspice parameters, edited in a popup.
- **Text blocks**: hold `.param`, `.tran`, `.ac`, `.dc`, `.op`, `.model`, `.include`, `.control`
  sections and any other ngspice directives.
- **Simulation**: ngspice runs as a child process. Stop works at any time, and ngspice's messages
  appear in an output log.
- **Plot pane**: docks at the top (the default), bottom, left or right. It has:
  - a signal selection
  - dB and phase display for AC results, on a logarithmic frequency axis
  - two X and two Y cursors, with ΔX, 1/ΔX and ΔY readouts
- **Files are plain ngspice netlists**: the drawing is stored in `*@rigel` comment lines, so every
  saved file also runs directly with `ngspice -b`. Hand-written netlists can be opened too; their
  elements are placed automatically.
- **Editing**: undo and redo, cut, copy and paste, rotate and mirror, rubber-band selection, pan
  and zoom.

## Prerequisites

- Rust stable 1.95 or later
- ngspice on `PATH`, or its location set in **Simulation → Settings…**
- On Linux, a Wayland or X11 desktop with an xdg-desktop-portal, for the file dialogs

## Build and run

```sh
cargo run --release
```

## Tests and quality gates

```sh
cargo fmt --all --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-features      # includes end-to-end tests against ngspice (needs ngspice on PATH)
cargo test --release -p rigelspice-core --test performance -- --include-ignored
cargo test                     # without ngspice: unit, fixture and UI tests only
```

## Layout

The project is a Cargo workspace with two crates:

- `crates/rigelspice-core`: GUI-free core. It holds the schematic model, connectivity, netlist
  generation and import, the file format, pre-simulation checks, the ngspice adapter, the raw file
  reader and measurements.
- `rigelspice` (the repository root): the egui application, with a thin binary.

The specification, plan and validation guide are in
[`specs/001-ngspice-circuit-editor/`](specs/001-ngspice-circuit-editor/). See
[`quickstart.md`](specs/001-ngspice-circuit-editor/quickstart.md) for manual validation
scenarios.

## License

GPL-3.0-or-later. See [LICENSE](LICENSE).
