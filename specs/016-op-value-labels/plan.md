# Implementation Plan: Operating-Point Value Labels

**Branch**: `feature/enhance-probing-labels` | **Date**: 2026-12-02 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `/specs/016-op-value-labels/spec.md`

## Summary

After an operating-point run, the tag beside each probe marker (`v(v50) = 5 V`) shows only the
value (`5 V`), drawn in bold. Markers for any other analysis, and the "pending" first-click
marker, keep their text and weight. The change sits in two places: the label string built in
[src/app/probing.rs](../../src/app/probing.rs) (`label` closure, ~line 288) and the marker tag
drawing in [src/ui/canvas/probe.rs](../../src/ui/canvas/probe.rs) (`tag`, ~line 178). A bold face
of the bundled Noto Sans is registered as a named font family, because egui has no synthetic bold.

## Technical Context

**Language/Version**: Rust, edition 2024, stable

**Primary Dependencies**: `eframe`/`egui` 0.37, `egui_plot` 0.38; no new crate. One new font asset
(Noto Sans Bold, OFL, same family and license as the bundled Regular).

**Storage**: N/A (display only; nothing is saved in the file)

**Testing**: `cargo test` (`egui_kittest` UI tests in `tests/probe_tool.rs`, unit tests beside the
code); release frame-time test `tests/probe_perf.rs`

**Target Platform**: Linux desktop (egui)

**Project Type**: desktop app

**Performance Goals**: 95th percentile frame time at most 16.7 ms (Principle X)

**Constraints**: no extra layout work per frame beyond one font-family choice per tag

**Scale/Scope**: one string builder, one marker flag, one font registration, one test update, one
manual paragraph

## Constitution Check

| Principle | Result |
|-----------|--------|
| I. English | Pass. |
| II. Rust | Pass. No new dependency; a font asset is data, not a crate. |
| III. Idiomatic | Pass. A `bold: bool` on `ProbeMarker` is replaced by a small `LabelStyle` enum (`Named`, `ValueOnly`) so the invariant is a type, not a flag. Public items documented. |
| IV. SOLID | Pass. The text choice stays where the values are known; drawing only reads the style. |
| V. Tests | Pass. See Testing below. |
| VI. Modular | Pass. No new module. |
| VII. Versioning | Pass. Bump `0.4.8` to `0.4.9` (PATCH, pre-1.0) with the commit and update `Cargo.lock`. |
| VIII. Manual | Pass. `docs/manual/probe.md` "Probing an operating point" updated; the probe screenshot scene regenerated. See Manual. |
| IX. Identity | Reviewed: the icon and thumbnail depict the Orion circuit and a waveform, not label text. **No change**; no report to the maintainer. |
| X. Responsive UI | Pass, with a test: `tests/probe_perf.rs` keeps measuring 95th percentile frame time with 20 probes; its scene runs an op simulation so bold tags are covered. |

No violations; Complexity Tracking is empty. Re-checked after design: unchanged.

## Project Structure

### Documentation (this feature)

```text
specs/016-op-value-labels/
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── contracts/ui-contract.md
└── tasks.md          # /speckit-tasks
```

### Source Code

```text
assets/fonts/noto-sans/
└── NotoSans-Bold.ttf        # NEW (OFL, covered by the existing OFL.txt; README updated)
src/ui/theme.rs              # CHANGED: register the bold family; expose BOLD family name
src/app/probing.rs           # CHANGED: op value -> LabelStyle::ValueOnly(value)
src/ui/canvas/probe.rs       # CHANGED: ProbeMarker label style; tag uses bold for ValueOnly
tests/probe_tool.rs          # CHANGED: op label assertions (line ~529 expects "v(vin) = 10 V")
tests/probe_perf.rs          # CHANGED: scene uses an op result
tests/manual_screenshots.rs  # CHANGED: op probe scene
docs/manual/probe.md         # CHANGED
Cargo.toml / Cargo.lock      # CHANGED: version 0.4.9
```

**Structure Decision**: single crate; edits stay inside the existing probe code paths.

## Testing

- Unit (beside `probing.rs`): with an op result, the marker label is exactly the value (`5 V`),
  for voltage, differential and current probes; with a transient result it is the signal name;
  with the signal missing from the op data it is the signal name (no empty bare label).
- UI (`tests/probe_tool.rs`): the existing assertion of `v(vin) = 10 V` becomes `10 V`; the text
  `v(vin)` and `=` are absent from the drawn texts; the drawn text uses the bold family; a
  transient run draws the same text and regular family as before; both themes.
- Zoom test at line ~529 keeps working with the new string.
- Performance: `tests/probe_perf.rs` in release, 20 probes in an op scene.

## Manual and identity

- Manual: change the example in "Probing an operating point" to `5 V`, say the value is bold and
  the name is in the signal list and the marker's color; regenerate the probe screenshot (alt text
  updated).
- Identity: reviewed, no change.
