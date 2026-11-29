//! Placing a painting with the pointer: a state machine that each click advances, as the
//! `MousePressing` and `MouseMoving` functions of the Qucs-S paintings do.

use std::f32::consts::TAU;

use super::geometry::arc_point;
use super::{
    ArcSpan, ArcStart, Area, FULL_TURN, Fill, HeadSize, HeadStyle, PaintPoint, Shape, Stroke,
};

/// Half of the side of the mark that shows where an arc starts, in drawing units.
const MARK: i32 = 3;

/// A painting that can be placed. The order is that of the panel.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PaintingTool {
    /// A straight line.
    Line,
    /// A line with a head.
    Arrow,
    /// Text.
    Text,
    /// An outline ellipse.
    Ellipse,
    /// A filled ellipse.
    FilledEllipse,
    /// An outline rectangle.
    Rectangle,
    /// A filled rectangle.
    FilledRectangle,
    /// A part of the outline of an ellipse.
    Arc,
    /// A picture.
    Image,
}

impl PaintingTool {
    /// Every tool, in panel order.
    pub const ALL: [PaintingTool; 9] = [
        PaintingTool::Line,
        PaintingTool::Arrow,
        PaintingTool::Text,
        PaintingTool::Ellipse,
        PaintingTool::FilledEllipse,
        PaintingTool::Rectangle,
        PaintingTool::FilledRectangle,
        PaintingTool::Arc,
        PaintingTool::Image,
    ];

    /// The name Qucs-S gives the painting.
    pub fn name(self) -> &'static str {
        match self {
            PaintingTool::Line => "Line",
            PaintingTool::Arrow => "Arrow",
            PaintingTool::Text => "Text",
            PaintingTool::Ellipse => "Ellipse",
            PaintingTool::FilledEllipse => "filled Ellipse",
            PaintingTool::Rectangle => "Rectangle",
            PaintingTool::FilledRectangle => "filled Rectangle",
            PaintingTool::Arc => "Elliptic Arc",
            PaintingTool::Image => "Image",
        }
    }

    /// The shape with default appearance from the first point to the second, when it is valid;
    /// `None` also for the tools that are not placed with two points.
    fn two_point(self, a: PaintPoint, b: PaintPoint) -> Option<Shape> {
        if a == b {
            return None;
        }
        let stroke = Stroke::default();
        let area = Area::new(a, b);
        let fill = |enabled| Fill {
            enabled,
            ..Fill::default()
        };
        let shape = match self {
            PaintingTool::Line => Shape::Line { a, b, stroke },
            PaintingTool::Arrow => Shape::Arrow {
                a,
                b,
                stroke,
                head_length: HeadSize::DEFAULT_LENGTH,
                head_width: HeadSize::DEFAULT_WIDTH,
                head_style: HeadStyle::TwoLines,
            },
            PaintingTool::Ellipse | PaintingTool::FilledEllipse => Shape::Ellipse {
                area,
                stroke,
                fill: fill(self == PaintingTool::FilledEllipse),
            },
            PaintingTool::Rectangle | PaintingTool::FilledRectangle => Shape::Rectangle {
                area,
                stroke,
                fill: fill(self == PaintingTool::FilledRectangle),
            },
            PaintingTool::Text | PaintingTool::Arc | PaintingTool::Image => return None,
        };
        shape.validate().ok().map(|()| shape)
    }
}

/// How far the placement has got.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Stage {
    #[default]
    Idle,
    /// The first point is set.
    First(PaintPoint),
    /// The ellipse of an arc is set.
    Bounds(Area),
    /// The ellipse of an arc and where the arc starts, in sixteenths of a degree.
    Started(Area, i32),
}

/// The direction from the center of `area` to the pointer, in sixteenths of a degree
/// counterclockwise from the positive x axis, from −180° to 180° (`paintings/ellipsearc.cpp`).
fn direction(area: Area, pointer: (f32, f32)) -> i32 {
    let (cx, cy) = area.center();
    let angle = (cy - pointer.1).atan2(pointer.0 - cx);
    // At most half a turn either way.
    (angle / TAU * FULL_TURN as f32).round() as i32
}

/// The arc from `start` to the direction of the pointer, when it covers something.
fn arc(area: Area, start: i32, pointer: (f32, f32)) -> Option<Shape> {
    let span = ArcSpan::new(i64::from(direction(area, pointer) - start)).ok()?;
    Some(Shape::Arc {
        area,
        stroke: Stroke::default(),
        start: ArcStart::wrapping(start.into()),
        span,
    })
}

/// The outline of the whole ellipse in `area`.
fn outline(area: Area) -> Shape {
    Shape::Ellipse {
        area,
        stroke: Stroke::default(),
        fill: Fill::default(),
    }
}

/// What a click led to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Step {
    /// More clicks are needed, or the click was ignored.
    Continue,
    /// A painting is complete, and the tool is ready for the next one.
    Finished(Shape),
    /// The painting goes at this point once a dialog has described it.
    OpenDialog(PaintPoint),
}

/// A painting being placed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Draft {
    tool: PaintingTool,
    stage: Stage,
}

impl Draft {
    /// Starts placing with `tool`.
    pub fn new(tool: PaintingTool) -> Self {
        Self {
            tool,
            stage: Stage::Idle,
        }
    }

    /// The tool.
    pub fn tool(&self) -> PaintingTool {
        self.tool
    }

    /// Whether a painting has been begun and not finished.
    pub fn is_started(&self) -> bool {
        self.stage != Stage::Idle
    }

    /// Takes a click. `at` is the pointer snapped to the grid and `pointer` its exact position,
    /// both in drawing units. A click that would make an invalid shape changes nothing.
    pub fn click(&mut self, at: PaintPoint, pointer: (f32, f32)) -> Step {
        if matches!(self.tool, PaintingTool::Text | PaintingTool::Image) {
            return Step::OpenDialog(at);
        }
        let (next, step) = match self.stage {
            Stage::Idle => (Stage::First(at), Step::Continue),
            Stage::First(first) if self.tool == PaintingTool::Arc => {
                let area = Area::new(first, at);
                if area.width() == 0 || area.height() == 0 {
                    return Step::Continue;
                }
                (Stage::Bounds(area), Step::Continue)
            }
            Stage::First(first) => match self.tool.two_point(first, at) {
                Some(shape) => (Stage::Idle, Step::Finished(shape)),
                None => return Step::Continue,
            },
            Stage::Bounds(area) => (
                Stage::Started(area, direction(area, pointer)),
                Step::Continue,
            ),
            Stage::Started(area, start) => match arc(area, start, pointer) {
                Some(shape) => (Stage::Idle, Step::Finished(shape)),
                None => return Step::Continue,
            },
        };
        self.stage = next;
        step
    }

    /// What to show while the pointer is at `at` (snapped) and `pointer` (exact).
    pub fn preview(&self, at: PaintPoint, pointer: (f32, f32)) -> Vec<Shape> {
        match self.stage {
            Stage::Idle => Vec::new(),
            Stage::First(first) if self.tool == PaintingTool::Arc => {
                let area = Area::new(first, at);
                (area.min() != area.max())
                    .then(|| outline(area))
                    .into_iter()
                    .collect()
            }
            Stage::First(first) => self.tool.two_point(first, at).into_iter().collect(),
            Stage::Bounds(area) => {
                // The whole ellipse, with a small mark where the arc would start.
                let angle = direction(area, pointer) as f32 / FULL_TURN as f32 * TAU;
                let (x, y) = arc_point(area, angle);
                // The point lies on the ellipse, so it is in range.
                let on = PaintPoint::new(x.round() as i32, y.round() as i32);
                let half = PaintPoint::new(MARK, MARK);
                vec![outline(area), outline(Area::new(on - half, on + half))]
            }
            Stage::Started(area, start) => arc(area, start, pointer).into_iter().collect(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::painting::{FillPattern, InkColor};

    fn p(x: i32, y: i32) -> PaintPoint {
        PaintPoint::new(x, y)
    }

    fn click(draft: &mut Draft, x: i32, y: i32) -> Step {
        draft.click(p(x, y), (x as f32, y as f32))
    }

    fn placed(tool: PaintingTool) -> Shape {
        let mut draft = Draft::new(tool);
        assert_eq!(click(&mut draft, 100, 50), Step::Continue);
        assert!(draft.is_started());
        let preview = draft.preview(p(20, 90), (20.0, 90.0));
        let Step::Finished(shape) = click(&mut draft, 20, 90) else {
            panic!("{tool:?} is not finished after two clicks");
        };
        assert_eq!(preview, std::slice::from_ref(&shape), "{tool:?}");
        assert!(!draft.is_started(), "ready for the next one");
        assert!(draft.preview(p(0, 0), (0.0, 0.0)).is_empty());
        shape
    }

    fn two_point_tools() -> impl Iterator<Item = PaintingTool> {
        PaintingTool::ALL.into_iter().filter(|t| {
            !matches!(
                t,
                PaintingTool::Text | PaintingTool::Arc | PaintingTool::Image
            )
        })
    }

    #[test]
    fn two_clicks_make_each_shape_with_the_defaults() {
        let area = Area::new(p(20, 50), p(100, 90));
        for tool in two_point_tools() {
            let shape = placed(tool);
            match (tool, &shape) {
                (PaintingTool::Line, Shape::Line { a, b, stroke }) => {
                    assert_eq!((*a, *b), (p(100, 50), p(20, 90)));
                    assert_eq!(*stroke, Stroke::default());
                    assert_eq!(stroke.ink.color, InkColor::Theme);
                }
                (
                    PaintingTool::Arrow,
                    Shape::Arrow {
                        a,
                        b,
                        head_length,
                        head_width,
                        head_style,
                        ..
                    },
                ) => {
                    assert_eq!((*a, *b), (p(100, 50), p(20, 90)), "the head is at the end");
                    assert_eq!((head_length.get(), head_width.get()), (20, 8));
                    assert_eq!(*head_style, HeadStyle::TwoLines);
                }
                (
                    PaintingTool::Ellipse | PaintingTool::FilledEllipse,
                    Shape::Ellipse { area: a, fill, .. },
                )
                | (
                    PaintingTool::Rectangle | PaintingTool::FilledRectangle,
                    Shape::Rectangle { area: a, fill, .. },
                ) => {
                    assert_eq!(*a, area);
                    let filled = matches!(
                        tool,
                        PaintingTool::FilledEllipse | PaintingTool::FilledRectangle
                    );
                    assert_eq!(fill.enabled, filled, "{tool:?}");
                    assert_eq!(fill.ink.color, Fill::LIGHT_GRAY);
                    assert_eq!(fill.pattern, FillPattern::Solid);
                }
                other => panic!("{other:?}"),
            }
        }
    }

    #[test]
    fn a_second_click_on_the_first_point_is_ignored() {
        for tool in two_point_tools() {
            let mut draft = Draft::new(tool);
            click(&mut draft, 10, 10);
            assert_eq!(click(&mut draft, 10, 10), Step::Continue, "{tool:?}");
            assert!(draft.is_started());
            assert!(draft.preview(p(10, 10), (10.0, 10.0)).is_empty());
            assert!(matches!(click(&mut draft, 30, 40), Step::Finished(_)));
        }
    }

    #[test]
    fn the_names_are_those_of_qucs_s() {
        let names: Vec<&str> = PaintingTool::ALL
            .into_iter()
            .map(PaintingTool::name)
            .collect();
        assert_eq!(
            names,
            [
                "Line",
                "Arrow",
                "Text",
                "Ellipse",
                "filled Ellipse",
                "Rectangle",
                "filled Rectangle",
                "Elliptic Arc",
                "Image"
            ]
        );
    }

    #[test]
    fn one_click_asks_for_the_text_or_the_picture() {
        for tool in [PaintingTool::Text, PaintingTool::Image] {
            let mut draft = Draft::new(tool);
            for _ in 0..2 {
                assert_eq!(click(&mut draft, 30, 40), Step::OpenDialog(p(30, 40)));
                assert!(!draft.is_started());
            }
            assert!(draft.preview(p(0, 0), (0.0, 0.0)).is_empty());
        }
    }

    #[test]
    fn four_clicks_make_an_arc() {
        let mut draft = Draft::new(PaintingTool::Arc);
        assert_eq!(click(&mut draft, 0, 0), Step::Continue);
        assert!(matches!(
            draft.preview(p(100, 60), (100.0, 60.0))[..],
            [Shape::Ellipse { .. }]
        ));
        // Without width or height there is no ellipse.
        assert_eq!(click(&mut draft, 100, 0), Step::Continue);
        assert_eq!(click(&mut draft, 0, 0), Step::Continue);
        assert_eq!(click(&mut draft, 100, 60), Step::Continue);
        let marked = draft.preview(p(100, 30), (140.0, 30.0));
        let [Shape::Ellipse { .. }, Shape::Ellipse { area, .. }] = marked[..] else {
            panic!("the ellipse and the mark: {marked:?}");
        };
        assert_eq!(area.center(), (100.0, 30.0), "the mark at the right end");
        // Start to the right, then end above: a quarter counterclockwise.
        assert_eq!(click(&mut draft, 140, 30), Step::Continue);
        assert!(
            draft.preview(p(140, 30), (140.0, 30.0)).is_empty(),
            "no span"
        );
        assert_eq!(click(&mut draft, 140, 30), Step::Continue, "no span");
        let preview = draft.preview(p(50, -20), (50.0, -20.0));
        let Step::Finished(shape) = click(&mut draft, 50, -20) else {
            panic!("an arc after the fourth click");
        };
        assert_eq!(preview, std::slice::from_ref(&shape));
        let Shape::Arc {
            area, start, span, ..
        } = shape
        else {
            panic!("an arc");
        };
        assert_eq!(area, Area::new(p(0, 0), p(100, 60)));
        assert_eq!((start.get(), span.get()), (0, 1440));
        assert!(!draft.is_started());
    }

    #[test]
    fn an_arc_may_go_clockwise() {
        let mut draft = Draft::new(PaintingTool::Arc);
        click(&mut draft, 0, 0);
        click(&mut draft, 100, 100);
        // Start above, end to the right.
        draft.click(p(50, 0), (50.0, -10.0));
        let Step::Finished(Shape::Arc { start, span, .. }) = draft.click(p(100, 50), (120.0, 50.0))
        else {
            panic!("an arc");
        };
        assert_eq!((start.get(), span.get()), (1440, -1440));
    }
}
