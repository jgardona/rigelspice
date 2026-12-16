# Feature Specification: Node Label Click Selects Its Wire

**Feature Branch**: `enhancement/click-label-select-signal`

**Created**: 2026-12-15

**Status**: Draft

**Input**: User description: "When we click a node label, it must work as if we select the same wire where this node label is positioned. We can enhance the node label color with the same wire glow color, and fill it also with this color with more alpha."

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Click a node label to probe its net (Priority: P1)

A designer sees a node label such as "Out" on the schematic. Today the label is inert to clicks: only clicking the wire probes the net. The designer clicks the label itself and gets exactly what they would get by clicking the wire the label sits on: the net's signal appears in the plot and the net's wires glow in the trace color.

**Why this priority**: labels are the natural handle for a named net and the most obvious place to click; making them inert is a small but constant friction.

**Independent Test**: run a transient on a circuit with a labeled net; click the label; compare the result (signal shown, wire glow, selection state) with clicking the wire that carries the label.

**Acceptance Scenarios**:

1. **Given** results with `v(out)` and a label "Out" on that net's wire, **When** the designer clicks the label, **Then** `v(out)` is displayed in the plot and the wires of the net glow in its trace color, identical to clicking the wire.
2. **Given** a label-selected net, **When** the designer clicks empty canvas or presses `Esc`, **Then** the glow and any trace added by the selection go away, as with a wire selection.
3. **Given** a label whose net has no signal in the results (or no run yet), **When** the designer clicks it, **Then** it behaves as clicking that wire does in the same situation, with no error.

---

### User Story 2 - Label shows the glow color when its net is selected (Priority: P2)

When a net is selected (by clicking its wire or its label), the node label on that net takes the wire's glow color for its text and border, and gets a translucent fill of the same color, so the label visibly belongs to the highlighted net.

**Why this priority**: visual feedback that ties the label to the selection; useful but the feature works without it.

**Independent Test**: select a labeled net by wire click; check the label's border and text match the glow color and the fill is the same color at lower opacity; release and check the label returns to its normal look.

**Acceptance Scenarios**:

1. **Given** a selected net with a label, **When** it is drawn, **Then** the label's text and border use the wire glow color and its background is filled with that color at partial opacity, keeping the text readable.
2. **Given** the selection is released, **When** the schematic is redrawn, **Then** the label returns to its normal appearance.
3. **Given** a label on a net that is not selected, **When** drawn, **Then** its appearance is unchanged.

---

### Edge Cases

- A label placed where several wires meet: it selects the net of the wire it is positioned on; all wires of that net glow.
- A label overlapping a wire and a part: a click on the label takes priority over what lies beneath.
- Dragging or moving a label keeps its current behavior; only a plain click selects.
- Light and dark themes: glow color, fill and text stay readable in both.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: Clicking a node label MUST have the same effect as clicking the wire the label is positioned on (signal shown, net glow, selection state).
- **FR-002**: Releasing the selection (empty-canvas click, `Esc`) MUST behave the same whether the net was selected by wire or by label.
- **FR-003**: While its net is selected, a node label MUST be drawn with the wire glow color for text and border.
- **FR-004**: While its net is selected, a node label MUST have a background fill of the glow color at reduced opacity, with the text remaining readable.
- **FR-005**: Labels on unselected nets MUST keep their current appearance.
- **FR-006**: Moving or editing a label MUST NOT change; only a plain click gains the selection behavior.

### Key Entities

- **Node label**: a named tag placed on a wire marking its net.
- **Net selection**: the state in which a net's wires glow and its signal is shown in the plot.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: A click on a label and a click on its wire produce the same visible outcome in 100% of tested cases.
- **SC-002**: A designer identifies which label belongs to the highlighted net at a glance, with no label of an unselected net showing the highlight.
- **SC-003**: Label text stays readable (clearly legible) on its highlighted fill in both themes.

## Assumptions

- The glow color is the one already used for the selected net's wires (the trace color).
- "More alpha" means a clearly translucent fill, noticeably lighter than the border, chosen at design time.
- Existing label dragging/editing interactions are unaffected.
- Builds on the existing node probe (spec 028).
