//! Symbols of the passive elements, the switches and ground.

use std::f32::consts::PI;

use super::Pen;

pub(super) fn resistor(pen: &Pen<'_>) {
    pen.line((-2.0, 0.0), (-1.2, 0.0));
    pen.polyline(&[
        (-1.2, 0.0),
        (-1.0, -0.5),
        (-0.6, 0.5),
        (-0.2, -0.5),
        (0.2, 0.5),
        (0.6, -0.5),
        (1.0, 0.5),
        (1.2, 0.0),
    ]);
    pen.line((1.2, 0.0), (2.0, 0.0));
}

pub(super) fn capacitor(pen: &Pen<'_>) {
    pen.line((-2.0, 0.0), (-0.25, 0.0));
    pen.line((-0.25, -0.8), (-0.25, 0.8));
    pen.line((0.25, -0.8), (0.25, 0.8));
    pen.line((0.25, 0.0), (2.0, 0.0));
}

pub(super) fn inductor(pen: &Pen<'_>) {
    pen.line((-2.0, 0.0), (-1.5, 0.0));
    for i in 0..3 {
        let x0 = -1.5 + i as f32;
        let arc: Vec<(f32, f32)> = (0..=10)
            .map(|k| {
                let a = PI * k as f32 / 10.0;
                (x0 + 0.5 - 0.5 * a.cos(), -0.5 * a.sin())
            })
            .collect();
        pen.polyline(&arc);
    }
    pen.line((1.5, 0.0), (2.0, 0.0));
}

/// The switched contact shared by both switches.
fn contact(pen: &Pen<'_>) {
    pen.line((-2.0, 0.0), (-0.9, 0.0));
    pen.circle((-0.9, 0.0), 0.12);
    pen.line((-0.8, -0.05), (0.9, -0.7));
    pen.circle((0.9, 0.0), 0.12);
    pen.line((0.9, 0.0), (2.0, 0.0));
}

pub(super) fn voltage_switch(pen: &Pen<'_>) {
    contact(pen);
    pen.line((-2.0, 2.0), (-0.6, 2.0));
    pen.line((0.6, 2.0), (2.0, 2.0));
    pen.polyline(&[
        (-0.6, 1.6),
        (0.6, 1.6),
        (0.6, 2.4),
        (-0.6, 2.4),
        (-0.6, 1.6),
    ]);
    pen.dashed((0.0, 1.6), (0.0, -0.35));
}

pub(super) fn current_switch(pen: &Pen<'_>) {
    contact(pen);
    // A small current arrow under the contact.
    pen.line((-0.5, 0.8), (0.5, 0.8));
    pen.polyline(&[(0.25, 0.6), (0.5, 0.8), (0.25, 1.0)]);
    pen.dashed((0.0, 0.8), (0.0, -0.35));
}

pub(super) fn ground(pen: &Pen<'_>) {
    pen.line((0.0, 0.0), (0.0, 0.6));
    pen.line((-0.7, 0.6), (0.7, 0.6));
    pen.line((-0.45, 0.9), (0.45, 0.9));
    pen.line((-0.2, 1.2), (0.2, 1.2));
}
