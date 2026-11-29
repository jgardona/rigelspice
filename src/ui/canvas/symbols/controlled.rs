//! Symbols of the controlled sources and the op-amp.
//!
//! The controlled sources follow the symbols of Qucs-S, translated from
//! `qucs/components/{vcvs,vccs,cccs,ccvs}.cpp` (Qucs-S, GPL-2.0-or-later, copyright (C) 2003 by
//! Michael Margraf) and rescaled to the RigelSpice grid: a box with the output circle on the
//! right and the control branch on the left, open for voltage control and unbroken for current
//! control.

use super::Pen;

/// The box, the output circle and the output leads shared by the controlled sources.
fn body(pen: &Pen<'_>) {
    pen.thin_polyline(&[
        (-1.67, -1.8),
        (1.67, -1.8),
        (1.67, 1.8),
        (-1.67, 1.8),
        (-1.67, -1.8),
    ]);
    pen.circle((0.73, 0.0), 0.73);
    pen.polyline(&[(2.0, -2.0), (0.73, -2.0), (0.73, -0.73)]);
    pen.polyline(&[(0.73, 0.73), (0.73, 2.0), (2.0, 2.0)]);
}

/// An open control branch: the arrow spans the voltage between the two control pins.
fn voltage_control(pen: &Pen<'_>) {
    pen.polyline(&[(-2.0, -2.0), (-0.8, -2.0), (-0.8, -1.53)]);
    pen.polyline(&[(-0.8, 1.53), (-0.8, 2.0), (-2.0, 2.0)]);
    pen.arrow((-0.8, -0.95), (-0.8, 0.95));
    pen.line((-1.45, -1.2), (-1.05, -1.2));
    pen.line((-1.25, -1.4), (-1.25, -1.0));
}

/// An unbroken control branch: the arrow shows the current from the first pin to the second.
fn current_control(pen: &Pen<'_>) {
    pen.polyline(&[(-2.0, -2.0), (-0.8, -2.0), (-0.8, 2.0), (-2.0, 2.0)]);
    pen.arrow((-0.8, 0.4), (-0.8, 1.35));
}

/// Plus toward the first output pin and minus toward the second.
fn voltage_output(pen: &Pen<'_>) {
    pen.line((1.1, -1.2), (1.5, -1.2));
    pen.line((1.3, -1.4), (1.3, -1.0));
    pen.line((1.1, 1.2), (1.5, 1.2));
}

/// The direction of positive output current, from the first output pin through the source.
fn current_output(pen: &Pen<'_>) {
    pen.arrow((0.73, -0.5), (0.73, 0.5));
}

pub(super) fn vcvs(pen: &Pen<'_>) {
    body(pen);
    voltage_control(pen);
    voltage_output(pen);
}

pub(super) fn vccs(pen: &Pen<'_>) {
    body(pen);
    voltage_control(pen);
    current_output(pen);
}

pub(super) fn cccs(pen: &Pen<'_>) {
    body(pen);
    current_control(pen);
    current_output(pen);
}

pub(super) fn ccvs(pen: &Pen<'_>) {
    body(pen);
    current_control(pen);
    voltage_output(pen);
}

/// The supply leads of an op-amp with a library part: from its terminals to the triangle.
pub(super) fn op_amp_supplies(pen: &Pen<'_>) {
    // The triangle crosses the vertical axis at this distance from the origin.
    let edge = 1.7 - 1.7 * 1.2 / 2.5;
    pen.line((0.0, -2.0), (0.0, -edge));
    pen.line((0.0, edge), (0.0, 2.0));
}

/// A triangle with the inverting input at the top.
pub(super) fn op_amp(pen: &Pen<'_>) {
    pen.polyline(&[(-1.2, -1.7), (1.3, 0.0), (-1.2, 1.7), (-1.2, -1.7)]);
    pen.line((-2.0, -1.0), (-1.2, -1.0));
    pen.line((-2.0, 1.0), (-1.2, 1.0));
    pen.line((1.3, 0.0), (2.0, 0.0));
    pen.line((-0.95, -0.85), (-0.45, -0.85));
    pen.line((-0.95, 0.85), (-0.45, 0.85));
    pen.line((-0.7, 0.6), (-0.7, 1.1));
}
