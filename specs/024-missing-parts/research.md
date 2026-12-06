# Research: Missing Parts and Part Shortcuts

Sources read: `../qucs_s/qucs/components/{transformer,symtrafo,mutual,mutual2,jfet,tline,tline_4port}.cpp`,
`../qucs_s/library/spicelibrary/xfmr.cir`, and the RigelSpice code listed under each decision.

## R1. How an ideal transformer reaches ngspice

- **Decision**: write the Qucs-S `XFMR` subcircuit (four lines of controlled sources) into the
  netlist, once per circuit and only when a transformer is used, under the name `rigel_xfmr`. Each
  transformer is an `X` line that calls it with `RATIO=`.
- **Rationale**: ngspice has no ideal-transformer element. Qucs-S ships `xfmr.cir` and `.INCLUDE`s
  it by path; a path is not saved with a circuit and would break `ngspice -b` on another machine
  (FR-011). Writing the subcircuit into the netlist keeps the file self-contained, the way the
  op-amp subcircuit is written today (`netlist/writer.rs`, `.subckt opamp_X1`). The text is
  GPL-2.0-or-later, compatible with GPL-3.0-or-later; its source is cited in the generated
  comment and in a notice.
- **Alternatives**: `K` with a very large inductance (poor DC behavior, no true ideal ratio);
  `B` sources (reads the circuit, harder to import); an `.include` of a shipped file (breaks
  portability).
- **Behavior check**: the subcircuit is a gyrator pair through an internal node, so DC and AC work
  and the ratio is exact; the manual notes it has no magnetizing inductance and no loss.

## R2. The symmetrical transformer

- **Decision**: two `XFMR` calls sharing the primary pins, as `symtrafo.cpp` does: `X…_W1 p1 p2
  s1p s1m` and `X…_W2 p1 p2 s2p s2m`, with ratios `T1` and `T2`.
- **Rationale**: same behavior as Qucs-S and reuses R1. Pin order: Qucs ports 1,2 are the primary,
  4 and 5 are the first secondary and 0 and 3 the second (verified in `symtrafo.cpp`).

## R3. Mutual inductors

- **Decision**: one component writes two or three `L` lines and the `K` lines that join them.
  Names are derived from the designator: component `K1` writes `LK1_1`, `LK1_2`, (`LK1_3`) and
  `KK1_12`, (`KK1_13`, `KK1_23`).
- **Rationale**: matches `mutual.cpp` and `mutual2.cpp` (inductors `L<Name>_L1…`, `K<Name>`), and
  ngspice's `K` needs the inductor names. The component keeps its designator prefix `K`, so
  designators stay unique with the existing uniqueness check. Names never start with the user's own
  `L1`-style designators, so the two cannot clash; the check that rejects a duplicate designator
  also covers the derived names.
- **Alternatives**: three separate parts the user wires to a `K` statement (more work for the user,
  rejected by the spec); a single `K` with an extra letter (ngspice has no three-winding form).
- **Coupling range**: ngspice documents the coupling of `K` as greater than 0 and at most 1 (to
  be confirmed against ngspice 47 by a test). A coupling of 0 is accepted by RigelSpice and the `K`
  line is then left out, so "no coupling" gives no voltage (spec scenario 3); values below 0 or
  above 1 are reported before the run (FR-009).

## R4. JFETs

- **Decision**: `J<name> d g s <model> [area]` plus a `.model <name> NJF|PJF (…)` line, with the
  same three model sources as the other semiconductors (`DeviceModel`: built-in, external name,
  library part). The built-in set is the part of the Qucs-S list that ngspice understands: `vto`,
  `beta`, `lambda`, `rd`, `rs`, `is`, `cgs`, `cgd`, `pb`, `fc`, with `area` as the instance
  parameter.
- **Rationale**: `jfet.cpp` drops `Type`, `Area`, `Temp`, `Ffe`, `N`, `Isr`, `Nr`, `M`, `Xti`,
  `Betatce`, and the library fields before writing the model, and renames `Vt0tc` to `tcv`. The
  parameters kept here are the ones that remain and that most designers set; `kf`, `af`, `tnom`
  and `tcv` are left to a model from a file, as for the other built-in models. Pin order is
  drain, gate, source (`pin_seq 1,0,2` in `jfet.cpp`).
- **Library**: the Qucs-S library `JFETs` was excluded for "no RigelSpice symbol"
  (`library/EXCLUDED.md`). This feature adds the symbol, so the generator
  (`crates/rigelspice-core/examples/model_library`, documented in `docs/maintaining.md`) is run
  again with two new part symbols. If a family does not convert cleanly, it stays excluded with its
  reason, and the manual says so; the parts themselves work either way (FR-010).
- **Alternatives**: all 25 Qucs-S properties (most have no ngspice meaning); no built-in model, only
  external (inconsistent with the other semiconductors).

## R5. Transmission lines

- **Decision**: the two-terminal line is `T<name> in 0 out 0 Z0=<z> TD={<l>/299792458}` and the
  four-terminal line is `T<name> in inr out outr Z0=<z> TD={…}`. `Alpha` and `Temp` are kept in
  the component and in the file but are not written. `tline_4port.cpp` writes its ports in the
  order 0, 2, 1, 3, which pairs a left terminal with a right one on its own symbol; this is treated
  as a Qucs-S defect and not copied (see the contract).
- **Rationale**: ngspice's `T` element is lossless and has no temperature (manual, "Lossless
  Transmission Lines"). The spec requires saying so, so a check warns when `Alpha` is not zero.
- **Length unit**: Qucs-S writes `1 mm`; in SPICE `1mm` is one milli-unit, so a bare `1m` already
  means 1 mm when the unit is the meter. The popup labels the field "length in meters" and the
  default is `1` (1 m): Qucs-S's 1 mm gives a 3 ps delay that makes ngspice take picosecond steps.
- **Alternatives**: `O` (lossy line, LTRA) and `U` (RC line): left for a later feature (FR-021).

## R6. File format

- **Decision**: format version 7, written only for files that hold one of the new parts, as
  versions 3 to 6 were each introduced (`document/format.rs`). The part is recorded by its `k`
  annotation (`"k":"transformer"` and similar), as the diode kinds are. Files without new parts
  keep the old version so earlier builds still open them.
- **Rationale**: avoids silently dropping a part in an older build (see the comment at
  `format.rs:168`); the older build already reports a newer version.

## R7. Importing hand-written netlists

- **Decision**: `J` lines become JFETs; `T` lines with `Z0` and `TD` or `F`/`NL` become lines when
  `TD` is a plain `{length/299792458}` or a number, otherwise they stay text; `K` lines are left as
  text unless the file's own `k` hint says they belong to a mutual-inductor part. An `X` line that
  calls `rigel_xfmr` is recognized through the hint.
- **Rationale**: matches how `elements/device.rs` treats `Q`, `M` and `D` (hint first, then the
  model), and keeps the "lines that no component can hold stay as text" rule. Free `K` lines tie
  user-drawn inductors together, which a three-in-one part cannot represent faithfully.

## R8. Keyboard shortcuts

- **Decision**: a pure table in the user interface layer maps a key to a family of kinds
  (`R`: resistor; `C`: capacitor; `L`: inductor; `G`: ground; `D`: diode, Zener, Schottky, LED;
  `Q`: NPN, PNP; `M`: N-MOS, P-MOS; `J`: N-JFET, P-JFET; `T`: transformer, symmetrical
  transformer, two and three mutual inductors; `V`: DC, AC, pulse, PWL voltage source; `I`: the
  same for current), and a function that, given the tool in use and the key, returns the kind to
  attach: the first of the family, or the next one when a member is already attached. The shortcut
  table in `ui/menu.rs` gains the entries, `Rotate` loses its bare `R`, `Mirror` moves to `Ctrl+M`,
  and the Node Label tool moves to `N` (decision of the maintainer, FR-017).
- **Rationale**: `SCHEMATIC` shortcuts are already skipped while a text field has focus
  (`menu.rs: shortcuts`), which gives FR-018. The pure function is unit-testable without egui
  (Principle V) and keeps `app.rs` thin. The `start_placing` path already used by the panel is
  reused, so the keyboard and the panel cannot differ.
- **Checked**: `Ctrl+R` already rotates the part still attached to the pointer (`rotate` in `src/ui/canvas/interaction.rs`), so spec scenario 7 needs only a test.
- **Alternatives**: a table in the settings file (more flexible, not asked for, adds a settings
  page); two-key chords (rejected by the maintainer).
- **Version**: moving `R`, `L` and `M` is an incompatible change before 1.0.0, so the crate goes
  from 0.5.6 to 0.6.0 (Principle VII).

## R9. Symbols, drawing and terminals

- **Decision**: symbols are drawn with the existing symbol helpers (`ui/canvas/symbols`), translated
  from the Qucs-S shapes (`transformer.cpp`, `symtrafo.cpp`, `mutual*.cpp`, `jfet.cpp`, `tline*.cpp`
  paint code), with the source named in a comment as the existing ones do. Terminals are placed on
  the grid in the order of the Qucs-S ports: Qucs coordinates divide by 15 for a half-pitch of 2
  (an inductor's `±30` is `±2`); points that do not land on the grid (the `±70` of the symmetrical
  transformer) are moved to the nearest grid point and tested to be distinct and aligned.
- **Rationale**: terminals must meet wires on the grid; the existing tests
  (`every_kind_supports_every_edit`) check each kind this way.

## R10. Performance (Principle X)

- **Decision**: add an interaction test with a dense circuit of the new parts, the panel with its
  longer list, and pressing part keys repeatedly, each checked at 16.7 ms (95th percentile), in
  release mode like `tests/file_components_performance.rs`.
- **Rationale**: the panel grows from 35 to 43 items and a key press re-enters placing.
