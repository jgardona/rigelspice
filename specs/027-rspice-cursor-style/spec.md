# Feature Specification: RSpice-Style Cursor Appearance

**Feature Branch**: `enhancement/enhance-cursors-appearance`

**Created**: 2026-12-11

**Status**: Draft

**Input**: User description: "We have now the source code of the rspice, that are in the Rust root folder. With it we will make our cursors to have the same appearance of the cursors of rspice, because rspice cursors have better color contrast and design."

## Reference Design

The reference is the RSpice source tree beside this project (`../RSpice`). Its waveform cursors look as follows; this specification adopts that look and nothing else of RSpice.

| Element | RSpice look |
|---------|-------------|
| Cursor colors | Two colors, one per cursor of a pair. The first cursor is a warm amber accent; the second is a neutral grey (dark theme) or slate (light theme). No other plot element shares them. |
| Dark theme values | First cursor amber `#F2B824`; second cursor light grey `#CDD4D9`. |
| Light theme values | First cursor deep gold `#8F6400`; second cursor slate `#343C42`. |
| Line | A solid line, one physical pixel thick at any display scale, crossing the whole plot area, fully opaque. |
| Vertical cursor name | A small filled tab (about 14 × 13 points) sitting on the top edge of the plot, centered on the line, filled with the cursor's color, holding the cursor's name in a small monospaced font in the plot's background color. |
| Horizontal cursor name | The cursor's name followed by its level (value and unit) in the cursor's color, at the left edge of the plot, just above its line (below the line when there is no room above). |
| Horizontal pair | When both horizontal cursors are placed, a dimension mark (a vertical bar with short end ticks) at the right edge of the plot spans the two levels and is labelled "ΔY" with the difference. |
| Cursor outside the view | A small tab on the top edge, at the side the cursor left by, in the cursor's color, with an arrow and the cursor's name ("‹X1" on the left, "X2›" on the right). Clicking it centers the view on that cursor, keeping the view's width. |

Today RigelSpice draws every cursor in one color (white or black at 80% opacity), with a one-point line, and names it with text in the interface's text color on a translucent box inside the plot. The two cursors of a pair cannot be told apart by color, and the translucent name box sits on top of the traces.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Tell the two cursors apart at a glance (Priority: P1)

A designer places both vertical cursors (X1 and X2) on a transient plot to measure a delay. X1 is drawn in amber and X2 in grey, so the designer sees at once which line is which, even where the lines cross dense traces, and the same two colors are used for Y1 and Y2.

**Why this priority**: color contrast is the main reason for the feature. Without it, the rest is decoration.

**Independent Test**: place X1, X2, Y1 and Y2 on a plot in each theme and check that each cursor has the color given in the Reference Design, that the colors meet the contrast requirement, and that each line is a crisp single-pixel line.

**Acceptance Scenarios**:

1. **Given** the dark theme and a plot with X1 and X2 placed, **When** the plot is shown, **Then** X1 is drawn in amber and X2 in light grey, each fully opaque.
2. **Given** the light theme and the same cursors, **When** the plot is shown, **Then** X1 is drawn in deep gold and X2 in slate.
3. **Given** Y1 and Y2 placed, **When** the plot is shown, **Then** Y1 takes the first cursor color and Y2 the second, in the theme in use.
4. **Given** a display scale of 100%, 150% or 200%, **When** a cursor line is drawn, **Then** it is one physical pixel thick and not blurred across two pixels.
5. **Given** the user switches the theme while cursors are placed, **When** the plot is redrawn, **Then** the cursors take the colors of the new theme without being moved or removed.
6. **Given** the spectrum view with cursors placed, **When** it is shown, **Then** its cursors look the same as the oscilloscope's.

---

### User Story 2 - Cursor names as tabs on the plot edge (Priority: P1)

The designer reads the name of each vertical cursor from a small colored tab on the top edge of the plot instead of from a text box that covers the traces. A horizontal cursor shows its name and level at the left edge, in its own color, so the level can be read without looking at the readout panel. With both horizontal cursors placed, a ΔY mark at the right edge shows the difference between them.

**Why this priority**: it is the second half of the RSpice look and removes the boxes that hide the traces today.

**Independent Test**: place X1, X2, Y1 and Y2 and check the tabs, the level labels and the ΔY mark against the Reference Design.

**Acceptance Scenarios**:

1. **Given** X1 placed, **When** the plot is shown, **Then** a tab filled with X1's color and reading "X1" in the plot background color sits on the top edge, centered on the line.
2. **Given** X1 and X2 close together, **When** their tabs would overlap, **Then** both names remain readable (the tabs are set apart, or one is offset), and each tab still points at its own line.
3. **Given** a cursor at the very left or right edge of the plot, **When** its tab is drawn, **Then** the whole tab stays inside the plot widget.
4. **Given** Y1 placed at 2.5 V, **When** the plot is shown, **Then** a label "Y1 2.5 V" (in the unit and significant digits the readout uses for that axis) is drawn in Y1's color at the left edge just above the line.
5. **Given** Y1 placed near the top of the plot, **When** there is no room above the line, **Then** its label is drawn just below the line.
6. **Given** Y1 and Y2 both placed, **When** the plot is shown, **Then** a ΔY dimension mark at the right edge spans the two levels and reads "ΔY" with the signed difference Y2 − Y1 in the axis unit.
7. **Given** a plot with a right axis and a Y cursor read on it, **When** its label and the ΔY mark are drawn, **Then** they use the unit of the axis the cursor belongs to.

---

### User Story 3 - Find a cursor that is outside the view (Priority: P3)

After zooming in, the designer has left X2 outside the visible range. A small tab in X2's color on the top edge, at the side X2 lies on, shows "X2›". Clicking the tab centers the view on X2 without changing the zoom width.

**Why this priority**: helpful after zooming, but cursors already stay placed and listed in the readout, so it is not needed for the look itself.

**Independent Test**: place X2, zoom so X2 is right of the view, check the tab, click it, and check that X2 is centered and the view width is unchanged.

**Acceptance Scenarios**:

1. **Given** X2 to the right of the visible range, **When** the plot is shown, **Then** a tab reading "X2›" in X2's color sits on the top edge at the right.
2. **Given** both X1 and X2 to the left of the view, **When** the plot is shown, **Then** both tabs are shown side by side at the left without overlapping.
3. **Given** an out-of-view tab, **When** the user hovers over it, **Then** the pointer becomes a hand and a tip says the cursor is before or after the view and that a click centers on it.
4. **Given** an out-of-view tab, **When** the user clicks it, **Then** the view is centered on that cursor, its width is kept, and the cursor's tab becomes a line again.

---

### Edge Cases

- A trace whose color is close to a cursor color: the dark trace palette has an amber slot (`#C98A0E`) and a yellow slot (`#F0E314`), and the light palette an orange slot (`#D3791C`), all near the first cursor color. These slots are given new colors (FR-014), as RSpice does, so that a cursor never reads as a trace.
- A saved session or user setting that refers to a trace color slot: the slot keeps its position, only its color changes, so the signal keeps its slot and gets the new color.
- A cursor exactly on a plot edge: its line is drawn and its tab or label is kept inside the plot.
- A cursor value that is not finite (for example after a run with no data): nothing is drawn for that cursor and no tab is shown.
- A plot too narrow for two tabs side by side: the tabs may overlap but each name stays legible on top of its own line.
- Only one horizontal cursor placed: its level label is shown, the ΔY mark is not.
- Exported plot images: cursors are drawn with the same colors, tabs and labels as on screen.
- Dragging a cursor: the line and its tab move together, and the tab never captures the drag of a neighboring cursor.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The first cursor of each pair (X1, Y1) MUST be drawn in the first cursor color and the second (X2, Y2) in the second cursor color, using the values in the Reference Design for the theme in use.
- **FR-002**: Cursor colors MUST be fully opaque and MUST have a contrast ratio of at least 4.5:1 against the plot background of the theme in use.
- **FR-003**: Cursor colors MUST follow the theme when the theme changes, without the cursors being moved or removed.
- **FR-004**: Each cursor line MUST be solid, one physical pixel thick at any display scale, and span the full plot area.
- **FR-005**: Each vertical cursor inside the view MUST show a tab on the top edge of the plot, centered on its line, filled with the cursor's color, with the cursor's name in a small monospaced font in the plot's background color.
- **FR-006**: Each horizontal cursor inside the view MUST show its name and level, formatted as the readout formats that axis, in the cursor's color at the left edge of the plot, above its line or below it when there is no room above.
- **FR-007**: When both horizontal cursors of a plot are placed, a ΔY dimension mark MUST be drawn at the right edge of the plot spanning both levels and labelled with the signed difference in the axis unit.
- **FR-008**: The translucent text boxes used today for cursor names MUST no longer be drawn.
- **FR-009**: A vertical cursor outside the visible range MUST be shown as a tab in its color on the top edge, at the side it lies on, with an arrow and its name; several such tabs on one side MUST not overlap.
- **FR-010**: Clicking an out-of-view tab MUST center the view on that cursor while keeping the view's width, and hovering it MUST show a hand pointer and a tip explaining the click.
- **FR-011**: The oscilloscope plots (including stacked plots) and the spectrum view MUST draw cursors the same way.
- **FR-012**: Cursor names (X1, X2, Y1, Y2), placement, dragging, snapping, attachment, keyboard control and readout values MUST behave as they do today.
- **FR-013**: Plot images exported by the user MUST show the cursors as they appear on screen.
- **FR-014**: No trace color in either theme MUST read as a cursor color of that theme, as RSpice requires of its traces. In the perceptual OKLCh color space, every trace hue MUST be at least 30° from the hue of the first cursor color (amber or gold, about 80°), and every trace MUST have a chroma of at least 0.06, so that none reads as the neutral second cursor. The trace slots that break this today (dark amber `#C98A0E` at 76°, dark yellow `#F0E314` at 105°, light orange `#D3791C` at 59°) MUST get new colors. The trace closest to the first cursor after them is 56° away, and every trace has a chroma of at least 0.11.
- **FR-015**: The new trace colors MUST keep the rule the trace palettes already follow (at least 3:1 against the plot background of the theme). Each MUST also be at least 0.1 in OKLab distance from every other trace color in its palette, so that no two traces look alike. Slots that already meet FR-014 keep their colors.
- **FR-016**: While the pointer is over a plot, the values under it MUST be shown in a box beside the pointer, below and to its right, moved to the other side where the plot would cut it: X, Y on each axis, and each signal of that plot at the pointer's X in its unit, the signal's name in its trace color. The readout in the plot's bottom left corner MUST no longer be shown. The spectrum view MUST show the same box with frequency and levels.

### Key Entities

- **Cursor color pair**: the first and second cursor colors for one theme; each theme (dark, light) has its own pair.
- **Trace palette**: the ten trace colors of a theme, assigned to signals by slot; this feature recolors the slots that sit near a cursor color.
- **Cursor tab**: the colored marker naming a vertical cursor on the top plot edge, either over its line (inside the view) or at a side (outside the view).
- **ΔY mark**: the dimension mark that spans two horizontal cursors and states their difference.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: In both themes, every cursor color has a contrast ratio of at least 4.5:1 against its plot background (the Reference Design values give about 11:1 and 13:1 on dark, 5.3:1 and 11:1 on light).
- **SC-002**: Shown a plot with two cursors placed, a user names which line is X1 and which is X2 correctly on the first try without opening the readout, in 10 of 10 trials.
- **SC-003**: Side by side with an RSpice plot holding the same cursors, a reviewer finds no difference in cursor color, line weight, tab shape or label placement.
- **SC-004**: No cursor name hides a trace except within its own tab on the top plot edge or its own level label at the left edge.
- **SC-005**: A user brings an out-of-view cursor back into view with one click.
- **SC-006**: All existing cursor behavior tests keep passing, and drawing the cursors adds no noticeable delay to zooming or panning.
- **SC-007**: In both themes, 0 of the 20 trace colors are within 30° of hue of the first cursor color or have less than 0.06 chroma, and all of them still stand at least 3:1 off the plot background.

## Assumptions

- Cursor names stay X1, X2, Y1, Y2 as in the readout and user manual; only their look changes. RSpice's letters A and B are not adopted.
- The plot backgrounds stay as they are (dark gray and white); the RSpice cursor colors are checked against these backgrounds, and they meet FR-002 (see SC-001).
- The pointer crosshair, the readout panel, the cursor toggle buttons and the measurement tools keep their present look; this feature covers the cursors drawn on the plot.
- RSpice's ruler boxes on a shared X axis and overview notches are out of scope; RigelSpice has no such ruler.
- RSpice is used as a visual reference only; no RSpice code or crate becomes a dependency.
- The user manual's cursor section is updated to describe the new look.
- Recoloring the three trace slots changes how existing plots look; this is accepted. The first dark color (the green the render tests rely on) is not among them and stays as it is.

## Clarifications

### Session 2026-12-11

- Q (after implementation, with RSpice screenshots): the pointer crosshair lacks the value box beside it → Show the values in a box beside the pointer and remove the bottom-left readout (FR-016).

- Q: Should the trace palette be changed so that no trace color is near a cursor color, as RSpice does? → A: Yes. Recolor the trace slots near a cursor color (FR-014, FR-015).
