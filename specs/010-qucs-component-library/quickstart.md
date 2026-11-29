# Quickstart: Validating the Component Model Library

Run from the repository root. Details: [contracts](contracts/), [data model](data-model.md).

## Prerequisites

- Rust stable and ngspice (results recorded with ngspice-47).
- Only to regenerate the data: the Qucs-S libraries (`../qucs_s/library`) and a built `qucs-s`.

## Automated checks

```bash
cargo fmt --all --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-features
cargo test --release --workspace --all-features -- --include-ignored
```

Expected: all pass, including data rules L1 to L8, every offered part in ngspice, the comparisons
with Qucs-S within 1%, and the frame times.

## Regenerate the library

```bash
cargo run -p rigelspice-core --example model_library -- \
    --qucs-lib ../qucs_s/library --qucs-s <path to qucs-s>
git diff --stat crates/rigelspice-core/library
```

Expected: about 3,222 offered parts, counts as in [source-inventory.md](source-inventory.md), and no
difference on a second run.

## Scenarios

| # | Steps | Expected |
|---|-------|----------|
| 1 | Build a rectifier with an AC source, a diode and a load; open the diode, choose "External", search `1n4148`, select it, OK, simulate | label shows the part; the run succeeds with no added text; the output differs from the built-in diode |
| 2 | Reopen the dialog | the part is selected and visible |
| 3 | "Show model"; scroll, select and copy text; press Escape | SPICE code shown, wrapped to the window; only the window closes |
| 4 | Select "External" on a new diode and choose nothing | plain message; "OK" disabled |
| 5 | Save, then `ngspice -b <file>` with a `.control` or analysis block present | same results without the library |
| 6 | Copy the diode into a new circuit and paste | the part works there |
| 7 | Choose parts for a Zener, an LED, an NPN, a PNP and both MOS types | each list holds only matching parts; simulations run |
| 8 | Place an op-amp, choose `LM324`, wire ±15 V and a follower | two supply terminals appear; wires stay; output follows input |
| 9 | Leave a supply unwired and simulate | the check names the component and terminal |
| 10 | Rotate and mirror the op-amp; switch back to "Built-in"; undo | terminals follow; three terminals again; undo restores the part |
| 11 | Define `.model Diodes_1N4148 D` in a text block and use the library part too | the netlist keeps both under different names |
| 12 | Open a file from `examples/` and an older circuit | unchanged; saved without version 4 |
| 13 | Repeat 1 and 3 in the light and the dark theme, in a small window | everything reachable and readable |
| 14 | Show the model of `1N4148` and of `IRF740` | each shows its correction note; SPICE code has `Ibv=1U` and `Rds=1MEG` |
| 15 | Use `TL071` as a follower and `TIP142` as a switch | both simulate |

## Results, 2026-11-29 (ngspice-47)

**Automated checks**: all four commands pass: format; lint with warnings denied; 897 tests in the
debug build, with 10 timing tests skipped there; 907 tests in the release build with none skipped.

**Frame times** (release, longest list of 1,295 parts), 95th percentile, after the review changes:
opening the popup 2.5 ms; opening and closing a group 2.5 ms; scrolling 1.2 ms; typing in the
search field 2.6 ms; showing the longest model code 2.4 ms. The slowest single frame was 8.3 ms.

**After review** (2026-11-29): the model window shows the SPICE code only, wrapped to the window.
The four commands pass again with the same counts. Scenarios 3 and 14 are covered by the updated
tests and the new manual picture; the temporary script was not run again.

**Regeneration**: 3,222 parts, the counts of the source inventory; a second run changed nothing.
The Qucs-S program used differs from the reference revision; see research R1.

**Scenarios**: checked by automated tests, and where marked *driven* also by a temporary script
that operated the real application with the real ngspice. No person has walked through them.

| # | Result | How |
|---|--------|-----|
| 1 | Pass; peak output 4.307 V with the built-in diode, 4.284 V with the 1N4148 | driven; `library_sim` |
| 2–4 | Pass | `tests/model_library.rs` |
| 5 | Pass | `library_sim` |
| 6 | Pass | driven; `library_circuit` |
| 7 | Pass: lists by test, every part simulated | `tests/model_library.rs`, `library_sim` |
| 8 | Pass; LM324 follower 0.9999 V | driven |
| 9 | Pass: the check names `vp` and `vn` of `X1` | driven; `library_circuit` |
| 10 | Pass | driven (rotate, mirror, built-in, undo) |
| 11 | Pass; the part was renamed `Diodes_1N4148_2`, same output | driven; `library_circuit` |
| 12 | Pass | existing example and file tests |
| 13 | Pass at 640 × 420 in both themes; in so small a window the popup has to be scrolled to reach the whole list | driven, pictures reviewed |
| 14 | Pass | driven; `tests/library.rs` |
| 15 | Pass; TL071 follower 1.0029 V; `TIP142` switches | driven (TL071); `library_sim` |

**Not measured**: the times of SC-001 (assigning a diode in under 30 s) and SC-002 (finding a part
in under 10 s) need a person. Choosing a part and starting a run takes six actions.
