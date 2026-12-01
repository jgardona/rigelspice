# Contract: Compatibility Mode

Values of the modes: [data model](../data-model.md#compatmode-core-sim). This contract adds to the
simulator contract of
[feature 001](../../001-ngspice-circuit-editor/contracts/simulator.md).

## Simulation settings dialog

From top to bottom:

| Element | Behavior |
|---------|----------|
| title **Simulation settings** | unchanged |
| **ngspice path**, **Browse…**, **Use PATH**, program line | unchanged |
| separator | new |
| label **Compatibility mode** | names the list for accessibility |
| drop-down list | closed: the label of the draft mode; open: all twelve labels in order, the draft one marked |
| description | the description of the draft mode, in room for two lines |
| **OK**, **Cancel** | **OK** stores path and mode; **Cancel** stores neither |

Keys and clicks:

| Input | List open | List closed |
|-------|-----------|-------------|
| click on an entry | chooses it, closes the list | — |
| click outside the list | closes the list | — |
| `Escape` | closes the list only | closes the dialog as **Cancel** |

The list shows all entries without scrolling when the window is high enough, and scrolls inside the
window otherwise. The dialog keeps its width. In a small window the dialog body scrolls and the
actions stay in view, as for every dialog.

## Simulator

For `RunRequest { compat_mode, .. }`:

1. `NotSet`: the run folder holds no start-up file; behavior is that of feature 001.
2. Otherwise, before ngspice starts, the run folder holds `.spiceinit` as in the
   [data model](../data-model.md#start-up-file-core-sim). On Unix only its owner can read it.
3. The user's file is searched as in [research R3](../research.md#r3-which-user-file-is-copied),
   with the working directory of the request as "the folder ngspice runs in", or the process's
   current directory when the request has none.
4. A failure to write the file ends the start with `SimError::Io` and removes the run folder.
   A user's file that cannot be read does not fail the run.
5. No file outside the run folder is created or changed.
6. The netlist, the arguments and the working directory of ngspice do not depend on the mode.

The output log is ngspice's own and names the modes it selected.
