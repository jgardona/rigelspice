# Data Model: Node Label Click Selects Its Wire

No persisted data changes. Transient types touched:

- **ProbeHit** (canvas -> app): adds `Label(LabelId)`; resolved to the net holding the label's anchor.
- **NetGlow** (app -> canvas overlay): `color`, `wires`, plus new `anchors: Vec<GridPoint>`, the label anchors on the glowing net. Rebuilt whenever the probe refreshes; never saved.
- **Node label** (`NodeLabel`): unchanged (`id`, `name`, `anchor`).

State transitions: unchanged from spec 028. Idle -> net selected (wire or label click) -> idle (second click, `Esc`, empty click).
