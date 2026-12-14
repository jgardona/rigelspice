//! The drawing of a symbol as lines, filled polygons and texts, in grid units.

use std::f32::consts::PI;

use super::{Align, Item, Point, Symbol, UNITS_PER_GRID};
use crate::painting::{Area, PaintPoint, geometry::flatten_arc};

/// The height of pin names, and of a text of size 100, in grid units.
pub const TEXT_HEIGHT: f32 = 0.6;
/// The bumps of a coil.
const COIL_TURNS: usize = 4;
/// The points of each bump of a coil.
const COIL_STEPS: usize = 12;
/// The peaks of a zigzag.
const PEAKS: usize = 6;

/// One drawing step.
#[derive(Clone, Debug, PartialEq)]
pub enum Primitive {
    /// A polyline.
    Line(Vec<(f32, f32)>),
    /// A filled convex polygon.
    Fill(Vec<(f32, f32)>),
    /// A line of text.
    Text {
        /// The anchor.
        at: (f32, f32),
        /// The text.
        text: String,
        /// The height in grid units.
        size: f32,
        /// The side of the anchor the text is on.
        align: Align,
    },
}

/// A point in grid units.
pub fn to_grid(p: Point) -> (f32, f32) {
    let unit = UNITS_PER_GRID as f32;
    (p.x as f32 / unit, p.y as f32 / unit)
}

/// The arc in the box from `a` to `b` as a polyline in grid units.
fn arc(a: Point, b: Point, start: i32, span: i32) -> Vec<(f32, f32)> {
    let area = Area::new(PaintPoint::new(a.x, a.y), PaintPoint::new(b.x, b.y));
    let unit = UNITS_PER_GRID as f32;
    flatten_arc(area, start, span)
        .into_iter()
        .map(|(x, y)| (x / unit, y / unit))
        .collect()
}

/// The frame of a coil or zigzag in the box from `a` to `b`: the start of its axis, the vector
/// along the whole axis and the vector from the axis to the side of the box, to the left of the
/// direction of travel. It runs from the end nearer `a` to the end nearer `b`.
fn axis(a: Point, b: Point) -> ((f32, f32), (f32, f32), (f32, f32)) {
    let (a, b) = (to_grid(a), to_grid(b));
    let (width, height) = (b.0 - a.0, b.1 - a.1);
    let (from, along) = if width.abs() >= height.abs() {
        ((a.0, (a.1 + b.1) / 2.0), (width, 0.0))
    } else {
        (((a.0 + b.0) / 2.0, a.1), (0.0, height))
    };
    let length = along.0.hypot(along.1).max(f32::EPSILON);
    let half = width.abs().min(height.abs()) / 2.0;
    // With y downwards, the left of (x, y) is (y, -x).
    let side = (along.1 / length * half, -along.0 / length * half);
    (from, along, side)
}

/// The point `t` of the way along the axis and `u` half widths to its side.
fn on_axis(frame: ((f32, f32), (f32, f32), (f32, f32)), t: f32, u: f32) -> (f32, f32) {
    let (from, along, side) = frame;
    (
        from.0 + along.0 * t + side.0 * u,
        from.1 + along.1 * t + side.1 * u,
    )
}

fn coil(a: Point, b: Point) -> Vec<(f32, f32)> {
    let frame = axis(a, b);
    let turns = COIL_TURNS as f32;
    let mut points = vec![on_axis(frame, 0.0, 0.0)];
    for turn in 0..COIL_TURNS {
        for step in 1..=COIL_STEPS {
            let angle = PI * step as f32 / COIL_STEPS as f32;
            let t = (turn as f32 + (1.0 - angle.cos()) / 2.0) / turns;
            points.push(on_axis(frame, t, angle.sin()));
        }
    }
    points
}

fn zigzag(a: Point, b: Point) -> Vec<(f32, f32)> {
    let frame = axis(a, b);
    let mut points = vec![on_axis(frame, 0.0, 0.0)];
    points.extend((0..PEAKS).map(|i| {
        let side = if i % 2 == 0 { 1.0 } else { -1.0 };
        on_axis(frame, (i as f32 + 0.5) / PEAKS as f32, side)
    }));
    points.push(on_axis(frame, 1.0, 0.0));
    points
}

fn outlined(mut points: Vec<(f32, f32)>, filled: bool) -> Vec<Primitive> {
    let mut out = Vec::new();
    if filled {
        out.push(Primitive::Fill(points.clone()));
    }
    if let Some(&first) = points.first() {
        points.push(first);
    }
    out.push(Primitive::Line(points));
    out
}

/// The drawing steps of `item`.
pub fn primitives(item: &Item) -> Vec<Primitive> {
    match item {
        Item::Line { a, b } => vec![Primitive::Line(vec![to_grid(*a), to_grid(*b)])],
        Item::Rect { a, b, filled } => {
            let (a, b) = (to_grid(*a), to_grid(*b));
            outlined(vec![a, (b.0, a.1), b, (a.0, b.1)], *filled)
        }
        Item::Ellipse { a, b, filled } => {
            let mut points = arc(*a, *b, 0, super::FULL_TURN);
            // The last point repeats the first one.
            points.pop();
            outlined(points, *filled)
        }
        Item::Arc { a, b, start, span } => vec![Primitive::Line(arc(*a, *b, *start, *span))],
        Item::Triangle { p, q, r, filled } => {
            outlined(vec![to_grid(*p), to_grid(*q), to_grid(*r)], *filled)
        }
        Item::Coil { a, b } => vec![Primitive::Line(coil(*a, *b))],
        Item::Zigzag { a, b } => vec![Primitive::Line(zigzag(*a, *b))],
        Item::Text {
            at,
            text,
            size,
            align,
        } => vec![Primitive::Text {
            at: to_grid(*at),
            text: text.clone(),
            size: TEXT_HEIGHT * f32::from(*size) / 100.0,
            align: *align,
        }],
    }
}

/// The two opposite corners around the drawing and the pins of `symbol`, or `None` when it is
/// empty.
pub fn bounds(symbol: &Symbol) -> Option<((f32, f32), (f32, f32))> {
    let mut points: Vec<(f32, f32)> = symbol.pins.iter().map(|p| to_grid(p.at)).collect();
    for item in &symbol.items {
        for primitive in primitives(item) {
            match primitive {
                Primitive::Line(p) | Primitive::Fill(p) => points.extend(p),
                Primitive::Text { at, size, .. } => {
                    points.push((at.0 - size / 2.0, at.1 - size / 2.0));
                    points.push((at.0 + size / 2.0, at.1 + size / 2.0));
                }
            }
        }
    }
    let first = *points.first()?;
    Some(points.iter().fold((first, first), |(low, high), p| {
        (
            (low.0.min(p.0), low.1.min(p.1)),
            (high.0.max(p.0), high.1.max(p.1)),
        )
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(x: i32, y: i32) -> Point {
        Point::new(x, y)
    }

    fn line(item: &Item) -> Vec<(f32, f32)> {
        match primitives(item).pop() {
            Some(Primitive::Line(points)) => points,
            other => panic!("no line: {other:?}"),
        }
    }

    fn near(a: (f32, f32), b: (f32, f32)) -> bool {
        (a.0 - b.0).abs() < 1e-4 && (a.1 - b.1).abs() < 1e-4
    }

    #[test]
    fn an_arc_runs_counterclockwise_on_screen() {
        // From the bottom of a circle about the origin to its top, as the AND gates have it.
        let points = line(&Item::Arc {
            a: p(-200, -200),
            b: p(200, 200),
            start: 270 * 16,
            span: 180 * 16,
        });
        assert!(near(points[0], (0.0, 2.0)));
        assert!(near(points[points.len() / 2], (2.0, 0.0)));
        assert!(near(points[points.len() - 1], (0.0, -2.0)));
    }

    #[test]
    fn a_coil_runs_along_the_long_side_and_bulges_left() {
        let points = line(&Item::Coil {
            a: p(0, -100),
            b: p(400, 100),
        });
        assert!(near(points[0], (0.0, 0.0)));
        assert!(near(points[points.len() - 1], (4.0, 0.0)));
        // Travelling to the right, the left is up.
        assert!(points.iter().all(|p| p.1 <= 1e-4));
        assert!(points.iter().any(|p| (p.1 + 1.0).abs() < 1e-4));
    }

    #[test]
    fn a_tall_zigzag_runs_down_between_the_short_sides() {
        let points = line(&Item::Zigzag {
            a: p(-100, 0),
            b: p(100, 600),
        });
        assert!(near(points[0], (0.0, 0.0)));
        assert!(near(points[1], (1.0, 0.5)));
        assert!(near(points[2], (-1.0, 1.5)));
        assert!(near(points[points.len() - 1], (0.0, 6.0)));
    }

    #[test]
    fn a_filled_rectangle_has_a_fill_and_a_closed_outline() {
        let steps = primitives(&Item::Rect {
            a: p(0, 0),
            b: p(100, 200),
            filled: true,
        });
        assert!(matches!(&steps[0], Primitive::Fill(f) if f.len() == 4));
        assert!(matches!(&steps[1], Primitive::Line(l) if l.len() == 5 && l[0] == l[4]));
    }

    #[test]
    fn bounds_include_pins() {
        let mut s = Symbol::new("s");
        assert_eq!(bounds(&s), None);
        s.items.push(Item::Line {
            a: p(0, 0),
            b: p(100, 0),
        });
        s.pins.push(super::super::Pin {
            at: p(-300, 200),
            ..super::super::Pin::default()
        });
        assert_eq!(bounds(&s), Some(((-3.0, 0.0), (1.0, 2.0))));
    }
}
