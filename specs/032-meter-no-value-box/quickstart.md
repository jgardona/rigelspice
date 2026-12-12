# Quickstart: Meters Without the Value Box

Prerequisites: the repository at this feature's branch. Capped builds (memory `cap-heavy-cargo-builds`): `-j2`, `RUST_TEST_THREADS=2`.

## Automated

```sh
CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=2 cargo test -j2 meter
CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=2 cargo test -j2 --test component_panel --test meters
CARGO_BUILD_JOBS=2 cargo clippy -j2 --all-targets -- -D warnings
```

Expected: the new tests pass (no rectangle drawn; value area unchanged; icon extent is the body and centered; scale test still passes), the old ones pass.

## Manual

1. `cargo run`, place a Voltmeter and an Ammeter, rotate and mirror each: no rectangle (FR-001).
2. Select, hover and run a transient on a circuit with a meter: still no rectangle.
3. Run `.op`: the values appear in bold where they did before (FR-003); run a transient: they disappear (FR-005).
4. Click on the value text: the meter is selected (FR-007).
5. Open the component panel: the meter icons have no rectangle and are centered (FR-006).
6. Open a document saved by the previous version: it opens unchanged (FR-008).
