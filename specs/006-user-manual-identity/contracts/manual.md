# Contract: User Manual

## Layout

```text
docs/manual/
├── README.md       # table of contents and version statement
├── <topic>.md      # pages listed in data-model.md
├── images/         # generated screenshots, <scene>.png
└── examples/       # circuits used by the walkthroughs
docs/maintaining.md # how to update the manual and artwork (not part of the user manual)
```

## Page rules

- One `#` title, then sections. English, for readers who know basic electronics but not RigelSpice.
- Each page links back to the table of contents.
- Interface names are written as the application shows them, in bold.
- Illustrations use `![description of what the picture shows](images/<name>.png)`.

## Table of contents

- Links every page directly (any topic in at most two selections, SC-004).
- Contains the line `Describes RigelSpice X.Y.Z`.

## Rules enforced by `cargo test`

1. Every relative link and image target exists, with the same letter case.
2. Every `#anchor` matches a heading of its target page, using GitHub's anchor form.
3. No link points to an absolute file path or leaves the repository.
4. Every image has non-empty alternative text.
5. Every page is linked from `README.md`; every page links back to it.
6. Every file in `images/` is used, and every page has at least one image.
7. Every component panel item name appears, in bold, in `components.md` or `editing.md`.
8. Every menu and panel shortcut appears, in code format, in `shortcuts.md`.
9. The version statement has the `X.Y` of `Cargo.toml` and a `Z` not above it.
10. Every example circuit loads without warnings.
11. The repository `README.md` links to the table of contents.

With `--all-features` (graphics adapter and ngspice needed): every screenshot scene renders, its
required labels are present, its image is at most 1000 px wide, and every example circuit
simulates successfully.
