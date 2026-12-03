# Implementation Plan: Voltmeter and Ammeter Probes

**Branch**: `refactor/probing-not-good-enough` | **Date**: 2026-12-02 | **Spec**: [spec.md](spec.md)

## Summary

Replace the Probe tool with two circuit components. The ammeter is a 0 V source and the voltmeter
a unity-gain controlled source with 100 MΩ across its pins, as in Qucs-S, so ngspice produces each
reading as an ordinary vector. The canvas draws op values in the meters; clicking a meter toggles
its check in the signal list, glows its wires and highlights its trace. Decisions: [research.md](research.md).

## Technical Context

**Language/Version**: Rust 2024, stable (MSRV 1.95)

**Primary Dependencies**: eframe/egui 0.37, egui_plot 0.38; no new dependency

**Storage**: RigelSpice netlist file, format version 5 for circuits with meters

**Testing**: cargo test, egui_kittest, ngspice end-to-end tests

**Target Platform**: desktop (Linux first)

**Project Type**: desktop application with a core library crate

**Performance Goals**: 95th percentile frame time at most 16.7 ms with 20 meters and 40 traces

**Constraints**: core crate stays free of UI; Qucs-S is read-only reference

**Scale/Scope**: two component kinds; removal of about three modules and three test files

## Constitution Check

| Principle | Status |
|---|---|
| I English, II Rust | Pass; no dependency, no `unsafe` |
| III Idiomatic, IV SOLID | Pass; meters extend the closed component enums with exhaustive matches; netlist and naming in core, drawing and state in UI |
| V Tests | Pass; unit tests for netlist, naming, file round trip; ngspice tests for readings (analytical expected values); UI tests for the toggle table |
| VI Modular | Pass; dependencies stay UI → core |
| VII Versioning | 0.5.0 |
| VIII Manual | `probe.md` replaced by `meters.md`; other pages and screenshots updated |
| IX Identity | Icon and thumbnail reviewed; updated if they show the Probe tool |
| X Responsive | Release frame-time test for SC-005; connectivity and values cached, not rebuilt per frame |
| Qucs-S citation | `qucs/components/iprobe.cpp`, `vprobe.cpp`; behavior re-expressed, no code copied |

No violations. Re-checked after design: unchanged.

## Project Structure

### Documentation

```text
specs/018-meter-probes/
├── spec.md, plan.md, research.md, data-model.md, quickstart.md
└── contracts/{netlist-and-file.md, ui.md}
```

### Source Code

```text
crates/rigelspice-core/src/
├── schematic/component/mod.rs   # two kinds, terminals
├── schematic/designator.rs      # text prefixes VM, AM
├── netlist/writer.rs            # meter lines, MeterReading list
├── document/format.rs           # version 5, placement, loading
├── sim/results.rs               # rename ammeter vectors
├── signal/unlabeled.rs          # drop withheld/reveal
├── signal/listing.rs            # drop Probed group
└── signal/probe.rs              # delete

src/
├── app.rs, app/meters.rs        # new; app/probing.rs deleted
├── ui/canvas/meter.rs           # new: value box, glow; canvas/probe.rs deleted
├── ui/canvas/{mod,interaction}.rs  # meter click, symbols
├── ui/{component_bar,icons}.rs  # buttons
└── ui/plot_pane/{draw,view,mod,spectrum_plot}.rs  # highlight, defaults, legend hover
```

Every exhaustive match on the component enums (symbols, hit test, export, parameter dialog) also
gains the two kinds.

**Structure Decision**: the existing workspace; no new crate.

## Implementation order

1. Remove the Probe tool (keeps later changes small).
2. Core: kinds, netlist, results, file format.
3. Canvas: symbols, buttons, op values.
4. Selection, check, glow, highlight, legend hover.
5. Tests of performance, manual, identity, version.

## Risks

- Legend hover may not be reported by the plot response (R4 has the check and fallback).
- A part with side-down leads is new to the symbol code; the value box must be included in the
  bounds used for hit testing and export.

## Complexity Tracking

None.

## Implementation outcome (2026-12-02)

- **Identity (T034)**: the icon and thumbnail show a constellation, a resistor and a wave, and no
  tool of the application. Neither changed; nothing to publish.
- **Image export (T018)**: the application exports images of plots only, so the values on the
  drawing need none.
- **Meter pins**: straight, at (-2, 0) and (2, 0), as the user asked after seeing the bent leads.
- **Found while testing**: the source inside a voltmeter has a current of its own, `i(evm1)`,
  which is now removed from the results.
- **Existing flaky test**: `the_signal_list_keeps_60_fps_with_1000_signals` fails about 2 runs in
  6 when the whole of `tests/plot_perf.rs` runs, on the previous commit as well.
