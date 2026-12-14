//! Symbols: the drawings with pins that a part can be shown with, and that the Symbol Editor
//! changes (feature 034, data-model.md). A symbol holds no simulation model.
//!
//! Coordinates are **symbol units**, [`UNITS_PER_GRID`] to a grid step, x to the right and y
//! downwards, relative to the symbol origin.

pub mod edit;
pub mod format;
pub mod geometry;

use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Symbol units in one grid step.
pub const UNITS_PER_GRID: i32 = 100;
/// The farthest a point may be from the origin along each axis.
pub const MAX_COORDINATE: i32 = 100_000;
/// The most drawn items of a symbol.
pub const MAX_ITEMS: usize = 5000;
/// The most pins of a symbol, which is the limit of a part.
pub const MAX_PINS: usize = 64;
/// The longest name of a symbol, in characters.
pub const MAX_NAME: usize = 100;
/// The longest description of a symbol, in characters.
pub const MAX_DESCRIPTION: usize = 500;
/// The longest name of a pin, in characters.
pub const MAX_PIN_NAME: usize = 64;
/// The longest text item, in characters.
pub const MAX_TEXT: usize = 200;
/// The smallest text size, in percent of the size of pin names.
pub const MIN_TEXT_SIZE: u16 = 25;
/// The largest text size, in percent of the size of pin names.
pub const MAX_TEXT_SIZE: u16 = 400;
/// A full turn in sixteenths of a degree, the unit of arc angles.
pub const FULL_TURN: i32 = 360 * 16;

/// Why a symbol cannot be saved or used.
#[derive(Clone, Debug, PartialEq, Eq, Error)]
pub enum SymbolError {
    /// The symbol name is empty, too long or has more than one line.
    #[error("a symbol needs a name of 1 to {MAX_NAME} characters on one line")]
    BadName,
    /// The description is too long.
    #[error("the description is longer than {MAX_DESCRIPTION} characters")]
    LongDescription,
    /// Too many items.
    #[error("a symbol holds at most {MAX_ITEMS} drawn items")]
    TooManyItems,
    /// Too many pins.
    #[error("a symbol holds at most {MAX_PINS} pins")]
    TooManyPins,
    /// A point is too far from the origin.
    #[error("a point lies more than {MAX_COORDINATE} units from the origin")]
    OutOfRange,
    /// A pin name is too long or has more than one line.
    #[error("a pin name is at most {MAX_PIN_NAME} characters on one line")]
    BadPinName,
    /// A pin is not on the grid.
    #[error("pin {0} is not on the grid")]
    OffGrid(String),
    /// Two pins are at one point.
    #[error("pins {0} and {1} are at the same point")]
    SamePoint(String, String),
    /// An item that covers nothing.
    #[error("a {0} has no size")]
    Degenerate(&'static str),
    /// An arc span that is 0 or more than a turn.
    #[error("an arc spans more than nothing and at most a full turn")]
    BadArc,
    /// A text item that is empty, too long or wrongly sized.
    #[error(
        "a text has 1 to {MAX_TEXT} characters and a size of {MIN_TEXT_SIZE} to {MAX_TEXT_SIZE}"
    )]
    BadText,
}

/// A point in symbol units, written as `[x, y]`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(from = "(i32, i32)", into = "(i32, i32)")]
pub struct Point {
    /// Horizontal coordinate, growing to the right.
    pub x: i32,
    /// Vertical coordinate, growing downwards.
    pub y: i32,
}

impl Point {
    /// Creates a point.
    pub const fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }

    /// Whether the point is a grid point.
    pub fn on_grid(self) -> bool {
        self.x % UNITS_PER_GRID == 0 && self.y % UNITS_PER_GRID == 0
    }

    fn in_range(self) -> bool {
        let range = -MAX_COORDINATE..=MAX_COORDINATE;
        range.contains(&self.x) && range.contains(&self.y)
    }
}

impl From<(i32, i32)> for Point {
    fn from((x, y): (i32, i32)) -> Self {
        Self::new(x, y)
    }
}

impl From<Point> for (i32, i32) {
    fn from(p: Point) -> Self {
        (p.x, p.y)
    }
}

/// The side of its anchor point on which a text is placed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Align {
    /// Centered on the point.
    #[default]
    Center,
    /// The text starts at the point.
    Left,
    /// The text ends at the point.
    Right,
    /// The top of the text is at the point.
    Top,
    /// The bottom of the text is at the point.
    Bottom,
}

/// A pin: a connection of the symbol.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Pin {
    /// The name; several pins may share one, and it may be empty.
    pub name: String,
    /// The connection point, on the grid.
    pub at: Point,
    /// Where the name is drawn, relative to `at`.
    pub label: Point,
    /// The side of the label point the name is on.
    pub align: Align,
    /// Whether the name is drawn.
    pub show: bool,
}

/// A drawn item of a symbol.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase", deny_unknown_fields)]
pub enum Item {
    /// A straight line.
    Line {
        /// Start.
        a: Point,
        /// End.
        b: Point,
    },
    /// A rectangle between two opposite corners.
    Rect {
        /// One corner.
        a: Point,
        /// The opposite corner.
        b: Point,
        /// Whether the inside is painted.
        filled: bool,
    },
    /// An ellipse in the rectangle between two opposite corners.
    Ellipse {
        /// One corner.
        a: Point,
        /// The opposite corner.
        b: Point,
        /// Whether the inside is painted.
        filled: bool,
    },
    /// A part of the outline of an ellipse.
    Arc {
        /// One corner of the box of the whole ellipse.
        a: Point,
        /// The opposite corner.
        b: Point,
        /// Where it starts, in sixteenths of a degree counterclockwise from the positive x axis.
        start: i32,
        /// How far it goes, counterclockwise when positive.
        span: i32,
    },
    /// A triangle.
    Triangle {
        /// First corner.
        p: Point,
        /// Second corner.
        q: Point,
        /// Third corner.
        r: Point,
        /// Whether the inside is painted.
        filled: bool,
    },
    /// The windings of a coil, along the longer side of its box.
    Coil {
        /// One corner of the box.
        a: Point,
        /// The opposite corner.
        b: Point,
    },
    /// The zigzag of a resistor, along the longer side of its box.
    Zigzag {
        /// One corner of the box.
        a: Point,
        /// The opposite corner.
        b: Point,
    },
    /// A line of text.
    Text {
        /// The anchor.
        at: Point,
        /// The text.
        text: String,
        /// Size in percent of the size of pin names.
        size: u16,
        /// The side of the anchor the text is on.
        align: Align,
    },
}

fn one_line(text: &str, max: usize) -> bool {
    text.chars().count() <= max && !text.chars().any(char::is_control)
}

impl Item {
    /// The points that define the item.
    pub fn points(&self) -> Vec<Point> {
        match self {
            Item::Line { a, b }
            | Item::Rect { a, b, .. }
            | Item::Ellipse { a, b, .. }
            | Item::Arc { a, b, .. }
            | Item::Coil { a, b }
            | Item::Zigzag { a, b } => vec![*a, *b],
            Item::Triangle { p, q, r, .. } => vec![*p, *q, *r],
            Item::Text { at, .. } => vec![*at],
        }
    }

    /// Checks that the item can be drawn and saved.
    ///
    /// # Errors
    ///
    /// Returns [`SymbolError`].
    pub fn validate(&self) -> Result<(), SymbolError> {
        if !self.points().into_iter().all(Point::in_range) {
            return Err(SymbolError::OutOfRange);
        }
        let area = |a: &Point, b: &Point, what| {
            if a.x == b.x || a.y == b.y {
                Err(SymbolError::Degenerate(what))
            } else {
                Ok(())
            }
        };
        match self {
            Item::Line { a, b } if a == b => Err(SymbolError::Degenerate("line")),
            Item::Line { .. } => Ok(()),
            Item::Rect { a, b, .. } => area(a, b, "rectangle"),
            Item::Ellipse { a, b, .. } => area(a, b, "ellipse"),
            Item::Coil { a, b } => area(a, b, "coil"),
            Item::Zigzag { a, b } => area(a, b, "zigzag"),
            Item::Arc { a, b, start, span } => {
                area(a, b, "arc")?;
                if *span == 0 || span.unsigned_abs() > FULL_TURN.unsigned_abs() {
                    return Err(SymbolError::BadArc);
                }
                if !(0..FULL_TURN).contains(start) {
                    return Err(SymbolError::BadArc);
                }
                Ok(())
            }
            Item::Triangle { p, q, r, .. } => {
                let edge = |a: &Point, b: &Point| (i64::from(b.x - a.x), i64::from(b.y - a.y));
                let (u, v) = (edge(p, q), edge(p, r));
                if u.0 * v.1 == u.1 * v.0 {
                    Err(SymbolError::Degenerate("triangle"))
                } else {
                    Ok(())
                }
            }
            Item::Text { text, size, .. } => {
                if text.is_empty()
                    || !one_line(text, MAX_TEXT)
                    || !(MIN_TEXT_SIZE..=MAX_TEXT_SIZE).contains(size)
                {
                    Err(SymbolError::BadText)
                } else {
                    Ok(())
                }
            }
        }
    }
}

/// A symbol.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Symbol {
    /// The name.
    pub name: String,
    /// What the symbol is for; may be empty.
    pub description: String,
    /// The drawing, in drawing order.
    pub items: Vec<Item>,
    /// The pins, in pin order.
    pub pins: Vec<Pin>,
}

impl Symbol {
    /// An empty symbol named `name`.
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            ..Self::default()
        }
    }

    /// The name of the pin at `index`, or its number when it has none.
    pub fn pin_label(&self, index: usize) -> String {
        match self.pins.get(index) {
            Some(pin) if !pin.name.is_empty() => pin.name.clone(),
            _ => (index + 1).to_string(),
        }
    }

    /// Checks everything a saved symbol must satisfy.
    ///
    /// # Errors
    ///
    /// Returns the first [`SymbolError`] found.
    pub fn validate(&self) -> Result<(), SymbolError> {
        if self.name.trim().is_empty() || !one_line(&self.name, MAX_NAME) {
            return Err(SymbolError::BadName);
        }
        if self.description.chars().count() > MAX_DESCRIPTION {
            return Err(SymbolError::LongDescription);
        }
        if self.items.len() > MAX_ITEMS {
            return Err(SymbolError::TooManyItems);
        }
        if self.pins.len() > MAX_PINS {
            return Err(SymbolError::TooManyPins);
        }
        self.items.iter().try_for_each(Item::validate)?;
        for (i, pin) in self.pins.iter().enumerate() {
            if !one_line(&pin.name, MAX_PIN_NAME) {
                return Err(SymbolError::BadPinName);
            }
            if !pin.at.in_range() || !pin.label.in_range() {
                return Err(SymbolError::OutOfRange);
            }
            if !pin.at.on_grid() {
                return Err(SymbolError::OffGrid(self.pin_label(i)));
            }
            if let Some(other) = self.pins[..i].iter().position(|p| p.at == pin.at) {
                return Err(SymbolError::SamePoint(
                    self.pin_label(other),
                    self.pin_label(i),
                ));
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pin(name: &str, x: i32, y: i32) -> Pin {
        Pin {
            name: name.to_owned(),
            at: Point::new(x, y),
            ..Pin::default()
        }
    }

    fn with_item(item: Item) -> Result<(), SymbolError> {
        let mut s = Symbol::new("s");
        s.items.push(item);
        s.validate()
    }

    #[test]
    fn pins_must_be_on_the_grid_and_apart() {
        let mut s = Symbol::new("s");
        s.pins = vec![pin("a", 0, 0), pin("", 0, 0)];
        assert_eq!(
            s.validate(),
            Err(SymbolError::SamePoint("a".into(), "2".into()))
        );
        s.pins = vec![pin("a", 50, 0)];
        assert_eq!(s.validate(), Err(SymbolError::OffGrid("a".into())));
    }

    #[test]
    fn limits_are_enforced() {
        assert_eq!(Symbol::new(" ").validate(), Err(SymbolError::BadName));
        let mut s = Symbol::new("s");
        s.pins = (0..65).map(|i| pin("", i * 100, 0)).collect();
        assert_eq!(s.validate(), Err(SymbolError::TooManyPins));
        let p = Point::new(100_001, 0);
        assert_eq!(
            with_item(Item::Line {
                a: p,
                b: Point::default()
            }),
            Err(SymbolError::OutOfRange)
        );
    }

    #[test]
    fn items_without_extent_are_refused() {
        let o = Point::default();
        let x = Point::new(100, 0);
        assert!(with_item(Item::Line { a: o, b: o }).is_err());
        assert!(
            with_item(Item::Rect {
                a: o,
                b: x,
                filled: false
            })
            .is_err()
        );
        assert!(
            with_item(Item::Triangle {
                p: o,
                q: x,
                r: Point::new(200, 0),
                filled: false
            })
            .is_err()
        );
        let arc = |span| Item::Arc {
            a: o,
            b: Point::new(100, 100),
            start: 0,
            span,
        };
        assert_eq!(with_item(arc(0)), Err(SymbolError::BadArc));
        assert_eq!(with_item(arc(FULL_TURN)), Ok(()));
    }
}
