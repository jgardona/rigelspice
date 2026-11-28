//! Symbols of the diodes and transistors.
//!
//! The Zener and Schottky bars and the MOSFET follow the symbols of Qucs-S, translated from
//! `qucs/components/diode.cpp` and `qucs/components/mosfet.cpp` (Qucs-S, GPL-2.0-or-later,
//! copyright (C) 2003 by Michael Margraf) and rescaled to the RigelSpice grid.

use super::Pen;

/// The leads, anode triangle and cathode bar shared by the diodes.
fn diode_body(pen: &Pen<'_>) {
    pen.line((-2.0, 0.0), (-0.55, 0.0));
    pen.polyline(&[(-0.55, -0.75), (0.55, 0.0), (-0.55, 0.75), (-0.55, -0.75)]);
    pen.line((0.55, -0.75), (0.55, 0.75));
    pen.line((0.55, 0.0), (2.0, 0.0));
}

pub(super) fn diode(pen: &Pen<'_>) {
    diode_body(pen);
}

/// A diode whose bar is bent at one end.
pub(super) fn zener(pen: &Pen<'_>) {
    diode_body(pen);
    pen.line((0.55, 0.75), (0.05, 0.75));
}

/// A diode whose bar is hooked at both ends into an S shape.
pub(super) fn schottky(pen: &Pen<'_>) {
    diode_body(pen);
    pen.polyline(&[(0.55, -0.75), (1.0, -0.75), (1.0, -0.4)]);
    pen.polyline(&[(0.55, 0.75), (0.1, 0.75), (0.1, 0.4)]);
}

/// A diode with two arrows leaving it.
pub(super) fn led(pen: &Pen<'_>) {
    diode_body(pen);
    pen.arrow((-0.45, -0.8), (0.05, -1.4));
    pen.arrow((0.35, -0.7), (0.85, -1.3));
}

/// A bipolar transistor; the emitter arrow leaves the base for NPN and enters it for PNP.
pub(super) fn bjt(pen: &Pen<'_>, npn: bool) {
    pen.line((-2.0, 0.0), (-1.0, 0.0));
    pen.line((-1.0, -0.8), (-1.0, 0.8));
    pen.polyline(&[(-1.0, -0.35), (0.0, -1.0), (0.0, -2.0)]);
    pen.polyline(&[(-1.0, 0.35), (0.0, 1.0), (0.0, 2.0)]);
    if npn {
        pen.arrow((-1.0, 0.35), (-0.2, 0.87));
    } else {
        pen.arrow((0.0, 1.0), (-0.75, 0.51));
    }
}

/// An enhancement MOSFET: insulated gate, broken channel and a substrate arrow pointing toward
/// the channel for N and away from it for P. Without a bulk terminal the substrate is drawn tied
/// to the source.
pub(super) fn mosfet(pen: &Pen<'_>, n_channel: bool, bulk_exposed: bool) {
    pen.line((-2.0, 0.0), (-1.1, 0.0));
    pen.line((-1.1, -0.9), (-1.1, 0.9));
    pen.line((-0.75, -1.1), (-0.75, -0.55));
    pen.line((-0.75, -0.3), (-0.75, 0.3));
    pen.line((-0.75, 0.55), (-0.75, 1.1));
    pen.polyline(&[(-0.75, -0.85), (0.0, -0.85), (0.0, -2.0)]);
    pen.polyline(&[(-0.75, 0.85), (0.0, 0.85), (0.0, 2.0)]);
    pen.line((-0.75, 0.0), (0.0, 0.0));
    if bulk_exposed {
        pen.line((0.0, 0.0), (2.0, 0.0));
    } else {
        pen.line((0.0, 0.0), (0.0, 0.85));
    }
    if n_channel {
        pen.arrow((0.0, 0.0), (-0.72, 0.0));
    } else {
        pen.arrow((-0.75, 0.0), (-0.05, 0.0));
    }
}
