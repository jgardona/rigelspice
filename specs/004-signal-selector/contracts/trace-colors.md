# Contract: Trace Colors

> **Superseded in part (spec 027)**: dark slots 2 and 6 and light slot 2 now have the colors in
> `specs/027-rspice-cursor-style/contracts/trace-colors.md`, so that no trace reads as a cursor.


## Palettes

Chosen by the theme in use. Measurements are in [research.md](../research.md) R6.

| Slot | Dark theme | Light theme |
|------|------------|-------------|
| 0 | `#06d264` green | `#1ca36b` green |
| 1 | `#1294f9` blue | `#1315fd` blue |
| 2 | `#c98a0e` amber | `#d3791c` amber |
| 3 | `#f704df` magenta | `#e13fd1` magenta |
| 4 | `#ea072f` red | `#cb0546` red |
| 5 | `#38f5ff` cyan | `#4783f7` light blue |
| 6 | `#f0e314` yellow | `#276203` olive green |
| 7 | `#d99eee` lilac | `#8314c4` violet |
| 8 | `#158b5a` dark green | `#0d4f88` navy |
| 9 | `#975b99` plum | `#691936` maroon |

## Acceptance of a palette

For each theme, over all 45 pairs and against the plot background (OKLab ΔE × 100):

- normal vision ΔE at least 15;
- simulated protanopia and deuteranopia ΔE at least 8;
- contrast with the background at least 3:1;
- OKLCH chroma at least 0.1.

A unit test in the app crate checks the contrast and that the ten values of a palette differ. The
color-vision measures were computed once with the palette validator and are recorded in research R6.

## Use

A signal's slot comes from the selection ([data-model.md](../data-model.md)). The same slot is used
for its traces (both dB and phase), its square in the signal list, the legend, the spectrum view and
therefore exported images.
