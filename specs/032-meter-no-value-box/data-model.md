# Data Model: Meters Without the Value Box

No data changes. Saved documents, the netlist and the meter overlay (`MeterOverlay.values`) are untouched (FR-008).

## Geometry of a meter symbol (grid units, default orientation)

| Part | Today | After |
| --- | --- | --- |
| Circle, leads, letter, `+` | drawn | drawn, unchanged |
| Value area (4 x 1.1 under the circle, gap 0.2) | drawn as a rectangle, holds the value text | **not drawn**; still anchors the value text |
| Canvas extent (hit test, selection, name) | body + value area | unchanged |
| Icon extent (palette) | body + value area | body only |
