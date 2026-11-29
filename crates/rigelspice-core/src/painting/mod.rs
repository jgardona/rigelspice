//! Paintings: drawings that annotate a circuit and never take part in it (feature 007).
//!
//! The shapes and their properties are those of Qucs-S (`../qucs_s/qucs/paintings/`), with an
//! alpha setting added to every color. Positions and lengths are in **drawing units**,
//! [`UNITS_PER_GRID`] to a grid step, so that the Qucs-S defaults carry over unchanged.

pub mod draft;
pub mod geometry;
pub mod hit;
pub mod richtext;

use std::fmt;
use std::ops::{Add, Sub};
use std::sync::Arc;

use thiserror::Error;

use crate::geometry::{GridPoint, Orientation};

/// Drawing units in one grid step.
pub const UNITS_PER_GRID: i32 = 10;
/// The farthest a painting point may be from the origin, in drawing units, along each axis.
pub const MAX_COORDINATE: i32 = 10_000_000;
/// The longest side of an image, in drawing units.
pub const MAX_IMAGE_SIDE: i32 = 10_000;
/// The largest picture that can be embedded, in bytes.
pub const MAX_PICTURE_BYTES: usize = 10 * 1024 * 1024;
/// A full turn in sixteenths of a degree, the unit of arc angles.
pub const FULL_TURN: i32 = 360 * 16;

/// Why a painting or one of its values is not acceptable.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Error)]
pub enum PaintingError {
    /// A number is outside its range.
    #[error("{what} {value} is outside {min} to {max}")]
    OutOfRange {
        /// What the number is.
        what: &'static str,
        /// The number given.
        value: i64,
        /// The least number allowed.
        min: i64,
        /// The greatest number allowed.
        max: i64,
    },
    /// An arc covers nothing.
    #[error("the span of an arc cannot be 0")]
    ZeroSpan,
    /// A line or arrow starts where it ends.
    #[error("a line needs two different points")]
    SamePoints,
    /// A shape has no extent.
    #[error("the shape has no size")]
    EmptyArea,
    /// A text painting has no text.
    #[error("the text must not be empty")]
    EmptyText,
    /// A picture has no bytes.
    #[error("the picture is empty")]
    EmptyPicture,
    /// A picture is larger than [`MAX_PICTURE_BYTES`].
    #[error("the picture is larger than 10 MB")]
    PictureTooLarge,
}

fn checked(what: &'static str, value: i64, min: i64, max: i64) -> Result<i64, PaintingError> {
    if (min..=max).contains(&value) {
        Ok(value)
    } else {
        Err(PaintingError::OutOfRange {
            what,
            value,
            min,
            max,
        })
    }
}

macro_rules! bounded {
    ($(#[$meta:meta])* $name:ident($inner:ty), $what:literal, $min:literal..=$max:literal) => {
        $(#[$meta])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
        pub struct $name($inner);

        impl $name {
            /// The least value.
            pub const MIN: $inner = $min;
            /// The greatest value.
            pub const MAX: $inner = $max;

            /// Creates the value.
            ///
            /// # Errors
            ///
            /// Returns [`PaintingError::OutOfRange`] outside [`Self::MIN`] to [`Self::MAX`].
            pub fn new(value: i64) -> Result<Self, PaintingError> {
                checked($what, value, $min, $max).map(|v| Self(v as $inner))
            }

            /// The value.
            pub fn get(self) -> $inner {
                self.0
            }
        }
    };
}

bounded!(
    /// Opacity in percent: 0 is fully transparent, 100 fully opaque.
    Alpha(u8),
    "alpha",
    0..=100
);
bounded!(
    /// Line width in drawing units; 0 is the thinnest line.
    #[derive(Default)]
    LineWidth(u8),
    "line width",
    0..=100
);
bounded!(
    /// A size of an arrow head in drawing units.
    HeadSize(u8),
    "arrow head size",
    0..=100
);
bounded!(
    /// Text size in points.
    TextSize(u8),
    "text size",
    1..=50
);
bounded!(
    /// Rotation of a text in degrees, counterclockwise.
    #[derive(Default)]
    Angle(u16),
    "angle",
    0..=359
);
bounded!(
    /// Where an arc starts: sixteenths of a degree, counterclockwise from the positive x axis.
    ArcStart(u16),
    "arc start",
    0..=5759
);

impl Default for Alpha {
    fn default() -> Self {
        Self(Self::MAX)
    }
}

impl HeadSize {
    /// The default length of an arrow head, measured along the shaft.
    pub const DEFAULT_LENGTH: Self = Self(20);
    /// The default distance from the shaft to each wing tip.
    pub const DEFAULT_WIDTH: Self = Self(8);
}

impl Default for TextSize {
    fn default() -> Self {
        Self(12)
    }
}

impl Angle {
    /// The angle equal to `degrees` after whole turns are removed.
    pub fn wrapping(degrees: i64) -> Self {
        // The remainder is from 0 to 359.
        Self(degrees.rem_euclid(360) as u16)
    }
}

impl ArcStart {
    /// The start equal to `sixteenths` after whole turns are removed.
    pub fn wrapping(sixteenths: i64) -> Self {
        // The remainder is from 0 to 5759.
        Self(sixteenths.rem_euclid(i64::from(FULL_TURN)) as u16)
    }
}

/// How far an arc goes from its start: sixteenths of a degree, counterclockwise when positive and
/// clockwise when negative; never 0.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ArcSpan(i16);

impl ArcSpan {
    /// Creates a span.
    ///
    /// # Errors
    ///
    /// Returns [`PaintingError::ZeroSpan`] for 0 and [`PaintingError::OutOfRange`] beyond a full
    /// turn in either direction.
    pub fn new(sixteenths: i64) -> Result<Self, PaintingError> {
        if sixteenths == 0 {
            return Err(PaintingError::ZeroSpan);
        }
        let turn = i64::from(FULL_TURN);
        checked("arc span", sixteenths, -turn, turn).map(|v| Self(v as i16))
    }

    /// The span in sixteenths of a degree.
    pub fn get(self) -> i16 {
        self.0
    }
}

/// A point of a painting, in drawing units.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct PaintPoint {
    /// Horizontal coordinate, growing to the right.
    pub x: i32,
    /// Vertical coordinate, growing downwards.
    pub y: i32,
}

impl PaintPoint {
    /// Creates a point.
    pub const fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }

    /// The point on a grid point.
    pub fn from_grid(p: GridPoint) -> Self {
        Self::new(
            p.x.saturating_mul(UNITS_PER_GRID),
            p.y.saturating_mul(UNITS_PER_GRID),
        )
    }

    /// The coordinates as floating point numbers, for geometry on curves.
    pub fn to_f32(self) -> (f32, f32) {
        (self.x as f32, self.y as f32)
    }

    fn in_range(self) -> Result<(), PaintingError> {
        let limit = i64::from(MAX_COORDINATE);
        for value in [self.x, self.y] {
            checked("coordinate", i64::from(value), -limit, limit)?;
        }
        Ok(())
    }
}

impl Add for PaintPoint {
    type Output = PaintPoint;
    fn add(self, rhs: PaintPoint) -> PaintPoint {
        PaintPoint::new(self.x.saturating_add(rhs.x), self.y.saturating_add(rhs.y))
    }
}

impl Sub for PaintPoint {
    type Output = PaintPoint;
    fn sub(self, rhs: PaintPoint) -> PaintPoint {
        PaintPoint::new(self.x.saturating_sub(rhs.x), self.y.saturating_sub(rhs.y))
    }
}

/// An upright rectangle, kept with its smaller coordinates in `min`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Area {
    min: PaintPoint,
    max: PaintPoint,
}

impl Area {
    /// The area spanned by two opposite corners, given in any order.
    pub fn new(a: PaintPoint, b: PaintPoint) -> Self {
        Self {
            min: PaintPoint::new(a.x.min(b.x), a.y.min(b.y)),
            max: PaintPoint::new(a.x.max(b.x), a.y.max(b.y)),
        }
    }

    /// The top-left corner.
    pub fn min(self) -> PaintPoint {
        self.min
    }

    /// The bottom-right corner.
    pub fn max(self) -> PaintPoint {
        self.max
    }

    /// The width.
    pub fn width(self) -> i32 {
        self.max.x.saturating_sub(self.min.x)
    }

    /// The height.
    pub fn height(self) -> i32 {
        self.max.y.saturating_sub(self.min.y)
    }

    /// The center.
    pub fn center(self) -> (f32, f32) {
        (
            (self.min.x as f32 + self.max.x as f32) / 2.0,
            (self.min.y as f32 + self.max.y as f32) / 2.0,
        )
    }
}

/// The base color of a line, fill or text.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum InkColor {
    /// The foreground color of the current theme, so that it contrasts with the canvas.
    #[default]
    Theme,
    /// A fixed color: red, green and blue.
    Rgb(u8, u8, u8),
}

/// A color and how opaque it is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Ink {
    /// The color.
    pub color: InkColor,
    /// The opacity.
    pub alpha: Alpha,
}

/// The dash pattern of a line.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum LineStyle {
    /// An unbroken line.
    #[default]
    Solid,
    /// Dashes.
    Dash,
    /// Dots.
    Dot,
    /// Dashes and dots in turn.
    DashDot,
    /// A dash and two dots in turn.
    DashDotDot,
}

impl LineStyle {
    /// Every style, in the order of Qucs-S.
    pub const ALL: [LineStyle; 5] = [
        LineStyle::Solid,
        LineStyle::Dash,
        LineStyle::Dot,
        LineStyle::DashDot,
        LineStyle::DashDotDot,
    ];
}

/// How a line is drawn.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Stroke {
    /// Color and opacity.
    pub ink: Ink,
    /// Width.
    pub width: LineWidth,
    /// Dash pattern.
    pub style: LineStyle,
}

/// The pattern of a filled area.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum FillPattern {
    /// Nothing is drawn.
    None,
    /// Uniform color.
    #[default]
    Solid,
    /// Dots covering most of the area.
    Dense1,
    /// Less dense than [`FillPattern::Dense1`].
    Dense2,
    /// Less dense than [`FillPattern::Dense2`].
    Dense3,
    /// Dots covering half of the area.
    Dense4,
    /// Less dense than [`FillPattern::Dense4`].
    Dense5,
    /// Less dense than [`FillPattern::Dense5`].
    Dense6,
    /// The sparsest dots.
    Dense7,
    /// Horizontal lines.
    Horizontal,
    /// Vertical lines.
    Vertical,
    /// Horizontal and vertical lines.
    Cross,
    /// Hatched backwards.
    Backward,
    /// Hatched forwards.
    Forward,
    /// Hatched in both directions.
    DiagonalCross,
}

impl FillPattern {
    /// Every pattern, in the order of Qucs-S.
    pub const ALL: [FillPattern; 15] = [
        FillPattern::None,
        FillPattern::Solid,
        FillPattern::Dense1,
        FillPattern::Dense2,
        FillPattern::Dense3,
        FillPattern::Dense4,
        FillPattern::Dense5,
        FillPattern::Dense6,
        FillPattern::Dense7,
        FillPattern::Horizontal,
        FillPattern::Vertical,
        FillPattern::Cross,
        FillPattern::Backward,
        FillPattern::Forward,
        FillPattern::DiagonalCross,
    ];
}

/// How the inside of a closed shape is drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Fill {
    /// Whether the shape is filled.
    pub enabled: bool,
    /// Color and opacity.
    pub ink: Ink,
    /// Pattern.
    pub pattern: FillPattern,
}

impl Fill {
    /// The default fill color, light gray.
    pub const LIGHT_GRAY: InkColor = InkColor::Rgb(192, 192, 192);

    /// Whether anything is drawn or hit inside the shape.
    pub fn covers(self) -> bool {
        self.enabled && self.pattern != FillPattern::None
    }
}

impl Default for Fill {
    fn default() -> Self {
        Self {
            enabled: false,
            ink: Ink {
                color: Self::LIGHT_GRAY,
                alpha: Alpha::default(),
            },
            pattern: FillPattern::Solid,
        }
    }
}

/// The head of an arrow.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum HeadStyle {
    /// Two lines.
    #[default]
    TwoLines,
    /// A filled triangle.
    Filled,
}

/// The bytes of a picture file, shared so that copies of a schematic stay cheap.
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct Picture {
    data: Arc<[u8]>,
}

impl Picture {
    /// Wraps the bytes of a picture file. They are not decoded.
    ///
    /// # Errors
    ///
    /// Returns [`PaintingError::EmptyPicture`] without bytes and
    /// [`PaintingError::PictureTooLarge`] above [`MAX_PICTURE_BYTES`].
    pub fn new(data: impl Into<Arc<[u8]>>) -> Result<Self, PaintingError> {
        let data = data.into();
        if data.is_empty() {
            Err(PaintingError::EmptyPicture)
        } else if data.len() > MAX_PICTURE_BYTES {
            Err(PaintingError::PictureTooLarge)
        } else {
            Ok(Self { data })
        }
    }

    /// The bytes.
    pub fn data(&self) -> &Arc<[u8]> {
        &self.data
    }
}

impl fmt::Debug for Picture {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Picture({} bytes)", self.data.len())
    }
}

/// What a painting draws.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Shape {
    /// A straight line.
    Line {
        /// Start.
        a: PaintPoint,
        /// End.
        b: PaintPoint,
        /// Appearance.
        stroke: Stroke,
    },
    /// A line with a head at its end.
    Arrow {
        /// Tail.
        a: PaintPoint,
        /// Tip.
        b: PaintPoint,
        /// Appearance.
        stroke: Stroke,
        /// Length of the head along the shaft.
        head_length: HeadSize,
        /// Distance from the shaft to each wing tip.
        head_width: HeadSize,
        /// Shape of the head.
        head_style: HeadStyle,
    },
    /// A rectangle.
    Rectangle {
        /// Extent.
        area: Area,
        /// Outline.
        stroke: Stroke,
        /// Inside.
        fill: Fill,
    },
    /// An ellipse.
    Ellipse {
        /// The rectangle around it.
        area: Area,
        /// Outline.
        stroke: Stroke,
        /// Inside.
        fill: Fill,
    },
    /// A part of the outline of an ellipse.
    Arc {
        /// The rectangle around the whole ellipse.
        area: Area,
        /// Appearance.
        stroke: Stroke,
        /// Where it starts.
        start: ArcStart,
        /// How far it goes.
        span: ArcSpan,
    },
    /// Text.
    Text {
        /// Top-left corner before rotation, and the center of rotation.
        at: PaintPoint,
        /// The text as typed, with the notation of Qucs-S unexpanded.
        text: String,
        /// Color and opacity.
        ink: Ink,
        /// Size.
        size: TextSize,
        /// Rotation.
        angle: Angle,
    },
    /// A picture.
    Image {
        /// Extent on the canvas.
        area: Area,
        /// The picture file.
        picture: Picture,
        /// Opacity of the whole picture.
        opacity: Alpha,
        /// Whether resizing keeps the ratio of the sides.
        keep_aspect: bool,
        /// How the picture is turned and mirrored inside `area`.
        orientation: Orientation,
    },
}

impl Shape {
    /// Checks that the shape can be drawn and saved.
    ///
    /// # Errors
    ///
    /// Returns [`PaintingError::OutOfRange`] for a point beyond [`MAX_COORDINATE`] or an image
    /// side beyond [`MAX_IMAGE_SIDE`], [`PaintingError::SamePoints`] for a line or arrow of no
    /// length, [`PaintingError::EmptyArea`] for a rectangle or ellipse whose corners coincide and
    /// for an arc or image without width or height, and [`PaintingError::EmptyText`] for an empty
    /// text.
    pub fn validate(&self) -> Result<(), PaintingError> {
        match self {
            Shape::Line { a, b, .. } | Shape::Arrow { a, b, .. } => {
                a.in_range()?;
                b.in_range()?;
                if a == b {
                    return Err(PaintingError::SamePoints);
                }
            }
            Shape::Rectangle { area, .. } | Shape::Ellipse { area, .. } => {
                area.min.in_range()?;
                area.max.in_range()?;
                if area.min == area.max {
                    return Err(PaintingError::EmptyArea);
                }
            }
            Shape::Arc { area, .. } | Shape::Image { area, .. } => {
                area.min.in_range()?;
                area.max.in_range()?;
                if area.width() <= 0 || area.height() <= 0 {
                    return Err(PaintingError::EmptyArea);
                }
                if matches!(self, Shape::Image { .. }) {
                    let side = i64::from(MAX_IMAGE_SIDE);
                    checked("image width", i64::from(area.width()), 1, side)?;
                    checked("image height", i64::from(area.height()), 1, side)?;
                }
            }
            Shape::Text { at, text, .. } => {
                at.in_range()?;
                if text.is_empty() {
                    return Err(PaintingError::EmptyText);
                }
            }
        }
        Ok(())
    }
}

/// Session-stable identifier of a painting.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct PaintingId(pub u64);

/// A placed painting.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Painting {
    /// Identifier, stable within a session.
    pub id: PaintingId,
    /// What it draws.
    pub shape: Shape,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(x: i32, y: i32) -> PaintPoint {
        PaintPoint::new(x, y)
    }

    #[test]
    fn bounded_values_accept_their_range_only() {
        macro_rules! range {
            ($type:ident, $min:expr, $max:expr) => {
                assert!($type::new($min).is_ok(), stringify!($type));
                assert!($type::new($max).is_ok(), stringify!($type));
                assert!($type::new($min - 1).is_err(), stringify!($type));
                assert!($type::new($max + 1).is_err(), stringify!($type));
            };
        }
        range!(Alpha, 0, 100);
        range!(LineWidth, 0, 100);
        range!(HeadSize, 0, 100);
        range!(TextSize, 1, 50);
        range!(Angle, 0, 359);
        range!(ArcStart, 0, 5759);
        assert!(ArcSpan::new(5760).is_ok() && ArcSpan::new(-5760).is_ok());
        assert!(ArcSpan::new(5761).is_err() && ArcSpan::new(-5761).is_err());
        assert_eq!(ArcSpan::new(0), Err(PaintingError::ZeroSpan));
    }

    #[test]
    fn defaults_are_those_of_qucs_s() {
        let stroke = Stroke::default();
        assert_eq!(stroke.ink.color, InkColor::Theme);
        assert_eq!(stroke.ink.alpha.get(), 100);
        assert_eq!(stroke.width.get(), 0);
        assert_eq!(stroke.style, LineStyle::Solid);
        let fill = Fill::default();
        assert!(!fill.enabled);
        assert_eq!(fill.ink.color, InkColor::Rgb(192, 192, 192));
        assert_eq!(fill.ink.alpha.get(), 100);
        assert_eq!(fill.pattern, FillPattern::Solid);
        assert_eq!(HeadSize::DEFAULT_LENGTH.get(), 20);
        assert_eq!(HeadSize::DEFAULT_WIDTH.get(), 8);
        assert_eq!(HeadStyle::default(), HeadStyle::TwoLines);
        assert_eq!(TextSize::default().get(), 12);
        assert_eq!(Angle::default().get(), 0);
    }

    #[test]
    fn angles_wrap() {
        assert_eq!(Angle::wrapping(-90).get(), 270);
        assert_eq!(Angle::wrapping(450).get(), 90);
        assert_eq!(ArcStart::wrapping(-1).get(), 5759);
        assert_eq!(ArcStart::wrapping(5760).get(), 0);
    }

    #[test]
    fn areas_are_normalized() {
        let area = Area::new(p(30, -10), p(-20, 40));
        assert_eq!((area.min(), area.max()), (p(-20, -10), p(30, 40)));
        assert_eq!((area.width(), area.height()), (50, 50));
        assert_eq!(area.center(), (5.0, 15.0));
    }

    #[test]
    fn grid_points_scale_to_units() {
        assert_eq!(PaintPoint::from_grid(GridPoint::new(3, -2)), p(30, -20));
    }

    #[test]
    fn pictures_have_a_size_limit() {
        assert_eq!(Picture::new(Vec::new()), Err(PaintingError::EmptyPicture));
        assert!(Picture::new(vec![0; MAX_PICTURE_BYTES]).is_ok());
        assert_eq!(
            Picture::new(vec![0; MAX_PICTURE_BYTES + 1]),
            Err(PaintingError::PictureTooLarge)
        );
        let picture = Picture::new(vec![1, 2, 3]).unwrap();
        assert_eq!(format!("{picture:?}"), "Picture(3 bytes)");
    }

    #[test]
    fn each_shape_rule_is_checked() {
        let line = |a, b| Shape::Line {
            a,
            b,
            stroke: Stroke::default(),
        };
        assert!(line(p(0, 0), p(0, 10)).validate().is_ok());
        assert_eq!(
            line(p(5, 5), p(5, 5)).validate(),
            Err(PaintingError::SamePoints)
        );
        assert!(line(p(0, 0), p(MAX_COORDINATE + 1, 0)).validate().is_err());

        let rect = |b| Shape::Rectangle {
            area: Area::new(p(0, 0), b),
            stroke: Stroke::default(),
            fill: Fill::default(),
        };
        // A rectangle without height is a line, as in Qucs-S.
        assert!(rect(p(10, 0)).validate().is_ok());
        assert_eq!(rect(p(0, 0)).validate(), Err(PaintingError::EmptyArea));

        let arc = |b| Shape::Arc {
            area: Area::new(p(0, 0), b),
            stroke: Stroke::default(),
            start: ArcStart::new(0).unwrap(),
            span: ArcSpan::new(16).unwrap(),
        };
        assert!(arc(p(10, 10)).validate().is_ok());
        assert_eq!(arc(p(10, 0)).validate(), Err(PaintingError::EmptyArea));
        assert_eq!(arc(p(0, 10)).validate(), Err(PaintingError::EmptyArea));

        let image = |b| Shape::Image {
            area: Area::new(p(0, 0), b),
            picture: Picture::new(vec![1]).unwrap(),
            opacity: Alpha::default(),
            keep_aspect: true,
            orientation: Orientation::default(),
        };
        assert!(image(p(MAX_IMAGE_SIDE, 1)).validate().is_ok());
        assert!(image(p(MAX_IMAGE_SIDE + 1, 1)).validate().is_err());
        assert_eq!(image(p(0, 1)).validate(), Err(PaintingError::EmptyArea));

        let text = |t: &str| Shape::Text {
            at: p(0, 0),
            text: t.to_owned(),
            ink: Ink::default(),
            size: TextSize::default(),
            angle: Angle::default(),
        };
        assert!(text("a").validate().is_ok());
        assert_eq!(text("").validate(), Err(PaintingError::EmptyText));
    }
}
