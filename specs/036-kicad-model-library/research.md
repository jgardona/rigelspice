# Research: KiCad Model Library

Experiments were run with ngspice 47 on 2026-12-17 against the KiCad SPICE Library clone at
`../../KiCad-Spice-Library` (last commit `3d7c89f`). The scripts were throw-away prototypes kept
outside the repository; their numbers are quoted here.

## R1. Size of the source library

**Finding**: 1,984 model files under `Models/`, holding 65,824 parts: 46,974 `.subckt` and 18,850
`.model` definitions. Their top-level folders are `Digital Logic`, `Diode`, `Manufacturer` (eight
makers), `Operational Amplifier`, `Optocoupler`, `Transistor` and `uncategorized`, which holds most
of the parts (the Bordodynovs Electronics library, the `spice_complete` collection and loose files).

**Consequence**: the categories of the bundled library cannot be the source folders (FR-011); see R5.

## R2. Checking parts one by one, with RigelSpice's own copy

**Decision**: the maintainer tool reads each source file with the core's `ModelFile::read`. For each
subcircuit it uses `ModelFile::definition`, the same code that the SPICE library device runs, so a
bundled part is verified with exactly the lines the application will copy (feature 023, R4). The
tool reads the top-level `.model`, `.param` and `.func` lines through the public
`ModelFile::block`, which returns the whole file as RigelSpice parsed it (`toplevel.rs`; files with
refused content, which have no block, are read from their text). The core library is not changed:
a first version that added `ModelFile::models()` to it slowed the release performance test of
feature 003 from about 15 ms to 39 ms for a reason not found (see the plan's outcome).

**Evidence**: whole-file checks bundle 1,779 of 1,984 files, but excluding a whole file throws away
good parts: `timers.lib` fails as a file because of its LTspice `NE555`, while its `LM555` runs
when copied alone.

**Alternatives**: a separate parser in the tool (two closures that could disagree with each other);
whole-file checks (loses good parts).

## R3. The test circuit of a part

**Decision**:

- `.model` parts: one standard circuit per device type, biased into conduction: diode from 5 V
  through 1 kΩ; NPN and PNP with base resistor and collector load; NMOS, PMOS and VDMOS with gate
  bias and drain load; N- and P-JFET with drain load. Other model types (switches, XSPICE digital
  models, `ako:` aliases of other simulators) are excluded as `unknown model type` unless a later
  run shows a need.
- Subcircuits: every pin on 1 MΩ to ground, except pins whose names mark a supply (`VCC`, `VDD`,
  `V+`, `VEE`, `VSS`, `V-` and similar), which get +5 V or −5 V.
- Passing means: ngspice exits with success and prints no error, `unknown`, `undefined`, singular
  matrix, no-convergence or time-step message, the rule of feature 009 (E14) extended to those
  messages.

**Evidence**: a sample of 1,200 random parts: 966 passed (80 %): 627 of 842 subcircuits (74 %) and
339 of 358 models (95 %). By source folder: Transistor 70/73, Manufacturer 38/40,
`uncategorized` 824/1,039, Digital Logic 17/23, Diode 17/25.

**Rationale**: an operating point proves that the part loads and that its equations can be solved;
a functional test per part is impossible at this scale. The 555 and the parts named in the spec's
success criteria get functional tests (R9).

**Alternatives**: all pins floating (the first survey: 48 %, many failures caused by the test
circuit); a transient run (several times slower, no stronger proof for most parts).

## R4. Compatibility modes and corrections

**Decision**: attempts in this order, stopping at the first that passes:

1. no mode, the source text;
2. no mode, with corrections (FR-004);
3. each library mode in the order `ltps`, `ps`, `lt`, `hs`, without and then with corrections.

Only the *library* modes are tried. RigelSpice hands the copied definitions to ngspice as an
included file (feature 023, R3), so these modes translate the part and leave the user's own netlist
as it is. A netlist-wide mode (`ltpsa`, `psa`, …) would change how the user's circuit is read.

**Evidence**: in the sample, 738 passing parts needed no mode and 228 needed `ltps`; no other mode
was needed. The `NE555` of `timers.lib` (LTspice `A` devices) fails in every mode; the `LM555`
needs `ltps` only for its `LPNP` model type, and runs without a mode once `LPNP` is written `PNP`.

**Rationale**: corrections come before modes because a mode is a setting the user must remember,
while a recorded correction is invisible to them.

**Corrections allowed** (FR-004):

- removing descriptive labels that carry no model value and that ngspice rejects: `mfg`, `type`,
  `Iave`, `Vpk`, `Ipk`, `Vceo`, `Icrating`, and, in `VDMOS` models only, the datasheet labels
  `Vds`, `Ron` and `Qg` (in an LTspice diode `Ron` is a real parameter and is never removed);
- writing device types of other simulators as their ngspice equivalent when the equations are the
  same: `LPNP` as `PNP`.

Every correction is listed in the bundled file's header and in the report.

## R5. Categories

**Decision**: the first rule that applies:

1. a `.model` part: by device type: `D` → Diodes; `NPN`, `PNP`, `LPNP` → Bipolar Transistors;
   `NMOS`, `PMOS`, `VDMOS` → MOSFETs; `NJF`, `PJF` → JFETs; `SW`, `CSW` → Thyristors and Switches;
   XSPICE digital types → Digital Logic.
2. a subcircuit in a source folder of one kind: `Operational Amplifier` → Op-Amps, `Optocoupler` →
   Optocouplers, `Digital Logic` → Digital Logic, `Diode` → Diodes, `Transistor` → by the device
   types of the models it uses.
3. keywords in the source file name, then in the comment lines just above the part: `opamp`,
   `op amp`, `operational` → Op-Amps; `comparator` → Comparators; `timer`, `555` → Timers;
   `regulator`, `LDO` → Voltage Regulators; `opto` → Optocouplers; `thyristor`, `triac`, `SCR` →
   Thyristors and Switches; `mosfet`, `IRF` → MOSFETs; logic family names (`74`, `CD4`) → Digital
   Logic.
4. a subcircuit whose device lines are only one transistor or diode and its parasitics: that
   device's category.
5. otherwise Other.

**Rationale**: device types are certain; folder and comments are good signals in this library; the
rule used is reported, so the maintainer can check a category sample by reading `REPORT.csv`.

**Alternatives**: keeping the source folders (`uncategorized` would hold most parts); a hand-made
list per part (65,824 parts).

## R6. Part names

**Finding**: names such as `LM358/NS` hold `/`. ngspice reads them as `.subckt` names and on `X`
lines; the follower test with `XU1 in out vcc vee out LM358/NS` passed.

**Decision**: a name is usable when it has no character that ends a word on a netlist line (space,
`=`, `(`, `)`, `,`) and does not start with a digit-free `.`; other names are excluded as `unusable
name`. Parts of one file with the same name are excluded as `duplicate within file` after the first,
because the SPICE library device would offer two entries that copy the same definition.

## R7. Where the bundled library lives and how the application finds it

**Decision**: `models/` at the repository root, beside `examples/`. The application looks for it,
in order: `models` beside the executable, `../share/rigelspice/models` beside the executable, and
the `models` folder of the source tree it was built from (`CARGO_MANIFEST_DIR`). The first that
exists is the *model folder*.

**Rationale**: users build from the source (`cargo run`, `cargo install --path .`, manual page
Getting Started), so the source tree is always present; the two other places cover a future
package. No file is embedded in the program: the library is tens of megabytes and the device reads
files anyway.

**Use in the interface**: the model file picker of the SPICE library device opens in the folder of
the file already chosen, or else in the model folder (FR-015). This is the only change to the
application.

`.model` parts, which the SPICE library device does not offer (feature 023 contract
model-files.md), are used with a text block's `.include` naming the file by its path. The manual
gives that path as `models/` inside the RigelSpice folder the user cloned, with an example; the
application does not show it (decided by the maintainer on 2026-12-17).

**Alternatives**: embedding with `include_str!` as feature 010 does (adds tens of megabytes to the
executable and still needs files for the device); a new panel listing parts (out of scope in the
spec); a row in **Simulation → Settings…** showing the model folder with a **Copy** button
(rejected by the maintainer: the user already knows where they cloned RigelSpice).

## R8. Files for a mode

**Decision**: parts needing a mode go into a separate file whose name ends with the mode:
`OpAmp_TI (ltps).lib`, so the user sees the requirement in the file picker before choosing
(FR-016); the file header repeats it.

**Alternatives**: one file with a comment per part (seen only after opening it); a new field in the
device dialog (a change to feature 023 for a hint).

## R9. The 555 example

**Decision**: the transistor-level `LM555` of `Bordodynovs Electronics Lib/sub/timers.lib`, in
`models/Timers/timers.lib` after the `LPNP` correction. Pins: 1 GND, 2 TRIG, 3 OUT, 4 RESET, 5 CTRL,
6 THR, 7 DIS, 8 VCC.

Astable circuit: VCC 9 V, RA 1 kΩ, RB 10 kΩ, C 100 nF, CTRL 10 nF to ground, 1 kΩ load.
Textbook frequency 1.44 / ((RA + 2·RB)·C) = 686 Hz; simulated 739 Hz (+7.8 %). Textbook duty cycle
(RA + RB) / (RA + 2·RB) = 52.4 %; simulated 54.0 %. Output high 7.4 V.
The manual states both and a tolerance of 15 % (SC-006). The netlist is kept as test data and run
by an `ngspice-tests` test, so the page stays true.

**Alternatives**: the three `NE555` definitions (LTspice `A` devices or `u()` in `B` sources: fail
in every mode); `IC.LIB`'s `LM555` (seven pins with ground fixed to node 0, needs inner subcircuits
from the same file; usable but a less faithful pinout).

## R10. Run time and the checks that run with the tests

**Evidence**: 0.21 s per part per thread; with four threads the whole source library takes about an
hour.

**Decision**:

- the maintainer tool checks every part (FR-002) and, with `--check`, checks every bundled part again
  (SC-001); both are run by hand, as the generator of feature 010 is;
- `cargo test` (no ngspice): every bundled file is read by `ModelFile` without an error; the parts
  it lists are those `REPORT.csv` says are bundled in it; every bundled file has its header; every
  source part appears in the report once (SC-002);
- `cargo test --features ngspice-tests`: each bundled file is included whole by a netlist and
  loads without an error, a fixed sample of 300 bundled parts (every 1/n-th row of the report) runs
  its operating point, the 1N4148 and LM358 circuits of SC-005 and the 555 astable of SC-006 run.
  About two minutes, so that the commit gate stays practical.

**Alternatives**: every bundled part in `cargo test --all-features` (about 50 minutes on each
commit).

## R11. Size in the repository

**Estimate**: the bundled files hold about 80 % of the 83 MB source text, less duplicates and
excluded parts: some tens of megabytes of text, which git compresses well. Accepted in the spec.
The tool writes files deterministically (sorted, `\n` line ends), so a second run changes nothing
(FR-008).

## R12. Licensing

The maintainer stated on 2026-12-17 that the KiCad SPICE Library models are open source and may be
included; this is the approval the constitution's License section asks for. The source repository
states that each model keeps its own license and offers to remove files on request; the bundled
library keeps every notice (FR-013), and `models/README.md` names the source and the approval
(FR-014). If an owner objects, the file is added to an exclusion list of the tool and the library
is generated again.
