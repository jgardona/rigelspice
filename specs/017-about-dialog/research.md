# Research: About Dialog

## Where the credits come from

- **Decision**: A constant list in `src/identity.rs`, checked by a test against the manifests.
- **Rationale**: Roles are written by hand anyway; no new dependency or build step; works offline.
- **Alternatives**: Generating at build time (`cargo metadata` in a build script, or a license
  crate) adds machinery and gives no role texts.

## Keeping the list complete (FR-008)

- **Decision**: A test in `tests/about.rs` reads `Cargo.toml` and
  `crates/rigelspice-core/Cargo.toml`, takes the keys of `[dependencies]` and
  `[target.*.dependencies]`, drops `rigelspice-core`, and requires the set to equal the names of
  the credited libraries.
- **Rationale**: The manifests list one dependency per line, so a line scan is enough. Dev and
  build dependencies are not listed (FR-005). The test must fail if it finds no dependencies.
- **Alternatives**: A TOML parser would be a new dev dependency for this one test.
- **Limit**: A dependency written as its own `[dependencies.name]` table must also be recognized.
- **Licenses**: The test does not check license texts. They were read from `cargo metadata` on
  2026-12-02.

## Licenses of the non-library components

- **ngspice**: shown as "Modified BSD and others"; it is run as a separate program.
- **Noto Sans**: SIL Open Font License 1.1 (`assets/fonts/noto-sans/OFL.txt`).

## Fonts that come with egui

egui's `default_fonts` feature embeds further fonts. They arrive through a dependency, and the
spec credits only direct libraries and the font the project bundles itself, so they are not
listed.

## Dialog

- **Decision**: `Dialog::About` in the existing enum, drawn with `modal::show`,
  `DialogSize::Short { width: 440.0 }`, one **Close** button.
- **Rationale**: The shared frame already limits the dialog to the window, scrolls the body,
  keeps the actions in view and blocks the window behind it (FR-009, FR-011, edge cases).
- **Escape**: consumed in the actions, as in the settings dialog. The canvas reads keys before
  dialogs, so About must set `canvas.keyboard_taken`, or Escape would also drop the tool in use.
- **Alternatives**: A separate window or `DialogSize::Reading` (mostly empty space for this text).
