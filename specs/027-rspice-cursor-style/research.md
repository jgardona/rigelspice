# Research: RSpice-Style Cursor Appearance

## R1. Using RSpice as a reference

- **Decision** (confirmed by the maintainer on 2026-12-11): use RSpice only for implementation ideas. Implement every mark from the spec's Reference Design table and the color values. Copy no RSpice code, comments or text, and do not mirror its structure.
- **Rationale**: `../RSpice/LICENSE` is the "RSpice Personal Use License 1.1". It forbids redistribution and derivative works for distribution, so it cannot be combined with GPL-3.0-or-later (constitution, License). A look (colors, sizes, where a label sits) is a design fact that we restate in our own words and build in our own code. The places the look was read from are `rspice-ui-kit/src/palette.rs` (canvas colors) and `rspice-ui-kit/src/plot/render.rs` (cursor lines, flags and chevrons). They are cited here for traceability only.
- **Alternatives considered**: translating RSpice's painting code. Rejected because it is a derivative work under a license we cannot accept.

## R2. Cursor colors

- **Decision**: per theme, a `CursorColors { first, second }`.

  | Theme | first (X1, Y1) | second (X2, Y2) | Plot background | Contrast first / second |
  |-------|----------------|-----------------|-----------------|-------------------------|
  | Dark  | `#F2B824` | `#CDD4D9` | `gray(10)` | 10.99 : 1 / 13.21 : 1 |
  | Light | `#8F6400` | `#343C42` | white      | 5.26 : 1 / 11.22 : 1 |

  Both pairs are fully opaque. `CURSOR_OPACITY` goes.
- **Rationale**: the values are the RSpice design (spec Reference Design). The contrast ratios use the WCAG 2 formula already in `palette.rs` tests, against the backgrounds those tests already use. All exceed the 4.5 : 1 of FR-002.
- **Alternatives considered**: keeping white or black at 80% opacity for the second cursor. Rejected because the spec asks for RSpice's grey and slate, and translucency lowers contrast over traces.

## R3. Trace colors that read as a cursor

- **Decision**: replace three slots. Every other slot keeps its color.

  | Theme | Slot | Old | New | OKLCh hue | Chroma | Contrast | Nearest other trace (OKLab) |
  |-------|------|-----|-----|-----------|--------|----------|-----------------------------|
  | Dark  | 2 | `#C98A0E` amber  | `#943CFC` violet | 298° | 0.262 | 4.06 : 1 | 0.169 |
  | Dark  | 6 | `#F0E314` yellow | `#B8F800` lime   | 126° | 0.230 | 15.52 : 1 | 0.174 |
  | Light | 2 | `#D3791C` orange | `#14809C` teal   | 221° | 0.098 | 4.57 : 1 | 0.147 |

- **Rule (FR-014, FR-015)**: we checked the final palettes against it with a scratch script that computes OKLab, OKLCh and WCAG contrast, and they pass:
  - **Hue gap**: every trace hue is at least 30° from the first cursor's hue (dark 84°, light 79°). The smallest gap is 41°, for dark lime.
  - **Chroma**: every chroma is at least 0.06; the smallest is 0.098.
  - **Contrast**: every trace stands at least 3 : 1 off its background.
  - **Separation**: each new color is at least 0.1 OKLab from every other trace in its palette.
- **How the colors were chosen**: we searched the sRGB cube in steps of 4 for colors that satisfy the rule with contrast ≥ 4 : 1. The candidates were restricted to the free hue gaps of each palette: violet 270–300° and lime above 114° for dark, teal 175–225° for light. Among them we took the color that maximizes the distance to the nearest existing trace and cursor.
- **Why a hue rule rather than a distance rule**: the 0.1 OKLab distance RSpice states for trace pairs does not catch the clash. The clashing traces are 0.109–0.140 from the amber cursor, while cyan, which does not clash, is 0.135. The clash is one of hue family, which hue and chroma capture.
- **Alternatives considered**:
  - A near-black navy `#000048` for light slot 2, the global optimum of the search. Rejected because it reads as text or axis ink.
  - Leaving the palette as it is. Rejected by the user in the clarification.

## R4. One-pixel lines

- **Decision**: stroke width `1.0 / pixels_per_point` (one device pixel). Line positions are snapped with `emath::GuiRounding::round_to_pixel_center(ppp)` before painting.
- **Rationale**: a one-point stroke at 1.5 points per pixel covers 1.5 device pixels and is drawn blurred. A position between pixel centers is spread over two pixels by feathering. Snapping both gives a crisp single pixel (FR-004).
- **Alternatives considered**: `Stroke::new(1.0, …)` as now, which blurs at fractional scales.

## R5. Tabs: size, text, overlap

- **Decision**:
  - **Font**: monospace, 9 points.
  - **Tab size**: height 13 points; width is the text width plus 3 points of padding per side, at least 14 points.
  - **Corner radius**: 1 point.
  - **Position**: the tab's top is the top of the plot frame, so it sits inside the plot and is not clipped. The text is the cursor name, in the plot background color (`visuals.extreme_bg_color`, which `egui_plot` fills the plot with).
  - **Overlap**: when the X1 and X2 tabs would overlap, the X2 tab moves down by one tab height plus 1 point. Each tab stays centered on its own line.
  - **Edges**: a tab that would cross the frame's left or right edge is shifted inward.
- **Rationale**: centering keeps each tab visibly attached to its line (spec US2 scenario 2). Moving X2 down rather than sideways never makes a tab point at the wrong line. The names are two characters ("X1") where RSpice uses one letter, hence the width from the text.
- **Alternatives considered**: pushing the tabs apart sideways. Rejected because with close cursors a tab then sits over the other cursor's line.

## R6. Out-of-view tabs and centering

- **Decision**:
  - **Tab**: an X cursor outside the visible X range gets a tab at the top-left (cursor before the range) or top-right (after it). It reads "‹X1" or "X2›". Two tabs on one side sit next to each other, 2 points apart, in cursor order from the edge.
  - **Interaction**: the tab is an `ui.interact` rect with `Sense::click()`. It carries widget info "Bring X1 into view" for accessibility and tests. On hover it shows a hand pointer and the tip "X2 is after the view: click to center on it" (or "before").
  - **Centering**: a click centers the view on the cursor. For an X window of width `w` (in plot coordinates, which are log10 on a logarithmic axis) the new window is `[x − w/2, x + w/2]`.
    - Main plots apply it through `PlotView::zoom_x`, whose log limit (`keep_log_range`) still applies.
    - The spectrum gets `SpectrumView::zoom_request: Option<(f64, f64)>`, taken and applied with `set_plot_bounds_x` when the spectrum is drawn.
  - **Glyphs**: if the monospace font has no glyph for `‹`/`›` (checked by a unit test with `Fonts::has_glyph`), the text falls back to `<X1` and `X2>`.
- **Rationale**: these are the spec's US3 scenarios. Centering in plot coordinates keeps the width on both linear and log axes. Painting the tab after the plot widget puts it above the plot in egui's hit testing, so the click reaches it. A drag that starts on it still goes to the plot, because the tab senses clicks only.
- **Alternatives considered**: centering in real X values on a log axis. Rejected because it changes the visible number of decades.

## R7. Stacked plots

- **Decision**: X cursor tabs, both in view and out of view, are drawn only on the topmost plot of a stack. The plots below draw the lines only. Y cursor labels and the ΔY mark belong to the plot of their cursors.
- **Rationale**: the stacked plots share their X range. Repeating the tabs on every plot adds clutter without information, and RSpice likewise names shared cursors in one place. The existing test that counts exactly one "X1" text per plot stays meaningful.
- **Alternatives considered**: tabs on every plot. Rejected as visual noise.

## R8. Y cursor labels and the ΔY mark

- **Y labels**:
  - **Text**: `"Y1 " + format_engineering(y, unit)`, using the same formatting and unit as the readout's `Y1` line. The spectrum uses dB.
  - **Color and font**: the cursor's color, monospace 9 points.
  - **Position**: at `frame.left() + 4`, with the label's bottom 3 points above the line. When the label's top would cross the frame top, its top goes 3 points below the line instead.
  - **Side by side**: two labels at the same left edge with close levels can overlap. Y2's label then moves right by Y1's label width plus 6 points, as the names do today.
- **ΔY mark**:
  - **When**: drawn when both Y cursors belong to this plot.
  - **Shape**: a vertical stroke at `frame.right() − 10` between the two levels (clamped to the frame), with ±3-point end ticks.
  - **Text**: `"ΔY " + format_engineering(y2 − y1, unit)`, right-aligned 5 points left of the stroke and vertically centered.
  - **Color**: `visuals.strong_text_color()`, one point wide.
- **Rationale**: these are spec US2 scenarios 4–7. Reusing the readout's formatting guarantees that the plot and the readout agree.

## R9. Tests that depend on the old look

- `tests/plot_cursors.rs::cursors_are_labelled_on_the_plot_and_stay_out_of_the_legend` matches the text "Y1" exactly. It changes to match a text starting with "Y1 ". The X1/X2 part is unchanged, since tab texts are "X1" and "X2".
- `tests/plot_render.rs::cursor_lines_stand_out_in_both_themes` finds lines by luminance contrast of more than 100 against their neighbors, with the label centered on the line. The new colors pass:
  - **Dark**: amber is about 186 against about 10.
  - **Light**: gold is about 102 against 255, and slate about 59 against 255.

  The test stays as a regression check.
- `palette.rs::the_first_dark_color_is_the_green_of_the_render_tests` is unaffected, because slot 0 is unchanged.
