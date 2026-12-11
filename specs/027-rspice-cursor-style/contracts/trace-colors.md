# Contract: Cursor and Trace Colors

This supersedes `specs/004-signal-selector/contracts/trace-colors.md` for the colors below. Its other rules (slot order, ten slots) still hold.

## Plot backgrounds (unchanged)

| Theme | Background |
|-------|------------|
| Dark | `gray(10)` |
| Light | white |

## Cursor colors

| Theme | First (X1, Y1) | Second (X2, Y2) |
|-------|----------------|-----------------|
| Dark | `#F2B824` | `#CDD4D9` |
| Light | `#8F6400` | `#343C42` |

The colors are opaque. Each has at least 4.5 : 1 contrast against its background.

## Trace colors

| Slot | Dark | Light |
|------|------|-------|
| 0 | `#06D264` | `#1CA36B` |
| 1 | `#1294F9` | `#1315FD` |
| 2 | **`#943CFC`** (was `#C98A0E`) | **`#14809C`** (was `#D3791C`) |
| 3 | `#F704DF` | `#E13FD1` |
| 4 | `#EA072F` | `#CB0546` |
| 5 | `#38F5FF` | `#4783F7` |
| 6 | **`#B8F800`** (was `#F0E314`) | `#276203` |
| 7 | `#D99EEE` | `#8314C4` |
| 8 | `#158B5A` | `#0D4F88` |
| 9 | `#975B99` | `#691936` |

## Rules (checked by unit tests)

1. Every trace has at least 3 : 1 contrast against the background of its theme.
2. No two traces of a palette are equal.
3. Every trace's OKLCh hue is at least 30° from the first cursor color's hue.
4. Every trace's OKLCh chroma is at least 0.06.
5. Every replaced slot is at least 0.1 in OKLab distance from every other trace of its palette.
6. Dark slot 0 stays `#06D264` (render tests).
