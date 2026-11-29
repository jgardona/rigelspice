# Contract: Artwork and Desktop Files

## Files

```text
assets/identity/
├── README.md         # theme, colors, license, how to regenerate and publish
├── icon.svg          # source, 48 px and above
├── icon-small.svg    # source, 16 and 32 px
├── thumbnail.svg     # source
├── icons/rigelspice-{16,32,48,128,256,512}.png
└── thumbnail.png
assets/linux/rigelspice.desktop
```

## Regeneration

| Command | Writes |
|---------|--------|
| `RIGELSPICE_UPDATE_ASSETS=1 cargo test --test identity` | icon PNGs and thumbnail |
| `RIGELSPICE_UPDATE_ASSETS=1 cargo test --features render-tests --test manual_screenshots` | manual screenshots |

Without the variable, both commands only check and write nothing in the repository. The identity
test fails when a committed PNG does not match its source.

## Menu entry

```ini
[Desktop Entry]
Type=Application
Name=RigelSpice
GenericName=Circuit Simulator
Comment=Schematic editor and frontend for ngspice
Exec=rigelspice
Icon=rigelspice
Terminal=false
Categories=Science;Electronics;
StartupWMClass=rigelspice
```

The file name without `.desktop` equals the application identifier.

## Installed locations (per user)

| File | Destination under `~/.local/share` |
|------|-----------------------------------|
| menu entry, with `Exec` set to the installed binary | `applications/rigelspice.desktop` |
| `rigelspice-<n>.png` | `icons/hicolor/<n>x<n>/apps/rigelspice.png` |
| `icon.svg` | `icons/hicolor/scalable/apps/rigelspice.svg` |

Removal deletes exactly these files.

## Publishing the thumbnail

GitHub → repository **Settings → General → Social preview → Edit → Upload an image**, with
`assets/identity/thumbnail.png`.
