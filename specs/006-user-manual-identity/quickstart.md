# Quickstart: Validating the User Manual and Visual Identity

## Prerequisites

Rust stable, ngspice on `PATH`, a graphics adapter, a Linux desktop. Run from the repository root.

## Automated checks

```sh
cargo fmt --all --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-features
git status --short      # must show no file changed by the tests
```

Expected: everything passes. Rules: [contracts/manual.md](contracts/manual.md).

## Regenerate the images

Run both commands of [contracts/assets.md](contracts/assets.md), then look at every changed image
in `git diff`. Expected: a second run changes nothing in `assets/identity/`.

## V1. The manual teaches a new user (US1, SC-001)

Give a person who does not know RigelSpice the manual only. Time them from
`docs/manual/getting-started.md` to reading the cutoff frequency in `first-circuit.md`.
Expected: at most 15 minutes, and their plot matches the picture.

## V2. The manual reads on GitHub (US1, FR-007)

Push the branch and browse `docs/manual/` on GitHub, then open the same files from a local clone
with the network off. Expected: every page, link and picture works.

## V3. Help menu (US1, FR-009)

1. `cargo run --release`, choose **Help → User Manual**, then press `F1`.
   Expected: the browser opens the address of [contracts/ui.md](contracts/ui.md) each time. Before
   the branch is merged into `master` and pushed, the page itself is not found.
2. The **Help** menu shows the version of `Cargo.toml`.
3. The failure dialog is covered by `cargo test --test help`.

## V4. Icon (US2, SC-005)

1. Install the menu entry and icons with the commands in `getting-started.md`.
2. Start RigelSpice from the application menu. Expected: the icon in the menu, taskbar and window
   switcher, on Wayland and on X11.
3. View each PNG in `assets/identity/icons/` at its own size on a light and a dark background.
   Expected: each is recognizable; 48 px and above show the constellation with Rigel standing out.
4. Remove the entry with the documented commands. Expected: it disappears from the menu.
5. Start the application again. Expected: earlier settings are still in effect.

## V5. Thumbnail (US3, SC-006)

```sh
magick assets/identity/thumbnail.png -resize 320x /tmp/rigelspice-thumb-320.png
```

Expected: **RigelSpice** is readable at 320 px. After uploading it
([contracts/assets.md](contracts/assets.md)), share the repository link and check the preview; the
repository front page shows the image and links to the manual.

## V6. The routine (US4, SC-007)

Follow `docs/maintaining.md` as if adding a component. Expected: `cargo test` fails until the
manual mentions it, and the generated task list of a new feature contains the manual and identity
work.
