# Research: Signal List of Labeled Signals

Observations were made with ngspice-47 and the source at version 0.4.0 on 2026-11-30.

## R1. How ngspice names the vectors

| Source | Name in the results | Type |
|--------|---------------------|------|
| node `in` | `v(in)` | voltage |
| node inside instance `x1`, nested instance `xi` | `v(x1.xi.m)` | voltage |
| top-level node written `x.y#z` | `v(x.y#z)` | voltage |
| `let plain = v(in) - v(n001)` | `plain` | notype |
| `let copy = v(in)` | `v(copy)` | voltage |
| `let cur = i(v1)` | `i(cur)` | current |
| `.options savecurrents` | `i(@r.x1.r1[i])` | current |
| `E`/`G` `POLY` sources | an extra current, no extra voltage | current |

Internal nodes of diodes, BJTs and MOSFETs with series resistances were not saved, also with
`save all`.

Consequence: a script signal cannot be told from a node voltage by its form (`v(copy)`).

## R2. Remove what is known to be unlabeled

**Decision**: remove only voltages whose node the application knows to be unlabeled. Everything
else stays.

**Rationale**: script signals (FR-003), nodes typed in text blocks and nodes of included files
(spec, terms) then need no detection at all. What the rule does not recognize stays visible;
R3 lists the one case in which a name the user wrote is hidden.

A script cannot overwrite a generated name by accident: `Connectivity::build` already skips every
identifier that appears in a text block, so `let n001 = …` makes the generator use another name.

**Alternatives considered**:

- Keep only names found in labels and netlist text. Rejected: it needs a parser for `.control`
  commands that create vectors (`let`, `meas`, `fft`, …) and must read included files.
- Recognize generated names by the pattern `nNNN`. Rejected: FR-006; users may label a node
  `n001`.

## R3. The rule

A vector is an unlabeled voltage when it is of type voltage, has the form `v(NODE)`, `NODE` is not
a label, and one of these holds, ignoring letter case:

1. `NODE` is a name the netlist generator made for a net without a label;
2. `NODE` is a subcircuit node: it starts with `x` and contains `.`;
3. `NODE` is an internal device node: it contains `#`.

In cases 2 and 3 one exception applies: a `NODE` written on an element line at top level was typed
by the user and stays listed, unless the part before the first `.` or `#` is an element of the
netlist, which makes it that element's inner node. Elements at top level are those of the generated
netlist, text blocks included, outside `.control` and `.subckt` sections.

Evidence: subcircuits instantiated in an included file appear as `v(xinc.m)` and, nested, as
`v(xo.xin.m)`. Instance names always start with `X`, so case 2 needs no knowledge of the included
file.

Case 3 covers internal device nodes, which ngspice-47 did not save in any trial (R1); it costs a
few lines and keeps FR-002 if a version or option saves them.

**Alternative considered**: hide dotted names only when the part before the dot is an instance that
RigelSpice can see. Rejected by the maintainer on 2026-11-30: instances in included files would
stay listed.

**Known limitations**:

- A node with the form of case 2 or 3 that is written **only in an included file**, such as a top
  level node `x.y` there, is hidden. A label on the drawing makes it listed.
- A `.global` node used inside a subcircuit appears under its own name, as a name written in netlist
  text, and stays listed. No bundled circuit or library part uses `.global`.

**Currents** (added 2026-11-30 at the maintainer's request): ngspice names the current of an
element inside a subcircuit after the instance, `i(e.x1.e1)`, `i(v.xo.xin.v2)` or, with
`savecurrents`, `i(@r.x1.r1[i])`. A current is internal when its second dotted part starts with
`x` and a third follows.

**Every analysis** (2026-11-30): op, dc, ac, tran, noise, tf, sens, pz and disto were run with a
subcircuit and an unlabeled node. Voltage typed vectors that are not nodes (`v(pole(1))`,
`v(r1)` and `v(d.x1.d1:is)` of a sensitivity, `v(onoise_total_r.x1.r1)` of a noise analysis) do
not match the rule and stay: they are results of the analysis. The transfer function's
`v(v1#input_impedance)` and `…#output_impedance` would match case 3 and are exempt.

With `.options savecurrents`, a subcircuit and several analyses, ngspice-47 fails to write the
results (`vector @r.x1.r1[i] is not available`). This happens without this feature.

## R4. Where the signals are removed

**Decision**: once, in the application, when a run succeeds: the hidden signals are taken out of
the vectors of every plot before the plot pane sees them. An operating point stores its first
signal as the plot's scale, which cannot be taken out; when it is hidden its name is among the
removed ones, and the table skips it.

**Rationale**: the signal list, its count and bulk actions, the default signal, the **Math…**
buttons and examples, math availability, measurements and export all read the same result set, so
FR-007, FR-008, FR-010 and FR-012 follow without changes to them. The removal happens in place on
the UI thread and costs one pass over the vector names.

**Alternatives considered**:

- A filter in each consumer. Rejected: six places to keep consistent, and a new consumer would
  show hidden signals by default.
- A filter in the simulator adapter. Rejected: the simulator port would learn about the drawing.

The rule uses the netlist as sent to the simulator, kept with the run, so later edits of the
drawing do not change the list (FR-006).

## R5. Refusing a hidden voltage in Math

**Decision**: the removal returns the removed names. When evaluating an expression fails on an
unknown signal whose name is one of them, the error becomes `MathError::UnlabeledNode` or, for a
signal inside a subcircuit or device, which no label reaches, `MathError::Inside`. Names are
compared as the expression evaluator compares them: without spaces and letter case.

**Rationale**: without the names, the dialog could only say “unknown signal”, which does not tell
the user what to do (FR-011).

## R6. Frame times

A temporary test, since removed, ran in release mode with seven and with 1 000 voltages, including
tessellation, on the current code.

| 1 000 signals | frames | p95 | slowest |
|---------------|--------|-----|---------|
| list, opening and open | 40 | 6.9 ms | 16.9 ms |
| list, scrolling | 40 | 7.0 ms | 12.2 ms |
| list, filtering | 24 | 6.6 ms | 6.8 ms |
| Math dialog, opening and open | 40 | 2.2 ms | 8.0 ms |
| Math dialog, scrolling | 40 | 2.1 ms | 3.6 ms |
| Math dialog, typing | 40 | 2.0 ms | 2.0 ms |

**Decision**: no virtualized rows. The signal list test tightens from a 100 ms maximum to a
16.7 ms 95th percentile, which settles that part of the constitution's migration note; a test of
the Math dialog is added.

## R7. Bundled examples

The 49 example and manual circuits were simulated. Many have unlabeled voltages (up to 34 of 36 in
the audio amplifier); four have subcircuit nodes such as `v(xop1.int)`. A search of their text
found no reference to a generated or internal node name, so no description asks for a signal that
this feature hides.
