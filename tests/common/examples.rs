//! The example circuits of the user manual, built in code so that the committed files and the
//! screenshots cannot differ from each other. It depends on nothing else in `common`.

#![allow(dead_code)] // reason: each test binary uses a different subset of these helpers.

use rigelspice_core::geometry::{GridPoint, Orientation, Rotation};
use rigelspice_core::schematic::edit::{
    add_junction, add_label, add_text_block, add_wire, place_component, set_param,
};
use rigelspice_core::schematic::{ComponentId, ComponentKind, NodeName, Schematic, TextOrigin};
use rigelspice_core::units::Value;

/// How far the walkthrough has come.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Stage {
    /// The components lie on the canvas.
    Placed,
    /// They are wired, and the nodes are named.
    Wired,
    /// Values are set and the analysis commands are written.
    Complete,
}

fn at(x: i32, y: i32) -> GridPoint {
    GridPoint::new(x, y)
}

/// A quarter turn, which stands a two-terminal part upright with its first terminal on top.
pub fn upright() -> Orientation {
    Orientation {
        rotation: Rotation::R90,
        mirrored: false,
    }
}

fn place(s: &mut Schematic, kind: ComponentKind, x: i32, y: i32) -> ComponentId {
    place_component(s, kind, at(x, y), Orientation::default())
}

fn set(s: &mut Schematic, id: ComponentId, key: &str, value: &str) {
    assert!(set_param(s, id, key, Value::new(value)), "{key}");
}

fn wire(s: &mut Schematic, points: &[(i32, i32)]) {
    let points: Vec<GridPoint> = points.iter().map(|&(x, y)| at(x, y)).collect();
    add_wire(s, &points).expect("an orthogonal wire");
}

fn label(s: &mut Schematic, x: i32, y: i32, name: &str) {
    add_label(s, at(x, y), NodeName::new(name).expect("a valid node name"));
}

fn commands(s: &mut Schematic, x: i32, y: i32, text: &str) {
    add_text_block(s, at(x, y), text, TextOrigin::User);
}

/// The RC low-pass filter of the walkthrough, as far as `stage`. Its cutoff frequency is
/// 1 / (2π · 1 kΩ · 159 nF) = 1000.97 Hz.
pub fn rc_lowpass(stage: Stage) -> Schematic {
    let mut s = Schematic::new("RC low-pass filter");
    place(&mut s, ComponentKind::AcVoltageSource, 4, 8);
    place(&mut s, ComponentKind::Resistor, 10, 6);
    let capacitor = place_component(&mut s, ComponentKind::Capacitor, at(16, 8), upright());
    place(&mut s, ComponentKind::Ground, 4, 10);
    place(&mut s, ComponentKind::Ground, 16, 10);
    if stage >= Stage::Wired {
        wire(&mut s, &[(4, 6), (8, 6)]);
        wire(&mut s, &[(12, 6), (16, 6)]);
        label(&mut s, 6, 6, "in");
        label(&mut s, 14, 6, "out");
    }
    if stage >= Stage::Complete {
        set(&mut s, capacitor, "c", "159n");
        commands(&mut s, 4, 13, ".tran 10u 5m\n.ac dec 50 10 100k");
    }
    s
}

/// A half-wave rectifier with a smoothing capacitor.
pub fn rectifier() -> Schematic {
    let mut s = Schematic::new("Half-wave rectifier");
    let source = place(&mut s, ComponentKind::AcVoltageSource, 4, 8);
    set(&mut s, source, "sin_ampl", "10");
    set(&mut s, source, "sin_freq", "50");
    place(&mut s, ComponentKind::Diode, 10, 6);
    place_component(&mut s, ComponentKind::Resistor, at(16, 8), upright());
    let capacitor = place_component(&mut s, ComponentKind::Capacitor, at(22, 8), upright());
    set(&mut s, capacitor, "c", "100u");
    for x in [4, 16, 22] {
        place(&mut s, ComponentKind::Ground, x, 10);
    }
    wire(&mut s, &[(4, 6), (8, 6)]);
    wire(&mut s, &[(12, 6), (16, 6)]);
    wire(&mut s, &[(16, 6), (22, 6)]);
    add_junction(&mut s, at(16, 6));
    label(&mut s, 6, 6, "in");
    label(&mut s, 19, 6, "out");
    commands(&mut s, 4, 13, ".tran 100u 100m");
    s
}

/// An inverting amplifier with a gain of −10 made of an ideal op-amp, followed by a
/// voltage-controlled voltage source that drives a second load with half of its output.
pub fn amplifier() -> Schematic {
    let mut s = Schematic::new("Inverting amplifier");
    let source = place(&mut s, ComponentKind::AcVoltageSource, 4, 9);
    set(&mut s, source, "sin_ampl", "0.1");
    place(&mut s, ComponentKind::Resistor, 9, 7);
    let feedback = place(&mut s, ComponentKind::Resistor, 16, 3);
    set(&mut s, feedback, "r", "10k");
    place(&mut s, ComponentKind::OpAmp, 16, 8);
    let buffer = place(&mut s, ComponentKind::Vcvs, 28, 10);
    set(&mut s, buffer, "gain", "0.5");
    place_component(&mut s, ComponentKind::Resistor, at(36, 10), upright());
    for (x, y) in [(4, 11), (14, 9), (26, 12), (30, 12), (36, 12)] {
        place(&mut s, ComponentKind::Ground, x, y);
    }
    wire(&mut s, &[(4, 7), (7, 7)]);
    wire(&mut s, &[(11, 7), (12, 7)]);
    wire(&mut s, &[(12, 7), (14, 7)]);
    wire(&mut s, &[(12, 7), (12, 3), (14, 3)]);
    add_junction(&mut s, at(12, 7));
    wire(&mut s, &[(18, 3), (20, 3), (20, 8)]);
    wire(&mut s, &[(18, 8), (20, 8)]);
    wire(&mut s, &[(20, 8), (26, 8)]);
    add_junction(&mut s, at(20, 8));
    wire(&mut s, &[(30, 8), (36, 8)]);
    label(&mut s, 5, 7, "in");
    label(&mut s, 23, 8, "out");
    label(&mut s, 33, 8, "load");
    commands(&mut s, 4, 15, ".tran 10u 5m");
    s
}

/// Every example, by its file name.
pub fn all() -> [(&'static str, Schematic); 3] {
    [
        ("rc-lowpass.cir", rc_lowpass(Stage::Complete)),
        ("rectifier.cir", rectifier()),
        ("amplifier.cir", amplifier()),
    ]
}
