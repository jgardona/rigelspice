# Data Model: About Dialog

## Credit

| Field | Meaning | Rule |
|-------|---------|------|
| `name` | Component name; for a library, its package name | Not empty, unique |
| `role` | What RigelSpice uses it for | Not empty |
| `license` | License of the component | Not empty |
| `kind` | `Program`, `Font` or `Library` | `Library` entries equal the direct dependencies |

## Entries

| Name | Kind | Role | License |
|------|------|------|---------|
| ngspice | Program | Circuit simulator, installed separately | Modified BSD and others |
| Noto Sans | Font | Text of the interface | OFL-1.1 |
| eframe | Library | Application window and event loop | MIT OR Apache-2.0 |
| egui | Library | User interface | MIT OR Apache-2.0 |
| egui_plot | Library | Plots | MIT OR Apache-2.0 |
| rfd | Library | File dialogs | MIT |
| resvg | Library | SVG pictures and shape drawing | Apache-2.0 OR MIT |
| image | Library | Reading pictures | MIT OR Apache-2.0 |
| png | Library | Image export | MIT OR Apache-2.0 |
| serde | Library | Reading and writing data | MIT OR Apache-2.0 |
| serde_json | Library | Reading the model library | MIT OR Apache-2.0 |
| base64 | Library | Pictures in circuit files | MIT OR Apache-2.0 |
| thiserror | Library | Error types | MIT OR Apache-2.0 |
| webbrowser | Library | Opening the online manual | MIT OR Apache-2.0 |
| zbus | Library | Desktop theme on Linux | MIT |

All entries are shown on every platform.

## Identity

- Author: `Julio C. B. Gardona`
- License: `GPL-3.0-or-later` (from the package metadata)
- Version: from the package metadata
- Description: `A schematic editor and frontend for the ngspice circuit simulator` (from the package metadata)
