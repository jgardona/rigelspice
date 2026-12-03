# Feature Specification: Meter Symbols Sized Like Sources

**Feature Branch**: `feature/meter-symbol-size`

**Created**: 2026-12-03

**Status**: Draft

**Input**: User description: "Probes icons are bigger than the sources. 1. Make the probes sizes compatible with the sources sizes. 2. When specifying, show me a comparation with a source icon and a probe icon."

## Context

The Voltmeter and the Ammeter (specification 018) are drawn with a larger circle than the voltage
and current sources, so they dominate the drawing.

## Comparison

![A DC voltage source beside today's and the proposed ammeter and voltmeter, at the same scale](comparison.svg)

Sizes in grid units, the same for the Voltmeter and the Ammeter, with the meters turned upright to
match the source:

| Part of the symbol    | Source | Meter today | Meter proposed |
|-----------------------|--------|-------------|----------------|
| Circle diameter       | 1.8    | 2.4         | 1.8            |
| Pin to pin            | 4      | 4           | 4              |
| Lead length, each     | 1.1    | 0.8         | 1.1            |
| Letter height         | none   | 1.5         | about 1.15     |
| Value box             | none   | 4 x 1.1     | 4 x 1.1        |

Today the meter circle is 33 % wider than the source circle and covers 78 % more area.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Meters in proportion on the drawing (Priority: P1)

The designer places meters beside sources and sees circles of the same size.

**Why this priority**: It is the problem reported.

**Independent Test**: Place a source, a Voltmeter and an Ammeter and compare their circles at
several zoom levels.

**Acceptance Scenarios**:

1. **Given** a source and a meter, **When** both are shown at any zoom and orientation, **Then**
   their circles have the same diameter.
2. **Given** a circuit saved before this change, **When** it is opened, **Then** every meter keeps
   its place, orientation and wiring.
3. **Given** an op result, **When** the value box is filled, **Then** the value is as large and as
   readable as before.

---

### User Story 2 - Meter buttons in proportion in the component panel (Priority: P2)

The Voltmeter and Ammeter buttons show circles that match those of the source buttons.

**Why this priority**: The panel uses the same symbols and should look consistent.

**Independent Test**: Compare the meter buttons with the source buttons.

**Acceptance Scenarios**:

1. **Given** the component panel, **When** the designer compares meter and source buttons, **Then**
   the circles look the same size and each symbol stays inside its button.

### Edge Cases

- Rotated or mirrored meters: the letter, the `+` and the value stay upright and do not overlap the
  circle.
- Smallest zoom: the letter and the `+` keep their proportion to the circle.
- Selection by click: the clickable area follows the new drawing, including the value box.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The circle of a Voltmeter and of an Ammeter MUST have the same diameter as the circle
  of an independent source.
- **FR-002**: The pins MUST stay where they are, so that existing circuits keep their wiring. The
  leads MUST reach from the pins to the smaller circle.
- **FR-003**: The letter and the `+` MUST be reduced or moved so that the letter fits inside the
  circle and the `+` stays next to the positive pin.
- **FR-004**: The value box MUST keep its size and its text size, and MUST keep the same gap to the
  circle as today, so that it moves closer to the symbol's center.
- **FR-005**: The component panel buttons of the meters MUST show the new proportions.
- **FR-006**: The meter name, selection, glow and hit area MUST follow the new drawing.
- **FR-007**: The user manual illustrations that show meters MUST be updated.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Meter and source circles differ in diameter by 0 % at every zoom and orientation.
- **SC-002**: 100 % of circuits saved before the change open with unchanged wiring.
- **SC-003**: All four rotations, mirrored and not, show no overlap between circle, letter, `+`,
  value box and name.
- **SC-004**: Interacting with 20 meters keeps the 95th percentile frame time at most 16.7 ms.

## Assumptions

- "Probes" means the Voltmeter and the Ammeter, and "sources" means the independent sources.
- "Icons" covers both the symbols on the drawing and the component panel buttons.
- Sources do not change.
- The value box is not shrunk, because it must stay readable.
- The application icon and thumbnail are reviewed, as the constitution requires.
