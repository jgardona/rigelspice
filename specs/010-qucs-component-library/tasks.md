---
description: "Task list for the Qucs-S component model library"
---

# Tasks: Qucs-S Component Model Library

**Input**: Design documents from `specs/010-qucs-component-library/`

**Prerequisites**: [plan.md](plan.md), [spec.md](spec.md), [research.md](research.md),
[data-model.md](data-model.md), [contracts/library-data.md](contracts/library-data.md),
[contracts/circuit-file.md](contracts/circuit-file.md), [contracts/ui.md](contracts/ui.md),
[quickstart.md](quickstart.md), [source-inventory.md](source-inventory.md)

**Tests**: included; constitution Principle V requires them. Write tests first and see them fail.

**Rules for every task**: English only; Rust only for code; document every public item; no
`unwrap`, `expect` or `panic!` in library code except documented internal invariants; no `unsafe`;
no new dependency other than T001's. `../qucs_s` and `../../Cpp/qucs_s` are read-only; build and
tests must not depend on them. The first commit of this feature carries version `0.4.0`; every
further commit increments the patch version in `Cargo.toml` and includes `Cargo.lock`. Commit only
when the maintainer asks. R1–R14 are the sections of [research.md](research.md); L1–L8 are the
rules of [contracts/library-data.md](contracts/library-data.md). `CORE` below stands for
`crates/rigelspice-core`.

**Module layout**: part types are component data and live in `CORE/src/schematic/component/`;
the catalog that loads and searches them lives in `CORE/src/library/` and depends on `schematic`,
never the other way round.

---

## Phase 1: Setup

- [X] T001 In `Cargo.toml` set the workspace version to `0.4.0`; add
  `serde = { version = "1.0.229", features = ["derive"] }` to `crates/rigelspice-core/Cargo.toml`
  with a comment (reads the library data; MIT OR Apache-2.0); change the version statement in
  `docs/manual/README.md` to `Describes RigelSpice 0.4.0` (test `rule_9` in `tests/manual.rs`
  requires the same series); run `cargo build` to update `Cargo.lock`
- [X] T002 Register the generator in `crates/rigelspice-core/Cargo.toml` as `[[example]]` with
  `name = "model_library"`, `path = "examples/model_library/main.rs"`, `test = true`; create
  `CORE/examples/model_library/main.rs` with a `main` that returns `Result` and declares the
  modules `lib_file`, `export`, `correct`, `convert`, `family_check`, each an otherwise empty file
  in the same folder with a module doc comment

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: part types, element lines, the generator, the committed data and the catalog

**⚠️ CRITICAL**: no user story work can begin until this phase is complete

- [X] T003 Create `CORE/src/schematic/component/library_part.rs` (export its types from
  `CORE/src/schematic/mod.rs`) with unit tests written first. Types: `PartSymbol` {`Diode`, `Zener`,
  `Schottky`, `Led`, `Npn`, `Pnp`, `Nmos`, `Pmos`, `OpAmp`} with the text forms `diode`, `zener`,
  `schottky`, `led`, `npn`, `pnp`, `nmos`, `pmos`, `opamp` and `terminals()` returning `a k`
  (diodes), `c b e` (BJT), `d g s` (MOS), `inp inn out vp vn` (op-amp); `PartForm` {`Device`,
  `Subcircuit`}; `PartNode` {`Ground`, `Terminal(&'static str)`} with text form `0` or the terminal
  name; `LibraryPart` with private fields and a validating constructor; `PartError` (thiserror).
  Constraints, verbatim from data-model.md: `library` "not empty"; `name` "unique within the
  group" (checked by the catalog, T012); `model` "a valid model name" (use `ModelName::new`);
  `nodes` "every terminal of the symbol appears; `0` only in sub-circuits" and no other names (a
  name may repeat); "op-amps are sub-circuits"; `instance` "may be empty"; `definition` "exactly
  one top-level `.model` or `.subckt`, named `model`", with no top-level `.end` or `.include`
  (nesting by `.subckt`/`.ends`; `*` comment lines and `+` continuation lines allowed;
  case-insensitive). Equality compares every field. Add `definition_as(&self, name) ->
  Vec<String>`, which replaces the name in the top-level head line and in a matching top-level
  `.ends <name>`, leaving all other text unchanged
- [X] T004 Create `CORE/src/netlist/elements/part.rs` (declare it in
  `CORE/src/netlist/elements/mod.rs`) with tests first: a public function that, given a designator,
  a lookup from terminal name to node name, a `LibraryPart` and the definition name to use,
  returns the element name and line of contracts/circuit-file.md: device form
  `<designator> <nodes> <name> [<instance>]`; sub-circuit form
  `<element> <nodes> <name> [<instance>]` where `<element>` is the designator if it starts with `X`
  (any case) and otherwise `X` followed by the designator; `PartNode::Ground` writes `0`; no
  trailing space when `instance` is empty. Cover a diode device, a MOS with `d g s s`, a Zener
  sub-circuit `0 k a`, and an op-amp
- [X] T005 [P] Implement `CORE/examples/model_library/lib_file.rs` with unit tests on inline
  samples: parse a Qucs-S `.lib` text into entries (name from `<Component NAME>`, `<Description>`
  lines, `<Model>` text, optional `<Spice>` text, `<.PortSym x y n r>` ports, the file names of
  `<…Attach "…">` tags); classify the model as component line (`<Diode`, `<_BJT`, `<_MOSFET`,
  `<VDMOS`, other) or sub-circuit (`.Def:`); report later entries with a repeated name as
  duplicates and keep the first, as Qucs-S does
- [X] T006 [P] Implement `CORE/examples/model_library/correct.rs` with unit tests first (R7).
  (a) A `<Diode …>` line with 17 or 27 quoted values follows the order `Is N Cj0 M Vj Fc Cp Isr Nr
  Rs Tt Temp Kf Af Ffe Bv Ibv Xti Eg Tbv Trs Ttt1 Ttt2 Tm1 Tm2 Tnom Area`: rewrite it, keeping the
  fields before the first quote, in the current order `Is N Cj0 M Vj Fc Cp Isr Nr Rs Tt Ikf Kf Af
  Ffe Bv Ibv Temp Xti Eg Tbv Trs Ttt1 Ttt2 Tm1 Tm2 Tnom Area Symbol UseGlobTemp LibName CompName`,
  mapping by name, each value written `"v" 0`, missing values taken from the defaults `Ikf=0`,
  `Temp=26.85`, `Symbol=normal`, `UseGlobTemp=yes`, `LibName=Generic`, `CompName=Generic` and, for
  17 values, `Xti=3.0 Eg=1.11 Tbv=0.0 Trs=0.0 Ttt1=0.0 Ttt2=0.0 Tm1=0.0 Tm2=0.0 Tnom=26.85
  Area=1.0` (as in `../qucs_s/qucs/components/diode.cpp`). Test the `1N4148` line:
  `Bv` 75, `Ibv` 1u, `Ikf` 0, `Temp` 26.85. (b) In `<VDMOS …>` lines of `VDMOS_IR` for `IRF740`,
  `IRFP462`, `IRLML6401_AB` only, replace the `M` of the 21st quoted value (`Rds`) by `Meg`.
  Return a correction note naming the changed values and the source; change nothing else (in
  particular not `BSX59`, `BSX60`, `BC369`). A diode line with any other count than 28, 17 or 27 is
  an error
- [X] T007 Implement `CORE/examples/model_library/export.rs` (R1): copy the `qucs-s` program to
  `<tmp>/bin/` and the `library` folder to `<tmp>/share/qucs-s/library/`; run it with
  `-n --ngspice -i <sch> -o <cir>`, `HOME` and `XDG_CONFIG_HOME` inside `<tmp>`,
  `QT_QPA_PLATFORM=offscreen`; fail with a message naming a missing program, folder or output
  file. Schematic text: header `<Qucs Schematic 26.1.1>`, empty `Properties`, `Symbol`, `Wires`,
  `Diagrams`, `Paintings` sections, and in `Components` the parts plus the line
  `<.DC DC1 1 100 50000 0 38 0 0 "26.85" 0 "0.001" 0 "1 pA" 0 "1 uV" 0 "no" 0 "150" 0 "no" 0 "none" 0 "CroutLU" 0>`.
  All component lines go in one schematic, each renamed `P<n>` (second field) at its own position
  (fields 4 and 5); each `.Def` part is exported alone as
  `<Lib P<n> 1 200 200 10 10 0 0 "<library>" 0 "<name>" 0>`. Return, per part, the netlist lines
  that belong to it (element line `P<n>`, `DP<n>`, `QP<n>`, `MP<n>` or `XP<n>`, and its
  definition), stopping at `.control`. Unit-test the schematic text and the netlist splitting on
  inline samples
- [X] T008 Implement `CORE/examples/model_library/convert.rs` with unit tests on inline netlists
  (R3, R4), producing a `LibraryPart` (T003). Definition and model name: `<Library>_<Part>` with
  every character other than ASCII letters, digits and `_` replaced by `_`. The part's own
  sub-circuit is the one its instance line calls; when none has that name (a Qucs-S defect in 10
  parts), it is the last top-level `.subckt` whose name starts like the library's. Device form: nodes
  `a k` (diode), `c b e` (BJT), `d g s s` (`_MOSFET`), `d g s` (VDMOS); `instance` is the text after
  the model name without `AREA=1.0`; polarity from the `.MODEL` type or `nchan`/`pchan`.
  Sub-circuit form: nodes `0` followed by `k a` (diode libraries), `c b e` (BJT), `g d s` (MOS),
  `inp inn vp vn out` (op-amp); BJT polarity from the `.model` types in the final definition; skip
  a part whose port count differs from the symbol's terminals ("terminals"). Symbol of a diode:
  `Z-Diodes` zener, `DiodesSchottky` schottky, `LEDs` led, others diode, except entries of
  `Diodes` whose description contains "schottky" (any case), which are schottky. Definition
  clean-up: remove a top-level `.end`; replace each `.include "path"` by the definitions of that
  file that the part calls, plus its top-level `.model` lines, keeping the comment lines that
  precede them (the Darlington "From file TIP140.LIB" notice must survive); move every other
  top-level definition inside the part's own `.subckt`, after its head and continuation lines; keep
  all other comment lines. Reject JFET and other component types
- [X] T009 Implement `CORE/examples/model_library/family_check.rs` (R5), usable by tests through
  `#[path]` and depending only on the public API of `rigelspice-core`: for a `LibraryPart`, build
  netlists with `part_element_line` (T004) and `definition`, run `ngspice -b` with `HOME` set to a
  temporary folder and a 30 s limit, read `print` output, and return pass, behavior failure or
  ngspice error. Diode: source through 1 kΩ, voltage across the part between 0.02 V and 4.8 V at
  5 V, below −0.8 V at −1 V (reversed polarity). BJT: 5 V (−5 V for PNP) and 100 Ω to the
  collector, emitter grounded: gain above 3 with 1 mA base current, and more than 4 V across the
  transistor with none. MOS: 5 V (−5 V for PMOS) and 1 kΩ: below 2.5 V at 20 V gate drive, above
  4.5 V at −20 V (signs reversed for PMOS). Op-amp: follower, ±15 V supplies, 1 V input, 10 kΩ load,
  output 1 V ± 0.05 V
- [X] T010 Implement `CORE/examples/model_library/main.rs`: arguments `--qucs-lib <dir>`,
  `--qucs-s <program>`, `--ngspice <program>` (default `ngspice`); for each of the 20 libraries of
  source-inventory.md: parse (T005), correct (T006), export (T007), convert (T008), check (T009,
  in parallel threads); write deterministically into `CORE/library/` one `<Library>.json` in the
  format of contracts/library-data.md (parts in source order; `description` trimmed lines;
  `original` the unchanged `<Model>` lines; `correction` when T006 gave one), `EXCLUDED.md`
  (every library not offered with the reason of source-inventory.md, and every skipped entry with
  one of: duplicate name, unsupported type, terminals, family check, ngspice error), and
  `NOTICE.md` (GPL-2.0-or-later used under GPL-3.0-or-later; Qucs-S revision read from
  `git -C <dir>`; program version; source files; the maintainer approvals of plan.md). Fail if a
  `.lib` file of the folder is neither offered nor listed as not offered. Also write
  `CORE/tests/data/library_reference/<Library>.json` for the first two offered parts of each
  library (name, the Qucs-S element line, the terminal role of each of its nodes, and the Qucs-S
  definition lines, from the corrected line for corrected parts). Print counts per library
- [X] T011 Run the generator:
  `cargo run --release -p rigelspice-core --example model_library -- --qucs-lib ../qucs_s/library --qucs-s ../../Cpp/qucs_s/builddir/qucs/qucs-s`.
  Compare the counts with source-inventory.md (3222 offered; 9 terminals, 17 family check, 12
  ngspice error) and explain every difference to the maintainer before accepting it, updating
  source-inventory.md, research.md and plan.md. Run it a second time and confirm that
  `git diff` of `CORE/library/` and `CORE/tests/data/library_reference/` does not change
- [X] T012 Create `CORE/src/library/mod.rs` and `CORE/src/library/data.rs` (declare `library` in
  `CORE/src/lib.rs` and mention it in the crate documentation), with unit tests on inline JSON
  first: serde types with `deny_unknown_fields` for contracts/library-data.md; `ModelLibrary`
  ("groups, sorted by name"), `LibraryGroup` (`name`, `source`, parts "in the order of the source
  file"), `LibraryEntry` (`part: Arc<LibraryPart>`, `description`, `original`, `correction:
  Option<String>`); `LibraryError`; `ModelLibrary::from_texts`, which rejects invalid parts and a
  repeated name within a group; lookup by library and name
- [X] T013 Create `CORE/src/library/bundled.rs`: `include_str!` of the 20 files of `CORE/library/`
  and `ModelLibrary::bundled() -> Result<ModelLibrary, LibraryError>`, without threads or global
  state; unit test that it loads
- [X] T014 [P] Write `CORE/tests/library.rs`: rules L1–L8 over the bundled data and the files
  (L6 holds the list of `.lib` names of Qucs-S `f2964897`; L7 checks that the 11 parts approved in
  plan.md are present and keep their author or source comment lines where the source has them;
  L8: `correction` on all parts of `Diodes` and on `IRF740`, `IRFP462`, `IRLML6401_AB` only, with
  `Ibv=1U` in `1N4148` and `Rds=1MEG` in `IRF740`); counts 398 diode-family, 796 NPN, 547 PNP,
  1295 NMOS, 160 PMOS, 26 op-amp (SC-005)
- [X] T015 [P] Write `CORE/tests/library_sim.rs` behind the `ngspice-tests` feature: run the family
  check of T009 (included with `#[path = "../examples/model_library/family_check.rs"]`) on every
  bundled part in parallel threads and report every failing part by library and name (SC-003)

**Checkpoint**: 3222 parts load and simulate; nothing in the application has changed

---

## Phase 3: User Story 1 - Choose a Library Model for a Diode (Priority: P1) 🎯 MVP

**Goal**: pick a library part in the diode dialog, simulate, save and reopen

**Independent Test**: place a diode, search `1n4148`, choose it, simulate; save, reopen, and run
the file with `ngspice -b` alone

### Tests for User Story 1 (write first, see them fail)

- [X] T016 [P] [US1] Write `CORE/tests/library_circuit.rs` for diodes: a part is accepted only by
  its own kind; element lines for the device form (`Diodes_1N4148`) and sub-circuit form (a
  `Varactor_RF` part, element `XD1`); one definition for several users; suffixed name `_2` when a
  text block defines the name, a component uses it as external model, or two different definitions
  share it (R10), but not when text only mentions it; no definition after the last user is
  deleted; copy and paste into another schematic keeps the part; undo restores; save then load
  equals the schematic, with version 4 only when a part is used, painting files still version 3
  and others 2; a missing part section or element line keeps the text and warns naming the
  designator; an unused section is kept as text; a foreign netlist import gains no part (FR-021)
- [X] T017 [P] [US1] Write `tests/model_library.rs` (egui_kittest, fixtures of
  `tests/common/mod.rs`) for contracts/ui.md "Component dialog" on a diode: list appears only
  under "External" and holds only `diode` parts grouped by library; open and close a group; search
  ignores case, opens matching groups, shows "No part matches", and "Clear" restores the opened
  groups; arrow keys and Enter; choosing fills "Model name" and shows name, library and
  description; typing in "Model name" drops the part; empty external choice shows
  "choose a part from the list or type a model name" with "OK" disabled; OK is one undo step and
  Cancel changes nothing; reopening shows the part selected and in view; "Built-in" restores the
  fields; "Loading library…" while the library is not ready; notes for a part that differs from or
  is missing in the library; dialog inside a small window in both themes

### Implementation for User Story 1

- [X] T018 [US1] In `CORE/src/schematic/component/semiconductor.rs` and
  `CORE/src/schematic/component/mod.rs` add `DeviceModel::Library(Arc<LibraryPart>)` (no model
  fields or values; `choose(None, builtin)` leaves it for the built-in model; `choose(Some(name))`
  makes it external), and on `ComponentParams`: `library_part()`,
  `set_library_part(Arc<LibraryPart>) -> Result<(), PartError>` rejecting a part whose symbol is
  not the kind's ("A component accepts only a part whose `symbol` is its own kind"),
  `ComponentKind::part_symbol()`, and `ComponentKind::offers_library_parts()` returning `true` for
  `Diode` only. `main_value()` shows the part `name` for a library part. `model_field_count()` and
  `external_model()` treat it as neither built-in nor external. State transitions follow
  data-model.md; update `CORE/src/netlist/elements/device.rs` if a match requires it
- [X] T019 [US1] In `CORE/src/netlist/writer.rs` write library parts: element lines through
  `part_element_line` with a unique element name (not a designator or sense name); `Netlist` gains
  the part sections (part, name used in this netlist, definition lines from `definition_as`),
  output after `definitions` in order of model name, and `ElementLine` records the definition and
  element name of a library user. Equal parts share one section; apply the naming rule of R10 in
  `CORE/src/netlist/names.rs` (add `.subckt` names to `DefinedNames`; generated names of other
  components must avoid part names)
- [X] T020 [US1] In `CORE/src/document/format.rs` save version 4: set `FORMAT_VERSION = 4`, add a
  separate constant for version 3 so that files with paintings and no part are still written as 3;
  write placement keys `part` and `el` and the part sections of contracts/circuit-file.md
  (`part_begin` with `library`, `name`, `symbol`, `form`, `nodes`, `instance`, plus `model` when
  the name in the file is suffixed; `part_end`). Change the "newer version" case in
  `CORE/tests/file_roundtrip.rs` from version 4 to 5
- [X] T021 [US1] In `CORE/src/document/format.rs` load version 4 following the four "Loading" rules
  of contracts/circuit-file.md: take part sections out of the netlist body (as text blocks are),
  restore the canonical model name with `definition_as`, build components from placements with
  `part`, and keep unmatched or invalid lines as text with a `LoadWarning`
- [X] T022 [P] [US1] Create `CORE/src/library/view.rs` with unit tests: `PartStatus` {`Current` "the
  library has an equal part", `Differs` "same library and name, other content", `Missing` "no such
  library or name"}; a function giving the flat rows (group header with open state, or part) for a
  symbol, a search text (case-insensitive name filter; matching groups open, others hidden) and a
  set of opened groups
- [X] T023 [US1] In `src/app.rs` hold the library as a shared handle filled by a background thread
  that calls `ModelLibrary::bundled()` at start and requests a repaint when done (R11); report a
  load error in the log; let tests replace the handle. Add a helper to `tests/common/mod.rs` that
  waits until the library is ready
- [X] T024 [US1] Create `src/ui/part_picker.rs` (declare it in `src/ui/mod.rs`): search field,
  "Clear" (disabled when empty), list about 10 rows high drawn with `ScrollArea::show_rows` over
  the rows of T022, group toggle, selection by click and keyboard, accessible names and selected
  state, "Loading library…", "No part matches", scrolling the selected row into view on opening,
  theme colors (contracts/ui.md)
- [X] T025 [US1] Integrate it in `src/ui/param_dialog.rs` for kinds where
  `offers_library_parts()`: dialog state `part`, search and opened groups ("Dialog state" of
  data-model.md), selected name, library, description and status note below the list, "Model name"
  showing the definition name and dropping the part when edited, `draft()` using
  `set_library_part`; add `FieldError::NoModelChosen` ("choose a part from the list or type a model
  name", key `model`) in `CORE/src/schematic/validate.rs` for external with neither, on kinds that offer
  parts, updating any case of `tests/param_dialog.rs` that this changes; pass the library handle
  in from `src/app.rs`
- [X] T026 [US1] Add to `CORE/tests/library_sim.rs`: a rectifier saved with the `1N4148` runs with
  `ngspice -b` from the file alone and matches the run through the application's netlist (SC-006),
  differs from the built-in diode, and also works with the suffixed-name case; for each diode
  library compare the two reference parts with RigelSpice's netlist of the same test circuit within
  1%, expected values from `CORE/tests/data/library_reference/` (SC-004)

**Checkpoint**: User Story 1 works on its own; T016 and T017 pass

---

## Phase 4: User Story 2 - Show the Model Code (Priority: P2)

**Goal**: read a part's description and model code in a separate window

**Independent Test**: select a part, press "Show model", scroll and copy the text, close with
Escape and find the dialog unchanged

### Tests for User Story 2 (write first)

- [X] T027 [US2] Add to `tests/model_library.rs`: "Show model" disabled without a selected part;
  window titled `<library> / <part>` with description, "SPICE" and "Qucs" texts; "Qucs" omitted for
  a missing part or equal texts; correction note shown for `1N4148`; the SPICE text carries the
  suffixed name when T019 would use one; text selectable and copyable but not editable; long lines
  scroll sideways; "Close" and Escape close only this window and keep the dialog's entries; inside
  a small window in both themes

### Implementation for User Story 2

- [X] T028 [US2] Create `src/ui/model_window.rs` (declare it in `src/ui/mod.rs`): a modal using
  `modal::show` with `DialogSize::Reading`, monospace read-only multiline texts without wrapping,
  and the elements of contracts/ui.md "Model window"
- [X] T029 [US2] In `src/ui/param_dialog.rs` add the "Show model" button and the `viewing` state;
  take the SPICE text from the netlist of a copy of the schematic with the draft applied; consume
  Escape in the model window so that the component dialog stays open

**Checkpoint**: User Stories 1 and 2 work

---

## Phase 5: User Story 3 - Library Models for Transistors and Op-Amps (Priority: P3)

**Goal**: the same for Zener, Schottky, LED, NPN, PNP, both MOS types and op-amps

**Independent Test**: for each symbol, the list holds only matching parts, and a chosen part
simulates in a test circuit

### Tests for User Story 3 (write first)

- [X] T030 [P] [US3] Add to `CORE/tests/library_circuit.rs`: each kind accepts only its symbol; a
  MOS part removes the exposed bulk and offers no width or length ("the part fixes them"), and its
  element line has the part's own geometry; BJT and MOS sub-circuit lines; op-amp terminals `inp`,
  `inn`, `out` without a part and also `vp` at (0, −2) and `vn` at (0, +2) with one, following
  rotation and mirroring; wires stay when switching either way; unwired `vp`/`vn` give
  `UnconnectedTerminal` and no `UndefinedModel`; round trip of each kind, including an op-amp
  designated `X1`; ideal op-amp files are written byte for byte as before
- [X] T031 [P] [US3] Add to `tests/model_library.rs`: lists for Zener, Schottky, LED, NPN, PNP,
  NMOS, PMOS and op-amp hold only matching parts; MOS hides "Width", "Length" and the bulk option
  under a part and keeps them for a typed external name; the op-amp offers "Built-in" with its three
  values and "External" with the list and no "Model name"; choosing `LM324` shows two supply
  terminals on the canvas, undo removes them, and the label shows the part name

### Implementation for User Story 3

- [X] T032 [US3] In `CORE/src/schematic/component/mod.rs` and `semiconductor.rs` make
  `offers_library_parts()` true for Zener, Schottky, LED, NPN, PNP, NMOS and PMOS; for a MOS with a
  library part return no instance or model fields from `meta`/`values`, set `bulk_exposed` false
  in `set_library_part`, and make `bulk_exposed()` report `None`
- [X] T033 [US3] In `CORE/src/schematic/component/controlled.rs` and `mod.rs` change the op-amp to
  `ComponentParams::OpAmp(OpAmpModel)` with `OpAmpModel = Ideal(OpAmpParams) |
  Library(Arc<LibraryPart>)`; terminals as in R13 with `vp`, `vn` appended after `inp`, `inn`,
  `out`; `meta`, `values`, `main_value`, `library_part`, `set_library_part`,
  `offers_library_parts` accordingly
- [X] T034 [US3] Adapt `CORE/src/netlist/writer.rs`, `CORE/src/netlist/elements/controlled.rs`,
  `CORE/src/netlist/import.rs` and `CORE/src/document/format.rs` to `OpAmpModel`: the ideal op-amp
  is unchanged; a library op-amp is written and read as a part with `"k":"opamp"`
- [X] T035 [P] [US3] In `src/ui/canvas/symbols/controlled.rs` and
  `src/ui/canvas/symbols/mod.rs` draw, for a library op-amp, lines from the triangle to (0, −2)
  and (0, +2) and use bounds of half extent (2.0, 2.0); the ideal symbol is unchanged
- [X] T036 [US3] In `src/ui/param_dialog.rs` handle the new kinds: hide MOS geometry and bulk for
  a library part; for the op-amp show the "Built-in / External" choice, the picker without "Model
  name", and require a part under "External"
- [X] T037 [US3] Add to `CORE/tests/library_sim.rs`: reference comparisons within 1% for the two
  parts of every remaining library (SC-004), and saved circuits using `TIP142`, a VDMOS part,
  `LM324` and `TL071` that run with `ngspice -b` alone (SC-006)

**Checkpoint**: all three user stories work

---

## Phase 6: Manual and Visual Identity (required for every feature)

**Purpose**: keep the user manual, icon and thumbnail current before the feature is accepted

- [X] T038 Write `docs/manual/model-library.md` (what the library is; choosing, searching and
  removing a part; "Show model"; op-amp supplies; MOS geometry; files carry their models; parts
  behave as in Qucs-S except the listed corrections; covered families and libraries; license
  notice); link it from `docs/manual/README.md`; update `docs/manual/components.md`,
  `docs/manual/files.md` (format version 4, older versions refuse it) and
  `docs/manual/troubleshooting.md` (unwired supplies, convergence of some parts, part differs or
  missing)
- [X] T039 Add screenshot scenes of the part list in the diode dialog, the model window and a wired
  library op-amp to `tests/manual_screenshots.rs`, each with the texts it depends on; regenerate
  with
  `RIGELSPICE_UPDATE_ASSETS=1 cargo test --features render-tests --test manual_screenshots`,
  review every changed picture in `docs/manual/images/`, and give each a text alternative
- [X] T040 Review the icon and thumbnail in `assets/identity/` against the finished feature; change
  them only if it makes them inaccurate or incomplete; record the outcome, including "no change",
  under **Identity review** in `specs/010-qucs-component-library/plan.md`
- [X] T041 If `assets/identity/thumbnail.png` changed, tell the maintainer to publish it in the
  GitHub repository settings; otherwise record in plan.md that nothing needs publishing

---

## Phase 7: Polish & Cross-Cutting Concerns

- [X] T042 Write `tests/model_library_performance.rs` after `tests/zoom_performance.rs` (ignored in
  debug builds with the reason stated): with the NMOS list (1295 parts), the 95th percentile of
  frame times is at most 16.7 ms for opening the dialog, scrolling the list, typing in the search
  field, opening a group, and showing the longest model code (SC-007, Principle X); correct
  anything that fails
- [X] T043 [P] Add the model library to the feature description in `README.md`, naming Qucs-S as
  its source and `crates/rigelspice-core/library/NOTICE.md`
- [X] T044 Run the gates from the folder of `Cargo.toml` and fix every failure:
  `cargo fmt --all --check`, `cargo clippy --all-targets --all-features -- -D warnings`,
  `cargo test --all-features`,
  `cargo test --release --workspace --all-features -- --include-ignored`
- [X] T045 Walk through all 15 scenarios of `specs/010-qucs-component-library/quickstart.md`,
  including the times of SC-001 and SC-002; record the results there, update plan.md where the
  implementation differs, set **Status** in spec.md to "Implemented, awaiting acceptance", and
  report to the maintainer

---

## Phase 8: Changes after Review

- [X] T046 Show only the SPICE code in `src/ui/model_window.rs`, wrapped to the window width, and
  remove the original Qucs-S code from `CORE/src/library/data.rs` and the generator; generate the
  data again; update the tests first
- [X] T047 Update `docs/manual/model-library.md`, its screenshot, the specification and the design
  documents for T046
- [X] T048 Run the four gates again

---

## Dependencies & Execution Order

### Phase dependencies

```text
Setup (T001–T002)
  └─► Foundational (T003–T015)
        └─► US1 (T016–T026)  🎯 MVP
              ├─► US2 (T027–T029)
              └─► US3 (T030–T037)
                    └─► Manual & identity (T038–T041) and Polish (T042–T045), after US2 and US3
```

- US2 and US3 each depend on US1 and not on each other; both edit `src/ui/param_dialog.rs` and
  `tests/model_library.rs`, so do them one after the other.

### Within the Foundational phase

- T003 → T004. T005 and T006 are independent. T007 needs T005. T008 needs T003 and T005. T009
  needs T004. T010 needs T005–T009. T011 needs T010. T012 needs T003. T013 needs T011 and T012.
  T014 and T015 need T013 (T015 also T009).

### Within each user story

- Tests first, failing; then core types, netlist, file format, interface; the simulation task last.
- US1: T018 → T019 → T020 → T021; T022 beside them; T023 → T024 → T025; T026 after T021.
- US3: T032 and T033 → T034 → T035, T036 → T037. T033 breaks the build until T034 is done.

## Parallel Examples

```text
Foundational: T005 lib_file.rs | T006 correct.rs          (after T002)
Foundational: T014 tests/library.rs | T015 library_sim.rs (after T013)
US1:          T016 library_circuit.rs | T017 tests/model_library.rs
US1:          T022 library/view.rs beside T019–T021
US3:          T030 core tests | T031 interface tests
US3:          T035 symbol drawing beside T036
```

## Implementation Strategy

1. **MVP**: Setup, Foundational and US1. Stop and validate quickstart scenarios 1, 2, 4, 5, 6 and
   11: diodes can already be chosen, simulated and saved.
2. Add US2 (model window) and validate scenarios 3 and 14.
3. Add US3 (all other families) and validate scenarios 7 to 10 and 15.
4. Manual, identity, frame times, gates and the full quickstart before the feature is accepted.

## Notes

- Most of the risk is in T007–T011: the data must reproduce the counts of the prototype. Raise any
  difference early.
- [P] tasks touch different files and have no dependency on unfinished tasks.
- Stop at each checkpoint and run `cargo test --all-features`.
