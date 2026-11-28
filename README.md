# RigelSpice

RigelSpice is a desktop schematic editor and frontend for the
[ngspice](https://ngspice.sourceforge.io/) circuit simulator, written in Rust with
[egui](https://github.com/emilk/egui).

You draw a circuit, set component values, add simulation commands in text blocks, and run
ngspice. The results appear in an oscilloscope-style plot pane with X and Y cursors for
measurements.

## Features

- **Component panel**: every component and tool is an icon on the right, in five groups. Hover
  for its name and shortcut; click it or drag it onto the canvas.
- **Components**, each with its ngspice parameters edited in a popup:
  - passives: resistor, capacitor, inductor and ground
  - voltage and current sources: DC, AC/sine, pulse, piecewise-linear and behavioral (`B`)
  - semiconductors: diode, Zener, Schottky, LED, NPN, PNP, and N- and P-channel MOSFETs, with
    editable built-in models or a model named from a text block or library file
  - controlled sources (`E`, `G`, `F`, `H`), voltage- and current-controlled switches, and an
    ideal op-amp
- **Parameter names**: a value may be a `.param` name or a `{…}` expression.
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
  elements are placed automatically, and lines that no component can hold stay as text. Files
  saved by version 0.1 still open; files saved now need version 0.2 or later.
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

## Limits

- The op-amp is linear: no supply rails, output saturation or bandwidth limit.
- Vendor parts supplied as `.subckt` cannot be assigned to a component; call them from a text
  block.
- A resistance, capacitance or inductance named by a parameter that only an included file defines
  needs braces (`{rload}`).
- Transformers, JFETs, transmission lines and other elements are written in text blocks.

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

The specifications, plans and validation guides are in
[`specs/001-ngspice-circuit-editor/`](specs/001-ngspice-circuit-editor/) and
[`specs/002-icon-panel-components/`](specs/002-icon-panel-components/). Their `quickstart.md`
files list the manual validation scenarios.

Parts of the schematic symbols are translated from
[Qucs-S](https://github.com/ra3xdh/qucs_s) (GPL-2.0-or-later); the source files under
`src/ui/canvas/symbols/` name the originals and their authors.

## License

GPL-3.0-or-later. See [LICENSE](LICENSE).
