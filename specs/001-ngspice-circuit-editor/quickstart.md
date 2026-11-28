# Quickstart: Validating the ngspice Circuit Editor

## Prerequisites

- Rust stable 1.95 or later (development uses 1.100.0)
- ngspice on `PATH` (development uses ngspice-47): `ngspice --version`
- Linux desktop with Wayland or X11 and an xdg-desktop-portal (for file dialogs)

## Quality gates (constitution)

```bash
cargo fmt --all --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-features          # includes the ngspice-tests feature; needs ngspice on PATH
cargo test --release -p rigelspice-core --test performance -- --include-ignored
                                   # SC-006 and SC-009 timing tests (ignored in debug builds)
cargo test                         # without ngspice: unit and fixture tests only
```

## Run

```bash
cargo run --release
```

## Manual validation scenarios

The fixtures referenced below live in `crates/rigelspice-core/tests/data/`.

| # | Scenario | Steps | Expected |
|---|----------|-------|----------|
| 1 | Draw and simulate (US1, SC-001) | New. Place V (DC 1), R (1k), C (1u, ic=0) and ground; wire V+→R→C→ground and V−→ground; label the R–C node `out`; add a text block with `.tran 10u 5m uic`; F5. | The run succeeds, the plot pane appears at the top, and `v(out)` rises as an RC curve. |
| 2 | Parameters (US2) | Double-click R1 and set `{rval}`; add `.param rval=2k` to the text block; F5. | The curve becomes slower (τ = 2 ms). Show Netlist shows `R1 in out {rval}`. |
| 3 | Cursors (US4, SC-007) | Select `v(out)`; put X1 at 0.1 V and X2 at 0.9 V (snap using the Y cursors as guides). | ΔX ≈ 2.2·R·C = 4.4 ms (with rval=2k) within 1 %. 1/ΔX is shown. |
| 4 | Dock (FR-034a) | Simulation ▸ Plot Pane ▸ Dock Right; restart the app. | The plot is on the right after the restart. |
| 5 | Save and reopen (US3, SC-003) | Save As `rc.cir`; New; Open `rc.cir`. | An identical schematic. `ngspice -b rc.cir` runs from a terminal (SC-004). |
| 6 | Import (US3, FR-031a, SC-010) | Open `import/rc_with_diode.cir`. | R, C and V appear placed, with node labels. The `D1` line, its `.model` and `.tran` are in a text block. The report says "3 placed, 3 kept as text". Running it matches `ngspice -b` on the original. |
| 7 | Switches (FR-010) | Open `import/switches.cir` (S and W driven by a SIN source); F5. | Both switches are placed with their parameters, and the switched-node waveforms toggle at the thresholds. |
| 8 | Errors (US1-5, SC-008) | Set R1 to `1k` and connect a capacitor to a floating node; F5 and choose *Run anyway*. | The pre-run warning lists the unconnected terminal. If ngspice fails, the log opens with its `Error` lines, and the app stays usable. |
| 9 | Stop (US1-6) | Text block `.tran 1n 10` (very long); F5, then Shift+F5. | The status shows Stopped within 1 s and no `ngspice` process remains (`pgrep ngspice`). |
| 10 | Missing ngspice (edge case) | In Simulation → Settings…, set the ngspice path to `/nonexistent`; F5. Then click *Use PATH* and F5 again without restarting. | The first run fails with a message naming the path and Simulation → Settings…; the second run succeeds. Editing and saving still work. |
| 11 | Large data (SC-006) | `.tran 1n 1m` (1,000,001 points); plot `v(out)` and drag a cursor. | The UI stays responsive (no visible stutter). |
| 12 | Unsaved changes (FR-032) | Edit anything; Ctrl+Q. | The Save / Discard / Cancel dialog appears; Cancel keeps the app open. |

## Contracts

[file-format](contracts/file-format.md) · [netlist-generation](contracts/netlist-generation.md) ·
[netlist-import](contracts/netlist-import.md) · [simulator](contracts/simulator.md) ·
[ui](contracts/ui.md)
