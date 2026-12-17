# RigelSpice

![RigelSpice, schematic editor and simulator frontend for ngspice: the Orion constellation drawn as a circuit, with a green waveform leaving the bright star Rigel](assets/identity/thumbnail.png)

RigelSpice is a desktop schematic editor and frontend for the
[ngspice](https://ngspice.sourceforge.io/) circuit simulator, written in Rust with
[egui](https://github.com/emilk/egui).

You draw a circuit, set component values, add simulation commands in text blocks, and run
ngspice. The results appear in an oscilloscope-style plot pane with cursors, automatic
measurements, math signals and a spectrum view.

## User manual

The [illustrated user manual](docs/manual/README.md) takes you from installation to your first
measured circuit and explains every feature. In the application, **Help → User Manual** (`F1`)
opens it in your web browser.

## Examples

The [`examples`](examples/README.md) folder holds ready-to-run circuits ported from the ngspice
examples of Qucs-S: filters, amplifiers, oscillators, mixers, rectifiers, device curves, parameter
sweeps and script-driven analyses. Open one with **File → Open** and run it with `F5`; the manual
page [Example circuits](docs/manual/example-circuits.md) says how to read the results.

## Features

- **Component panel**: every component, tool and painting is an icon on the right, in named
  groups. Hover for its name and shortcut; click it, or drag a component onto the canvas.
- **Components**, each with its ngspice parameters edited in a popup:
  - passives: resistor, capacitor, inductor and ground
  - voltage and current sources: DC, AC/sine, pulse, piecewise-linear and behavioral (`B`)
  - transformers: ideal and symmetric, and two or three mutual inductors; ideal transmission
    lines with two or four terminals
  - semiconductors: diode, Zener, Schottky, LED, NPN, PNP, N- and P-channel MOSFETs and JFETs, with
    editable built-in models, a part of the model library, or a model named from a text block or
    library file
  - controlled sources (`E`, `G`, `F`, `H`), voltage- and current-controlled switches, and an
    op-amp, ideal or from the model library
- **File components**: use a manufacturer's `.subckt` model, with a generated or gallery symbol;
  wrap a netlist file as a block; place generic SPICE and XSPICE devices. See
  [the manual](docs/manual/file-components.md).
- **KiCad models**: the parts of the KiCad SPICE Library that run in ngspice 47, checked one by
  one and sorted by category in [`models`](models/README.md), for file components and `.include`
  lines; with a 555 timer example. See [the manual](docs/manual/kicad-models.md).
- **Model library**: about 3,200 real diodes, transistors and op-amps, searched and chosen in the
  component popup, with their model code on show. A circuit file holds the definitions of the
  parts it uses. See [the manual](docs/manual/model-library.md).
- **Parameter names**: a value may be a `.param` name or a `{…}` expression.
- **Paintings**, as in Qucs-S, that annotate a circuit without taking part in it: line, arrow,
  text with Greek letters, subscripts and superscripts, ellipse and rectangle (outline or filled),
  elliptic arc and image (BMP, GIF, JPEG, PNG, SVG). Every color has an alpha setting and images
  an opacity, so a translucent area can highlight a part of the circuit.
- **Text blocks**: hold `.param`, `.tran`, `.ac`, `.dc`, `.op`, `.model`, `.include`, `.control`
  sections and any other ngspice directives.
- **Simulation**: ngspice runs as a child process. Stop works at any time, and ngspice's messages
  appear in an output log. **Simulation → Settings…** chooses ngspice's compatibility mode, for
  models and netlists written for PSpice, LTspice, HSPICE and other simulators.
- **Voltmeter and ammeter**: instruments that you place and wire like parts. After an operating
  point they show their value; after other analyses, clicking one shows its waveform. See
  [the manual](docs/manual/meters.md).
- **Plot pane**: docks at the top (the default), bottom, left or right. It has:
  - a **Signals** list to choose what is drawn: a filter, groups for voltages, currents, other
    values and math signals, **Show listed**, **Hide all**, and **Only** to look at one signal
  - ten trace colors: up to ten displayed signals never share one, and a signal keeps its color
    while it is displayed
  - dB and phase display for AC results, on a logarithmic frequency axis
  - waveforms drawn from the samples themselves: nothing is smoothed, spikes and noise stay
    visible at every zoom level, and samples are marked when zoomed in
  - one plot with a left and a right axis, or stacked plots with one per unit; each axis can be
    zoomed alone by dragging or scrolling over it
  - **Cursors**: two X and two Y cursors with differences and slopes, a readout under the
    pointer, and snapping to samples, peaks, valleys and zero crossings
  - **Measure**: minimum, maximum, peak-to-peak, mean, RMS, period, frequency, duty cycle, rise
    and fall time, overshoot and settling time; delay and phase between two signals; peak gain,
    cutoff frequencies and bandwidth of AC results. They apply between the X cursors, or to the
    visible range
  - **Math…**: signals computed from others, such as `v(a) - v(b)` or `v(out) * i(r1)`, with
    `+ - * /`, parentheses, `abs` and SPICE number suffixes
  - **Spectrum**: the amplitude spectrum of transient signals, in dB, with a Hann or no window
  - **Export**: the displayed signals as CSV with every sample, and the plot as a PNG image
- **Dark and light themes**, chosen in the **Theme** menu and remembered. **System** follows the
  desktop's light or dark preference, also when it changes.
- **Readable text**: the interface uses the Noto Sans font, which comes with the application. On
  KDE the text sizes follow the desktop's general, fixed-width and smallest readable font sizes,
  read when the application starts; titles are a third larger than body text.
- **Files are plain ngspice netlists**: the drawing is stored in `*@rigel` comment lines, so every
  saved file also runs directly with `ngspice -b`. Hand-written netlists can be opened too; their
  elements are placed automatically, and lines that no component can hold stay as text. Files
  saved by version 0.1 still open; files saved now need version 0.2 or later, and circuits with
  paintings need version 0.3 or later.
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

- The built-in op-amp is linear: no supply rails, output saturation or bandwidth limit; library
  op-amps model them.
- Parts of your own supplied as `.subckt` cannot be assigned to a component; call them from a text
  block.
- A resistance, capacitance or inductance named by a parameter that only an included file defines
  needs braces (`{rload}`).
- Lossy and coupled transmission lines, magnetic cores and other elements are written in text
  blocks. The transmission line of the panel is lossless.
- Cursors, measurements, math signals and the plot layout last until the application closes.
- The spectrum shows amplitude only. Its highest frequency can lie above half the simulator's
  sampling rate; small components there come from resampling, not from the circuit.

## Tests and quality gates

```sh
cargo fmt --all --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-features      # includes end-to-end tests against ngspice (needs ngspice on PATH)
cargo test --release -p rigelspice-core --test performance -- --include-ignored
cargo test --release --test plot_perf -- --include-ignored
cargo test --release --test zoom_performance -- --include-ignored
cargo test                     # without ngspice: unit, fixture and UI tests only
```

`--all-features` also runs pixel tests of the plot, which need a graphics adapter (hardware or
software).

## Layout

The project is a Cargo workspace with two crates:

- `crates/rigelspice-core`: GUI-free core. It holds the schematic model, connectivity, netlist
  generation and import, the file format, pre-simulation checks, the ngspice adapter, the raw file
  reader, measurements, math signals, spectra and data export.
- `rigelspice` (the repository root): the egui application, with a thin binary.

`assets/` holds files that are compiled into the application, such as its font, and the
[artwork](assets/identity/README.md): the icon and the repository thumbnail. `docs/` holds the
[user manual](docs/manual/README.md) and the [maintenance guide](docs/maintaining.md).
`examples/` holds the [example circuits](examples/README.md).

The specifications, plans and validation guides are in
[`specs/001-ngspice-circuit-editor/`](specs/001-ngspice-circuit-editor/),
[`specs/002-icon-panel-components/`](specs/002-icon-panel-components/),
[`specs/003-oscilloscope-measure-tools/`](specs/003-oscilloscope-measure-tools/),
[`specs/004-signal-selector/`](specs/004-signal-selector/),
[`specs/005-font-dialog-readability/`](specs/005-font-dialog-readability/),
[`specs/006-user-manual-identity/`](specs/006-user-manual-identity/),
[`specs/007-paintings-panel/`](specs/007-paintings-panel/),
[`specs/008-theme-choice/`](specs/008-theme-choice/),
[`specs/009-qucs-ngspice-examples/`](specs/009-qucs-ngspice-examples/),
[`specs/010-qucs-component-library/`](specs/010-qucs-component-library/) and
[`specs/013-ngspice-compat-modes/`](specs/013-ngspice-compat-modes/). The `quickstart.md`
files list the manual validation scenarios.

Parts of the schematic symbols and the names of the special characters of painted text are
translated from [Qucs-S](https://github.com/ra3xdh/qucs_s) (GPL-2.0-or-later); the source files
under `src/ui/canvas/symbols/` and `crates/rigelspice-core/src/painting/richtext.rs` name the
originals and their authors.

The model library in `crates/rigelspice-core/library/` is derived from the component libraries of
Qucs-S; its [notice](crates/rigelspice-core/library/NOTICE.md) names the sources and terms, and
[the maintenance guide](docs/maintaining.md) how to generate it again.

## License

GPL-3.0-or-later. See [LICENSE](LICENSE).

The application embeds the Noto Sans font, copyright The Noto Project Authors, under the SIL Open
Font License 1.1. See [assets/fonts/noto-sans/OFL.txt](assets/fonts/noto-sans/OFL.txt).
