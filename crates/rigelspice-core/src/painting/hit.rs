//! Where shapes are: their bounds and whether a point touches them.
//!
//! Selection follows Qucs-S: an outline is hit near its line, a filled rectangle or ellipse also
//! inside, and texts and images anywhere in their box. Transparency never matters.

use super::geometry::{arrow_wings, flatten_arc};
use super::{Angle, Area, FULL_TURN, PaintPoint, Painting, PaintingId, Shape, Stroke, TextSize};

/// How close to a line a point must be, in drawing units, beyond half of the line width.
pub const TOLERANCE: f32 = 4.0;

/// Measures texts. The domain has no fonts, so the user interface provides them.
pub trait TextMetrics {
    /// The width and height in drawing units of `text`, as typed, at `size`, before rotation.
    fn text_size(&self, text: &str, size: TextSize) -> (f32, f32);
}

/// The smallest upright rectangle around something, in drawing units.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bounds {
    /// Smallest coordinates.
    pub min: (f32, f32),
    /// Greatest coordinates.
    pub max: (f32, f32),
}

impl Bounds {
    /// The bounds of some points; empty at the origin without any.
    fn around(points: &[(f32, f32)]) -> Self {
        let first = points.first().copied().unwrap_or_default();
        points.iter().fold(
            Self {
                min: first,
                max: first,
            },
            |b, &(x, y)| Self {
                min: (b.min.0.min(x), b.min.1.min(y)),
                max: (b.max.0.max(x), b.max.1.max(y)),
            },
        )
    }

    fn of_area(area: Area) -> Self {
        Self {
            min: area.min().to_f32(),
            max: area.max().to_f32(),
        }
    }
}

/// The offset from the anchor of a point `(u, v)` of a text turned counterclockwise by `angle`.
fn turn(angle: Angle, (u, v): (f32, f32)) -> (f32, f32) {
    let (sin, cos) = f32::from(angle.get()).to_radians().sin_cos();
    (u * cos + v * sin, -u * sin + v * cos)
}

/// The inverse of [`turn`].
fn unturn(angle: Angle, (x, y): (f32, f32)) -> (f32, f32) {
    let (sin, cos) = f32::from(angle.get()).to_radians().sin_cos();
    (x * cos - y * sin, x * sin + y * cos)
}

/// The points that bound a shape whose extent does not depend on fonts: the ends of a line, those
/// of an arrow with its wing tips, or two corners of an area. A text has only its anchor.
pub fn frame_points(shape: &Shape) -> Vec<(f32, f32)> {
    match shape {
        Shape::Line { a, b, .. } => vec![a.to_f32(), b.to_f32()],
        Shape::Arrow {
            a,
            b,
            head_length,
            head_width,
            ..
        } => {
            let [left, right] = arrow_wings(*a, *b, *head_length, *head_width);
            vec![a.to_f32(), b.to_f32(), left, right]
        }
        Shape::Rectangle { area, .. }
        | Shape::Ellipse { area, .. }
        | Shape::Arc { area, .. }
        | Shape::Image { area, .. } => vec![area.min().to_f32(), area.max().to_f32()],
        Shape::Text { at, .. } => vec![at.to_f32()],
    }
}

/// The bounds of a shape, without the line width.
pub fn bounds(shape: &Shape, metrics: &dyn TextMetrics) -> Bounds {
    let points = match shape {
        Shape::Text {
            at,
            text,
            size,
            angle,
            ..
        } => {
            let (w, h) = metrics.text_size(text, *size);
            let (x, y) = at.to_f32();
            [(0.0, 0.0), (w, 0.0), (w, h), (0.0, h)]
                .map(|corner| {
                    let (dx, dy) = turn(*angle, corner);
                    (x + dx, y + dy)
                })
                .to_vec()
        }
        other => frame_points(other),
    };
    Bounds::around(&points)
}

fn distance_to_segment(p: (f32, f32), a: (f32, f32), b: (f32, f32)) -> f32 {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let length_sq = dx * dx + dy * dy;
    let t = if length_sq > 0.0 {
        (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / length_sq).clamp(0.0, 1.0)
    } else {
        0.0
    };
    (p.0 - a.0 - t * dx).hypot(p.1 - a.1 - t * dy)
}

fn near_polyline(p: (f32, f32), points: &[(f32, f32)], within: f32) -> bool {
    points
        .windows(2)
        .any(|s| distance_to_segment(p, s[0], s[1]) <= within)
}

fn reach(stroke: Stroke) -> f32 {
    TOLERANCE + f32::from(stroke.width.get()) / 2.0
}

fn inside_box(p: (f32, f32), b: Bounds, grow: f32) -> bool {
    p.0 >= b.min.0 - grow && p.0 <= b.max.0 + grow && p.1 >= b.min.1 - grow && p.1 <= b.max.1 + grow
}

/// Whether the point, in drawing units, touches the shape.
pub fn hit(shape: &Shape, p: (f32, f32), metrics: &dyn TextMetrics) -> bool {
    let point = PaintPoint::to_f32;
    match shape {
        Shape::Line { a, b, stroke } => {
            distance_to_segment(p, point(*a), point(*b)) <= reach(*stroke)
        }
        Shape::Arrow {
            a,
            b,
            stroke,
            head_length,
            head_width,
            ..
        } => {
            let [left, right] = arrow_wings(*a, *b, *head_length, *head_width);
            let within = reach(*stroke);
            near_polyline(p, &[point(*a), point(*b)], within)
                || near_polyline(p, &[left, point(*b), right], within)
        }
        Shape::Rectangle { area, stroke, fill } => {
            let b = Bounds::of_area(*area);
            let within = reach(*stroke);
            if fill.covers() {
                return inside_box(p, b, within);
            }
            let outline = [b.min, (b.max.0, b.min.1), b.max, (b.min.0, b.max.1), b.min];
            near_polyline(p, &outline, within)
        }
        Shape::Ellipse { area, stroke, fill } => {
            let within = reach(*stroke);
            if fill.covers() {
                let (cx, cy) = area.center();
                let x = (p.0 - cx) / (area.width() as f32 / 2.0 + within);
                let y = (p.1 - cy) / (area.height() as f32 / 2.0 + within);
                if x * x + y * y <= 1.0 {
                    return true;
                }
            }
            near_polyline(p, &flatten_arc(*area, 0, FULL_TURN), within)
        }
        Shape::Arc {
            area,
            stroke,
            start,
            span,
        } => near_polyline(
            p,
            &flatten_arc(*area, i32::from(start.get()), i32::from(span.get())),
            reach(*stroke),
        ),
        Shape::Text {
            at,
            text,
            size,
            angle,
            ..
        } => {
            let (w, h) = metrics.text_size(text, *size);
            let (x, y) = at.to_f32();
            let (u, v) = unturn(*angle, (p.0 - x, p.1 - y));
            u >= 0.0 && u <= w && v >= 0.0 && v <= h
        }
        Shape::Image { area, .. } => inside_box(p, Bounds::of_area(*area), 0.0),
    }
}

/// The topmost painting at a point: the last one in drawing order.
pub fn painting_at(
    paintings: &[Painting],
    p: (f32, f32),
    metrics: &dyn TextMetrics,
) -> Option<PaintingId> {
    paintings
        .iter()
        .rev()
        .find(|painting| hit(&painting.shape, p, metrics))
        .map(|painting| painting.id)
}

#[cfg(test)]
mod tests {
    use super::super::{
        Alpha, ArcSpan, ArcStart, Fill, FillPattern, HeadSize, HeadStyle, Ink, Picture,
    };
    use super::*;
    use crate::geometry::Orientation;

    /// Every character is as wide as half the size, and a line as high as the size.
    struct FixedMetrics;

    impl TextMetrics for FixedMetrics {
        fn text_size(&self, text: &str, size: TextSize) -> (f32, f32) {
            let size = f32::from(size.get());
            (text.chars().count() as f32 * size / 2.0, size)
        }
    }

    fn p(x: i32, y: i32) -> PaintPoint {
        PaintPoint::new(x, y)
    }

    fn touches(shape: &Shape, x: f32, y: f32) -> bool {
        hit(shape, (x, y), &FixedMetrics)
    }

    fn area() -> Area {
        Area::new(p(0, 0), p(100, 60))
    }

    fn filled(pattern: FillPattern) -> Fill {
        Fill {
            enabled: true,
            pattern,
            ..Fill::default()
        }
    }

    #[test]
    fn a_line_is_hit_near_it_only() {
        let line = |width| Shape::Line {
            a: p(0, 0),
            b: p(100, 0),
            stroke: Stroke {
                width: super::super::LineWidth::new(width).unwrap(),
                ..Stroke::default()
            },
        };
        assert!(touches(&line(0), 50.0, 4.0));
        assert!(!touches(&line(0), 50.0, 5.0));
        assert!(touches(&line(20), 50.0, 14.0));
        assert!(!touches(&line(0), 110.0, 0.0));
    }

    #[test]
    fn an_arrow_is_hit_at_its_wings() {
        let arrow = Shape::Arrow {
            a: p(0, 0),
            b: p(100, 0),
            stroke: Stroke::default(),
            head_length: HeadSize::new(40).unwrap(),
            head_width: HeadSize::new(30).unwrap(),
            head_style: HeadStyle::TwoLines,
        };
        assert!(touches(&arrow, 60.0, 30.0));
        assert!(touches(&arrow, 60.0, -30.0));
        assert!(!touches(&arrow, 20.0, 30.0));
        let b = bounds(&arrow, &FixedMetrics);
        assert!((b.min.1 + 30.0).abs() < 1e-3 && (b.max.1 - 30.0).abs() < 1e-3);
    }

    #[test]
    fn outlines_are_hit_at_the_line_and_filled_shapes_inside() {
        for fill in [Fill::default(), filled(FillPattern::None)] {
            let rect = Shape::Rectangle {
                area: area(),
                stroke: Stroke::default(),
                fill,
            };
            assert!(touches(&rect, 0.0, 30.0) && touches(&rect, 102.0, 30.0));
            assert!(!touches(&rect, 50.0, 30.0), "{fill:?}");
            let ellipse = Shape::Ellipse {
                area: area(),
                stroke: Stroke::default(),
                fill,
            };
            assert!(touches(&ellipse, 100.0, 30.0) && touches(&ellipse, 50.0, 0.0));
            assert!(!touches(&ellipse, 50.0, 30.0), "{fill:?}");
            assert!(!touches(&ellipse, 2.0, 2.0), "a corner of the box");
        }
        let invisible = Stroke {
            ink: Ink {
                alpha: Alpha::new(0).unwrap(),
                ..Ink::default()
            },
            ..Stroke::default()
        };
        let mut fill = filled(FillPattern::Dense7);
        fill.ink.alpha = Alpha::new(0).unwrap();
        let rect = Shape::Rectangle {
            area: area(),
            stroke: invisible,
            fill,
        };
        assert!(touches(&rect, 50.0, 30.0), "transparency does not matter");
        let ellipse = Shape::Ellipse {
            area: area(),
            stroke: invisible,
            fill,
        };
        assert!(touches(&ellipse, 50.0, 30.0));
        assert!(!touches(&ellipse, 2.0, 2.0));
    }

    #[test]
    fn an_arc_is_hit_on_its_drawn_part() {
        let arc = |start, span| Shape::Arc {
            area: area(),
            stroke: Stroke::default(),
            start: ArcStart::new(start).unwrap(),
            span: ArcSpan::new(span).unwrap(),
        };
        // A quarter from the right end to the top.
        let upper_right = arc(0, 1440);
        assert!(touches(&upper_right, 100.0, 30.0) && touches(&upper_right, 50.0, 0.0));
        assert!(!touches(&upper_right, 50.0, 60.0) && !touches(&upper_right, 0.0, 30.0));
        // The same quarter drawn clockwise from the top.
        let clockwise = arc(1440, -1440);
        assert!(touches(&clockwise, 100.0, 30.0) && touches(&clockwise, 50.0, 0.0));
        assert!(!touches(&clockwise, 50.0, 60.0));
    }

    #[test]
    fn a_text_is_hit_inside_its_turned_box() {
        let text = |angle| Shape::Text {
            at: p(100, 100),
            text: "abcd".to_owned(),
            ink: Ink::default(),
            size: TextSize::new(10).unwrap(),
            angle: Angle::new(angle).unwrap(),
        };
        // 20 × 10 units.
        assert!(touches(&text(0), 115.0, 105.0));
        assert!(!touches(&text(0), 105.0, 90.0));
        // Turned counterclockwise it goes up from the anchor.
        assert!(touches(&text(90), 105.0, 85.0));
        assert!(!touches(&text(90), 115.0, 105.0));
        let b = bounds(&text(90), &FixedMetrics);
        assert!((b.min.0 - 100.0).abs() < 1e-3 && (b.min.1 - 80.0).abs() < 1e-3);
        assert!((b.max.0 - 110.0).abs() < 1e-3 && (b.max.1 - 100.0).abs() < 1e-3);
    }

    #[test]
    fn an_image_is_hit_anywhere_inside() {
        let image = Shape::Image {
            area: area(),
            picture: Picture::new(vec![1]).unwrap(),
            opacity: Alpha::new(0).unwrap(),
            keep_aspect: true,
            orientation: Orientation::default(),
        };
        assert!(touches(&image, 50.0, 30.0));
        assert!(!touches(&image, 101.0, 30.0));
    }

    #[test]
    fn the_last_painting_is_on_top() {
        let rect = |id| Painting {
            id: PaintingId(id),
            shape: Shape::Rectangle {
                area: area(),
                stroke: Stroke::default(),
                fill: filled(FillPattern::Solid),
            },
        };
        let paintings = [rect(1), rect(2)];
        assert_eq!(
            painting_at(&paintings, (50.0, 30.0), &FixedMetrics),
            Some(PaintingId(2))
        );
        assert_eq!(painting_at(&paintings, (500.0, 30.0), &FixedMetrics), None);
    }
}
