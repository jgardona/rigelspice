//! Moving, turning, mirroring and resizing shapes, and the points that drawing and hit testing
//! share.
//!
//! Qucs-S (`paintings/*.cpp`) turns and mirrors a painting about its own center. Here rotation is
//! clockwise, as for components, and the turned box is placed on whole grid steps, so that
//! repeated turns never drift.

use std::f32::consts::TAU;

use super::{
    Angle, ArcStart, Area, FULL_TURN, HeadSize, MAX_COORDINATE, MAX_IMAGE_SIDE, PaintPoint, Shape,
    UNITS_PER_GRID,
};

/// Segments used for a full turn of a flattened arc or ellipse.
const SEGMENTS_PER_TURN: f32 = 96.0;

/// A point that can be dragged to resize a shape.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Handle {
    /// The start of a line or the tail of an arrow.
    Start,
    /// The end of a line or the tip of an arrow.
    End,
    /// The top-left corner.
    TopLeft,
    /// The top-right corner.
    TopRight,
    /// The bottom-right corner.
    BottomRight,
    /// The bottom-left corner.
    BottomLeft,
}

/// Moves a shape by `delta`. The movement stops where a point would leave the allowed range.
pub fn translated(shape: &Shape, delta: PaintPoint) -> Shape {
    let (low, high) = extremes(shape);
    let limit = |d: i32, low: i32, high: i32| {
        let least = (-MAX_COORDINATE).saturating_sub(low).min(0);
        let most = MAX_COORDINATE.saturating_sub(high).max(0);
        d.clamp(least, most)
    };
    let delta = PaintPoint::new(limit(delta.x, low.x, high.x), limit(delta.y, low.y, high.y));
    let mut out = shape.clone();
    match &mut out {
        Shape::Line { a, b, .. } | Shape::Arrow { a, b, .. } => {
            *a = *a + delta;
            *b = *b + delta;
        }
        Shape::Rectangle { area, .. }
        | Shape::Ellipse { area, .. }
        | Shape::Arc { area, .. }
        | Shape::Image { area, .. } => {
            *area = Area::new(area.min() + delta, area.max() + delta);
        }
        Shape::Text { at, .. } => *at = *at + delta,
    }
    out
}

/// The smallest and greatest coordinates of the stored points.
fn extremes(shape: &Shape) -> (PaintPoint, PaintPoint) {
    let area = match shape {
        Shape::Line { a, b, .. } | Shape::Arrow { a, b, .. } => Area::new(*a, *b),
        Shape::Rectangle { area, .. }
        | Shape::Ellipse { area, .. }
        | Shape::Arc { area, .. }
        | Shape::Image { area, .. } => *area,
        Shape::Text { at, .. } => Area::new(*at, *at),
    };
    (area.min(), area.max())
}

/// How far the corner of a box moves when the box turns by a quarter: half of the difference of
/// its sides, in whole grid steps, towards zero. Turning back moves it by the opposite amount.
fn turn_shift(area: Area) -> PaintPoint {
    let s = (area.width().saturating_sub(area.height()) / (2 * UNITS_PER_GRID)) * UNITS_PER_GRID;
    PaintPoint::new(s, -s)
}

/// The box after a quarter turn.
fn turned_area(area: Area) -> Area {
    let min = area.min() + turn_shift(area);
    Area::new(min, min + PaintPoint::new(area.height(), area.width()))
}

/// Turns a shape 90° clockwise about its own box; a text turns about its anchor.
pub fn rotated(shape: &Shape) -> Shape {
    let mut out = shape.clone();
    match &mut out {
        Shape::Line { a, b, .. } | Shape::Arrow { a, b, .. } => {
            let old = Area::new(*a, *b);
            let new = turned_area(old);
            let turn = |p: PaintPoint| {
                let offset = p - old.min();
                new.min() + PaintPoint::new(old.height() - offset.y, offset.x)
            };
            *a = turn(*a);
            *b = turn(*b);
        }
        Shape::Rectangle { area, .. } | Shape::Ellipse { area, .. } => *area = turned_area(*area),
        Shape::Arc { area, start, .. } => {
            *area = turned_area(*area);
            *start = ArcStart::wrapping(i64::from(start.get()) - i64::from(FULL_TURN / 4));
        }
        Shape::Text { angle, .. } => *angle = Angle::wrapping(i64::from(angle.get()) + 270),
        Shape::Image {
            area, orientation, ..
        } => {
            *area = turned_area(*area);
            *orientation = orientation.rotated();
        }
    }
    out
}

/// Mirrors a shape horizontally about the middle of its own box. Text stays as it is, so that it
/// remains readable.
pub fn mirrored(shape: &Shape) -> Shape {
    let mut out = shape.clone();
    match &mut out {
        Shape::Line { a, b, .. } | Shape::Arrow { a, b, .. } => std::mem::swap(&mut a.x, &mut b.x),
        Shape::Rectangle { .. } | Shape::Ellipse { .. } | Shape::Text { .. } => {}
        Shape::Arc { start, span, .. } => {
            *start = ArcStart::wrapping(
                i64::from(FULL_TURN / 2) - i64::from(start.get()) - i64::from(span.get()),
            );
        }
        Shape::Image { orientation, .. } => *orientation = orientation.mirrored_on_screen(),
    }
    out
}

/// The corners of an area with the handle of each.
fn corners(area: Area) -> [(Handle, PaintPoint); 4] {
    let (min, max) = (area.min(), area.max());
    [
        (Handle::TopLeft, min),
        (Handle::TopRight, PaintPoint::new(max.x, min.y)),
        (Handle::BottomRight, max),
        (Handle::BottomLeft, PaintPoint::new(min.x, max.y)),
    ]
}

/// The handles of a shape: two ends, four corners, or none for a text.
pub fn handles(shape: &Shape) -> Vec<(Handle, PaintPoint)> {
    match shape {
        Shape::Line { a, b, .. } | Shape::Arrow { a, b, .. } => {
            vec![(Handle::Start, *a), (Handle::End, *b)]
        }
        Shape::Rectangle { area, .. }
        | Shape::Ellipse { area, .. }
        | Shape::Arc { area, .. }
        | Shape::Image { area, .. } => corners(*area).to_vec(),
        Shape::Text { .. } => Vec::new(),
    }
}

/// The area after the corner `handle` of `area` is dragged to `to`.
fn dragged_corner(area: Area, handle: Handle, to: PaintPoint) -> Option<Area> {
    let opposite = match handle {
        Handle::TopLeft => Handle::BottomRight,
        Handle::TopRight => Handle::BottomLeft,
        Handle::BottomRight => Handle::TopLeft,
        Handle::BottomLeft => Handle::TopRight,
        Handle::Start | Handle::End => return None,
    };
    let fixed = corners(area)
        .into_iter()
        .find_map(|(h, p)| (h == opposite).then_some(p))?;
    Some(Area::new(fixed, to))
}

/// Like [`dragged_corner`], keeping the ratio of the sides: the pointer gives the width.
fn dragged_corner_keeping_ratio(area: Area, handle: Handle, to: PaintPoint) -> Option<Area> {
    let spanned = dragged_corner(area, handle, to)?;
    // The fixed corner is the corner of the spanned area that is not the pointer.
    let fixed = PaintPoint::new(
        spanned.min().x + spanned.max().x - to.x,
        spanned.min().y + spanned.max().y - to.y,
    );
    let width = spanned.width().min(MAX_IMAGE_SIDE);
    if width == 0 || area.width() <= 0 {
        return None;
    }
    let ratio = f64::from(area.height()) / f64::from(area.width());
    let height = ((f64::from(width) * ratio).round() as i32).clamp(1, MAX_IMAGE_SIDE);
    let leftwards = to.x < fixed.x;
    let upwards = match to.y.cmp(&fixed.y) {
        std::cmp::Ordering::Less => true,
        std::cmp::Ordering::Greater => false,
        std::cmp::Ordering::Equal => matches!(handle, Handle::TopLeft | Handle::TopRight),
    };
    let corner = fixed
        + PaintPoint::new(
            if leftwards { -width } else { width },
            if upwards { -height } else { height },
        );
    Some(Area::new(fixed, corner))
}

/// The shape after `handle` is dragged to `to`. `original` is the shape as it was when the drag
/// began, so that dragging past the opposite corner and back loses nothing. Returns `None` when
/// the result would not be a valid shape, or when the shape has no such handle.
pub fn resized(original: &Shape, handle: Handle, to: PaintPoint) -> Option<Shape> {
    let mut out = original.clone();
    match &mut out {
        Shape::Line { a, b, .. } | Shape::Arrow { a, b, .. } => match handle {
            Handle::Start => *a = to,
            Handle::End => *b = to,
            _ => return None,
        },
        Shape::Rectangle { area, .. } | Shape::Ellipse { area, .. } | Shape::Arc { area, .. } => {
            *area = dragged_corner(*area, handle, to)?;
        }
        Shape::Image {
            area, keep_aspect, ..
        } => {
            *area = if *keep_aspect {
                dragged_corner_keeping_ratio(*area, handle, to)?
            } else {
                dragged_corner(*area, handle, to)?
            };
        }
        Shape::Text { .. } => return None,
    }
    out.validate().ok().map(|()| out)
}

/// The two wing tips of an arrow from `a` to `b` (`paintings/arrow.cpp`).
pub fn arrow_wings(
    a: PaintPoint,
    b: PaintPoint,
    head_length: HeadSize,
    head_width: HeadSize,
) -> [(f32, f32); 2] {
    let (length, width) = (f32::from(head_length.get()), f32::from(head_width.get()));
    let half_angle = width.atan2(length);
    let wing = length.hypot(width);
    let shaft = ((b.y - a.y) as f32).atan2((b.x - a.x) as f32);
    [shaft + half_angle, shaft - half_angle].map(|angle| {
        (
            b.x as f32 - wing * angle.cos(),
            b.y as f32 - wing * angle.sin(),
        )
    })
}

/// An arc angle in sixteenths of a degree as radians.
pub fn radians(sixteenths: i32) -> f32 {
    sixteenths as f32 / FULL_TURN as f32 * TAU
}

/// The point of the ellipse in `area` at the parameter `angle`, in radians counterclockwise from
/// the positive x axis, as Qt draws arcs.
pub fn arc_point(area: Area, angle: f32) -> (f32, f32) {
    let (cx, cy) = area.center();
    let (rx, ry) = (area.width() as f32 / 2.0, area.height() as f32 / 2.0);
    (cx + rx * angle.cos(), cy - ry * angle.sin())
}

/// The arc from `start` going `span`, both in sixteenths of a degree, as a polyline with its two
/// ends.
pub fn flatten_arc(area: Area, start: i32, span: i32) -> Vec<(f32, f32)> {
    let turns = span.unsigned_abs() as f32 / FULL_TURN as f32;
    let segments = (turns * SEGMENTS_PER_TURN).ceil().max(1.0) as u32;
    (0..=segments)
        .map(|i| {
            let t = i as f32 / segments as f32;
            arc_point(area, radians(start) + t * radians(span))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::super::{Alpha, ArcSpan, Fill, HeadStyle, Ink, Picture, Stroke, TextSize};
    use super::*;
    use crate::geometry::Orientation;

    fn p(x: i32, y: i32) -> PaintPoint {
        PaintPoint::new(x, y)
    }

    fn line(a: PaintPoint, b: PaintPoint) -> Shape {
        Shape::Line {
            a,
            b,
            stroke: Stroke::default(),
        }
    }

    fn rect(a: PaintPoint, b: PaintPoint) -> Shape {
        Shape::Rectangle {
            area: Area::new(a, b),
            stroke: Stroke::default(),
            fill: Fill::default(),
        }
    }

    fn arc(start: i64, span: i64) -> Shape {
        Shape::Arc {
            area: Area::new(p(0, 0), p(60, 30)),
            stroke: Stroke::default(),
            start: ArcStart::new(start).unwrap(),
            span: ArcSpan::new(span).unwrap(),
        }
    }

    fn image(b: PaintPoint, keep_aspect: bool) -> Shape {
        Shape::Image {
            area: Area::new(p(0, 0), b),
            picture: Picture::new(vec![1]).unwrap(),
            opacity: Alpha::default(),
            keep_aspect,
            orientation: Orientation::default(),
        }
    }

    /// One of every kind, with sides whose difference is odd in grid steps and in units.
    fn samples() -> Vec<Shape> {
        vec![
            line(p(10, 20), p(70, 30)),
            line(p(0, 0), p(0, 50)),
            Shape::Arrow {
                a: p(40, 0),
                b: p(0, 30),
                stroke: Stroke::default(),
                head_length: HeadSize::DEFAULT_LENGTH,
                head_width: HeadSize::DEFAULT_WIDTH,
                head_style: HeadStyle::TwoLines,
            },
            rect(p(0, 0), p(40, 10)),
            rect(p(-30, 5), p(4, 38)),
            Shape::Ellipse {
                area: Area::new(p(10, 10), p(20, 70)),
                stroke: Stroke::default(),
                fill: Fill::default(),
            },
            arc(100, 2000),
            arc(5000, -3000),
            Shape::Text {
                at: p(10, 10),
                text: "a".to_owned(),
                ink: Ink::default(),
                size: TextSize::default(),
                angle: Angle::new(45).unwrap(),
            },
            image(p(321, 200), true),
        ]
    }

    fn times(shape: &Shape, n: usize, f: impl Fn(&Shape) -> Shape) -> Shape {
        (0..n).fold(shape.clone(), |s, _| f(&s))
    }

    #[test]
    fn turns_and_mirrors_restore_every_shape() {
        for shape in samples() {
            // Two turns of a text change its angle by 180°, so it needs four.
            if !matches!(
                shape,
                Shape::Text { .. } | Shape::Arc { .. } | Shape::Image { .. }
            ) {
                let twice = times(&shape, 2, rotated);
                let (a, b) = (extremes(&twice), extremes(&shape));
                assert_eq!(a, b, "{shape:?}");
            }
            assert_eq!(times(&shape, 4, rotated), shape, "{shape:?}");
            assert_eq!(times(&shape, 2, mirrored), shape, "{shape:?}");
        }
    }

    #[test]
    fn a_turned_box_swaps_its_sides_and_stays_on_the_grid() {
        let turned = rotated(&rect(p(0, 0), p(40, 10)));
        // s = ((40 − 10) / 20) · 10 = 10.
        assert_eq!(turned, rect(p(10, -10), p(20, 30)));
        for shape in samples() {
            let on_grid = |s: &Shape| {
                handles(s)
                    .iter()
                    .all(|(_, p)| p.x % UNITS_PER_GRID == 0 && p.y % UNITS_PER_GRID == 0)
            };
            if on_grid(&shape) {
                assert!(on_grid(&rotated(&shape)), "{shape:?}");
            }
        }
    }

    #[test]
    fn a_line_turns_clockwise() {
        // A line to the right points down after a clockwise turn.
        let turned = rotated(&line(p(0, 0), p(40, 0)));
        assert_eq!(turned, line(p(20, -20), p(20, 20)));
        let mirrored = mirrored(&line(p(0, 0), p(40, 10)));
        assert_eq!(mirrored, line(p(40, 0), p(0, 10)));
    }

    fn covered(shape: &Shape) -> Vec<i32> {
        let Shape::Arc { start, span, .. } = shape else {
            panic!("an arc");
        };
        let (start, span) = (i32::from(start.get()), i32::from(span.get()));
        let (from, to) = (start.min(start + span), start.max(start + span));
        (from..to).step_by(100).collect()
    }

    fn contains(shape: &Shape, angle: i32) -> bool {
        let Shape::Arc { start, span, .. } = shape else {
            panic!("an arc");
        };
        let (start, span) = (i32::from(start.get()), i32::from(span.get()));
        let offset = (angle - start).rem_euclid(FULL_TURN);
        if span > 0 {
            offset <= span
        } else {
            offset == 0 || offset - FULL_TURN >= span
        }
    }

    #[test]
    fn mirrored_and_turned_arcs_cover_the_matching_angles() {
        for shape in [arc(100, 2000), arc(5000, -3000)] {
            for angle in covered(&shape) {
                assert!(contains(&mirrored(&shape), FULL_TURN / 2 - angle));
                // Clockwise on screen lowers a counterclockwise angle.
                assert!(contains(&rotated(&shape), angle - FULL_TURN / 4));
            }
        }
    }

    #[test]
    fn a_turned_text_and_image_follow_the_command() {
        let text = samples()
            .into_iter()
            .find(|s| matches!(s, Shape::Text { .. }))
            .unwrap();
        let Shape::Text { angle, at, .. } = rotated(&text) else {
            panic!("a text");
        };
        assert_eq!((angle.get(), at), (315, p(10, 10)));
        assert_eq!(mirrored(&text), text);
        let Shape::Image { orientation, .. } = rotated(&image(p(40, 20), true)) else {
            panic!("an image");
        };
        assert_eq!(orientation, Orientation::default().rotated());
    }

    #[test]
    fn translation_moves_every_point_and_stops_at_the_limit() {
        for shape in samples() {
            let moved = translated(&shape, p(30, -20));
            assert_eq!(translated(&moved, p(-30, 20)), shape);
            let far = translated(&shape, p(i32::MAX, i32::MIN));
            assert!(far.validate().is_ok(), "{far:?}");
        }
    }

    #[test]
    fn handles_depend_on_the_shape() {
        let count = |s: &Shape| handles(s).len();
        let counts: Vec<usize> = samples().iter().map(count).collect();
        assert_eq!(counts, [2, 2, 2, 4, 4, 4, 4, 4, 0, 4]);
    }

    #[test]
    fn dragging_an_end_moves_only_that_end() {
        let shape = line(p(0, 0), p(40, 0));
        assert_eq!(
            resized(&shape, Handle::Start, p(0, 20)),
            Some(line(p(0, 20), p(40, 0)))
        );
        assert_eq!(
            resized(&shape, Handle::End, p(10, 10)),
            Some(line(p(0, 0), p(10, 10)))
        );
        assert_eq!(resized(&shape, Handle::End, p(0, 0)), None);
        assert_eq!(resized(&shape, Handle::TopLeft, p(1, 1)), None);
    }

    #[test]
    fn dragging_a_corner_keeps_the_opposite_one() {
        let shape = rect(p(0, 0), p(40, 20));
        let drag = |h, to| resized(&shape, h, to);
        assert_eq!(
            drag(Handle::TopLeft, p(-10, -10)),
            Some(rect(p(-10, -10), p(40, 20)))
        );
        assert_eq!(
            drag(Handle::TopRight, p(50, 10)),
            Some(rect(p(0, 10), p(50, 20)))
        );
        assert_eq!(
            drag(Handle::BottomLeft, p(10, 40)),
            Some(rect(p(10, 0), p(40, 40)))
        );
        // Past the opposite corner, the area spanned by both.
        assert_eq!(
            drag(Handle::BottomRight, p(-30, -10)),
            Some(rect(p(-30, -10), p(0, 0)))
        );
        assert_eq!(drag(Handle::BottomRight, p(0, 0)), None);
        assert_eq!(resized(&arc(0, 16), Handle::BottomRight, p(60, 0)), None);
    }

    #[test]
    fn an_image_keeps_its_ratio_when_set() {
        let area = |s: Option<Shape>| match s {
            Some(Shape::Image { area, .. }) => area,
            other => panic!("an image, not {other:?}"),
        };
        let keep = image(p(40, 20), true);
        assert_eq!(
            area(resized(&keep, Handle::BottomRight, p(80, 70))),
            Area::new(p(0, 0), p(80, 40))
        );
        assert_eq!(
            area(resized(&keep, Handle::TopLeft, p(20, 0))),
            Area::new(p(20, 10), p(40, 20))
        );
        // Past the opposite corner, upwards and leftwards of the fixed corner.
        assert_eq!(
            area(resized(&keep, Handle::BottomRight, p(-20, -90))),
            Area::new(p(-20, -10), p(0, 0))
        );
        assert_eq!(resized(&keep, Handle::BottomRight, p(0, 30)), None);
        let free = image(p(40, 20), false);
        assert_eq!(
            area(resized(&free, Handle::BottomRight, p(80, 70))),
            Area::new(p(0, 0), p(80, 70))
        );
    }

    #[test]
    fn arrow_wings_are_behind_the_tip() {
        // A shaft to the right: the wings are the head length back and the head width aside
        // (paintings/arrow.cpp).
        let [left, right] = arrow_wings(
            p(0, 0),
            p(100, 0),
            HeadSize::DEFAULT_LENGTH,
            HeadSize::DEFAULT_WIDTH,
        );
        for (wing, y) in [(left, -8.0), (right, 8.0)] {
            assert!(
                (wing.0 - 80.0).abs() < 1e-3 && (wing.1 - y).abs() < 1e-3,
                "{wing:?}"
            );
        }
    }

    #[test]
    fn arcs_go_counterclockwise_for_a_positive_span() {
        let area = Area::new(p(0, 0), p(60, 40));
        let quarter = flatten_arc(area, 0, FULL_TURN / 4);
        let near = |a: (f32, f32), b: (f32, f32)| (a.0 - b.0).hypot(a.1 - b.1) < 1e-3;
        assert!(near(quarter[0], (60.0, 20.0)));
        assert!(near(*quarter.last().unwrap(), (30.0, 0.0)));
        let clockwise = flatten_arc(area, 0, -FULL_TURN / 4);
        assert!(near(*clockwise.last().unwrap(), (30.0, 40.0)));
        assert!(flatten_arc(area, 0, FULL_TURN).len() > 64);
    }
}
