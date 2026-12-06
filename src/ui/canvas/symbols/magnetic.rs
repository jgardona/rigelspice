//! Symbols of the transformers, the mutual inductors, the JFETs and the transmission lines
//! (feature 024).
//!
//! The shapes follow the Qucs-S symbols of `transformer.cpp`, `symtrafo.cpp`, `mutual.cpp`,
//! `mutual2.cpp`, `jfet.cpp`, `tline.cpp` and `tline_4port.cpp` (Qucs-S, GPL-2.0-or-later,
//! copyright (C) 2003 by Michael Margraf), redrawn on the RigelSpice grid.

use std::f32::consts::PI;

use super::Pen;

/// A vertical coil at `x` from `y0` to `y1` with `bumps` turns that bulge toward `dir` (`-1.0`
/// left, `1.0` right).
fn coil(pen: &Pen<'_>, x: f32, y0: f32, y1: f32, bumps: u32, dir: f32) {
    let step = (y1 - y0) / bumps as f32;
    for i in 0..bumps {
        let top = y0 + step * i as f32;
        let arc: Vec<(f32, f32)> = (0..=10)
            .map(|k| {
                let t = k as f32 / 10.0;
                (x + dir * 0.5 * (PI * t).sin(), top + step * t)
            })
            .collect();
        pen.polyline(&arc);
    }
}

/// A winding between two terminals on one side: the leads reach the coil at `x`.
fn winding(pen: &Pen<'_>, side: f32, x: f32, terminal_top: f32, terminal_bottom: f32, bumps: u32) {
    let dir = if side < 0.0 { -1.0 } else { 1.0 };
    let span = bumps as f32 / 2.0;
    let (top, bottom) = (-span, span);
    let (top, bottom) = if (terminal_bottom - terminal_top).abs() < 2.0 * span {
        (top, bottom)
    } else {
        (
            (terminal_top + terminal_bottom) / 2.0 - span,
            (terminal_top + terminal_bottom) / 2.0 + span,
        )
    };
    pen.polyline(&[(side * 2.0, terminal_top), (x, terminal_top), (x, top)]);
    coil(pen, x, top, bottom, bumps, dir);
    pen.polyline(&[
        (x, bottom),
        (x, terminal_bottom),
        (side * 2.0, terminal_bottom),
    ]);
}

/// The two vertical core lines between the windings.
fn core(pen: &Pen<'_>, half: f32) {
    pen.line((-0.15, -half), (-0.15, half));
    pen.line((0.15, -half), (0.15, half));
}

/// A small dot beside the first terminal of a winding.
fn dot(pen: &Pen<'_>, at: (f32, f32)) {
    pen.circle(at, 0.1);
}

pub(super) fn transformer(pen: &Pen<'_>) {
    winding(pen, -1.0, -0.7, -2.0, 2.0, 3);
    winding(pen, 1.0, 0.7, -2.0, 2.0, 3);
    core(pen, 1.6);
    dot(pen, (-1.4, -1.4));
    dot(pen, (1.4, -1.4));
}

pub(super) fn symmetric_transformer(pen: &Pen<'_>) {
    winding(pen, 1.0, 0.7, -2.0, 2.0, 3);
    // The two secondary windings, upper then lower.
    winding(pen, -1.0, -0.7, -4.0, -1.0, 2);
    winding(pen, -1.0, -0.7, 1.0, 4.0, 2);
    core(pen, 3.6);
    dot(pen, (-1.4, -3.6));
    dot(pen, (-1.4, 1.4));
    dot(pen, (1.4, -1.4));
}

pub(super) fn mutual(pen: &Pen<'_>) {
    winding(pen, -1.0, -0.7, -2.0, 2.0, 3);
    winding(pen, 1.0, 0.7, -2.0, 2.0, 3);
    dot(pen, (-1.4, -1.4));
    dot(pen, (1.4, -1.4));
}

pub(super) fn mutual3(pen: &Pen<'_>) {
    winding(pen, 1.0, 0.7, -2.0, 2.0, 3);
    winding(pen, -1.0, -0.7, -4.0, -1.0, 2);
    winding(pen, -1.0, -0.7, 1.0, 4.0, 2);
    dot(pen, (-1.4, -3.6));
    dot(pen, (-1.4, 1.4));
    dot(pen, (1.4, -1.4));
}

/// A junction FET: the channel is a bar; the gate arrow points toward it for N and away for P.
pub(super) fn jfet(pen: &Pen<'_>, n_channel: bool) {
    pen.line((-2.0, 0.0), (-1.1, 0.0));
    pen.line((-0.35, -1.2), (-0.35, 1.2));
    pen.polyline(&[(-0.35, -1.0), (0.0, -1.0), (0.0, -2.0)]);
    pen.polyline(&[(-0.35, 1.0), (0.0, 1.0), (0.0, 2.0)]);
    if n_channel {
        pen.arrow((-1.1, 0.0), (-0.38, 0.0));
    } else {
        pen.arrow((-0.38, 0.0), (-1.1, 0.0));
    }
}

/// A transmission line with one conductor over the reference node.
pub(super) fn line(pen: &Pen<'_>) {
    pen.line((-2.0, 0.0), (-1.2, 0.0));
    pen.line((1.2, 0.0), (2.0, 0.0));
    pen.polyline(&[
        (-1.2, -0.55),
        (1.2, -0.55),
        (1.2, 0.55),
        (-1.2, 0.55),
        (-1.2, -0.55),
    ]);
    pen.line((-0.7, 0.0), (0.7, 0.0));
}

/// A transmission line with a signal and a return conductor at each end.
pub(super) fn line4(pen: &Pen<'_>) {
    pen.line((-2.0, -1.0), (-1.2, -1.0));
    pen.line((1.2, -1.0), (2.0, -1.0));
    pen.line((-2.0, 1.0), (-1.2, 1.0));
    pen.line((1.2, 1.0), (2.0, 1.0));
    pen.polyline(&[
        (-1.2, -1.5),
        (1.2, -1.5),
        (1.2, 1.5),
        (-1.2, 1.5),
        (-1.2, -1.5),
    ]);
    pen.line((-0.7, -1.0), (0.7, -1.0));
    pen.line((-0.7, 1.0), (0.7, 1.0));
}
