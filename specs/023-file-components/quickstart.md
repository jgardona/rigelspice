# Quickstart: Validating File Components

Needs ngspice on `PATH`. Test models are written for this feature under
`crates/rigelspice-core/tests/data/external/`.

## Automated

```bash
cargo test --all-features
cargo test --release --workspace --all-features -- --include-ignored
```

Cap build jobs (for example `-j 4`) on a 16 GiB machine.

## By hand

1. **Part from a file**: place a SPICE Library Device, choose a file with two parts, pick one, wire,
   run. Matches the hand-written netlist.
2. **Self-contained**: save, move the model file away, reopen, run: same results; the dialog says
   the file was not found. `ngspice -b circuit.cir` gives them too.
3. **No clash**: two files with same-named helper models; both devices keep their own values.
4. **Compatibility**: a PSpice-syntax part runs with **PSpice libraries (ps)** chosen.
5. **Safety**: a file with a `.control shell` block: the user is told, nothing runs, also after
   save and reopen.
6. **Netlist and generic devices**: compare each with its equivalent netlist.
7. **Gallery**: give a 5-pin part `opamp5t`, assign pins, run: same results as with the box.
8. **Panel**: the new group in both themes.
9. **Makers' files** (SC-002): five parts from three makers, kept outside the repository; within 1%.
