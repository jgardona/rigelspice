# Research: Meter Symbols Sized Like Sources

## R1. Circle radius
- **Decision**: a constant `CIRCLE_RADIUS = 0.9` in `symbols/mod.rs`, used by sources and meters.
- **Rationale**: it is the radius `source::body` draws today; sharing it satisfies FR-001 for good.
- **Alternatives**: a second literal 0.9 in `meter.rs` (can drift); enlarging the sources (rejected
  by the spec).

## R2. Letter and `+`
- **Decision**: letter size 1.15 (from 1.5), at the center. `+` keeps size 0.9 and moves from
  (-1.7, -0.7) to (-1.6, -0.6), in default orientation.
- **Rationale**: the letter scales with the circle (about 0.75). The `+` stays as legible and moves
  with the smaller circle, still beside the first pin.
- **Alternatives**: shrinking the `+` too (hard to see at low zoom).

## R3. Bounding box
- **Decision**: the body half height becomes 1.05 (from 1.2); half width stays 2.
- **Rationale**: the box must enclose the `+`, which now reaches about 1.05, beyond the circle. It
  drives hit testing, name placement and fit to view.
- **Alternatives**: half height 0.9 (clips the `+`).

## R4. Value box
- **Decision**: same size and gap. Its position derives from the radius, so it moves 0.3 closer.
- **Rationale**: FR-004; the value text and its fitting in `canvas/meter.rs` need no change.

## R5. Component panel
- **Decision**: no change to `icons.rs`.
- **Rationale**: it draws the canvas symbol at a scale set by the largest half extent, which stays 2.
