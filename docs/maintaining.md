# Keeping the Manual and Artwork Current

This guide is for people who change RigelSpice. It is not part of the
[user manual](manual/README.md).

## When

A feature is accepted, before it is merged into the main branch, only when:

1. the user manual describes and illustrates it, and
2. the icon and thumbnail have been reviewed against it and changed only if the feature makes them
   inaccurate or incomplete.

The feature's plan records both: the manual pages and screenshot scenes it changes (or why none),
and the outcome of the artwork review, including "no change". Any other change to what a user sees
or does, such as a bug fix, updates the affected pages too.

## Updating the manual

- Pages are Markdown files in `docs/manual/`. Write for people who know basic electronics, not the
  source code. Write interface names as the application shows them, in bold, and keys in code
  format.
- A new page is linked from `docs/manual/README.md` and links back to it, and has at least one
  picture.
- Every feature has at least one picture, with a text alternative that says what it shows.
- Correct or remove text and pictures that the change makes wrong; adding is not enough.
- Set `Describes RigelSpice X.Y.Z` in `docs/manual/README.md` to the version being accepted.

## Updating the screenshots

Every picture is a scene in `tests/manual_screenshots.rs`, which drives the application, checks
that the texts it is about are on screen, and renders it. To add or change a picture, add or edit
its scene, with the texts it depends on.

The documented setup is a window of 1000 × 700 points at one pixel per point, the dark theme, the
default text sizes and the bundled Noto Sans font. A scene that needs more room, such as the whole
component panel, uses a taller window. Pictures are at most 1000 pixels wide, and show no path or
name from your computer.

Example circuits are built in `tests/common/examples.rs`. Their files in `docs/manual/examples/`
are written by the same command as the pictures:

```sh
RIGELSPICE_UPDATE_ASSETS=1 cargo test --features render-tests --test manual_screenshots
```

It needs a graphics adapter and ngspice. Look at every changed picture in `git diff` before
committing: the tests check that the texts are there, not that the picture is clear.

## Updating the artwork

The sources and the theme are described in
[assets/identity/README.md](../assets/identity/README.md). After editing a source:

```sh
RIGELSPICE_UPDATE_ASSETS=1 cargo test --test identity
```

A changed thumbnail must also be published by the maintainer on GitHub: repository **Settings →
General → Social preview → Edit → Upload an image**, with `assets/identity/thumbnail.png`. Tell
the maintainer whenever it changes.

## Generating the model library

The files in `crates/rigelspice-core/library/` and
`crates/rigelspice-core/tests/data/library_reference/` are generated; do not edit them. They are
committed, so that building and testing need no Qucs-S. To generate them again from the Qucs-S
libraries, with a built `qucs-s` and ngspice:

```sh
cargo run --release -p rigelspice-core --example model_library -- \
    --qucs-lib ../qucs_s/library --qucs-s <path to qucs-s>
```

A second run changes nothing. Review the differences, then run `cargo test --all-features`, whose
tests state the number of parts and the corrected values. The rules are in
[specs/010-qucs-component-library/](../specs/010-qucs-component-library/research.md); a part with
unclear terms needs the maintainer's approval, recorded in that feature's plan.

## Generating the bundled model library

The folder `models/` holds the parts of the
[KiCad SPICE Library](https://github.com/kicad-spice-library/KiCad-Spice-Library) (the source of
the models; keep its notices) that run in ngspice 47, sorted by category, with `README.md` and `REPORT.csv`. It is generated; do not edit it.
To generate it again, clone the KiCad SPICE Library beside the Rust root folder
(`../../KiCad-Spice-Library` from this repository) and have ngspice 47 on `PATH`:

```sh
cargo run --release -p rigelspice-core --example kicad_library -- \
    --source ../../KiCad-Spice-Library
cargo run --release -p rigelspice-core --example kicad_library -- --check
```

The first command checks every part of the source in ngspice, tries the recorded corrections and
the library compatibility modes, and replaces `models/` only when it completes. The second checks
every bundled part and file again and fails on the first problem it lists. A second generation
changes nothing but the date in `models/README.md`.

Review the differences, read a sample of `REPORT.csv` for each category rule, then run
`cargo test --all-features`. To leave out a file or part, for example when its owner objects, add it
to `crates/rigelspice-core/examples/kicad_library/excluded.txt` with the reason, and generate
again. The rules are in
[specs/036-kicad-model-library/](../specs/036-kicad-model-library/research.md).

## What the tests catch

`cargo test` fails when:

- a link, anchor or picture of the manual is missing, or a picture is unused or has no text
- a component panel item is not explained, or a shortcut is not listed
- the stated version does not fit the version in `Cargo.toml`
- an example circuit no longer loads cleanly
- an image of the artwork no longer shows its source

`cargo test --all-features` also fails when a screenshot scene no longer finds what it shows, an
example file differs from the circuit built in the code, or an example does not simulate.

The tests cannot tell whether a description is still true. Read the pages that your change
touches.
