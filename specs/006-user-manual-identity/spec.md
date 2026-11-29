# Feature Specification: User Manual and Visual Identity

**Feature Branch**: `feature/documentation`

**Created**: 2026-11-29

**Status**: Draft

**Input**: User description: "We need to add in our constitution, that this system needs a user guidance (user manual). This manual needs illustrations. At every new feature we need to update the manual. Also we need an icon for the application. This icon needs a theme that explores the Rigel star and Orion constellation with electrical simulation staff. We need a thumbnail for GitHub in same way. All is updated at every successfully feature added."

The governance part of this request is recorded in constitution 2.1.0, Principles VIII
(Illustrated User Manual) and IX (Visual Identity). This specification covers the first manual,
icon and thumbnail, and the way they stay current.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Learn RigelSpice from an illustrated manual (Priority: P1)

A person who has never used RigelSpice opens the manual, installs and starts the application,
draws a circuit, runs a simulation and reads a value from the plot by following the text and
pictures. Later they return to the manual to look up one particular feature.

**Why this priority**: the manual is the main request, and without it users cannot discover most of
what the application already does.

**Independent Test**: give the manual to a person who does not know RigelSpice and ask them to
simulate an RC filter and measure its cutoff frequency using nothing else.

**Acceptance Scenarios**:

1. **Given** a computer without RigelSpice, **When** a new user follows the getting-started part,
   **Then** they have the application running with the simulator found.
2. **Given** a running application, **When** the user follows the first-circuit walkthrough,
   **Then** they obtain a plot that matches the illustration and read a measurement from it.
3. **Given** a feature the user wants to understand, **When** they use the table of contents,
   **Then** they reach its explanation and at least one illustration of it.
4. **Given** the manual viewed on the GitHub web site, **When** the user browses it, **Then** all
   pages, links and illustrations display without installing any tool.
5. **Given** a running application with network access, **When** the user chooses the manual entry
   in the **Help** menu, **Then** the online manual opens in their web browser.

---

### User Story 2 - Recognize the application by its icon (Priority: P2)

A user finds RigelSpice among other applications by an icon that shows the Orion constellation,
with Rigel standing out, combined with circuit simulation imagery.

**Why this priority**: it is requested directly and gives the application its identity, which the
thumbnail builds on; the application is usable without it.

**Independent Test**: install and start the application and check the icon in the window list or
taskbar and in the application menu.

**Acceptance Scenarios**:

1. **Given** RigelSpice is running, **When** the user looks at the taskbar and window switcher,
   **Then** they see the RigelSpice icon instead of a generic one.
2. **Given** the user has followed the installation instructions for the menu entry, **When** they
   search the application menu, **Then** RigelSpice appears with its icon.
3. **Given** the icon at its smallest listed size, **When** viewed on a light and on a dark
   background, **Then** it remains distinct and recognizable.

---

### User Story 3 - Recognize the project on GitHub (Priority: P3)

Someone who receives a link to the repository sees a thumbnail with the project name, a short
description and the same Rigel and Orion theme as the icon.

**Why this priority**: it helps visitors identify the project but does not affect use of the
application.

**Independent Test**: publish the thumbnail in the repository settings, share the repository link
and check the preview shown.

**Acceptance Scenarios**:

1. **Given** the thumbnail is published, **When** the repository link is shared in a service that
   shows previews, **Then** the preview shows the thumbnail with the name readable.
2. **Given** the repository front page, **When** a visitor reads it, **Then** they see the project
   imagery and a link to the manual.

---

### User Story 4 - Keep everything current with each feature (Priority: P2)

The maintainer adds a feature. Before accepting it, the manual is updated and the icon and
thumbnail are reviewed, and the feature's records show that this happened.

**Why this priority**: the request requires updates at every successful feature; without a
repeatable routine the manual drifts after its first release.

**Independent Test**: take the first feature added after this one and check that its tasks include
the manual and identity work and that its records show the outcome.

**Acceptance Scenarios**:

1. **Given** a new feature with a user-visible effect, **When** it is submitted for acceptance,
   **Then** the manual describes and illustrates it in the same branch.
2. **Given** a new feature, **When** it is submitted for acceptance, **Then** its plan states the
   result of the icon and thumbnail review.
3. **Given** a feature that lacks the manual update, **When** it is checked against the
   constitution, **Then** it is not accepted.
4. **Given** the thumbnail changed, **When** the feature is completed, **Then** the maintainer is
   told to publish the new image on GitHub.

---

### Edge Cases

- The full constellation cannot be read at very small sizes: a simplified variant of the icon is
  used there, keeping Rigel as the focal point.
- Desktop theme or font size changes how the application looks: all manual screenshots are taken
  under one documented setup so they stay consistent.
- A feature changes or removes existing behavior: outdated text and illustrations are corrected or
  removed, not only supplemented.
- A feature has no user-visible effect: its plan records that the manual needs no change.
- The simulator is missing or not found: the manual explains what the user sees and how to fix it.
- The manual is read offline from a copy of the repository: text and illustrations still display.
- No web browser can be opened from the **Help** menu: the application shows the manual's address.
- The online manual describes a newer version than the one installed: the stated version lets the
  user notice the difference.
- The new thumbnail is not yet published on GitHub: the repository copy is current and the pending
  publication is reported to the maintainer.

## Requirements *(mandatory)*

### Functional Requirements

#### User manual

- **FR-001**: The project MUST provide a user manual in English, stored in the repository, with a
  table of contents that reaches every topic.
- **FR-002**: The manual MUST cover installation and prerequisites, a first-circuit walkthrough
  from an empty canvas to a measured result, keyboard shortcuts, known limits, and common problems
  with their solutions.
- **FR-003**: The manual MUST explain every user-facing feature the application has when this
  feature is completed, including the component panel and every component, text blocks, files,
  editing, simulation, the plot pane, signal selection, cursors, measurements, math signals,
  spectrum, export and the interface text sizes.
- **FR-004**: Every user-facing feature MUST have at least one illustration showing the current
  application, and every illustration MUST have a text alternative.
- **FR-005**: Illustration text MUST be legible at the size the manual displays it, and screenshots
  MUST be taken under one documented setup.
- **FR-006**: Example circuits used in the walkthroughs MUST be provided as files that open and
  simulate in the application.
- **FR-007**: The manual MUST display completely on the GitHub web site and from a local copy of
  the repository.
- **FR-008**: The repository front page MUST link to the manual.
- **FR-009**: The application MUST have a **Help** menu with an entry that opens the online manual
  in the user's web browser. When it cannot be opened, the application MUST show the manual's
  address so the user can copy it. The manual MUST state which application version it describes.

#### Application icon

- **FR-010**: The icon MUST show the Orion constellation with its stars in recognizable relative
  positions and Rigel visibly emphasized, combined with at least one element of circuit simulation
  such as a waveform, a component symbol or wires.
- **FR-011**: The icon MUST be recognizable at 16, 32, 48, 128, 256 and 512 pixels square, on light
  and dark backgrounds.
- **FR-012**: The running application MUST show the icon wherever the desktop shows application
  icons, including the taskbar and window switcher.
- **FR-013**: The project MUST provide an application menu entry carrying the icon, with
  instructions to install and remove it.

#### GitHub thumbnail

- **FR-014**: The project MUST provide a thumbnail of 1280 by 640 pixels, under 1 MB, in a format
  GitHub accepts for social previews.
- **FR-015**: The thumbnail MUST show the name "RigelSpice", a short description of the
  application, and the same theme and colors as the icon, with nothing essential within 40 pixels
  of its edges.
- **FR-016**: The project MUST give the maintainer instructions to publish the thumbnail in the
  repository settings.

#### Keeping current

- **FR-017**: The editable sources of the icon and thumbnail MUST be stored in the repository,
  with a documented way to produce every delivered image from them.
- **FR-018**: All artwork MUST be original or under a license compatible with GPL-3.0-or-later,
  with its source cited.
- **FR-019**: The project MUST document how to update the manual and its illustrations when a
  feature is added.
- **FR-020**: Every feature added after this one MUST update the manual and MUST review the icon
  and thumbnail, changing them only when the feature makes them inaccurate or incomplete.
- **FR-021**: The planning and task lists of later features MUST include the work in FR-020.

### Key Entities

- **User manual**: the ordered set of topics that explain RigelSpice to its users; each topic
  relates to one or more features.
- **Illustration**: a screenshot or diagram belonging to a topic, with a text alternative.
- **Application icon**: one design delivered in several sizes, including a simplified small variant
  where needed.
- **Thumbnail**: the repository preview image, sharing the icon's theme.
- **Feature record**: a feature's plan and tasks, which hold the manual update and the identity
  review outcome.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: A person new to RigelSpice, with the prerequisites installed, completes the
  first-circuit walkthrough and reads a measurement within 15 minutes using only the manual.
- **SC-002**: 100% of the user-facing features have a manual explanation and at least one
  illustration.
- **SC-003**: The manual has no broken links or missing illustrations.
- **SC-004**: Any topic is reachable from the table of contents in at most two selections.
- **SC-005**: The icon is identified correctly among other applications at every listed size.
- **SC-006**: The project name in the thumbnail is readable when the preview is shown 320 pixels
  wide.
- **SC-007**: Every feature accepted after this one includes its manual update and a recorded
  identity review.

## Assumptions

- The audience of the manual is people who know basic electronics but not RigelSpice or ngspice
  syntax in detail.
- The manual is written in English only, as the constitution requires.
- Illustrations are mainly screenshots of the real application, with drawn diagrams where a
  screenshot cannot show the idea.
- The first manual covers the features delivered by specifications 001 to 005, plus the **Help**
  menu added here.
- The online manual is the one on the main branch of the public GitHub repository, so the **Help**
  menu entry reaches it only after this feature is merged and published there.
- Reading the manual inside the application is outside this feature.
- Desktop icon integration targets Linux, the platform the application is currently used on; other
  platforms are outside this feature.
- Publishing the thumbnail is a manual step performed by the maintainer in the GitHub repository
  settings.
- A hosted documentation web site, printed or PDF editions and video tutorials are outside this
  feature.
- A feature counts as successfully added when it meets the constitution's acceptance gate, before
  it is merged into the main branch.
