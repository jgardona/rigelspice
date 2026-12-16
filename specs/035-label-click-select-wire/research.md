# Research: Node Label Click Selects Its Wire

No unknowns remained in the Technical Context; the decisions below come from reading the code.

- **Decision**: route the click as a new `ProbeHit::Label`, resolved through the label's anchor point.
  **Rationale**: a label's anchor is a connectivity point, so `Connectivity::net_of_point` yields the net the same way as for a wire, and the whole probe lifecycle is reused.
  **Alternatives**: map the label to the wire under its anchor then reuse `ProbeHit::Wire` (fails when the anchor is on a junction or a pin with no wire id); synthesize a click on the wire (hides intent).

- **Decision**: carry label anchors inside `NetGlow` and let `draw_label` receive an optional color.
  **Rationale**: keeps the canvas result-agnostic (overlay rule) and resolves membership once per drawing change.
  **Alternatives**: test each label against wire segments every frame (per-frame cost, geometry on mid-segment anchors); store a color on `NodeLabel` (leaks transient state into the saved model).

- **Decision**: fill alpha around 0.25 of the glow color, tuned visually in both themes.
  **Rationale**: the wire band uses 0.45 blended with the background; a lighter fill keeps label text legible.
  **Alternatives**: same 0.45 (text contrast suffers in light theme).
