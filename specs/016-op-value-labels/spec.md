# Feature Specification: Operating-Point Value Labels

**Feature Branch**: `feature/enhance-probing-labels`

**Created**: 2026-12-02

**Status**: Draft

**Input**: User description: "Only in op simulation, remove the label ex. v(a) - v(b) or kind of v(a)... and let only the value. Make the label more visible with making the font bold."

## Context

After an operating-point (op) simulation, the schematic shows a result label next to each
probed node, for example `v(v50) = 5 V` or `v(in) = 10 V`. The signal name and the equals sign
repeat what the colored node dot and the net label already tell the designer, and they make the
text long and cluttered. The designer wants the canvas to show only the number, and wants that
number to stand out against the schematic.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Read op results as bare values (Priority: P1)

After running an operating-point simulation, the designer sees, next to each probed node, only
the value with its unit (for example `5 V`), without the signal name (`v(v50)`) or the `=` sign.

**Why this priority**: This is the core request; it removes the redundant text.

**Independent Test**: Probe a node, run an op simulation, and check that the on-canvas label
reads only the value and unit.

**Acceptance Scenarios**:

1. **Given** a probed node `v50` and a completed op simulation, **When** the result labels are
   shown, **Then** the label next to the node reads `5 V` and not `v(v50) = 5 V`.
2. **Given** a differential probe (`v(a) - v(b)`) and a completed op simulation, **When** the
   label is shown, **Then** it reads only the resulting value and unit, without the expression.
3. **Given** a current probe and a completed op simulation, **When** the label is shown, **Then**
   it reads only the current value and unit, without the `i(...)` name.

---

### User Story 2 - Value labels are easy to see (Priority: P2)

The value labels are drawn in bold type so they stand out from component names, values and
net labels.

**Why this priority**: Once the name is gone, legibility of the value matters most; it is
independent of the text change.

**Independent Test**: Run an op simulation and compare the value label with the component
labels next to it; it must look visibly heavier.

**Acceptance Scenarios**:

1. **Given** a completed op simulation, **When** the value labels are drawn, **Then** they use
   a bold font weight.
2. **Given** either the light or the dark theme, **When** the labels are drawn, **Then** they
   remain bold and readable against the background.

---

### User Story 3 - Other analyses keep full labels (Priority: P3)

Outside the op simulation, nothing changes: labels keep their current text and weight.

**Why this priority**: The request is explicitly limited to op simulation; it guards against
regressions.

**Independent Test**: Run a transient or AC simulation and confirm that any probe or result
labels are unchanged from today.

**Acceptance Scenarios**:

1. **Given** a transient, AC or DC-sweep analysis, **When** labels are shown, **Then** their
   text and font weight are unchanged.

---

### Edge Cases

- A node whose value is very small, very large or negative: the label shows the value with its
  existing number and unit formatting, still without the name.
- A probed signal missing from the op data: the existing clear message is kept; no empty or
  bare label is drawn.
- Several labels close together: bolder text must not make the labels overlap more than they do
  today.
- Exporting or printing the schematic with op results shows the same bare bold labels as the
  screen.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: After an op simulation, each on-canvas result label MUST show only the value and
  its unit, with no signal name, expression (`v(a) - v(b)`), kind prefix (`v(...)`, `i(...)`)
  or `=` sign.
- **FR-002**: This applies to every kind of probe label: node voltage, differential voltage
  and current.
- **FR-003**: The result labels MUST be drawn in a bold font weight.
- **FR-004**: Labels for any analysis other than op MUST keep their current text and weight.
- **FR-005**: The value's number formatting and unit (for example `7.5 V`) MUST be unchanged.
- **FR-006**: The signal name MUST stay available elsewhere (the plot signal list, the probe
  marker and its tooltip) so a bare value can still be tied to its signal.
- **FR-007**: The bold labels MUST remain legible in both light and dark themes.

### Key Entities

- **Result label**: Text drawn next to a probed node after an op simulation; has a value, a
  unit and a weight.
- **Probe**: The marked node or branch whose value the label reports; keeps its signal name.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: In 100% of op simulations, no on-canvas result label contains a signal name or
  `=`.
- **SC-002**: In 100% of op simulations, result labels are bold.
- **SC-003**: Labels in non-op analyses are identical to those before this change.
- **SC-004**: A designer can identify the voltage at a probed node at a glance, and in a
  review of the example circuit all labels are judged more readable than before.

## Assumptions

- "Label" means the on-canvas result text next to a probed node (as in the reference
  screenshot), not the net name labels (`mid`, `v75`) or component values.
- Bold applies to the result value labels only.
- The probe marker's color and the net label stay as they are and are enough to tell which
  signal a bare value belongs to.
- No file-format change: this is a display-only change.
