# Quickstart: KiCad Model Library

Validation scenarios that prove the feature end to end. Run heavy commands in a memory-capped scope
(see `docs/maintaining.md`).

## Prerequisites

- ngspice 47 on `PATH` (`ngspice --version`)
- the KiCad SPICE Library cloned at `../../KiCad-Spice-Library` (only for scenarios 1 and 2)

## 1. Generate the library (US2, FR-001 to FR-009)

```sh
cargo run --release -p rigelspice-core --example kicad_library -- --source ../../KiCad-Spice-Library
```

Expected: about an hour; totals printed; `models/` holds category folders, `README.md` and
`REPORT.csv`. `REPORT.csv` has one row per source part (65,824 at revision `3d7c89f`), and the
manufacturer, diode, transistor and op-amp folders reach at least 80 % bundled (SC-002, SC-003).

Run it again: `git status models/` shows no change (FR-008).

## 2. Check every bundled part again (SC-001)

```sh
cargo run --release -p rigelspice-core --example kicad_library -- --check
```

Expected: exit status 0, no failure printed.

## 3. Tests

```sh
cargo test --all-features
```

Covers the file, report and header rules without ngspice, and with `ngspice-tests` the whole-file
loads, the sample of bundled parts, the 1N4148 and LM358 circuits (SC-005) and the 555 astable
(SC-006). See [research R10](research.md#r10-run-time-and-the-checks-that-run-with-the-tests).

## 4. In the application (US1)

1. `cargo run --release`; place a **SPICE library device**; **Browse…**: the picker opens in
   `models/`.
2. Open `Op-Amps`, choose the file holding `LM358/NS`, choose the part; wire it as a follower with
   ±/single supply as in SC-005; run a transient: the output follows a 4 V to 8 V input within
   0.1 V.
3. In a text block: `.include "<RigelSpice folder>/models/Diodes/DIODE2.lib"`; place a diode, model **External**,
   name `1N4148`; 5 V through 1 kΩ: the operating point shows 0.6 V to 0.7 V across the diode.

## 5. The manual (US3)

Open `docs/manual/kicad-models.md`; build the 555 astable from its schematic alone; the measured
frequency is within 15 % of the simulated value the page states (SC-006).
