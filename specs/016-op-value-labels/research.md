# Research: Operating-Point Value Labels

## R1. How to draw bold text

- **Decision**: Bundle `NotoSans-Bold.ttf` and register it as a named font family
  (`FontFamily::Name("bold")`) whose fallbacks are the proportional fonts; draw value tags with it.
- **Rationale**: egui 0.37 has no bold style or synthetic bold. The regular face is already Noto
  Sans, so the bold face matches it, shares the OFL license, and keeps the glyph set for `V`, `A`,
  `m`, `µ`, `−`.
- **Alternatives**: fake bold by painting the text twice offset by 0.5 px (blurry at zoom, doubles
  text work, looks smeared); use the system variable font (not portable, not reproducible); make
  all tag text bold (breaks the "other analyses unchanged" requirement).

## R2. Where the bare value is decided

- **Decision**: In `probing.rs`, where the op value map is already built, produce
  `LabelStyle::ValueOnly(value)` when the signal has an op value, else `LabelStyle::Named(signal)`.
- **Rationale**: That is the one place that knows whether the shown result is an operating point
  and has the value; it already falls back to the bare signal name when a value is missing, which
  satisfies the edge case.
- **Alternatives**: strip the prefix at draw time (draw code would parse text; fragile).

## R3. Pending marker and tooltip

- **Decision**: The pending first-click marker keeps its signal name, regular weight. The name
  stays reachable through the signal list and the marker color (FR-006).
- **Rationale**: Pending has no value yet, and a bare tag would be empty.

## R4. Export or print

- **Decision**: No separate work; any export that renders the canvas goes through the same draw
  path. Verify during implementation that no other code builds the `name = value` string
  (`grep " = "` in `src/`); if one is found, route it through the same style.

No NEEDS CLARIFICATION remain.
