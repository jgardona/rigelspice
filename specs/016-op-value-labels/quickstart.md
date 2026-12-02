# Quickstart: Validate Operating-Point Value Labels

Run capped, as the project requires for heavy builds (for example `cargo test -j2`).

1. `cargo test --test probe_tool` : op tags read `10 V` (bold family), transient tags unchanged.
2. `cargo test -p rigelspice --lib probing` : label unit tests.
3. `cargo test --release --test probe_perf -- --include-ignored` : frame time at most 16.7 ms.
4. Manual check: open an example (for instance `docs`/Examples resistor divider), press `P`,
   probe `in`, `v50` and a difference, run `.op`. Expect bare bold values (`10 V`, `5 V`) in the
   light and dark themes; then run a transient: tags show names as before.
5. `cargo clippy --all-targets -- -D warnings` and `cargo fmt --check`.
