# Visual Identity

## Theme

The night sky around the star Rigel, drawn as a circuit:

- the constellation Orion, with its constellation lines as circuit wires and the stars as their
  nodes
- a resistor on the line between Betelgeuse and Bellatrix
- a waveform that leaves Rigel
- a faint oscilloscope graticule behind everything

Rigel is the largest star, with a glow and four rays.

| Color | Value | Used for |
|-------|-------|----------|
| Night blue | `#0B1026` | background |
| Rigel blue-white | `#BFE3FF` | Rigel |
| Betelgeuse orange | `#FFB066` | Betelgeuse |
| Star white | `#E8EEFF` | the other stars |
| Wire blue | `#5B9BD8` | constellation wires |
| Trace green | `#06D264` | the waveform; the first trace color of the plot pane |

Star positions follow their right ascension and declination, with north up and east to the left,
as seen in the sky. The belt is drawn slightly more spread so that its stars stay apart at small
sizes.

## Files

| File | Contents |
|------|----------|
| `icon.svg` | source of the icon, used at 48 pixels and above |
| `icon-small.svg` | source for 16 and 32 pixels: Rigel, the belt and the waveform |
| `icons/` | the rendered icon images; the 128 pixel one is built into the application, for the About dialog |
| `thumbnail.svg` | source of the repository thumbnail: the name, a short description and the constellation |
| `thumbnail.png` | the rendered thumbnail, 1280 × 640 pixels and under 1 MB; shown on the repository front page |

The menu entry that uses the icon is [../linux/rigelspice.desktop](../linux/rigelspice.desktop).
Installing it is described in the
[user manual](../../docs/manual/getting-started.md).

## Changing the artwork

Edit an SVG source, then render the images again from the repository root:

```sh
RIGELSPICE_UPDATE_ASSETS=1 cargo test --test identity
```

Without the variable, `cargo test` checks that every committed image shows its source. Text is
rendered with the bundled Noto Sans font only. The name, the description and the stars of the
thumbnail stay in its `essential` group, at least 40 pixels from every edge, so that previews do
not cut them.

## Publishing the thumbnail

GitHub does not read the social preview from the repository, so upload it after every change:

1. Open the repository on GitHub.
2. Go to **Settings → General → Social preview → Edit → Upload an image**.
3. Choose `assets/identity/thumbnail.png`.

## License

Original work for RigelSpice, licensed under GPL-3.0-or-later. Star positions are astronomical
facts.
