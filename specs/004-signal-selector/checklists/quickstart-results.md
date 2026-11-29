# Results: Plot Pane Signal Selector

## Baseline (T001, 2026-11-28)

Branch: `feature/use_list_for_nodes`. Tools: cargo 1.100.0, ngspice 47. Run before any code change.

| Gate | Result |
|------|--------|
| `cargo fmt --all --check` | pass |
| `cargo clippy --all-targets --all-features -- -D warnings` | pass |
| `cargo test --all-features` | pass |
| `cargo test --release --test plot_perf -- --include-ignored` | pass (1 test) |

## Quickstart scenarios (T030, 2026-11-28)

Method: **A** automated UI test (`tests/signal_selector.rs`, `tests/plot_perf.rs`); **I** image
rendered offscreen from real ngspice 47 results (boost converter, 200-node ladder) and inspected.
No scenario was run by a person in a real window.

| # | Scenario | Method | Result |
|---|----------|--------|--------|
| 1 | One button; same header height | A, I | pass (5 and 500 signals) |
| 2 | Check three signals | A, I | pass |
| 3 | Filter `n15` | A, I | pass |
| 4 | Natural order and groups | A, I | pass |
| 5 | **Only**, **Hide all** | A | pass |
| 6 | Ten signals, hide and show | A | pass |
| 7 | An eleventh signal | I | pass: it took slot 0, the first color |
| 8 | Run again | A | pass |
| 9 | `Delete` and `Escape` with the list open | A | pass; the `Delete` test fails without the keyboard handling |
| 10 | Keyboard only, far down | A | pass after a fix: the filter held the down arrow |
| 11 | Dock sides and small window | A, I | pass |
| 12 | Light theme | A, I | pass with the theme set by the test; switching the system theme not run |
| 13 | Spectrum and image export | A, I | spectrum colors pass; exporting an image from a real window not run |

## Final (T031, 2026-11-28)

| Gate | Result |
|------|--------|
| `cargo fmt --all --check` | pass |
| `cargo clippy --all-targets --all-features -- -D warnings` | pass |
| `cargo test --all-features` | pass: 507 passed, 6 timing tests ignored in debug builds |
| `cargo test --release --test plot_perf -- --include-ignored` | pass (2 tests) |
| `cargo test --features render-tests --test plot_render` | pass (3 tests) |
| `cargo test --release -p rigelspice-core --test performance -- --include-ignored` | pass (4 tests) |

Contract check against `contracts/ui.md` and `contracts/trace-colors.md`: met. Two behaviors
beyond the contract: the left arrow on a row moves the focus back to **Signals** (the menu behavior
of the library), and **Hide all** stays enabled while only signals of another plot of the results
are displayed.

The version in `Cargo.toml` is unchanged (0.2.5); it is to be incremented with the commit.
