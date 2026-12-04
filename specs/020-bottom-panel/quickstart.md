# Quickstart: validating the bottom panel

Prerequisite: ngspice on `PATH`.

## Automated

```sh
cargo fmt --all --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-features
cargo test --release --workspace --all-features -- --include-ignored
```

Memory: cap the build jobs on this machine (`-j 4`), since uncapped test builds have run it out of
memory.

## By hand (`cargo run`)

1. Open `docs/manual/examples/rc-lowpass.cir`, press **Simulate**: running, then succeeded, with
   the log and the plot.
2. Set a very long transient analysis, press **Simulate**: progress advances; press **Stop**: the
   run shows as stopped within 1 s and no `ngspice` process remains.
3. Break a model name and simulate: the panel shows the failure, errors in red, and no popup log.
4. Retract, press `F5`: the panel opens.
5. Resize and retract, restart the application: both are restored.
6. Open **Compiler**, then return: the log is unchanged.
7. Repeat step 1 in the light theme and check the icons.

Expected behavior is defined in [contracts/bottom-panel.md](contracts/bottom-panel.md).
