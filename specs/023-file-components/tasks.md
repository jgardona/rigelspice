# Tasks: File Components

**Input**: Design documents from `/specs/023-file-components/` (plan.md, spec.md, research.md,
data-model.md, contracts/, quickstart.md)

**Tests**: required by constitution Principle V. Write each story's tests first and see them fail.

**Paths**: `core/` below means `crates/rigelspice-core/`. Run cargo with `-j 4` (16 GiB machine).
Every commit needs the four gates of the constitution and a PATCH version increment in
`Cargo.toml` with `Cargo.lock`.

## Phase 1: Setup

- [X] T001 [P] Write project-authored test models in `core/tests/data/external/`: `two_parts.lib` (two `.subckt`, one with `params: k=1`), `helpers_a.lib` and `helpers_b.lib` (same-named `.model rm` and `.subckt part`, 1 kΩ and 3 kΩ), `includes/main.lib` with `.include` and `.lib file section`, `sections.lib` (two `.lib name … .endl`), `pspice_switch.lib` (`VSWITCH` model), `unsafe.lib` (`.control` with `shell`), `latin1.lib` (CRLF, Latin-1 `µ`), `block.cir` (netlist without `.subckt`, nodes `in`, `out`, `0`)

## Phase 2: Foundational (blocks all stories)

- [X] T002 Change `Terminal.name` to `Cow<'static, str>` and `ComponentParams::terminals(&self)` to return `&[Terminal]` borrowed from self (research R1) in `core/src/schematic/component/mod.rs`; adapt callers in `core/src/{check.rs,schematic/mod.rs,schematic/edit.rs,netlist/writer.rs,netlist/layout.rs,schematic/component/library_part.rs}` and `src/ui/`; no behavior change, existing tests pass unedited except for type adjustments

**Checkpoint**: `cargo test --all-features` passes.

## Phase 3: User Story 1 - Use a Manufacturer's Part (P1) 🎯 MVP core

**Goal**: choose a `.subckt` part from a file, wire it, simulate; the circuit holds a copy.

**Independent Test**: place a device (from the canvas API until US2 adds the panel), choose a part of `two_parts.lib`, wire, run, compare with a hand-written netlist.

### Tests

- [X] T003 [P] [US1] Integration tests of `contracts/model-files.md` (listing, includes, sections, Latin-1, every error row, refused content) in `core/tests/external_files.rs`
- [X] T004 [P] [US1] Netlist and ngspice tests (feature `ngspice-tests`): pin order, user params, one shared section for equal definition and params, `helpers_a`/`helpers_b` give 0.5 V and 0.25 V in the divider of research R2, PSpice switch under `ps` and `psa`, in `core/tests/external_sim.rs`
- [X] T005 [P] [US1] Circuit file tests of `contracts/circuit-file.md` (version 6 only with file components, round trip without the source file, damaged or refused section opens the component empty with a warning, versions 1–5 unchanged) in `core/tests/external_roundtrip.rs`
- [X] T006 [P] [US1] Dialog tests with a fake `FileDialogs` (choose file, search, pick, confirm, cancel, one undo step, wires stay, file state same/differs/not found, error messages) in `tests/file_components.rs`

### Core

- [X] T007 [US1] Create `core/src/external/{mod.rs,source.rs}` and export from `core/src/lib.rs`: a file-reader trait (injected), UTF-8 with Latin-1 fallback, `.include`/`.inc`/`.lib file section` relative to the holding file, limits "16 MiB in total, depth 10, cycles refused", binary or encrypted content rejected
- [X] T008 [US1] Create `core/src/external/parse.rs`: logical lines (`+` continuation; `*`, `;`, `$ ` comments; case ignored), `.subckt name pin… [params:] [name=value…]` with nesting, list of top-level parts and of `.lib` sections; typed errors naming file and line
- [X] T009 [P] [US1] Create `core/src/external/safety.rs` (research R5): drop `.control … .endc` blocks and report them; refuse `.exec` and model types `d_process`, `d_cosim`, `d_source`, `d_state`, `filesource`, `table2d`, `table3d`, ignoring case
- [X] T010 [US1] Create `core/src/external/{closure.rs,definition.rs}`: copy the chosen `.subckt`, every top-level `.subckt`/`.model` it names transitively, all top-level `.param`/`.func`; report other dropped lines (research R4). `ExternalDefinition { source_path, part, section, pins, lines }` with private fields: "pins 1 or more, unique ignoring case"; "lines validated: balanced blocks, nothing refused by R5, no file references"
- [X] T011 [US1] Create `core/src/schematic/component/file.rs` and add `ComponentKind::SpiceLibraryDevice` (designator `X`, shared numbering with op-amps) with `LibraryDevice { definition: Option, params: Vec<(name, value)>, symbol: Box, assignment }` in `core/src/schematic/component/mod.rs`; box terminals as in research R8 (pins alternate left and right in pin order, two grid units apart, built once); `main_value` is the part name; fix every exhaustive match and `ALL` length
- [X] T012 [US1] Netlist: create `core/src/netlist/external.rs` and use it in `core/src/netlist/writer.rs`: wrapper `rsx_<part>` made unique against all netlist names, holding the copied lines and `X0 … <part> k=v`; element `X1 <nodes in pin order> rsx_…`; equal definition and params share one section; `Netlist::text()` inline
- [X] T013 [US1] Add `include: Option<String>` to `RunRequest` in `core/src/sim/mod.rs`; a netlist method splitting run text from external sections; in `core/src/sim/ngspice.rs` write `external.inc` in the run folder and add `.include "<absolute path>"` (research R3); pass it from `src/app.rs`
- [X] T014 [US1] Checks in `core/src/check.rs` and generation errors: a device without definition stops simulation naming the component; unconnected pins reported by pin name
- [X] T015 [US1] Create `core/src/document/external_format.rs` and use it in `core/src/document/format.rs`: placement annotation (`"k":"splib"`, `ext`, `file`, `part`, `pins`, `params`, `symbol`, `assign`), `ext_begin`/`ext_end` sections, `FORMAT_VERSION = 6` written only for file components, validation of T009/T010 on reading
- [X] T016 [US1] Paths: store `source_path` relative to the circuit folder when below it, resolve from that folder, handle never-saved circuits and "save as" elsewhere, in `core/src/document/io.rs`

### Interface

- [X] T017 [US1] Add `pick_model_file` (filters `lib cir sub mod sp spice txt` and all files) to `src/platform/file_dialogs.rs` and its fakes in `tests/common/mod.rs`
- [X] T018 [P] [US1] Create `src/ui/canvas/symbols/boxed.rs`: box with pin names inside, hit box and text placement, rotation and mirroring; wire into `src/ui/canvas/symbols/mod.rs`
- [X] T019 [US1] Create `src/ui/file_component_dialog.rs` (library device of `contracts/user-interface.md`): path and **Browse…**, section choice, **Search parts** with virtualized list, pins and parameters, **Show model** (reuse `src/ui/model_window.rs`), notes on dropped lines, **OK** disabled with reason, one undo step; background thread for reading and for the same/differs/not found comparison (research R10); open it from `src/app.rs`

**Checkpoint**: T003–T006 pass.

## Phase 4: User Story 2 - File Components in the Panel (P1) 🎯 completes MVP

**Goal**: a "File components" group with original icons.

**Independent Test**: in both themes, identify, hover, click and drag each item.

- [X] T020 [P] [US2] Extend `tests/component_panel.rs`: group "File components" after Controlled, tooltips, click, drag, highlight, both themes
- [X] T021 [US2] Add `PanelGroup::Files` titled "File components" and its `slot` entries in `src/ui/component_bar.rs`
- [X] T022 [US2] Draw the library device icon (chip with open book) in `src/ui/icons.rs`; it must pass `every_symbol_fits_its_button`. T027, T031 and T032 add the other three items with their icons

**Checkpoint**: MVP usable by hand (quickstart steps 1–5, 8).

## Phase 5: User Story 3 - Netlist and Generic Devices (P2)

**Goal**: netlist file block, SPICE generic and XSPICE generic devices.

**Independent Test**: each matches its hand-written netlist.

- [X] T023 [P] [US3] Core tests (netlist golden lines, file round trip, ngspice comparison for each, XSPICE with `v`, `vd` and array ports) in `core/tests/file_devices.rs`
- [X] T024 [P] [US3] Dialog tests for the three components in `tests/file_devices_dialog.rs`
- [X] T025 [US3] Netlist block loading in `core/src/external/block.rs` (research R6): list nodes except ground, "at least 1, never ground"; wrap lines in a subcircuit with the chosen nodes as pins; drop analyses and `.control` with remarks
- [X] T026 [US3] Add `ComponentKind::SpiceNetlist` (`X`, `NetlistBlock`) to `core/src/schematic/component/{mod.rs,file.rs}`, `core/src/netlist/external.rs` and `core/src/document/external_format.rs` (`"k":"spnet"`)
- [X] T027 [US3] Netlist file dialog (path, node checklist whose order is pin order, remarks) in `src/ui/file_component_dialog.rs`; panel item and icon (document with wires) in `src/ui/{component_bar.rs,icons.rs}`
- [X] T028 [P] [US3] Parse the XSPICE port list in `core/src/external/ports.rs` (research R7): comma separated `v i g h d vd id gd hd`; "balanced, not nested brackets; known types; at least one port"; differential types give two terminals; netlist form `%type(node [node])` with brackets kept
- [X] T029 [US3] Add `ComponentKind::SpiceGeneric` (designator `GD`; "pins 1–64, letter A–Z, model and params single-line text, both optional"; line `<letter><designator> nodes model params`; add `GD` to prefix handling in `core/src/schematic/designator.rs`) in `core/src/schematic/component/{mod.rs,file.rs}`, `core/src/netlist/writer.rs`, `core/src/document/external_format.rs` (`"k":"spgen"`)
- [X] T030 [US3] Add `ComponentKind::XspiceGeneric` (designator `A`; `ports`, `model` "a model name"; `"k":"xspice"`) in the same files, and teach `core/src/check.rs` to report an undefined model
- [X] T031 [US3] SPICE generic dialog with validation as typed in `src/ui/file_component_dialog.rs`; panel item and icon (box with `Z`)
- [X] T032 [US3] XSPICE dialog in `src/ui/file_component_dialog.rs`; panel item and icon (box with `A`)

## Phase 6: User Story 4 - Symbol Gallery (P2)

**Goal**: 28 gallery symbols with pin assignment for library devices.

**Independent Test**: each symbol, assigned to a part of matching pin count, gives the netlist of the box.

- [X] T033 [P] [US4] Core tests: 28 symbols, pin counts of research R9, terminals on the grid and distinct, assignment rules, netlist unchanged by symbol, round trip, in `core/tests/gallery.rs`
- [X] T034 [P] [US4] Dialog tests (only fitting symbols plus box, keyboard, unassigned or doubled pin named and **OK** refused, wires stay, one undo) in `tests/symbol_gallery.rs`
- [X] T035 [US4] Create `core/src/gallery.rs`: `GallerySymbol { id, title, terminals, primitives }` for the 28 symbols of research R9, hand drawn on the RigelSpice grid, terminal i = `.PortSym` i of `../qucs_s/library/symbols/<id>.sym`; cite source, revision f2964897 and copyright in the module doc
- [X] T036 [US4] Add the gallery choice and assignment to `LibraryDevice` ("symbol with as many terminals as the part has pins", "every pin exactly once") in `core/src/schematic/component/file.rs`, netlist order in `core/src/netlist/external.rs`, persistence in `core/src/document/external_format.rs`; choosing a part with another pin count returns to the box
- [X] T037 [P] [US4] Draw primitives in `src/ui/canvas/symbols/gallery.rs` with theme colors, rotation, mirroring and upright text
- [X] T038 [US4] Create `src/ui/symbol_gallery.rs` (previews, arrows, `Enter`, `Esc`) and the assignment table in `src/ui/file_component_dialog.rs`

## Phase 7: Polish

- [X] T039 [P] Release frame-time tests, 95th percentile ≤ 16.7 ms, ignored in debug with the reason: panel, dialog with a 3,000-part file, canvas with 40-pin boxes, gallery, in `tests/file_components_performance.rs`
- [X] T040 [P] Write `docs/manual/file-components.md` (each component, using a maker's model, limits: encrypted models, dialects, left-out commands, maker's terms when sharing, netlist mode for `ngspice -b`); link it in `docs/manual/README.md`; update `docs/manual/{interface,files,model-library,troubleshooting,text-blocks}.md` and `README.md`
- [X] T041 Add illustrated scenes with text alternatives in `tests/manual_screenshots.rs`, generate into `docs/manual/images/`, re-render the panel images; `tests/manual.rs` passes
- [X] T042 [P] Review icon and thumbnail in `assets/identity/`; record the outcome in `specs/023-file-components/plan.md`; report to the maintainer if the thumbnail changes
- [ ] T043 Walk `specs/023-file-components/quickstart.md`; for SC-002 and SC-003 use five parts from three makers kept outside the repository (the maintainer downloads or approves them); record results in that file
- [X] T044 Run the four constitution gates and set the version in `Cargo.toml`/`Cargo.lock`

## Dependencies

- Setup → Foundational → US1 → US2. US3 and US4 each need US1 and US2, not each other.
- US2 depends on US1 because a panel item needs a component kind to place.
- Within US1: T007 → T008 → T010 (T009 independent) → T011 → T012 → T013–T016 → T017–T019.
- US3 and US4 both edit `file.rs`, `external_format.rs` and the dialog: do them one after the other.
- Polish last.

## Parallel Examples

- US1: T003, T004, T005, T006 together; T009 beside T008; T018 beside T016.
- US2: T020 beside T021.
- US3: T023, T024, T028 together.
- US4: T033, T034 together; T037 after T035, beside T036.

## Implementation Strategy

MVP is Phases 1–4: manufacturer parts through the library device, reachable from the panel. Stop and
validate there, then US3, then US4, then Polish. A story merged on its own into the main branch
still needs its manual and identity work (constitution).
