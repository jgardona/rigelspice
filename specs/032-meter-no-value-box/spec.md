# Feature Specification: Meters Without the Value Box

**Feature Branch**: `enhancement/icon-probes`

**Created**: 2026-12-12

**Status**: Draft

**Input**: User description: "To enhance the probes icon, we will remove the empty value box. When we run an op simulation, the value will appear as it appear today, but without the box. So, we are just removing the box. So the same for the pallete icons."

## Context

The Voltmeter and the Ammeter (specifications 018 and 019) are drawn as a circle with a letter between two leads, and a rectangle under the circle that holds the measured value. Before any simulation the rectangle is empty and looks like a stray shape, and in the component panel it pushes the icon off center. This feature removes the rectangle and nothing else.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - A clean meter on the drawing (Priority: P1)

The designer places a Voltmeter or an Ammeter and sees only the circle, the letter, the `+` mark and the two leads, with no rectangle under it.

**Why this priority**: It is the visual problem reported.

**Independent Test**: Place a Voltmeter and an Ammeter, in each orientation, and check that no rectangle is drawn, before and after a simulation.

**Acceptance Scenarios**:

1. **Given** an empty drawing, **When** the designer places a meter, **Then** the symbol shows the circle, the letter, the `+` and the leads, and no box.
2. **Given** a meter that is selected, hovered or highlighted, **When** it is shown, **Then** it has no box in the highlight color either.
3. **Given** a meter turned or mirrored, **When** it is shown, **Then** it has no box in any orientation.

---

### User Story 2 - The value stays, without the box (Priority: P1)

After an operating point simulation, the designer reads the measured value of each meter where it appears today, as bold text, only without the rectangle around it.

**Why this priority**: The value is the purpose of the meter and must not be lost or moved.

**Independent Test**: Run an operating point simulation on a circuit with meters and compare the position, size and style of the values with those of the previous version.

**Acceptance Scenarios**:

1. **Given** a circuit with meters, **When** an operating point simulation completes, **Then** each value appears in the same place, size and style as today, with no rectangle.
2. **Given** a long value, **When** it is shown, **Then** it is made smaller to fit the same width as today.
3. **Given** a simulation that has not run, or whose values were cleared, **When** the drawing is shown, **Then** nothing is written under the meter.

---

### User Story 3 - Readable icons in the component panel (Priority: P2)

The panel buttons of the Voltmeter and the Ammeter show the symbol without the box, so the symbol is centered in the button instead of sitting above its middle.

**Why this priority**: It is part of the request, and it follows from Story 1 on the same symbol.

**Independent Test**: Open the component panel and check that both meter icons have no rectangle and fit their buttons.

**Acceptance Scenarios**:

1. **Given** the component panel, **When** it is shown, **Then** the meter icons have no rectangle under the circle.
2. **Given** the meter icons, **When** compared with the source icons, **Then** their circles are as large as those of the source icons, the symbol is centered in the button, and the letters are readable.

---

### Edge Cases

- A document saved with meters in an earlier version opens with the same meters, positions and values, now drawn without the box.
- The selection area of a meter and the room needed for the value after a simulation must not make a meter harder to click or select than it is today.
- The name of the meter (for example `VM1`) stays above the symbol.
- A value shown under a meter must not hide or be hidden by neighbouring wires more than it is today.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The Voltmeter and the Ammeter MUST be drawn without a rectangle around or under the value area, in every orientation and in every state (normal, selected, hovered, highlighted).
- **FR-002**: The meter symbol MUST keep its circle, letter, `+` mark, leads and pin positions unchanged.
- **FR-003**: After an operating point simulation, the value of each meter MUST be shown in the same position, size and bold style as today, without a rectangle.
- **FR-004**: A long value MUST still be reduced to fit the same width as today.
- **FR-005**: Before a simulation, and after the values are cleared, nothing MUST be drawn where the value goes.
- **FR-006**: The component panel icons of the Voltmeter and the Ammeter MUST be drawn without the rectangle, centered in their buttons, with a circle as large as that of the source icons.
- **FR-007**: The meter name, the selection and the clicking behaviour of the meters MUST not change.
- **FR-008**: Saved documents MUST open and save as before; no file format change is needed.

### Key Entities

- **Meter (Voltmeter, Ammeter)**: A part with two pins that shows a measured value after a simulation.
- **Meter value**: The text shown under a meter after an operating point simulation.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: In 100 % of placed meters, in all 8 orientations, no rectangle is visible before or after a simulation.
- **SC-002**: The measured values appear at the same position and size as in the previous version in 100 % of the example circuits with meters.
- **SC-003**: The circle of a meter icon in the component panel is as large as that of a source icon, the symbol is centered in its button, and its letter is identifiable at a glance.
- **SC-004**: Existing saved documents with meters open with no change to their content.

## Assumptions

- "As it appears today" means the value text keeps the position it has now, centered where the box was, so the symbol's footprint under the circle is kept for the value.
- Only the rectangle is removed; the `+` mark, the leads and the colors are unchanged.
- The panel icons are the canvas symbol fitted to the button, so removing the rectangle also removes it from the panel. The circle already has the size of the source circles in the panel, so it will not grow; the symbol is centered in the button instead of sitting high.
- Other probe improvements discussed (a `-` mark, pin dots, a dedicated panel icon) are out of scope.
