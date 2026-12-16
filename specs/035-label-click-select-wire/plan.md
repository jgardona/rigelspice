# Implementation Plan: Node Label Click Selects Its Wire

**Branch**: `enhancement/click-label-select-signal` | **Date**: 2026-12-15 | **Spec**: [spec.md](spec.md)

## Summary

A click on a node label becomes a probe click on the net the label sits on (spec 028), and a label on a glowing net is drawn in the glow color with a translucent fill. Two small changes: a new `ProbeHit::Label` routed through the existing `handle_probe_click`, and the label drawing reading the glow color from the overlay the application already hands the canvas.

## Technical Context

**Language/Version**: Rust, edition 2024, stable. Version bump 0.6.10 -> 0.6.11 (Constitution VII: PATCH before 1.0.0).
**Primary Dependencies**: existing only (`eframe`/`egui`). None added.
**Storage**: none; the state is the transient probe state of spec 028.
**Testing**: `cargo test`, capped (`-j2`, `RUST_TEST_THREADS=2`; memory `cap-heavy-cargo-builds`). Unit test for hit-to-net and color blending; `egui_kittest` integration test in `tests/` beside `tests/probe_performance.rs`/`tests/meters.rs`.
**Constraints**: the canvas knows nothing of results (overlay rule, `ui/canvas/meter.rs`); no per-frame cost beyond a lookup while the drawing is unchanged (Constitution X).

## Constitution Check

| Principle | Status |
| --- | --- |
| I English, II Rust, III Idiomatic | Pass; `///` docs on new items. |
| IV SOLID / VI Modular | Pass; canvas stays result-agnostic, the app resolves the net. |
| V Tests | Pass; tests listed below ship in the same change. |
| VII Versioning | Bump to 0.6.11 with `Cargo.lock`. |
| VIII Manual | Update `docs/manual/probes.md` text and its illustration (label highlighted). |
| X Responsiveness | Pass; anchors are resolved in `refresh`, not per frame. |

No violations; no Complexity Tracking needed.

## Design

### D1. Click routing (US1, FR-001, FR-002, FR-006)

- `src/ui/canvas/interaction.rs`: add `ProbeHit::Label(LabelId)`; in the Select-tool click block map `Some(Item::Label(id))` to it. `hit_test` already tests labels first, so a label wins over the wire or part beneath (edge case). The block already ignores double clicks and drags, so label move/edit is untouched.
- `src/app/probes.rs::probe_of`: for `ProbeHit::Label(id)` find the label, take its `anchor`, and resolve the net with `Connectivity::net_of_point` exactly as the wire branch does. Factor the shared "net of a point -> `(Target::Net, signal)`" into one helper used by both. Everything after (toggle on second click, refusal messages, release on `Esc`/empty click) is unchanged, so FR-002 and the no-results case hold by construction.

### D2. Highlight (US2, FR-003..005)

- `NetGlow` gains `anchors: Vec<GridPoint>`: the label anchors lying on the net's points, filled where `net_glows` are built (`probes.rs`, active and hover cases) from `net.points` and `schematic.labels`.
- `MeterOverlay::label_color(anchor) -> Option<Color32>` returns the glow color of the net glow holding the anchor.
- `symbols::draw_label` takes `glow: Option<Color32>`: when present, text, dot and border use it, and the box is filled with `color.gamma_multiply(~0.25)` (value tuned visually; text must stay legible in both themes). A canvas-selected label keeps `palette.selected` priority only when no glow applies.
- Fill is drawn before the text so the text stays on top.

### D3. Out of scope

No change to the probe signal logic, to label editing, or to the netlist.

## Project Structure

```text
src/ui/canvas/interaction.rs     # ProbeHit::Label, click mapping
src/ui/canvas/meter.rs           # NetGlow.anchors, MeterOverlay::label_color
src/ui/canvas/symbols/mod.rs     # draw_label glow + fill
src/app/probes.rs                # probe_of(Label), anchors in net_glows
tests/label_probe.rs             # new integration test
docs/manual/probes.md            # text + illustration
Cargo.toml / Cargo.lock          # 0.6.11
```

## Tests

- Click on a label produces the same `active` target, signal and `net_glows` wires as a click on its wire (SC-001).
- Second click on the label releases; `Esc` and empty-canvas click release (FR-002).
- With no results, click on a label gives the same status message as the wire (US1.3).
- `label_color` returns the glow color only for labels on the glowing net (FR-005).
- Label over a wire/part: click selects the net of the label's anchor.
