# Getting Started

[← Table of contents](README.md)

## What you need

- Linux with a Wayland or X11 desktop. File dialogs need an `xdg-desktop-portal` service, which
  desktops such as KDE Plasma and GNOME provide.
- Rust, stable version 1.95 or later, to build the program. [rustup](https://rustup.rs/) installs
  it.
- ngspice, the circuit simulator. Install the `ngspice` package of your distribution.

Check that ngspice answers:

```sh
ngspice --version
```

## Build and run

Get the source and start the program from its folder:

```sh
git clone https://github.com/jgardona/rigelspice.git
cd rigelspice
cargo run --release
```

The first build takes a few minutes.

To install RigelSpice so that you can start it from any folder:

```sh
cargo install --path .
rigelspice
```

`cargo install` puts the program in `~/.cargo/bin`.

## Telling RigelSpice where ngspice is

RigelSpice looks for `ngspice` in the folders of your `PATH`. If it is somewhere else, choose
**Simulation → Settings…**, then type the location in **ngspice path** or find it with
**Browse…**. The line under the buttons says which program will be used. **Use PATH** clears the
field and searches `PATH` again.

![The simulation settings dialog, with the ngspice path field, the program that will be used and the compatibility mode list](images/settings-dialog.png)

The same dialog holds the **Compatibility mode** list, for models and netlists written for another
simulator; leave it at **Not set** unless you need one. See
[compatibility modes](simulation.md#compatibility-modes).

The settings are kept for the next time.

## Try an example

The [examples](examples/) folder holds ready circuits. Choose **File → Open…**, pick one and press
`F5` or **Simulate**.

| File | Circuit |
|------|---------|
| [rc-lowpass.cir](examples/rc-lowpass.cir) | resistor and capacitor low-pass filter |
| [rectifier.cir](examples/rectifier.cir) | half-wave rectifier with a smoothing capacitor |
| [amplifier.cir](examples/amplifier.cir) | op-amp amplifier followed by a controlled source |

Next: [build your first circuit](first-circuit.md).
