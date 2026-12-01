# Research: prometheuscs Examples

**Date**: 2026-12-01. Observations were made with ngspice-47, prometheuscs 1.1.2 in
`../prometheuscs` (commit `a3e2d95`) and RigelSpice 0.4.6.

## R1. Which circuits convert

Method: a throwaway probe (kept, uncommitted, in `target/prometheus-port/`) loads each file of
`../prometheuscs/assets/circuits` with the prometheuscs library, which gives every element's
class, posts, node numbers and parameters. A script writes an ngspice netlist using the
substitutions of R3, runs `ngspice -b`, and compares the smallest and largest voltage of each
element with a prometheuscs run over the same window (20,000 time steps, at most 0.2 s).

All 374 files load without errors in prometheuscs. The result per circuit is in
[candidates.md](candidates.md):

| Group | Circuits |
|-------|---------:|
| Simulates and agrees within 5% | 185 |
| Converts, but fails (3), differs by more than 5% (18) or has no reference (1) | 22 |
| Allowed by R3, not yet converted (controlled sources, current conveyors and others) | 27 |
| Needs a part that is not allowed, including the neon lamp | 140 |

**Limits of this result**:

- It compares netlists, not RigelSpice drawings. Whether each drawing loads with no warnings is
  proved only when it is built.
- The envelope comparison is coarser than the final checkpoints, and does not compare the
  terminals of transistors and op-amps directly.
- 43 of the 185 show no changing voltage in the window. Some are DC circuits; others need a
  switch action or a sweep to show anything (R5).

**Decision**: port the 185, then try the 22 and the 27. A circuit that cannot meet the contract
is listed as not ported with the reason.

## R2. How to convert

**Decision**: a one-time converter written in Rust, kept in `target/prometheus-port/` and not
committed, depending on the prometheuscs library and `rigelspice-core`. It reads each circuit
with prometheuscs, builds a RigelSpice schematic and saves it with the core document writer.
Titles come from the example menu (`assets/setuplist.txt`). Descriptions, analyses and layout
corrections are then finished by hand in the `.cir` files, which become the only source.

**Rationale**: the prometheuscs library already reads both file formats, knows where every
terminal is and which nodes are joined, and produces the reference results. It builds in under a
minute without its GTK interface.

**Geometry**: 8 drawing units of the original are one RigelSpice grid unit. A two-terminal part
of 32 units is then exactly a RigelSpice symbol, and longer parts get wire stubs. RigelSpice
wires and symbols are orthogonal, so the 8 verified circuits with diagonal parts (bridge
diamonds and the like) are redrawn by hand.

**Alternatives**: a second parser for the circuit files (the probe's parser work would be
repeated, with its own errors); writing the drawings by hand (about 200 circuits).

## R3. Substitutions

The closed list of what stands for a part is in the [contract](contracts/examples.md). Findings
behind it:

| Original | Finding |
|----------|---------|
| Op-amp (clips at its limits) | A behavioral source with a `tanh` limit matched. The ideal op-amp symbol serves only where the output never reaches a limit |
| Transformer | Leakage and magnetizing inductors with an ideal transformer made of controlled sources is exact for a coupling below 1 |
| JFET | The original is a square-law MOS equation with a gate diode: a depletion MOSFET and a diode matched |
| Diodes and transistors | ngspice models with the original's saturation current, emission coefficient, series resistance and breakdown matched |
| Analog switch | The voltage-controlled switch; barely tested (1 circuit matched, 1 differed), since most circuits with it also need digital parts |
| Frequency sweep, tunnel diode | Behavioral sources with the original's equations matched |
| Square, triangle, sawtooth and pulse sources | Pulse sources matched for square, triangle and pulse; no matched circuit uses a sawtooth |
| Variable source, potentiometer | A DC source or two resistors at the saved slider value |
| Capacitor and inductor state saved in the file | Initial conditions with `uic` |

**Not yet verified**: the crystal (1 circuit differed), LEDs (no circuit matched), the sawtooth
source, and every substitution the probe did not try: gyrator, current conveyor, varactor,
tapped transformer, Darlington pair, antenna and controlled-source expressions.

**Excluded**: logic gates, flip-flops and other digital chips, the timer, relays, transmission
lines, noise sources, memristors, spark gaps, thyristors, triodes, motors, lamps, saturable
cores, custom subcircuits and the neon lamp. ngspice could imitate some of them with large
behavioral macro-models, but those are not an equivalent a reader would recognize on a drawing.

## R4. RigelSpice drawing rules that affect conversion

From `rigelspice-core::check` and the rules of feature 009:

- A terminal alone on its node is reported. A load of 1 Gohm to ground is added where an open
  switch or an unused output leaves one.
- A ground symbol is required. 11 verified circuits have no node at ground; one ground is added
  on a node that does not change the voltages of interest.
- Circuits with floating parts need `option rshunt=1e12` in their control section.
- A closed switch drawn between two points already joined becomes a wire.

## R5. Analyses and user actions

**Decision**:

- Default: a transient analysis with `uic`, its step from the circuit's time step and its length
  chosen to show the behavior, plus `op` for pure DC circuits.
- A circuit that demonstrates a characteristic with a slider (transistor curves, for example)
  gets a DC sweep of that source or resistance.
- A circuit that demonstrates a click (27 verified circuits hold switches) gets a
  voltage-controlled switch driven by a pulse source, so that the action happens at a stated
  time. A switch whose action is not the point stays in its saved position, drawn as a wire or
  left open.

Interactive instructions in the original's texts ("click the switch") are reworded.

## R6. Solver settings

Five of the 185 needed settings other than the defaults (`method=gear`, in some cases with
`reltol` up to 0.005). Of the 3 failures left, all stop with a time step too small.

**Decision**: settings go in the example's control section and are recorded in the index.

## R7. Reference results (SC-003)

**Decision**: the converter records checkpoints from prometheuscs with the circuit's time step
divided by 20, after applying the same timed actions as the example. Compare linear circuits at
1% and others at 5%, with an absolute floor near zero. Oscillators are compared by frequency and
peak-to-peak value.

**Rationale**: prometheuscs uses a fixed step. At the saved step, 3 of the 27 verified linear
circuits differed from ngspice by 1.2% to 3.4%; with the step divided by 20 all three agree
within 0.2%.

**Alternatives**: the recorded CircuitJS values in `tests/compat/golden`: 131 of the 373
recordings timed out, and they use the saved step.

## R8. Removing the Qucs mentions

All 46 existing examples hold a `Source: Qucs-S …` text; a few notes also mention Qucs-S,
Qucsator, `spice4qucs` or a Qucs-S web address.

**Decision**: delete the source texts, reword the other notes keeping their technical content,
and move the pinned source of each file to a committed data file that the index is checked
against. The index keeps the license notice, authors and source of every example. Node names,
values and scripts do not change, so existing checkpoints stay as they are.

**Rationale**: the license of those files requires their notices to be kept, and the
constitution requires the source to be cited; the index does both.

## R9. License

prometheuscs records in `assets/ATTRIBUTION.md` that the circuit files come unmodified from
CircuitJS1, copyright Paul Falstad and Iain Sharp, GPL-2.0-or-later, which is compatible with
GPL-3.0-or-later. The neon lamp circuit is not used. A text on a circuit that credits another
author is kept.

## R10. Dependencies and run time

No new dependency in the repository. Every verified netlist finished within the probe's 25 s
limit; the simulation checks enforce the 30 s of SC-006.

## R11. Findings from the first slice

- **Zener and other breakdown.** The original breaks down with the emission coefficient 1,
  ngspice by default with that of the diode. At 0.33 V past breakdown the currents differed by a
  factor of 600. A diode with a breakdown voltage therefore refers to a `.model` text block with
  `NBV=1`, which a built-in model cannot hold. The probe of R1 compared voltages only and did not
  show this: **a circuit that depends on a current needs a checkpoint of that current**.
- **Op-amp form.** The converter runs the original and takes the ideal symbol when the output
  stays 2% inside its limits over the whole run.
- **Checkpoint windows.** `max`, `min`, `frequency` and `peak_to_peak` are measured over the
  whole analysis, by the checks and by the reference alike.
- **Supplies.** A one-terminal source above its node is drawn on its side, so that its ground
  symbol does not point up.
- **Signals between two points.** Where the original shows the voltage across a floating pair,
  grounds are added on the lower terminals; the index says so.
- **Plot pane.** It plots signals over the scale of the analysis, not against each other, so a
  Lissajous example describes the signals over time.
- **Fast sweeps.** The sweep source of the original advances its frequency step by step, so its
  phase lags until the step is small. At 6 kHz the reference of the 10 pole high-pass read
  -0.370 V with the step divided by 20, -0.316 V by 80 and -0.303 V by 320, against -0.298 V of
  ngspice. Such a circuit uses a finer reference step.
