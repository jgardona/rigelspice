# Validation

Needs `ngspice`. Limit build jobs to keep memory use low.

```sh
cargo test -j 4 -p rigelspice-core --test examples
cargo test -j 4 -p rigelspice-core --features ngspice-tests --test examples_sim
cargo test -j 4 --test examples_layout
RIGELSPICE_RENDER_EXAMPLES=1 cargo test -j 4 --features render-tests --test examples_layout
```

Expected: all pass. Review the 17 pictures in `target/example-renders/` for overlaps with wires.

By hand: open the Wheatstone bridge, run it, and read about 0 A under AM1. Open the DC transistor
curves, run, click the ammeter: `i(am1)` appears in the plot.

Before committing, run the gates of the constitution.
