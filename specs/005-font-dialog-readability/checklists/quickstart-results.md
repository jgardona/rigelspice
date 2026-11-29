# Validation Results: Readable Fonts and Dialogs

## Baseline (T001, 2026-11-29)

Branch `feature/enhance-font-and-dialogs-readability`, version 0.2.5, before any code change.
rustc 1.100.0, ngspice 47.

| Gate | Result |
|------|--------|
| `cargo fmt --all --check` | pass |
| `cargo clippy --all-targets --all-features -- -D warnings` | pass |
| `cargo test --all-features` | pass |
| `cargo test --release --test plot_perf -- --include-ignored` | pass |

## Quickstart scenarios (T033, 2026-11-29)

The live desktop application was not opened. "Automated" means a UI test covers the stated sizes
and behavior; "rendered" means an offscreen picture of the application was also looked at.

| # | Scenario | Result | Evidence and gaps |
|---|----------|--------|-------------------|
| 1 | Font and sizes in the main window | pass | automated (`tests/theme.rs`), rendered |
| 2 | Parameter dialogs | pass | automated for resistor, MOSFET, switch and 20 points; rendered for MOSFET. At 640 × 420 the last row scrolls |
| 3 | Invalid value | pass | automated |
| 4 | Unsaved changes | pass | automated |
| 5 | Netlist and output log, resize | pass | automated; netlist rendered |
| 6 | Settings with a long path | pass | automated; settings rendered |
| 7 | Import report, load and run warnings | pass | automated; warning dialogs drawn from set values, not from opened files |
| 8 | Error dialog | pass | automated and rendered; saving to a protected folder not run |
| 9 | Node label prompt at the edges | pass | automated; rendered at one corner |
| 10 | Math signals | pass | automated and rendered |
| 11 | Plot pane | pass with a remark | automated and rendered. At the default pane height fewer readout lines are in view; the rest scroll (research R7) |
| 12 | Smallest window, each dock side | pass | automated; dialogs rendered |
| 13 | PNG export | not run | needs the live window; the picture is taken from the screen |
| 14 | Light theme and 150% scaling | partly run | rendered offscreen; switching a live desktop not run |
| 15 | Symbols in a text block and a file name | partly run | text block and error message rendered; file name not run |

Font checksum: matches research R1. `OFL.txt`: the text from the preamble on matches
<https://openfontlicense.org/documents/OFL.txt>.

**Maintainer review (SC-006)**: not run; needs the maintainer at the screen.

## Final result (T034, 2026-11-29)

| Gate | Result |
|------|--------|
| `cargo fmt --all --check` | pass |
| `cargo clippy --all-targets --all-features -- -D warnings` | pass |
| `cargo test --all-features` | pass: 541 passed, 0 failed, 6 ignored (release performance tests) |
| `cargo test --release --test plot_perf -- --include-ignored` | pass |

The code was checked against `contracts/ui.md` and `data-model.md`. The core crate,
`Cargo.toml` and `Cargo.lock` are unchanged. The version stays 0.2.5 until a commit is made.

### Differences from the plan

- Hack is appended to the proportional fonts, because the default ones lack `→` (research R3).
- Dialog titles take one line (research R4).
- The plot header needs no scroll area at 640 × 420 (research R7).
- Existing tests changed: three use a taller plot pane, the spectrum readout helper skips the
  header buttons, and the signal list limits follow the new sizes.

## Text size revision (2026-11-29)

After review, the maintainer lowered body text to 15 points and titles to 20. Button and
fixed-width text follow the body size; the smallest text stays at 13. All four gates above were run
again and pass (541 tests passed, 0 failed, 6 ignored). The rendered checks above were made with
the earlier sizes and were not repeated.

## KDE font sizes (T040, 2026-11-29)

On this machine (Plasma 6.8.3, Wayland, 100% scale) the application's reader returns: general
13.3, fixed-width 13.3 and smallest 10.7 interface points, from KDE's settings of 10, 10 and 8 pt.
Titles are then 17.8.

All four gates pass: `cargo fmt`, Clippy with warnings denied, `cargo test --all-features` (554
passed, 0 failed, 6 ignored) and the release plot performance tests.

At these sizes the main window and a dialog were rendered offscreen and looked at. In an offscreen
check at 640 × 420, every plot header button stayed reachable in each dock position at desktop
sizes of 10, 11, 12, 14 and 18 pt.

Quickstart scenario 16 (comparing with a KDE application on screen, then changing the size in
System Settings): not run; it needs the maintainer at the screen.
