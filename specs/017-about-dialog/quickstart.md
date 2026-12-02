# Quickstart: About Dialog

Run heavy cargo commands with limited jobs and memory on this machine, for example:

```sh
systemd-run --user --scope --quiet -p MemoryMax=4G -p MemorySwapMax=512M -p OOMPolicy=continue \
    env CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=4 nice -n 10 cargo test --all-features
```

## Automated

```sh
cargo test --test about
cargo test --release --test about_performance -- --include-ignored
```

Expected: all pass. Then run the four gates of the constitution.

## Manual (`cargo run`)

1. **Help → About RigelSpice**: the content matches [the contract](contracts/ui-contract.md).
2. Choose a component tool, open the dialog and press `Escape`: the dialog closes and the tool
   stays chosen.
3. Shrink the window to its smallest size: the list scrolls and **Close** stays visible.
4. Repeat step 1 in the light and in the dark theme.

## Manual pictures

```sh
RIGELSPICE_UPDATE_ASSETS=1 cargo test --features render-tests --test manual_screenshots
```

Look at `about-dialog.png` and `help-menu.png`.
