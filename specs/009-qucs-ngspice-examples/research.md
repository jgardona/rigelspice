# Research: Qucs-S ngspice Examples

**Date**: 2026-11-29. Observations were made with ngspice-47, the Qucs-S sources in `../qucs_s`
(commit `f2964897`) and the Qucs-S 26.1.1 program built from an identical set of example files at
`../../Cpp/qucs_s/builddir/qucs/qucs-s`.

## R1. Which examples are in scope

Method: each of the 109 `.sch` files was classified by its active component types, exported with
`qucs-s -n --ngspice -i <file> -o <netlist>` (offscreen, private `HOME`, on a copy), and each
candidate netlist was run with `ngspice -b`. The third field of a Qucs component line holds flags:
`flags & 3` is the activation (0 open, 1 active, 2 shorted) and 4 hides the name.

| Group | Count |
|-------|-------|
| Simulation, only parts with a RigelSpice symbol (candidates) | 47 |
| Simulation, at least one part without a symbol | 50 |
| No simulation of its own | 12 |

- **45** candidates run without errors from the exported netlist.
- **2** do not: `General Electronics/Waveform Generation/sawtooth-2.sch` (time step too small) and
  `RF/Amplifiers/Distortion simulations/Distortion.sch` (the generated script reads plots that do
  not exist).
- No candidate refers to an external model or library file.
- The longest candidate run takes 2.2 s, far below SC-006.

**Decision**: port the 45. Port either of the other 2 only if a documented change to its script or
solver settings makes it run without changing the circuit; otherwise list it as not ported.

## R2. How to convert

**Decision**: a one-time converter written in Rust against `rigelspice-core`, kept in the ignored
directory `target/qucs-port/` and not committed. It takes two inputs per example:

- the Qucs-S netlist, whose element lines are read with the core element parser, giving component
  parameters without a second mapping of Qucs properties;
- the `.sch` file, giving positions, orientations, wires, wire labels and paintings
  (format: `../qucs_s/qucs/schematic_file.cpp`).

It saves through the core document writer. Control scripts, descriptions and layout touch-ups are
then written by hand into the `.cir` files, which become the only source.

**Geometry**: one RigelSpice grid unit = 10 Qucs units (painting coordinates are then Qucs
coordinates). Qucs two-terminal parts, transistors and MOSFETs have pins at ±30
(`components/{resistor,volt_dc,BJT,mosfet}.cpp`), RigelSpice at ±2 units, so a one-unit stub wire
joins each pin and the original wires are kept. The op-amp (`opamp.cpp`) and controlled sources
(`vccs.cpp`) need bent stubs. 2 of 785 candidate parts are off the 10-unit grid and are snapped.

**Netlist differences to handle**: the factor `AREA=1` is the ngspice default and is removed,
because a RigelSpice device line has no area field.

**Verification of each conversion** (at conversion time): the nodes of the converted circuit and of
the Qucs-S netlist must be equivalent (same elements and values, one-to-one node mapping).

**Alternatives**:

- Writing 45 files or 45 Rust builders by hand: rejected, slow and error-prone for circuits with up
  to 83 parts.
- A committed converter: rejected, the specification excludes a Qucs-S importer, and a maintained
  converter would overwrite the hand work if run again.
- The existing netlist import with automatic placement: rejected, it does not resemble the original
  (FR-004).

## R3. Equivalents for parts and probes

| Qucs-S | RigelSpice | Note |
|--------|------------|------|
| `IProbe` | DC voltage source of 0 V, same name | as in the Qucs-S netlist |
| `VProbe` | node labels, and a difference in the script | |
| equation-defined sources (`S4Q_*`, `src_eqndef`) | behavioral sources | |
| `OpAmp` | ideal op-amp when the output stays inside the limits in every analysis; behavioral source with the Qucs-S limiting expression when saturation matters | the RigelSpice op-amp does not clip |
| device models | external model names with `.model` text blocks, wrapped with `+` lines | all parameters preserved |

A source output that nothing but a formula or a plot uses gets a 1 Gohm resistor to ground:
RigelSpice reports a terminal alone on its node, and a load on an ideal voltage source changes no
voltage. The index records it as a difference.

Painted text has no escape for an underscore, which starts a subscript. The texts written for the
examples spell it `_{_}`.

A single unwrapped transistor model line is about 400 characters, which would make a text block far
wider than the drawing, hence the wrapping.

## R4. Simulation scripts

Qucs-S netlists run everything from a `.control` section that writes files and calls `destroy all`
(`extsimkernels/ngspice.cpp`). RigelSpice instead adds commands that write every remaining plot
before the final `quit`.

Observations with ngspice-47:

- A file with only `.tran` and no `.print` fails under `ngspice -b` ("no simulations run", exit 1).
  A `.control` section ending in `quit` runs and exits 0.
- A misspelled command still exits 0, so checks must also read the messages.

**Decision**: each example has exactly one `.control` section, in one text block, ending with
`quit`. It uses no `write`, `destroy`, `reset`, output redirection or file name, so that nothing is
written into the examples folder (the run starts there) and every plot reaches the plot pane.
Post-processing equations become `let` commands.

## R5. Parameter sweeps

Qucs-S loops over values and writes one plot per step. In RigelSpice that gives up to 20 plots with
the same name in the plot list, and curves that cannot be compared.

**Decision**: after each step, copy the signals of interest into the first plot under a name that
states the value (for example `ic_20u`), destroy the step plot, and name the plot with
`set curplotname`, keeping the analysis prefix ("DC transfer characteristic", "AC Analysis",
"Transient Analysis") from which RigelSpice reads the analysis kind. Verified: current signals keep
their type. Transient sweeps use `option interp`, as Qucs-S does, so that steps share a time base.
Loop counters are shell variables (`set`), so that they do not appear as signals.

**Alternatives**: one plot per step with distinct names: rejected, no overlay. A nested `.dc`
sweep: rejected, it covers only source sweeps and draws retrace lines.

## R6. Gap found in RigelSpice

`check::has_analysis` accepts only `tran`, `ac`, `dc`, `op` and `run` inside `.control`. Examples
that only run `noise`, `sens` or `disto` would show a false "No analysis is defined" warning before
running.

**Decision**: add `noise`, `sens`, `disto`, `tf` and `pz`, with a regression test. This is a bug
fix: the same words are already accepted as directives.

Result display needs no change: noise, sensitivity and distortion plots are read as ordinary plots,
and single-point plots are shown as tables.

## R7. License

`../qucs_s/examples/README` places the "Qucs example schematics" under the GNU GPL, version 2 or
any later version, which is compatible with GPL-3.0-or-later. The candidates hold their model
parameters inside the schematic files and use no third-party library file, so that notice covers
them. `examples/README.md` repeats the notice, credits the authors listed in `../qucs_s/AUTHORS`,
and cites the source file of each example; each drawing cites its source too. Text paintings of the
originals, including any author credit, are kept.

## R8. Reference results (SC-003)

**Decision**: store a few checkpoints per example, taken once from ngspice-47 runs of the Qucs-S
26.1.1 netlists, and compare with 1% relative tolerance (plus an absolute floor for values near
zero). Point values suit DC, AC and driven transient results; oscillators are compared by frequency
and peak-to-peak value, because equivalent netlists with another element order need not match
sample by sample.

**Alternatives**: committing the Qucs-S netlists and running both in the tests: rejected, their
scripts write files and destroy results, so they would need rewriting anyway.

## R9. Dependencies

None new. The checks use `serde_json`, already a dependency of the core crate.

## R10. Findings during porting

- **`chargepump.sch` is not ported.** Its MOS transistor sets drain and source area and perimeter,
  which a RigelSpice MOSFET cannot hold, and without them ngspice aborts the transient.
- **`sawtooth-2.sch` is ported.** The schematic selects Gear integration, which the exported
  netlist drops; with `option method=gear` it runs. Its op-amps are behavioral sources (R3).
- **`Distortion.sch` is ported** with a rewritten script; the distortion amplitudes are set with
  `alter @v[distof1]`, which gives the results of the `DISTOF1` forms. References come from the
  exported netlist run with a script that writes the same plots.
- **Solver sensitivity.** Two values depend on the order of the elements at the default tolerance,
  in the Qucs-S netlist itself as much as in the port: the harmonic distortion sweep of
  `nutmeg-script` (3 percent) and the spectrum of the frequency doubler (3 percent between orders,
  25 percent from the converged value). With `reltol=1e-6` and `reltol=1e-5` the Qucs-S netlist,
  a reordered one and the example agree within 0.02 percent. The examples set these tolerances,
  record it in the index, and compare with Qucs-S runs at the same tolerance.
- `nutmeg-script` changes its source amplitude with `alter` instead of `alterparam` and `reset`,
  with identical results.
- Sweeps that wrote text files in Qucs-S (noise totals, DC sensitivity) gather their values in a
  plot of their own.
- Long `compose` and `foreach` lines continue with `+`, which ngspice also joins inside a script.
