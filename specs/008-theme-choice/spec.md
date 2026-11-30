# Feature Specification: Theme Choice

**Feature Branch**: `feature/bring-paintings-tools`

**Created**: 2026-11-29

**Status**: Draft

**Input**: User description: "A" (option A offered by the assistant: "Theme choice in a menu:
System / Dark / Light buttons, using what egui already provides, remembered between sessions.
**System** would still mean dark on Linux.")

RigelSpice has a dark and a light appearance, but offers no way to choose one. It is meant to follow
the desktop, and the windowing library does not report the desktop theme on Linux, so users always
see the dark one.

**Correction of 2026-11-29**: the first version of this specification left **System** dark on
Linux. The maintainer reported that it does not follow the system; **System** now follows the
desktop's preference.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Choose the theme (Priority: P1)

A user who prefers a light interface, for example to read it in a bright room or to take pictures
for a printed report, chooses **Theme → Light**. The whole window changes at once and stays
that way the next time RigelSpice starts.

**Why this priority**: it is the whole request.

**Independent Test**: choose **Light**, restart the application and see it light; choose **Dark**.

**Acceptance Scenarios**:

1. **Given** the application is open, **When** the user opens the **Theme** menu, **Then** they see
   **System**, **Dark** and **Light**, with the current choice marked.
2. **Given** that menu, **When** the user chooses **Light** or **Dark**, **Then** menus, panels,
   canvas, paintings, dialogs and plots take that theme immediately.
3. **Given** a chosen theme, **When** the user closes and starts RigelSpice again, **Then** the
   choice still applies.
4. **Given** the choice **System** on a desktop that prefers light or dark, **When** RigelSpice
   starts, **Then** it has that theme.
5. **Given** the choice **System** and RigelSpice running, **When** the user changes the desktop
   between light and dark, **Then** RigelSpice changes with it without a restart.
6. **Given** the choice **System**, **When** neither the desktop nor the window system states a
   preference, **Then** RigelSpice is dark.

### Edge Cases

- Settings stored by an earlier version have no theme: the choice is **System**.
- Changing the theme neither changes the circuit nor marks it as unsaved.
- Colors chosen for paintings stay as chosen; default painting colors follow the theme.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: A **Theme** menu in the menu bar MUST offer **System**, **Dark** and **Light**,
  marking the current one.
- **FR-002**: A choice MUST apply to the whole application at once.
- **FR-003**: The choice MUST be remembered between sessions; the default is **System**.
- **FR-004**: **System** MUST follow the desktop's light or dark preference, at the start and
  while running. Without one it MUST follow the theme the window system reports, and be dark when
  neither says anything.
- **FR-005**: Everything in the interface MUST be readable in both themes.
- **FR-006**: The user manual MUST describe and illustrate the choice, including what **System**
  means on Linux.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: A user changes the theme in two clicks, without restarting.
- **SC-002**: The choice is the same after a restart in 100% of cases.
- **SC-003**: No text, symbol or plot trace becomes unreadable in either theme.

## Assumptions

- On Linux the preference is the one the desktop portal publishes; KDE Plasma and GNOME provide
  it.
- Only light or dark is followed. The colors of the desktop theme are not copied.
- No keyboard shortcut is needed.
- The existing dark and light colors are kept. **Superseded on 2026-11-30** by bug
  theme-accent-contrast: the controls of both themes have an accent color (`#3584e4`, and
  `#1c71d8` behind white text). The schematic, painting and trace colors are kept.
