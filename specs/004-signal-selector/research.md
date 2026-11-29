# Research: Plot Pane Signal Selector

**Date**: 2026-11-28 | **Spec**: [spec.md](spec.md)

Facts below were read from the project sources and from `egui` 0.37 and `egui_plot` 0.38 in the
Cargo registry, unless marked as an expectation to verify.

## R1. Container of the signal list

**Decision**: an `egui` popup anchored to the **Signals** button (`Popup::menu`) with
`PopupCloseBehavior::CloseOnClickOutside`, holding the filter, two buttons and a vertical
`ScrollArea`.

**Rationale**: it closes on an outside click and on Escape without extra code, stays open while
entries are clicked (FR-004), toggles from its button and is placed inside the window.

**Alternatives considered**: `menu_button` (its close behavior is meant for commands); a modal or
free `egui::Window` (needs own open, close and placement code); a docked side list (excluded by the
spec, as it takes plot width); a combo box (single choice, closes on selection).

## R2. Long lists

**Decision**: lay out every listed row. Call `scroll_to_me` on a row that gains keyboard focus.

**Rationale**: keyboard focus moves only among widgets that exist in the frame, so virtualized rows
(`ScrollArea::show_rows`) would break FR-016. `ScrollArea` does not follow focus by itself.

**Verified** (release build, 2026-11-28, 1 000 signals, slowest frame including tessellation):
opening 18 ms, scrolling 7 ms, filtering 17 ms, showing all at once 22 ms. SC-003 allows 100 ms, so
the rows are not virtualized. `tests/plot_perf.rs` guards it.

**Keys in the filter**: a single line `TextEdit` holds all arrow keys by default. The filter keeps
only the left and right arrows, so that up and down move through the list.

## R3. Keyboard ownership while the list is open

**Facts**: `Context::egui_wants_keyboard_input` is true only while some widget has focus.
Schematic shortcuts (`menu::shortcuts`) and canvas keys (Escape, W, L, …) are gated by it. After a
mouse click on a check box no widget may have focus, so Delete or W would act on the schematic
behind the open list. The popup closes on Escape but does not consume the key, and the canvas is
drawn after the plot pane.

**Decision**: `PlotView` reports that the list is open; the application then treats the keyboard as
taken for schematic shortcuts and canvas keys. The list consumes Escape when it closes on it and
returns focus to the **Signals** button. Application shortcuts (Run, Save, …) stay active.

**Alternatives considered**: keeping focus on the filter at all times (breaks Tab navigation).

## R4. Where the selection rules live

**Decision**: a `Selection` type in `rigelspice-core` replaces `PlotView::selected: Vec<String>`.
It holds the displayed names with their color slots and is the only way to change them.
Grouping, ordering and filtering are pure functions beside it.

**Rationale**: "every displayed signal has a color" and the allocation rules hold by construction
(constitution III) and are testable without a user interface (VI).

**Alternatives considered**: a separate name-to-color map kept in step with the vector (five places
change the vector today, and each could forget the map).

## R5. Color allocation

**Decision**: when a signal becomes displayed it takes the slot with the fewest displayed users,
the lowest slot among equals. One rule covers both parts of FR-013.

**Identity**: names are compared ignoring ASCII case, as result signals are today. Math signal
names are already unique ignoring case.

**Scope**: the selection is global and keeps names that other plots of the same results have, so
slots are shared across plots. A signal keeps one color in every plot (FR-018).

**Limitation**: with results of several plots, signals chosen only in another plot also occupy
slots. If the whole selection exceeds 10, two signals of one plot can share a color although that
plot shows 10 or fewer. SC-006 holds whenever the selection has at most 10 signals.

**Alternatives considered**: slots per plot (a signal present in two plots could then change color
or collide when the plot is switched).

## R6. Palette

**Decision**: two palettes of 10 colors, one for the dark and one for the light theme, listed in
[contracts/trace-colors.md](contracts/trace-colors.md). The same slot has a similar hue in both
where possible.

**Rationale**: the plot background follows the theme (`extreme_bg_color`: gray 10 or white), and
today's single palette is hard to see on white.

**Evidence** (dataviz palette validator, all pairs, OKLab ΔE × 100; found by a random search with
these measures as the objective):

| Measure | Today, 8 colors | New dark | New light |
|---------|-----------------|----------|-----------|
| Worst pair, normal vision (≥ 15) | 12.2 | 20.4 | 19.6 |
| Worst pair, protan or deutan (≥ 8) | 2.0 | 8.2 | 8.2 |
| Worst pair, tritan (reported only) | 5.7 | 10.0 | 3.4 |
| Contrast with background (≥ 3:1) | fails on white (1.6) | all pass | all pass |
| Chroma floor (≥ 0.1) | one gray | all pass | all pass |

**Accepted deviation**: both new palettes fail the validator's lightness band (four dark colors are
lighter, two light colors darker). The band balances the visual weight of filled marks. Ten colors
that all differ need the extra lightness range for thin lines.

**Render tests**: `tests/plot_render.rs` measures coverage as green minus red of the first trace,
which is 120 today. The first dark slot stays green (`#06d264`), and the constant becomes 204.

**Alternatives considered**: one palette for both themes (the 3:1 contrast on both backgrounds
leaves too narrow a lightness range for ten colors); generated hues (rejected by the clarification).

## R7. Name order

**Decision**: an own natural comparison: ASCII case ignored, runs of digits compared by value (any
length, without overflow), the raw text as the last tie break.

**Alternatives considered**: a natural-sort crate (a new dependency for about thirty lines).

## R8. Dependencies

No new dependency.
