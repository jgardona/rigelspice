//! Integer grid geometry: points, orientations and orthogonal wire segments.

use std::ops::{Add, Sub};

use thiserror::Error;

/// A point on the schematic grid. One unit is one grid step.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct GridPoint {
    /// Horizontal coordinate, growing to the right.
    pub x: i32,
    /// Vertical coordinate, growing downwards (screen convention).
    pub y: i32,
}

impl GridPoint {
    /// Creates a grid point.
    pub const fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }
}

impl Add for GridPoint {
    type Output = GridPoint;
    fn add(self, rhs: GridPoint) -> GridPoint {
        GridPoint::new(self.x + rhs.x, self.y + rhs.y)
    }
}

impl Sub for GridPoint {
    type Output = GridPoint;
    fn sub(self, rhs: GridPoint) -> GridPoint {
        GridPoint::new(self.x - rhs.x, self.y - rhs.y)
    }
}

/// A rotation in 90° steps (clockwise on screen).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Rotation {
    /// No rotation.
    #[default]
    R0,
    /// 90° clockwise.
    R90,
    /// 180°.
    R180,
    /// 270° clockwise.
    R270,
}

impl Rotation {
    /// Returns the rotation in degrees (0, 90, 180 or 270).
    pub fn degrees(self) -> u16 {
        match self {
            Rotation::R0 => 0,
            Rotation::R90 => 90,
            Rotation::R180 => 180,
            Rotation::R270 => 270,
        }
    }

    /// Builds a rotation from degrees. Returns `None` unless `degrees` is 0, 90, 180 or 270.
    pub fn from_degrees(degrees: i64) -> Option<Self> {
        match degrees {
            0 => Some(Rotation::R0),
            90 => Some(Rotation::R90),
            180 => Some(Rotation::R180),
            270 => Some(Rotation::R270),
            _ => None,
        }
    }

    /// Returns this rotation turned a further 90° clockwise.
    pub fn next(self) -> Self {
        match self {
            Rotation::R0 => Rotation::R90,
            Rotation::R90 => Rotation::R180,
            Rotation::R180 => Rotation::R270,
            Rotation::R270 => Rotation::R0,
        }
    }

    fn apply(self, p: GridPoint) -> GridPoint {
        match self {
            Rotation::R0 => p,
            Rotation::R90 => GridPoint::new(-p.y, p.x),
            Rotation::R180 => GridPoint::new(-p.x, -p.y),
            Rotation::R270 => GridPoint::new(p.y, -p.x),
        }
    }
}

/// Orientation of a symbol: an optional horizontal mirror followed by a rotation.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Orientation {
    /// Rotation applied after mirroring.
    pub rotation: Rotation,
    /// Horizontal mirror (x → −x), applied first.
    pub mirrored: bool,
}

impl Orientation {
    /// Maps a symbol-local offset to an offset in schematic orientation.
    pub fn apply(self, local: GridPoint) -> GridPoint {
        let mirrored = if self.mirrored {
            GridPoint::new(-local.x, local.y)
        } else {
            local
        };
        self.rotation.apply(mirrored)
    }

    /// Returns the orientation rotated a further 90° clockwise.
    pub fn rotated(self) -> Self {
        Self {
            rotation: self.rotation.next(),
            mirrored: self.mirrored,
        }
    }

    /// Returns the orientation mirrored horizontally on screen.
    ///
    /// Mirroring on screen after a rotation r equals mirroring first and rotating by −r.
    pub fn mirrored_on_screen(self) -> Self {
        let rotation = match self.rotation {
            Rotation::R0 => Rotation::R0,
            Rotation::R90 => Rotation::R270,
            Rotation::R180 => Rotation::R180,
            Rotation::R270 => Rotation::R90,
        };
        Self {
            rotation,
            mirrored: !self.mirrored,
        }
    }
}

/// Errors raised when building geometry.
#[derive(Clone, Debug, PartialEq, Eq, Error)]
pub enum GeometryError {
    /// The segment is neither horizontal nor vertical.
    #[error("segment from {a:?} to {b:?} is not horizontal or vertical")]
    Diagonal {
        /// Start point.
        a: GridPoint,
        /// End point.
        b: GridPoint,
    },
    /// The segment starts and ends at the same point.
    #[error("segment at {0:?} has zero length")]
    ZeroLength(GridPoint),
    /// A wire needs at least two distinct points.
    #[error("a wire needs at least two distinct points")]
    TooFewPoints,
}

/// A horizontal or vertical segment of non-zero length.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Segment {
    a: GridPoint,
    b: GridPoint,
}

impl Segment {
    /// Creates a segment.
    ///
    /// # Errors
    ///
    /// Returns [`GeometryError::Diagonal`] when the points share neither x nor y, and
    /// [`GeometryError::ZeroLength`] when they are equal.
    pub fn new(a: GridPoint, b: GridPoint) -> Result<Self, GeometryError> {
        if a == b {
            return Err(GeometryError::ZeroLength(a));
        }
        if a.x != b.x && a.y != b.y {
            return Err(GeometryError::Diagonal { a, b });
        }
        Ok(Self { a, b })
    }

    /// Start point.
    pub fn a(&self) -> GridPoint {
        self.a
    }

    /// End point.
    pub fn b(&self) -> GridPoint {
        self.b
    }

    /// Returns `true` for a horizontal segment.
    pub fn is_horizontal(&self) -> bool {
        self.a.y == self.b.y
    }

    /// Returns `true` when `p` lies on the segment, endpoints included.
    pub fn contains(&self, p: GridPoint) -> bool {
        if self.is_horizontal() {
            p.y == self.a.y && p.x >= self.a.x.min(self.b.x) && p.x <= self.a.x.max(self.b.x)
        } else {
            p.x == self.a.x && p.y >= self.a.y.min(self.b.y) && p.y <= self.a.y.max(self.b.y)
        }
    }

    /// Returns `true` when `p` lies on the segment strictly between its endpoints.
    pub fn contains_interior(&self, p: GridPoint) -> bool {
        self.contains(p) && p != self.a && p != self.b
    }

    /// Returns `true` when the two segments share at least one point.
    pub fn intersects(&self, other: &Segment) -> bool {
        let (ax0, ax1) = (self.a.x.min(self.b.x), self.a.x.max(self.b.x));
        let (ay0, ay1) = (self.a.y.min(self.b.y), self.a.y.max(self.b.y));
        let (bx0, bx1) = (other.a.x.min(other.b.x), other.a.x.max(other.b.x));
        let (by0, by1) = (other.a.y.min(other.b.y), other.a.y.max(other.b.y));
        ax0 <= bx1 && bx0 <= ax1 && ay0 <= by1 && by0 <= ay1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rotations_of_unit_offset() {
        let p = GridPoint::new(2, 0);
        let o = |r| Orientation {
            rotation: r,
            mirrored: false,
        };
        assert_eq!(o(Rotation::R0).apply(p), GridPoint::new(2, 0));
        assert_eq!(o(Rotation::R90).apply(p), GridPoint::new(0, 2));
        assert_eq!(o(Rotation::R180).apply(p), GridPoint::new(-2, 0));
        assert_eq!(o(Rotation::R270).apply(p), GridPoint::new(0, -2));
    }

    #[test]
    fn mirror_then_rotate() {
        let p = GridPoint::new(2, 1);
        let m = Orientation {
            rotation: Rotation::R0,
            mirrored: true,
        };
        assert_eq!(m.apply(p), GridPoint::new(-2, 1));
        let m90 = Orientation {
            rotation: Rotation::R90,
            mirrored: true,
        };
        assert_eq!(m90.apply(p), GridPoint::new(-1, -2));
    }

    #[test]
    fn screen_mirror_matches_definition() {
        // Mirroring on screen flips the x coordinate of the already oriented offset.
        for rotation in [Rotation::R0, Rotation::R90, Rotation::R180, Rotation::R270] {
            for mirrored in [false, true] {
                let o = Orientation { rotation, mirrored };
                let p = GridPoint::new(2, 1);
                let before = o.apply(p);
                let after = o.mirrored_on_screen().apply(p);
                assert_eq!(after, GridPoint::new(-before.x, before.y), "{o:?}");
            }
        }
    }

    #[test]
    fn four_rotations_are_identity() {
        let mut o = Orientation::default();
        for _ in 0..4 {
            o = o.rotated();
        }
        assert_eq!(o, Orientation::default());
    }

    #[test]
    fn segment_validation() {
        let a = GridPoint::new(0, 0);
        assert!(Segment::new(a, GridPoint::new(3, 0)).is_ok());
        assert!(Segment::new(a, GridPoint::new(0, -3)).is_ok());
        assert_eq!(
            Segment::new(a, GridPoint::new(1, 1)),
            Err(GeometryError::Diagonal {
                a,
                b: GridPoint::new(1, 1)
            })
        );
        assert_eq!(Segment::new(a, a), Err(GeometryError::ZeroLength(a)));
    }

    #[test]
    fn segment_containment() {
        let s = Segment::new(GridPoint::new(0, 0), GridPoint::new(4, 0)).unwrap();
        assert!(s.contains(GridPoint::new(0, 0)));
        assert!(s.contains_interior(GridPoint::new(2, 0)));
        assert!(!s.contains_interior(GridPoint::new(4, 0)));
        assert!(!s.contains(GridPoint::new(2, 1)));
        let v = Segment::new(GridPoint::new(2, -2), GridPoint::new(2, 2)).unwrap();
        assert!(s.intersects(&v));
        let far = Segment::new(GridPoint::new(9, -2), GridPoint::new(9, 2)).unwrap();
        assert!(!s.intersects(&far));
    }
}
