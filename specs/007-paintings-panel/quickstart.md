# Quickstart: Validating Paintings

Run from the repository root. Behavior is defined in [contracts/ui.md](contracts/ui.md),
[contracts/file-format.md](contracts/file-format.md) and [data-model.md](data-model.md).

## Prerequisites

Rust stable, ngspice on `PATH`, and a graphics adapter (hardware or software) for render tests.

## Quality gates

```sh
cargo fmt --all --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-features
cargo test --release -p rigelspice-core --test performance -- --include-ignored
cargo test --release --test painting_performance -- --include-ignored
```

## Targeted tests

| Command | Proves |
|---------|--------|
| `cargo test -p rigelspice-core painting` | geometry, hit testing, placement, text notation |
| `cargo test -p rigelspice-core --test file_roundtrip` | every property survives saving; old files open; damaged entries warn |
| `cargo test -p rigelspice-core --features ngspice-tests` | results are unchanged by paintings |
| `cargo test --test paintings` | panel, placing, selecting, resizing, dialogs, undo |
| `cargo test painting::raster` | uniform alpha, patterns, dashes (no graphics adapter) |
| `cargo test --features render-tests --test painting_render` | transparency on the rendered canvas |
| `RIGELSPICE_UPDATE_ASSETS=1 cargo test --features render-tests --test manual_screenshots` | regenerates the manual pictures |

## Manual scenarios

Start with `cargo run`.

1. **Panel and shapes** (US1): open `docs/manual/examples/rc-lowpass.cir`. Place one of each of the
   six shapes from **Paintings**. Run the simulation: the plot matches the one before. Save, close,
   reopen: every shape is unchanged.
2. **Transparency** (US2): put a **filled Rectangle** over a resistor, double-click it, choose a
   color and set the fill alpha to 40%. The resistor shows through and is still selected by a click.
   Make the line half transparent and wide on an **Arrow** with a filled head: no darker spot where
   head and shaft meet. Repeat with crossed-line filling at 50%. Choose **Theme → Light**, then
   **Theme → Dark**: shapes with default colors stay visible.
3. **Editing** (US3): drag each kind of handle; select shapes and components together; move, `R`,
   `M`, copy, paste, delete; undo each.
4. **Text and arc** (US4): add the text `\tau_{out} = R^{2}` rotated by 90 degrees; draw an arc.
5. **Images** (US5): insert a PNG and an SVG, set opacity 50%, rotate, reset the size. Save, move
   the picture files away, reopen: the pictures are there.
6. **Failures**: choose a text file renamed to `.png`, and a file over 10 MB: each is refused with
   its reason.
7. **File compatibility**: `ngspice -b <saved file>` runs. A saved circuit without paintings still
   says `"version":2`.

## Performance (SC-005)

The `painting_performance` test draws 200 mixed paintings and times a zoom step. Also check by eye:
panning and zooming that circuit has no visible delay.
