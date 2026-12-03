//! Symbols of the independent sources.
//!
//! The placement of the arrow, the waveform marks and the `PWL` lettering follows the symbols of
//! Qucs-S (GPL-2.0-or-later), rescaled to the RigelSpice grid and drawn with upright leads:
//!
//! - `qucs/components/ipulse.cpp`: copyright (C) 2004 by Michael Margraf, (C) 2015 by Vadim
//!   Kuznetsov;
//! - `qucs/components/irect.cpp`: copyright (C) 2004 by Michael Margraf, (C) 2015 by Mike
//!   Brinson;
//! - `qucs/spicecomponents/vPWL.cpp` and `iPWL.cpp`: copyright (C) 2007 by Gunther Kraut,
//!   (C) 2015 by Mike Brinson.
//!
//! The behavioral sources are original drawings.

use std::f32::consts::PI;

use super::{CIRCLE_RADIUS, Pen};

/// The vertical leads and circle shared by the sources.
fn body(pen: &Pen<'_>) {
    pen.line((0.0, -2.0), (0.0, -CIRCLE_RADIUS));
    pen.circle((0.0, 0.0), CIRCLE_RADIUS);
    pen.line((0.0, CIRCLE_RADIUS), (0.0, 2.0));
}

/// Plus toward the positive terminal and minus toward the negative one.
fn polarity(pen: &Pen<'_>) {
    pen.line((-0.25, -0.45), (0.25, -0.45));
    pen.line((0.0, -0.7), (0.0, -0.2));
    pen.line((-0.25, 0.45), (0.25, 0.45));
}

/// The direction of positive current: from the positive terminal through the source.
fn current_arrow(pen: &Pen<'_>) {
    pen.arrow((0.0, -0.6), (0.0, 0.6));
}

/// One period of a sine wave, `width` wide, starting at `x`.
fn sine(pen: &Pen<'_>, x: f32, width: f32, amplitude: f32) {
    let wave: Vec<(f32, f32)> = (0..=16)
        .map(|k| {
            let t = k as f32 / 16.0;
            (x + width * t, -amplitude * (2.0 * PI * t).sin())
        })
        .collect();
    pen.polyline(&wave);
}

/// A square wave beside the circle.
fn square_beside(pen: &Pen<'_>) {
    pen.polyline(&[
        (1.2, 0.4),
        (1.5, 0.4),
        (1.5, -0.4),
        (1.95, -0.4),
        (1.95, 0.4),
        (2.3, 0.4),
    ]);
}

/// The lettering that marks a piecewise-linear source.
fn pwl_beside(pen: &Pen<'_>) {
    pen.text((2.1, 0.0), 1.1, "PWL");
}

pub(super) fn dc_voltage(pen: &Pen<'_>) {
    body(pen);
    polarity(pen);
}

pub(super) fn ac_voltage(pen: &Pen<'_>) {
    body(pen);
    sine(pen, -0.55, 1.1, 0.3);
    pen.line((-0.15, -0.65), (0.15, -0.65));
    pen.line((0.0, -0.8), (0.0, -0.5));
}

pub(super) fn pulse_voltage(pen: &Pen<'_>) {
    dc_voltage(pen);
    square_beside(pen);
}

pub(super) fn pwl_voltage(pen: &Pen<'_>) {
    dc_voltage(pen);
    pwl_beside(pen);
}

pub(super) fn dc_current(pen: &Pen<'_>) {
    body(pen);
    current_arrow(pen);
}

pub(super) fn ac_current(pen: &Pen<'_>) {
    dc_current(pen);
    sine(pen, 1.2, 1.1, 0.4);
}

pub(super) fn pulse_current(pen: &Pen<'_>) {
    dc_current(pen);
    square_beside(pen);
}

pub(super) fn pwl_current(pen: &Pen<'_>) {
    dc_current(pen);
    pwl_beside(pen);
}

/// The lettering that marks a behavioral source.
fn behavioral_beside(pen: &Pen<'_>) {
    pen.text((1.55, 0.0), 1.3, "B");
}

pub(super) fn behavioral_voltage(pen: &Pen<'_>) {
    dc_voltage(pen);
    behavioral_beside(pen);
}

pub(super) fn behavioral_current(pen: &Pen<'_>) {
    dc_current(pen);
    behavioral_beside(pen);
}
