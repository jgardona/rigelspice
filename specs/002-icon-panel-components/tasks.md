---

description: "Task list for the icon component panel and extended ngspice components"
---

# Tasks: Icon Component Panel and Extended ngspice Components

**Input**: Design documents in `specs/002-icon-panel-components/`

**Prerequisites**: [plan.md](plan.md), [spec.md](spec.md), [research.md](research.md),
[data-model.md](data-model.md), [contracts/](contracts/), [quickstart.md](quickstart.md)

**Tests**: required. Constitution V demands automated tests with every behavior change, and a
failing regression test for every bug fix. In each phase, write the test tasks first and confirm
they fail.

**Organization**: tasks are grouped by user story. Two shared phases and one defect-fix phase carry
no story label.

## Format: `[ID] [P?] [Story?] Description`

- **[P]**: touches different files from the other open tasks and depends on none of them
- **[US1]–[US5]**: user story from [spec.md](spec.md)

## Conventions for every task

- `core/` in this file's headings means `crates/rigelspice-core/`. Task paths are written in full.
- **Gates**, run from the repository root:
  `cargo fmt --all --check`,
  `cargo clippy --all-targets --all-features -- -D warnings`,
  `cargo test --all-features`,
  `cargo test --release -p rigelspice-core --test performance -- --include-ignored`.
- **Compile checkpoints**: adding `ComponentKind` variants breaks exhaustive matches. Between a
  model task and the last writer and symbol task of the same phase, the workspace may not build.
  It must build and pass the gates at each phase checkpoint.
- **Versions and commits**: commit only when the maintainer asks. Every commit increments
  `version` under `[workspace.package]` in `Cargo.toml` and updates `Cargo.lock`.
- Unit tests go in `#[cfg(test)]` modules beside the code. Every numeric expectation records its
  source (ngspice-47 on a hand-written netlist, or analytical) and its tolerance.
- Public items need `///` documentation. No `unwrap`, `expect` or `panic!` on caller-triggered
  conditions in library code.

---

## Phase 1: Setup

**Purpose**: a known-good baseline and fixtures that only the current build can produce

- [X] T001 Confirm the working branch is `feature/complete_right_panel`, then run all gates and record the baseline result, with any failure, in `specs/002-icon-panel-components/checklists/quickstart-results.md` before changing code
- [X] T002 Before changing any source file, generate `crates/rigelspice-core/tests/data/files/v1_all_kinds.cir` with the current build: a temporary test builds the schematic of `full_schematic()` in `crates/rigelspice-core/tests/file_roundtrip.rs`, saves it with `rigelspice_core::document::io::save` to that path, and is deleted afterwards
- [X] T003 In the same way generate `crates/rigelspice-core/tests/data/files/v1_param_names.cir`: DC source `1`, resistor value `rval`, capacitor value `cval` to ground, a voltage switch across the capacitor with `roff` = `offval` and both control terminals grounded, ground, and a text block `.param rval=2k cval=1u offval=1meg` plus `.tran 10u 2m` (this file fails in ngspice today)

---

## Phase 2: Defect fix, parameter names without braces (FR-025, SC-009)

**Goal**: a value typed as a parameter name simulates correctly in every existing value field.
Ships alone as a patch commit.

**Independent Test**: each case in [research.md](research.md) R16 gives the same ngspice results with
a parameter name as with the number.

**Definition**: a *name* is a value that is neither a number nor a brace expression: it starts with
an ASCII letter or `_` and continues with ASCII letters, digits or `_`.

### Tests (write first, confirm they fail)

- [X] T004 Add to `crates/rigelspice-core/tests/ngspice_e2e.rs` a test that runs, for each case, a generated schematic with a `.param` name and the same one with the number, and compares them with `assert_equivalent`: resistor `r`, capacitor `c`, inductor `l`, AC source `ac_mag`, AC source `sin_offset`, voltage switch `roff`, current switch `roff`; also load `tests/data/files/v1_param_names.cir` and assert that its regenerated netlist runs
- [X] T005 [P] Add golden tests in the test module of `crates/rigelspice-core/src/netlist/writer.rs` for: `R1 a 0 r=rval tc1=1e-3`, `c=`, `l=` when `.param` in a text block defines the name; positional output when a `.model` line in a text block also defines it, and when nothing defines it; `acmag=mag acphase=0`; `SIN( off 1 1k 0 0 0)`; and change the switch expectations to `.model sw_S1 SW VT=0.5 VH=0 RON=1 ROFF=1meg` and `.model csw_W1 CSW IT=… IH=… RON=… ROFF=…` without parentheses
- [X] T006 [P] Add parser tests in the test module of `crates/rigelspice-core/src/netlist/elements.rs`: `R1 a b r=2k tc1=1e-3`, `C1 a b c=1u ic=0`, `L1 a b l=1m`, `V1 a 0 DC 0 acmag=1 acphase=90`, `V1 a 0 acmag=m`; in a foreign netlist a keyword name not defined by `.param`, and `r={v(a)*2}` or `r={i(V1)}`, stay unparsed; in a RigelSpice file a keyword name is accepted without a definition

### Implementation

- [X] T007 [P] Add `Value::is_name()` with the definition above to `crates/rigelspice-core/src/units.rs`, with unit tests (`rload` true; `1k`, `{rload}`, `1meg`, empty false)
- [X] T008 Create `crates/rigelspice-core/src/netlist/names.rs` (register it in `netlist/mod.rs`) with functions returning the lower-case names defined by `.param` lines (including `+` continuation lines; the name is the token before each `=`, skipping function definitions) and by `.model` lines of all text blocks, with unit tests
- [X] T009 Change `element_line` and `build` in `crates/rigelspice-core/src/netlist/writer.rs` to follow the "Parameter names" table of [contracts/netlist-generation.md](contracts/netlist-generation.md): `r=`/`c=`/`l=` only when the value is a name defined by `.param` and by no `.model`; `acmag=<name>[ acphase=<ac_phase>]` when the AC magnitude is a name; a space after `SIN(` when its first argument is a name; switch models without parentheses
- [X] T010 In `crates/rigelspice-core/src/netlist/elements.rs` parse the `r=`, `c=`, `l=` forms (with the same optional keys as the positional form) and `acmag=`/`acphase=` in source lines, and add a `ConvertOptions { foreign: bool }` argument to `convert` in `crates/rigelspice-core/src/netlist/import.rs`, passed from `import` (foreign) and `from_text` in `crates/rigelspice-core/src/document/format.rs` (not foreign), applying the foreign-netlist restrictions of T006
- [X] T011 Run the gates, confirm T004–T006 pass, and increment the patch version in `Cargo.toml` and `Cargo.lock`

**Checkpoint**: the defects are fixed and old files with names simulate correctly.

---

## Phase 3: Foundational refactoring (no behavior change)

**Purpose**: structure needed by every user story. No test expectation may change in this phase.

- [X] T012 [P] Split `crates/rigelspice-core/src/schematic/component.rs` into `schematic/component/{mod.rs,passive.rs,source.rs}`: `mod.rs` keeps `ComponentKind`, `ComponentParams`, `ParamMeta`, `Terminal` and the `param_struct!` macro; `passive.rs` gets resistor, capacitor, inductor and switches; `source.rs` gets the DC and AC sources; tests move with their code
- [X] T013 [P] Split `crates/rigelspice-core/src/netlist/elements.rs` into `netlist/elements/{mod.rs,model.rs,source.rs}`: tokenizer and `parse_element` in `mod.rs`, `Model` and `parse_model` in `model.rs`, `parse_source` in `source.rs`
- [X] T014 [P] Split `src/ui/canvas/symbols.rs` into `src/ui/canvas/symbols/{mod.rs,passive.rs,source.rs}`: `Pen`, `Palette`, text blocks, wires and labels stay in `mod.rs`; each family module provides the drawing and extents of its kinds; make `Pen` usable for an arbitrary screen origin and scale, so icons can reuse the drawing
- [X] T015 Add `ComponentParams::terminals()` in `crates/rigelspice-core/src/schematic/component/mod.rs`, remove `ComponentKind::terminals()`, and update its callers in `schematic/mod.rs` (`terminal_points`), `netlist/writer.rs`, `netlist/layout.rs`, `check.rs` and the tests, all under `crates/rigelspice-core/src/`
- [X] T016 Add `field: FieldKind` (`Value`, `ControlSource`, `Expression`) to `ParamMeta`, set it in `param_struct!` (the current switch's `control` is `ControlSource`), make `ComponentParams::meta()` return `Vec<ParamMeta>`, and replace the string comparisons with `"control"` in `crates/rigelspice-core/src/schematic/validate.rs` and `src/ui/param_dialog.rs`
- [X] T017 Run the gates and increment the patch version in `Cargo.toml` and `Cargo.lock`

**Checkpoint**: same behavior, new structure.

---

## Phase 4: User Story 1, icon component panel (Priority: P1) 🎯 MVP

**Goal**: the right panel shows every existing component and tool as an icon in named groups.

**Independent Test**: with the 8 existing component kinds, identify each of the 12 items by icon
and tooltip and place each by click and by drag.

### Tests (write first)

- [X] T018 [P] [US1] Add `fixture_with_size(width, height)` to `tests/common/mod.rs`, keeping `fixture()` at 1280 × 820
- [X] T019 [US1] Create `tests/component_panel.rs` (egui_kittest): group headings `Tools`, `Passives`, `Sources`, `Controlled` appear and `Semiconductors` is omitted while it has no items; every item is found by its accessible name from [contracts/ui.md](contracts/ui.md); at 1280 × 720 every item rectangle lies inside the panel (SC-001); click then canvas click places; drag onto the canvas places; clicking the active item returns to Select; pressing W, L and Esc moves the selected state; exactly one item is selected at all times; at 640 × 420 the last item is reachable by scrolling

### Implementation

- [X] T020 [US1] Create `src/ui/icons.rs` (register in `src/ui/mod.rs`): a function that draws a component's canvas symbol from `symbols` fitted and centred in a given rectangle and color, without designator or terminal markers, plus drawing functions for Select (mouse pointer), Wire (right-angled line with a dot at each end), Node Label (tag with a pointed end) and Text Block (page with lines of text)
- [X] T021 [US1] Rewrite `src/ui/component_bar.rs`: `PanelItem` (`Tool(Select|Wire|Label)` or `Place(PlaceKind)`) and `PanelGroup` (Tools, Passives, Sources, Semiconductors, Controlled) with an exhaustive kind-to-group match and the order of [contracts/ui.md](contracts/ui.md); under each non-empty group heading, 40 × 40 buttons that wrap to the panel width inside a vertical scroll area; each button senses click and drag, sets the drag payload for placeable items, takes background and icon colors from `ui.style().interact_selectable`, reports its name and selected state through `Response::widget_info`, and shows a tooltip with the name plus `(Esc)`, `(W)` or `(L)` for Select, Wire and Node Label
- [X] T022 [US1] In `src/ui/component_bar.rs`, derive the selected item only from `CanvasState::tool`, keep click-to-toggle back to Select, and make a focused button activate from the keyboard; adjust the default width in `src/app.rs` only if four buttons do not fit in 190 points
- [X] T023 [US1] Update any test in `tests/` that uses the old labels `Wire (W)`, `Node Label (L)` or `Select (Esc)`, run the gates, perform scenario M1 of [quickstart.md](quickstart.md) for the existing items in both themes, and increment the patch version in `Cargo.toml` and `Cargo.lock`

**Checkpoint**: the icon panel works and can ship.

---

## Phase 5: Shared file and netlist infrastructure (blocks US2–US5)

**Purpose**: format version 2, multi-line netlist output and collision-free names

### Tests (write first)

- [X] T024 [P] Add to `crates/rigelspice-core/tests/file_roundtrip.rs`: `tests/data/files/v1_all_kinds.cir` loads without warnings and matches a schematic built by a frozen copy of today's `full_schematic()` that lists the 8 existing kinds explicitly; saving writes `"version":2`; version 3 is rejected naming it (update the existing newer-version test)
- [X] T025 [P] Add unit tests in `crates/rigelspice-core/src/netlist/names.rs` for a name allocator that avoids, ignoring case, text block tokens and designators and appends `_2`, `_3`; and in `crates/rigelspice-core/src/netlist/writer.rs` for a switch whose `sw_S1` name appears in a text block producing `sw_S1_2`
- [X] T026 [P] Add unit tests in `crates/rigelspice-core/src/schematic/edit.rs`: placing and pasting skip a designator that is the first word of a text block line (a block containing `X1 a b sub` or `R1 a 0 1k`)

### Implementation

- [X] T027 Add the generated-name allocator to `crates/rigelspice-core/src/netlist/names.rs` (research R7) and use it for `sw_` and `csw_` names in `netlist/writer.rs`
- [X] T028 Add `Schematic::taken_designators()` (component designators plus the first word of every text block line) to `crates/rigelspice-core/src/schematic/mod.rs` and use it in `place_component` and `paste` in `schematic/edit.rs` (research R8)
- [X] T029 In `crates/rigelspice-core/src/netlist/writer.rs` rename `Netlist::models` to `definitions`, let one component contribute several element lines and several definition lines, order definitions as switch models, device models, then subcircuits, and extend the element letter order to `R C L V S W I B E F G H D Q M X`
- [X] T030 In `crates/rigelspice-core/src/document/format.rs` set `FORMAT_VERSION` to 2, accept versions 1 and 2, parse the placement keys `k` and `bulk` into per-designator hints, add those hints to `ConvertOptions` in `netlist/import.rs`, and have `to_text` obtain each component's extra keys from one function (none for existing kinds)
- [X] T031 Run the gates and set the version to `0.2.0` in `Cargo.toml` and `Cargo.lock` (older builds cannot open the new format, research R15)

**Checkpoint**: infrastructure ready; stories US2, US3 and US4 can start.

---

## Phase 6: User Story 2, diodes and transistors (Priority: P1)

**Goal**: 8 new kinds (diode, Zener, Schottky, LED, NPN, PNP, N- and P-channel MOSFET) with built-in
or external models.

**Independent Test**: draw a half-wave rectifier, a common-emitter amplifier and a CMOS inverter and
compare their results with hand-written netlists.

### Tests (write first)

- [X] T032 [P] [US2] Add reference netlists `crates/rigelspice-core/tests/data/netlists/equiv/{diode_rectifier.cir,common_emitter.cir,cmos_inverter.cir,diode_variants.cir,bjt_pnp.cir,mosfet_exposed_bulk.cir}` written by hand with the default values of spec FR-011
- [X] T033 [P] [US2] Add golden tests in the test module of `crates/rigelspice-core/src/netlist/writer.rs`: each of the 8 kinds (for example `D1 a 0 d_D1` with `.model d_D1 D is=10f rs=0 n=1 cjo=0 tt=0`), an external model with no definition, all-empty model parameters (`.model d_D1 D`), MOSFET `M1 d g s s m_M1 w=10u l=1u`, exposed bulk, and two devices with different values
- [X] T034 [US2] Add to `crates/rigelspice-core/tests/ngspice_e2e.rs`: `check_kind` runs for the T032 files (0.1 %, SC-003); forward voltage at 10 mA of 0.6–0.8 V (diode), 0.2–0.4 V (Schottky), 1.8–2.4 V (LED), and the default Zener at 5 mA reverse of 5.0–5.3 V (SC-004); every semiconductor value field with a `.param` name equals the number (SC-009)
- [X] T035 [P] [US2] Add to `crates/rigelspice-core/tests/file_roundtrip.rs`: round trip of every variant with built-in, external and empty models, `w`/`l`, and exposed bulk (including bulk wired to the source net); a hand edit of a generated `.model` value is loaded; adding an unsupported parameter turns the device external and keeps the line in an imported text block
- [X] T036 [P] [US2] Add to `tests/param_dialog.rs`: switching Model between Built-in and External shows and hides the model rows; an empty external name disables OK; toggling "Expose bulk terminal" off with a wire attached leaves the wire and undoes in one step

### Implementation

- [X] T037 [US2] Create `crates/rigelspice-core/src/schematic/component/semiconductor.rs` with `ModelName` ("non-empty text without whitespace or any of `( ) = , { } ;`", compared ignoring case), `DeviceModel<P> { Builtin(P), External(ModelName) }` (default built-in), `DiodeParams` {`is`,`rs`,`n`,`cjo`,`tt`} with per-variant defaults (diode `10f,0,1,0,0`; Schottky `1u,0.5,1.05,0,0`; LED `1e-20,2,2,0,0`), `ZenerParams` (diode `10f,0,1,0,0` plus `bv` `5.1`, `ibv` `1m`), `BjtParams` {`is` `10f`, `bf` `100`, `br` `1`, `vaf`,`cje`,`cjc`,`tf` empty}, `MosModelParams` {`vto` `1`/`-1`, `kp` `200u`/`100u`, `lambda` `0`} and `MosfetParams` {`w` `10u`, `l` `1u`, `bulk_exposed` false, `model`}; all model fields and `w`, `l` are optional
- [X] T038 [US2] Add kinds `Diode`, `ZenerDiode`, `SchottkyDiode`, `Led`, `Npn`, `Pnp`, `Nmos`, `Pmos` in `crates/rigelspice-core/src/schematic/component/mod.rs` with letters D, Q, M, the names of [data-model.md](data-model.md), terminals a(-2,0) k(2,0); c(0,-2) b(-2,0) e(0,2); d(0,-2) g(-2,0) s(0,2) plus b(2,0) only when exposed; `meta()` returning instance fields then built-in model fields (no model fields when external); and `main_value()` showing the external name, else `D`, `Zener`, `Schottky`, `LED`, `NPN`, `PNP`, `NMOS`, `PMOS`; add their `ComponentParams` variants and defaults, and append them to `ComponentKind::ALL`
- [X] T039 [US2] Add `FieldError::BadModelName` and its validation to `crates/rigelspice-core/src/schematic/validate.rs`, with unit tests
- [X] T040 [US2] Write element lines and `.model d_<des>|q_<des>|m_<des>` definitions (no parentheses, empty parameters omitted, keys in table order, allocator names, no definition for external models; three-terminal MOSFET repeats the source node as bulk) in `crates/rigelspice-core/src/netlist/writer.rs`, and report an empty external name as `InvalidValue`
- [X] T041 [US2] Create `crates/rigelspice-core/src/netlist/elements/device.rs` parsing `D a k model`, `Q c b e model` and `M d g s b model [w=] [l=]` (any other token leaves the line unparsed; three terminals when `b` equals `s` ignoring case unless the `bulk` hint says otherwise)
- [X] T042 [US2] Implement the "Models" table of [contracts/netlist-import.md](contracts/netlist-import.md) in `crates/rigelspice-core/src/netlist/import.rs`: read `D`, `NPN`, `PNP`, `NMOS`, `PMOS` models; absorb into built-in values (absent parameters empty; `level=1` allowed on MOS) when all users can absorb and nothing else mentions the name; otherwise external with the line kept; a diode without a model line is external; a transistor without one stays verbatim; the `k` hint selects the diode variant (default general) and the polarity of external transistors
- [X] T043 [US2] In `crates/rigelspice-core/src/document/format.rs` write `k` for D, Q and M placements and `bulk: true` for exposed bulk, ignore a `k` that does not fit the element letter with a load warning, and follow the "Source of truth" rules for models in [contracts/file-format.md](contracts/file-format.md)
- [X] T044 [US2] Add `CheckWarning::UndefinedModel { designator, model }` to `crates/rigelspice-core/src/check.rs` (no `.model <model>` or `<model>.<number>` in any text block and no `.include` or `.lib` line), with the message of [contracts/ui.md](contracts/ui.md) and unit tests
- [X] T045 [US2] Create `src/ui/canvas/symbols/semiconductor.rs`: diode (triangle against a bar), Zener (one end of the bar bent), Schottky (both ends hooked into an S), LED (two outward arrows), BJT (emitter arrow out for NPN, in for PNP), MOSFET (insulated gate, broken channel, arrow toward the channel for N and away for P, bulk tied to source or drawn as a pin when exposed), with half extents and centers; translate Zener, Schottky and MOSFET geometry from `../qucs_s/qucs/components/{diode,mosfet}.cpp`, check their license headers, and cite the files with copyright "(C) 2003 Michael Margraf", GPL-2.0-or-later, in the module documentation
- [X] T046 [US2] Add the Semiconductors group items to `src/ui/component_bar.rs` and extend `tests/component_panel.rs` to expect them
- [X] T047 [US2] Refactor `ParamDialog` in `src/ui/param_dialog.rs` to hold a draft (field texts by key, model choice, model name, bulk choice, switch state) that builds `ComponentParams`, keeping typed built-in values while toggling; add the Model combo (Built-in, External), the Model name field replacing the model rows when External, and the "Expose bulk terminal" check box
- [X] T048 [US2] Update `crates/rigelspice-core/tests/import.rs` (`rc_with_diode`: D1 is now placed with built-in `is`=`1e-14`, its model consumed, only `.tran` verbatim) and the `parse("D1 a 0 dmod")` expectation in the element parser tests, noting that feature 002 changes this behavior
- [X] T049 [US2] Run the gates, perform quickstart M5 steps 1–2, re-check the new icons (M1), and increment the patch version in `Cargo.toml` and `Cargo.lock`

**Checkpoint**: semiconductor circuits draw, simulate, save and reopen.

---

## Phase 7: User Story 3, current, pulse and PWL sources (Priority: P1)

**Goal**: 6 new kinds: pulse and PWL voltage sources; DC, AC, pulse and PWL current sources.

**Independent Test**: drive an RC circuit with a pulse source and a resistor with each current source
and compare with hand-written netlists.

### Tests (write first)

- [X] T050 [P] [US3] Add `crates/rigelspice-core/tests/data/netlists/equiv/{pulse_voltage.cir,pwl_voltage.cir,dc_current.cir,ac_current_ac.cir,ac_current_tran.cir,pulse_current.cir,pwl_current.cir}` written by hand with the defaults of spec FR-010
- [X] T051 [P] [US3] Add golden tests in `crates/rigelspice-core/src/netlist/writer.rs`: `I1 a 0 DC 1m`; AC current; `V1 a 0 PULSE(0 5 0 1n 1n 500u 1m)`; trailing-empty pulse fields (`PULSE(0 5)`); optional `DC` and `AC` before `PULSE` and `PWL`; `PWL(0 0 1m 5)`; `acmag=` and `PULSE( name` / `PWL( name` forms
- [X] T052 [US3] Add to `crates/rigelspice-core/tests/ngspice_e2e.rs`: `check_kind` for the T050 files; a 1 mA DC current source into 1 kΩ gives 1 V with the sign set by the arrow (positive current flows from `p` through the source to `n`); every value field of the new kinds, PWL points included, with a `.param` name (SC-009)
- [X] T053 [P] [US3] Add to `tests/param_dialog.rs`: PWL add and remove rows (remove disabled at two), non-increasing times disable OK with a message, a `{name}` time is accepted
- [X] T054 [P] [US3] Add round trips of the 6 kinds, with and without optional fields, to `crates/rigelspice-core/tests/file_roundtrip.rs`

### Implementation

- [X] T055 [US3] In `crates/rigelspice-core/src/schematic/component/source.rs` add `PwlPoint {time, value}`, `PulseParams` {`v1` `0` required; `v2` required, `5` for voltage and `1m` for current; `td` `0`, `tr` `1n`, `tf` `1n`, `pw` `500u`, `per` `1m`, each empty only if all later ones are empty; `dc`, `ac_mag`, `ac_phase` empty} and `PwlParams` {`points` at least two, default (0,0) (1m,5) voltage or (0,0) (1m,1m) current; `dc`, `ac_mag`, `ac_phase` empty}
- [X] T056 [US3] Add kinds `PulseVoltageSource`, `PwlVoltageSource`, `DcCurrentSource`, `AcCurrentSource`, `PulseCurrentSource`, `PwlCurrentSource` in `crates/rigelspice-core/src/schematic/component/mod.rs`: letters V and I, terminals p(0,-2) n(0,2), names from [data-model.md](data-model.md), defaults (DC current `dc` `1m`; AC current as AC voltage with `sin_ampl` `1m`), and `main_value()` per [contracts/ui.md](contracts/ui.md) (`PULSE(v1 v2)`, `PWL <number> points`); add their `ComponentParams` variants and defaults, and append them to `ComponentKind::ALL`
- [X] T057 [US3] In `crates/rigelspice-core/src/schematic/validate.rs` add `BadWaveform` ("fewer than two points, or an incomplete pair"; "two numeric times that do not increase", non-numeric times skipped), `PulseGap` and `PhaseWithoutMagnitude`, with unit tests
- [X] T058 [US3] Write the new lines in `crates/rigelspice-core/src/netlist/writer.rs` following [contracts/netlist-generation.md](contracts/netlist-generation.md), including the parameter-name forms, and report fewer than two PWL points as `InvalidValue`
- [X] T059 [US3] Generalize `crates/rigelspice-core/src/netlist/elements/source.rs` to `V` and `I`: `PULSE(v1 v2 [td [tr [tf [pw [per]]]]])` and `PWL(t v …)` with at least two complete pairs, with optional `DC` and `AC`/`acmag`; two transient functions, a pulse count, `r=`/`td=`, `EXP`, `SFFM` and `AM` stay unparsed
- [X] T060 [US3] Make the current-switch control check in `crates/rigelspice-core/src/check.rs` accept every voltage source kind, and list every voltage source kind in the control source picker in `src/ui/param_dialog.rs`, with a unit test using a pulse source
- [X] T061 [US3] Extend `src/ui/canvas/symbols/source.rs`: current sources with an arrow pointing from `p` to `n`; AC current with a sine wave beside the circle; pulse sources with a square wave beside it; PWL sources with upright `PWL` text beside it; voltage forms with plus and minus; translate the layouts from `../qucs_s/qucs/components/{ipulse,irect}.cpp` and `../qucs_s/qucs/spicecomponents/{vPWL,iPWL}.cpp`, check their headers, and keep the copyright notices of [research.md](research.md) R14
- [X] T062 [US3] Add the six Sources items to `src/ui/component_bar.rs` and update `tests/component_panel.rs`
- [X] T063 [US3] Add the points table (time, value, add, remove, scrolling) and the new field errors to `src/ui/param_dialog.rs`
- [X] T064 [US3] Update `pulse_subcircuit_and_control_are_verbatim` in `crates/rigelspice-core/tests/import.rs` (V1 is now placed; X1, `.subckt` and `.control` stay verbatim) and `unsupported_sources` in the element parser tests, noting that feature 002 changes this behavior
- [X] T065 [US3] Run the gates, perform quickstart M5 step 3, re-check the source icons (M1), and increment the patch version in `Cargo.toml` and `Cargo.lock`

**Checkpoint**: all independent sources work.

---

## Phase 8: User Story 4, controlled sources, behavioral sources and op-amp (Priority: P2)

**Goal**: 7 new kinds: VCVS, VCCS, CCCS, CCVS, behavioral voltage and current, ideal op-amp.

**Independent Test**: an inverting amplifier, one circuit per controlled source and a behavioral
multiplier give the analytical outputs.

### Tests (write first)

- [X] T066 [P] [US4] Add `crates/rigelspice-core/tests/data/netlists/equiv/{vcvs.cir,vccs.cir,cccs.cir,ccvs.cir,behavioral_v.cir,behavioral_i.cir,opamp.cir}` written by hand
- [X] T067 [P] [US4] Add golden tests in `crates/rigelspice-core/src/netlist/writer.rs`: E and G lines; `F1 p n V_F1 1` directly followed by `V_F1 cp cn DC 0`; a preserved sense name; a collision giving `V_F1_2`; `B1 a 0 V=v(in)*2` and `I=`; the five-line `opamp_X1` subcircuit with `r=` resistors; automatic node names skipping words used in expressions
- [X] T068 [US4] Add to `crates/rigelspice-core/tests/ngspice_e2e.rs`: `check_kind` for the T066 files; op-amp with 1 kΩ and 10 kΩ gives −10 within 0.1 %; two op-amps with different settings; `v(a)*v(b)` with 2 V and 4 V gives 8 V; a conditional expression using a `.param`; `i(v_f1)` is present in the results; every value field of the new kinds with a `.param` name (SC-009)
- [X] T069 [P] [US4] Add to `crates/rigelspice-core/tests/file_roundtrip.rs`: round trips of the 7 kinds, preserved sense name, automatic sense name after renaming, suffixed sense name loading as automatic, a hand-edited op-amp subcircuit staying verbatim with a warning, and an F line whose control cannot be a sense source staying verbatim with a warning
- [X] T070 [P] [US4] Add to `tests/param_dialog.rs`: empty expression, `;`, a standalone `$` and unbalanced parentheses each disable OK

### Implementation

- [X] T071 [US4] Create `crates/rigelspice-core/src/schematic/component/controlled.rs` with `GainParams {gain}` (E `1`, G `1m`, required), `SensedGainParams {gain` (F `1`, H `1k`, required)`, sense: Option<Designator>}` and `OpAmpParams {gain 100k, rin 10meg, rout 10}` (all required); add `Expression` ("non-empty, free of `;` and of a standalone `$`, with balanced `()` and `{}`", one line, trimmed) and `BehavioralParams {expr` default `0`, required`}` to `component/source.rs`
- [X] T072 [US4] Add kinds `Vcvs`, `Vccs`, `Cccs`, `Ccvs`, `OpAmp`, `BehavioralVoltageSource`, `BehavioralCurrentSource` in `crates/rigelspice-core/src/schematic/component/mod.rs`: letters E, G, F, H, X, B; terminals p(2,-2) n(2,2) cp(-2,-2) cn(-2,2) for the four controlled sources, inp(-2,1) inn(-2,-1) out(2,0) for the op-amp, p(0,-2) n(0,2) for behavioral; `main_value()` `Gain <gain>`, `A=<gain>`, and `V=<expr>`/`I=<expr>` cut to 24 characters with `…`; add their `ComponentParams` variants and defaults, and append them to `ComponentKind::ALL`
- [X] T073 [US4] In `crates/rigelspice-core/src/schematic/validate.rs` add `BadExpression` and make designator uniqueness include preserved sense names; add preserved sense names to `taken_designators()` in `schematic/mod.rs`
- [X] T074 [US4] In `crates/rigelspice-core/src/schematic/edit.rs` keep a pasted preserved sense name only when it is still free, otherwise clear it, with unit tests (a renamed F keeps a preserved name; an automatic one follows the designator)
- [X] T075 [US4] In `crates/rigelspice-core/src/netlist/writer.rs` write the E, G, F, H, B and op-amp lines, sense sources (`V_<des>` via the allocator, or the preserved name) and the subcircuit, and add the words of behavioral expressions to the reserved set used for automatic node names (`text_tokens`)
- [X] T076 [US4] Create `crates/rigelspice-core/src/netlist/elements/controlled.rs` parsing `E`/`G a b c d gain`, `F`/`H a b vname gain` and `B a b V=expr`/`I=expr` (leave unparsed `value=`, `vol=`, `table`, `poly`, extra options, and `tc1=`, `tc2=`, `temp=`, `dtemp=`, `reciproctc=`, `reciprocm=` or `m=` after an expression; take the expression text from the line, not rejoined tokens)
- [X] T077 [US4] In `crates/rigelspice-core/src/netlist/import.rs` merge sense sources: a `V` element whose whole specification is `0` or `DC 0`, named by exactly one `F` or `H` line (counting verbatim ones), and in foreign netlists by no `W` line, becomes that component's control nodes and preserved name; an F or H without such a source stays verbatim with a note
- [X] T078 [US4] In `crates/rigelspice-core/src/document/format.rs` apply the sense source rules only to `V` lines without a placement (default names not stored as preserved), write `k: "opamp"`, rebuild an op-amp only when the referenced `.subckt` block has the canonical five-line form, and otherwise keep the lines verbatim and drop the placement with a warning
- [X] T079 [US4] In `crates/rigelspice-core/src/check.rs` add `ShortedControl { designator }` (cp and cn of F or H on one net) and `MissingNode { designator, node }` (each `v(name)` or `v(a,b)` where `v` is not preceded by a letter, digit or `_`; known names are ground, a label on a net with a terminal, or a text block token, ignoring case; names containing braces are skipped), with the messages of [contracts/ui.md](contracts/ui.md), treat sense names as voltage sources in the current-switch check, and add unit tests
- [X] T080 [US4] Create `src/ui/canvas/symbols/controlled.rs`: output circle with plus and minus (E, H) or arrow (G, F); open control branch with an arrow and two pins (E, G); unbroken branch with an arrowhead and two pins (F, H); op-amp triangle with plus and minus inputs; translate from `../qucs_s/qucs/components/{vcvs,vccs,cccs,ccvs}.cpp` with copyright "(C) 2003 Michael Margraf", GPL-2.0-or-later, after checking each header; add the behavioral symbols (circle with plus and minus or arrow, upright `B` beside it) to `symbols/source.rs` as original drawings
- [X] T081 [US4] Add the Sources items for the behavioral kinds and the Controlled items to `src/ui/component_bar.rs` in the order of [contracts/ui.md](contracts/ui.md), and update `tests/component_panel.rs` to expect all 33 items inside the panel at 1280 × 720 (SC-001)
- [X] T082 [US4] Add the wide single-line Expression field for `FieldKind::Expression` to `src/ui/param_dialog.rs`, preserving a preserved sense name through the dialog
- [X] T083 [US4] Run the gates, perform quickstart M3 and re-check all icons (M1), and increment the patch version in `Cargo.toml` and `Cargo.lock`

**Checkpoint**: all 29 component kinds work.

---

## Phase 9: User Story 5, save, reopen and import (Priority: P2)

**Goal**: complete circuits round-trip, saved files run in ngspice, and hand-written netlists import
with the new elements as symbols.

**Independent Test**: save a circuit with every kind, reopen and compare; run it with `ngspice -b`;
open the reference netlists and compare their results with the originals.

### Tests (write first)

- [X] T084 [P] [US5] Add at least five fixtures to `crates/rigelspice-core/tests/data/import/`: `semiconductors.cir` (built-in, shared, external and non-absorbable models, MOSFET with separate bulk), `sources.cir` (DC, AC, short and full PULSE, PWL, current sources, keyword forms), `controlled.cir` (E, G, F and H with dedicated sense sources, and a `.dc` or `.control` reference to one), `behavioral.cir` (B lines reading nodes), `unsupported.cir` (area factor, substrate node, pulse count, `r=` on PWL, `value=` and `poly` E, `tc1=` on B, F measuring a real or W-shared source, transistor model only included, X call)
- [X] T085 [US5] Add to `crates/rigelspice-core/tests/import.rs` one test per fixture asserting placed kinds, verbatim lines, notes, preserved sense names, node labels, and that no input element line is lost (SC-007)
- [X] T086 [US5] Add the new fixtures to `imported_fixtures_simulate_like_the_originals` in `crates/rigelspice-core/tests/ngspice_e2e.rs`, and add a `saved_files_run_in_plain_ngspice` case containing every component kind (SC-003, FR-021)
- [X] T087 [US5] Extend `full_schematic()` in `crates/rigelspice-core/tests/file_roundtrip.rs` so that every kind in `ComponentKind::ALL`, both model choices, exposed bulk, PWL points, expressions and a preserved sense name round-trip with `content_eq` (SC-006)

### Implementation

- [X] T088 [US5] Fix whatever T084–T087 expose in `crates/rigelspice-core/src/netlist/import.rs`, `netlist/layout.rs` and `netlist/elements/`: each verbatim line has a note naming it, a consumed sense source counts within its component in `placed_elements`, and placed symbols do not overlap
- [X] T089 [US5] Run the gates, perform quickstart M4, and increment the patch version in `Cargo.toml` and `Cargo.lock`

**Checkpoint**: all user stories are complete.

---

## Phase 10: Polish

- [X] T090 [P] Add to the test module of `crates/rigelspice-core/src/schematic/edit.rs` a test over `ComponentKind::ALL`: move, rotate and mirror keep attached wires on the terminals, and delete, copy, paste, undo and redo keep parameters (FR-018)
- [X] T091 [P] Change the 200-component schematic in `crates/rigelspice-core/tests/performance.rs` to mix all kinds, including models, sense sources and expressions, keeping the existing time limit (SC-008)
- [X] T092 [P] Update the feature list and layout notes in `README.md` for the icon panel, the new components and parameter names
- [ ] T093 Run all gates and plain `cargo test` without ngspice on `PATH`, perform every scenario of [quickstart.md](quickstart.md) (M1 and M2 need a person: SC-002, SC-005), record the results in `specs/002-icon-panel-components/checklists/quickstart-results.md`, and increment the patch version in `Cargo.toml` and `Cargo.lock`

---

## Dependencies and Execution Order

```text
Phase 1 Setup
  └─ Phase 2 Defect fix (shippable alone)
       └─ Phase 3 Refactoring
            ├─ Phase 4 US1 icon panel (MVP)
            └─ Phase 5 Shared infrastructure
                 ├─ Phase 6 US2 semiconductors ─┐
                 ├─ Phase 7 US3 sources ────────┤
                 └─ Phase 8 US4 controlled ─────┴─ Phase 9 US5 import ─ Phase 10 Polish
```

- **US1** needs only Phase 3. It does not depend on Phase 5.
- **US2, US3, US4** are logically independent after Phase 5, but each edits `writer.rs`,
  `component/mod.rs`, `component_bar.rs` and `param_dialog.rs`. Do them one at a time, in priority
  order. T047 (dialog draft) comes before T063 and T082.
- Adding panel items in T046, T062 and T081 requires Phase 4.
- **US5** needs US2, US3 and US4.
- Within a phase: tests, then model, validation, writer, parser and loader, checks, UI.

## Parallel Opportunities

| Phase | Tasks that can run together |
|-------|-----------------------------|
| 2 | T005, T006, T007 |
| 3 | T012, T013, T014 |
| 4 | T018 beside T020 |
| 5 | T024, T025, T026 |
| 6 | T032, T033, T035, T036 |
| 7 | T050, T051, T053, T054 |
| 8 | T066, T067, T069, T070 |
| 10 | T090, T091, T092 |

### Example: User Story 2

```text
Together: T032 reference netlists, T033 writer tests, T035 round-trip tests, T036 dialog tests
Then:     T034, then T037 → T038 → T039 → T040 → T041 → T042 → T043 → T044
Then:     T045 symbols (may start once the kinds of T038 exist)
Finally:  T046 → T047 → T048 → T049
```

## Implementation Strategy

**MVP**: Phases 1, 3 and 4: the icon panel with today's components. Phase 2 comes first in this
list because it is small, independent and fixes a defect users can hit now.

**Increments**, each passing the gates and usable:

1. Defect fix (Phase 2)
2. Icon panel (US1)
3. File format and semiconductors (Phase 5, US2)
4. Sources (US3)
5. Controlled and behavioral sources, op-amp (US4)
6. Import and polish (US5, Phase 10)

Stop at each checkpoint, run the gates and validate the story before starting the next.

## Notes

- Defaults, names, terminals and line forms are quoted from [data-model.md](data-model.md) and
  [contracts/](contracts/). If a task and a contract disagree, stop and ask.
- Qucs-S at `../qucs_s` is read-only reference material; the build must not depend on it.
