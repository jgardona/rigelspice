# Quickstart: Validating Label Placement

## Automated

```sh
cargo test --all-features
cargo test --release --workspace --all-features -- --include-ignored
```

Expected: all pass, including `tests/labels.rs`, `tests/label_performance.rs` and the label check of
`tests/examples_layout.rs`. Cap build parallelism on a small machine (`-j 4`).

## By hand (`cargo run --release`)

1. Draw the circuit of the reported image: an ammeter in a vertical branch, two resistors and a
   ground. `AM1` stands clear of the wire (SC-001).
2. Draw a wire through the label of `R2`: the label changes side. Undo: it returns.
3. Zoom and pan: no label changes place.
4. Drag the label of `R2`, rotate `R2`: the label turns with it. Save, reopen: same place.
5. Drag a label that was never moved, then undo: it is automatic again. Redo: back where dragged.
6. Add a node label on a corner: drag its text (netlist unchanged), then its dot (anchor moves).
7. Open several examples: no text crosses a wire or symbol.

Behavior details: [contracts/](contracts/).
