# Research: Ground Kinds

## R1. How a ground kind is modelled

- **Decision**: two new variants, `ChassisGround` and `DigitalGround`, in `ComponentKind` and
  `ComponentParams`, plus `ComponentKind::is_ground()`.
- **Rationale**: look-alike parts are already separate kinds (`PolarizedCapacitor`,
  `ZenerDiode`), and the key families, panel, icons and tests all work on kinds.
- **Alternatives**: a style field inside `Ground` would need a second cycling mechanism in the
  key table and the panel.
- **Watch out**: the compiler does not flag `== ComponentKind::Ground` comparisons. Each one must
  become `is_ground()`: `connectivity.rs`, `check.rs`, `edit.rs`, `format.rs`, `labels.rs`,
  `interaction.rs`, and the `ComponentParams::Ground` test in `drawn_extent`.

## R2. Electrical meaning

- **Decision**: every ground kind is node `0` (maintainer, 2026-12-27).
- **Alternatives**: separate named nets, rejected for this feature.

## R3. Circuit file

- **Decision**: the ground annotation gains `"k": "chassis"` or `"k": "digital"`; an ordinary
  ground has no `k`. A file holding a new kind is written as version 11.
- **Rationale**: a version 10 reader ignores `k` on a ground and would turn it into an ordinary
  one, then save it that way. Refusing the file prevents that silent change. Files without the new
  kinds are written exactly as before.
- **Alternatives**: no version bump, rejected for the loss above.

## R4. Symbols

- **Decision**: both keep the stem and the hit box of the existing ground. Chassis: a bar with
  three slanted strokes. Digital: an outlined triangle pointing down.
- **Rationale**: same terminal and size, so wiring and layout behave alike; outline matches the
  line style of the other symbols.

## R5. Netlist import

- **Decision**: unchanged; `netlist/layout.rs` keeps placing ordinary grounds.
