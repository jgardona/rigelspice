//! The schematic model: components, wires, junctions, node labels, text blocks and paintings.

pub mod component;
pub mod designator;
pub mod edit;
pub mod label_layout;
pub mod validate;

use crate::geometry::{GeometryError, GridPoint, Orientation, Segment};
use crate::painting::{Painting, Shape};

pub use component::{
    BOX_HALF_WIDTH, ComponentKind, ComponentParams, FieldKind, FileParamError, GenericDevice,
    LibraryDevice, LibraryPart, MAX_GENERIC_PINS, ModelName, NetlistBlock, ParamMeta, PartError,
    PartFields, PartForm, PartNode, PartSymbol, PwlPoint, SwitchState, SymbolChoice, Terminal,
    XspiceDevice, XspiceError, default_assignment,
};
pub use designator::{Designator, NameError, NodeName};

macro_rules! id_type {
    ($(#[$meta:meta])* $name:ident) => {
        $(#[$meta])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
        pub struct $name(pub u64);
    };
}

id_type!(
    /// Session-stable identifier of a component.
    ComponentId
);
id_type!(
    /// Session-stable identifier of a wire.
    WireId
);
id_type!(
    /// Session-stable identifier of a node label.
    LabelId
);
id_type!(
    /// Session-stable identifier of a text block.
    TextBlockId
);

/// How far from its owner a label was put by hand: the center of its text, in tenths of a grid
/// unit (feature 037).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct LabelOffset {
    /// To the right of the owner.
    pub x: i32,
    /// Below the owner.
    pub y: i32,
}

impl LabelOffset {
    /// Tenths of a grid unit in one grid unit.
    pub const UNITS_PER_GRID: i32 = 10;
    /// The largest offset on each axis: 200 grid units.
    pub const LIMIT: i32 = 200 * Self::UNITS_PER_GRID;

    /// The offset with each axis brought within [`Self::LIMIT`].
    pub fn clamped(self) -> Self {
        let clamp = |v: i32| v.clamp(-Self::LIMIT, Self::LIMIT);
        Self {
            x: clamp(self.x),
            y: clamp(self.y),
        }
    }
}

/// A placed circuit element.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Component {
    /// Identifier, stable within a session.
    pub id: ComponentId,
    /// `Some` for every kind except ground.
    pub designator: Option<Designator>,
    /// Symbol origin on the grid.
    pub position: GridPoint,
    /// Symbol orientation.
    pub orientation: Orientation,
    /// Parameters; their variant determines the kind.
    pub params: ComponentParams,
    /// Where the designator and value were put by hand, before orientation, so that the place
    /// turns with the part. `None`: they are placed automatically. Always `None` for ground.
    pub label_offset: Option<LabelOffset>,
}

impl Component {
    /// Returns the component kind.
    pub fn kind(&self) -> ComponentKind {
        self.params.kind()
    }

    /// Returns the terminal positions in netlist order, in schematic coordinates.
    pub fn terminal_points(&self) -> Vec<GridPoint> {
        self.params
            .terminals()
            .iter()
            .map(|t| self.position + self.orientation.apply(t.offset))
            .collect()
    }
}

/// A wire: an orthogonal polyline of at least two distinct points.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Wire {
    /// Identifier, stable within a session.
    pub id: WireId,
    points: Vec<GridPoint>,
}

impl Wire {
    /// Creates a wire from polyline points. Consecutive duplicates and collinear interior points
    /// are removed.
    ///
    /// # Errors
    ///
    /// Returns [`GeometryError::Diagonal`] when two consecutive points are not on a horizontal or
    /// vertical line, and [`GeometryError::TooFewPoints`] when fewer than two distinct points
    /// remain.
    pub fn new(id: WireId, points: &[GridPoint]) -> Result<Self, GeometryError> {
        let points = simplify(points);
        if points.len() < 2 {
            return Err(GeometryError::TooFewPoints);
        }
        for pair in points.windows(2) {
            Segment::new(pair[0], pair[1])?;
        }
        Ok(Self { id, points })
    }

    /// Returns the polyline points.
    pub fn points(&self) -> &[GridPoint] {
        &self.points
    }

    /// Returns the segments of the polyline.
    pub fn segments(&self) -> Vec<Segment> {
        self.points
            .windows(2)
            .filter_map(|pair| Segment::new(pair[0], pair[1]).ok())
            .collect()
    }

    /// Returns the two end points.
    pub fn ends(&self) -> (GridPoint, GridPoint) {
        (self.points[0], self.points[self.points.len() - 1])
    }

    /// Returns `true` when `p` lies anywhere on the wire.
    pub fn contains(&self, p: GridPoint) -> bool {
        self.segments().iter().any(|s| s.contains(p))
    }
}

/// Removes consecutive duplicates and collinear interior points of an orthogonal polyline.
pub fn simplify(points: &[GridPoint]) -> Vec<GridPoint> {
    let mut out: Vec<GridPoint> = Vec::with_capacity(points.len());
    for &p in points {
        if out.last() == Some(&p) {
            continue;
        }
        if out.len() >= 2 {
            let a = out[out.len() - 2];
            let b = out[out.len() - 1];
            let collinear = (a.x == b.x && b.x == p.x) || (a.y == b.y && b.y == p.y);
            if collinear {
                out.pop();
                if out.last() == Some(&p) {
                    continue;
                }
            }
        }
        out.push(p);
    }
    out
}

/// A node label: names the net it touches. Labels with the same name are connected.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NodeLabel {
    /// Identifier, stable within a session.
    pub id: LabelId,
    /// Anchor point; the label connects to whatever is at this point.
    pub anchor: GridPoint,
    /// Node name.
    pub name: NodeName,
    /// Where the name was put by hand, from the anchor. `None`: it is placed automatically.
    pub text_offset: Option<LabelOffset>,
}

/// Where a text block came from.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TextOrigin {
    /// Created by the user.
    #[default]
    User,
    /// Created by importing lines that could not become symbols.
    Imported,
}

/// A block of free text placed on the canvas holding ngspice directives.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TextBlock {
    /// Identifier, stable within a session.
    pub id: TextBlockId,
    /// Top-left position.
    pub position: GridPoint,
    /// Verbatim multi-line text.
    pub text: String,
    /// Origin of the block.
    pub origin: TextOrigin,
}

/// The drawing in the editor space.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Schematic {
    /// Netlist title line.
    pub title: String,
    /// Placed components.
    pub components: Vec<Component>,
    /// Wires.
    pub wires: Vec<Wire>,
    /// Explicit junction dots; they join wires crossing at that point.
    pub junctions: Vec<GridPoint>,
    /// Node labels.
    pub labels: Vec<NodeLabel>,
    /// Text blocks.
    pub text_blocks: Vec<TextBlock>,
    /// Paintings, drawn from first to last above everything else. They are not part of the
    /// circuit: nothing electrical reads them.
    pub paintings: Vec<Painting>,
    next_id: u64,
}

impl Default for Schematic {
    fn default() -> Self {
        Self::new("untitled")
    }
}

impl Schematic {
    /// Creates an empty schematic with the given title.
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            components: Vec::new(),
            wires: Vec::new(),
            junctions: Vec::new(),
            labels: Vec::new(),
            text_blocks: Vec::new(),
            paintings: Vec::new(),
            next_id: 1,
        }
    }

    /// Returns a fresh identifier number.
    pub fn allocate_id(&mut self) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        id
    }

    /// Finds a component by identifier.
    pub fn component(&self, id: ComponentId) -> Option<&Component> {
        self.components.iter().find(|c| c.id == id)
    }

    /// Finds a component by identifier, mutably.
    pub fn component_mut(&mut self, id: ComponentId) -> Option<&mut Component> {
        self.components.iter_mut().find(|c| c.id == id)
    }

    /// Finds a component by designator, ignoring case.
    pub fn component_by_designator(&self, designator: &str) -> Option<&Component> {
        self.components.iter().find(|c| {
            c.designator
                .as_ref()
                .is_some_and(|d| d.eq_ignore_case(designator))
        })
    }

    /// Returns every designator in use.
    pub fn designators(&self) -> Vec<&str> {
        self.components
            .iter()
            .filter_map(|c| c.designator.as_ref().map(Designator::as_str))
            .collect()
    }

    /// Returns the sense source names that components keep from imported netlists.
    pub fn sense_names(&self) -> impl Iterator<Item = &str> {
        self.components
            .iter()
            .filter_map(|c| c.params.sense_name().map(Designator::as_str))
    }

    /// Returns every name that a new designator must avoid: the designators in use, the kept
    /// sense source names, and the first word of each text block line, which names an element
    /// when the line is one (research R8 of feature 002).
    pub fn taken_designators(&self) -> Vec<&str> {
        let mut taken = self.designators();
        taken.extend(self.sense_names());
        taken.extend(
            self.text_blocks
                .iter()
                .flat_map(|t| t.text.lines())
                .filter_map(|line| line.split_whitespace().next()),
        );
        taken
    }

    /// Compares two schematics by content, ignoring identifiers and the order of items. The
    /// order of paintings counts, because it is their drawing order.
    ///
    /// Used for the save/load round-trip guarantee (SC-003).
    pub fn content_eq(&self, other: &Schematic) -> bool {
        fn components(s: &Schematic) -> Vec<String> {
            let mut v: Vec<String> = s
                .components
                .iter()
                .map(|c| {
                    format!(
                        "{:?}|{:?}|{:?}|{:?}|{:?}",
                        c.designator, c.position, c.orientation, c.params, c.label_offset
                    )
                })
                .collect();
            v.sort();
            v
        }
        fn wires(s: &Schematic) -> Vec<Vec<GridPoint>> {
            let mut v: Vec<Vec<GridPoint>> = s
                .wires
                .iter()
                .map(|w| {
                    let mut p = w.points().to_vec();
                    if p.last() < p.first() {
                        p.reverse();
                    }
                    p
                })
                .collect();
            v.sort();
            v
        }
        fn labels(s: &Schematic) -> Vec<(GridPoint, String, Option<LabelOffset>)> {
            let mut v: Vec<_> = s
                .labels
                .iter()
                .map(|l| (l.anchor, l.name.to_string(), l.text_offset))
                .collect();
            v.sort();
            v
        }
        fn texts(s: &Schematic) -> Vec<(GridPoint, String, bool)> {
            let mut v: Vec<_> = s
                .text_blocks
                .iter()
                .map(|t| (t.position, t.text.clone(), t.origin == TextOrigin::Imported))
                .collect();
            v.sort();
            v
        }
        fn paintings(s: &Schematic) -> Vec<&Shape> {
            s.paintings.iter().map(|p| &p.shape).collect()
        }
        let mut j1 = self.junctions.clone();
        let mut j2 = other.junctions.clone();
        j1.sort();
        j2.sort();
        self.title == other.title
            && components(self) == components(other)
            && wires(self) == wires(other)
            && labels(self) == labels(other)
            && texts(self) == texts(other)
            && paintings(self) == paintings(other)
            && j1 == j2
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(x: i32, y: i32) -> GridPoint {
        GridPoint::new(x, y)
    }

    #[test]
    fn wire_simplifies_points() {
        let w = Wire::new(WireId(1), &[p(0, 0), p(0, 0), p(2, 0), p(4, 0), p(4, 3)]).unwrap();
        assert_eq!(w.points(), &[p(0, 0), p(4, 0), p(4, 3)]);
        assert_eq!(w.segments().len(), 2);
    }

    #[test]
    fn wire_rejects_diagonal_and_degenerate() {
        assert!(matches!(
            Wire::new(WireId(1), &[p(0, 0), p(1, 1)]),
            Err(GeometryError::Diagonal { .. })
        ));
        assert_eq!(
            Wire::new(WireId(1), &[p(0, 0), p(0, 0)]),
            Err(GeometryError::TooFewPoints)
        );
    }

    #[test]
    fn content_equality_compares_paintings_in_order() {
        use crate::painting::{Area, Fill, PaintPoint, PaintingId, Stroke};
        let painting = |id, x| Painting {
            id: PaintingId(id),
            shape: Shape::Rectangle {
                area: Area::new(PaintPoint::new(0, 0), PaintPoint::new(x, 10)),
                stroke: Stroke::default(),
                fill: Fill::default(),
            },
        };
        let with = |paintings| Schematic {
            paintings,
            ..Schematic::default()
        };
        let a = with(vec![painting(1, 10), painting(2, 20)]);
        assert!(a.content_eq(&with(vec![painting(7, 10), painting(8, 20)])));
        assert!(!a.content_eq(&with(vec![painting(1, 20), painting(2, 10)])));
        assert!(!a.content_eq(&Schematic::default()));
    }

    #[test]
    fn terminal_points_follow_orientation() {
        let mut s = Schematic::default();
        let id = ComponentId(s.allocate_id());
        let c = Component {
            label_offset: None,
            id,
            designator: Some(Designator::new("R1", 'R').unwrap()),
            position: p(10, 10),
            orientation: Orientation {
                rotation: crate::geometry::Rotation::R90,
                mirrored: false,
            },
            params: ComponentParams::defaults(ComponentKind::Resistor),
        };
        assert_eq!(c.terminal_points(), vec![p(10, 8), p(10, 12)]);
    }
}
