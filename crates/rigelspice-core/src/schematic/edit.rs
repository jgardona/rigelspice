//! Pure editing operations on a [`Schematic`].
//!
//! Every function mutates the schematic it is given and performs no I/O. Undo is provided by
//! [`crate::document::Document::apply`], which snapshots the schematic around these calls.

use std::collections::{BTreeSet, HashMap};

use crate::geometry::{GeometryError, GridPoint, Orientation};
use crate::painting::{PaintPoint, Painting, PaintingError, PaintingId, Shape, geometry};
use crate::units::Value;

use super::label_layout::LabelOwner;
use super::{
    Component, ComponentId, ComponentKind, ComponentParams, Designator, LabelId, LabelOffset,
    NodeLabel, NodeName, Schematic, TextBlock, TextBlockId, TextOrigin, Wire, WireId, simplify,
};

/// Places a new component with default parameters and the lowest unused designator (FR-009).
pub fn place_component(
    s: &mut Schematic,
    kind: ComponentKind,
    at: GridPoint,
    orientation: Orientation,
) -> ComponentId {
    let designator = kind
        .prefix()
        .map(|prefix| Designator::next_free(prefix, s.taken_designators()));
    let id = ComponentId(s.allocate_id());
    s.components.push(Component {
        label_offset: None,
        id,
        designator,
        position: at,
        orientation,
        params: ComponentParams::defaults(kind),
    });
    id
}

/// Adds a wire through `points`.
///
/// # Errors
///
/// Returns a [`GeometryError`] when the points do not form an orthogonal polyline.
pub fn add_wire(s: &mut Schematic, points: &[GridPoint]) -> Result<WireId, GeometryError> {
    let id = WireId(s.allocate_id());
    let wire = Wire::new(id, points)?;
    s.wires.push(wire);
    Ok(id)
}

/// Adds a junction dot at `at` (no-op when one already exists there).
pub fn add_junction(s: &mut Schematic, at: GridPoint) {
    if !s.junctions.contains(&at) {
        s.junctions.push(at);
    }
}

/// Adds a node label.
pub fn add_label(s: &mut Schematic, at: GridPoint, name: NodeName) -> LabelId {
    let id = LabelId(s.allocate_id());
    s.labels.push(NodeLabel {
        text_offset: None,
        id,
        anchor: at,
        name,
    });
    id
}

/// Adds a text block.
pub fn add_text_block(
    s: &mut Schematic,
    at: GridPoint,
    text: impl Into<String>,
    origin: TextOrigin,
) -> TextBlockId {
    let id = TextBlockId(s.allocate_id());
    s.text_blocks.push(TextBlock {
        id,
        position: at,
        text: text.into(),
        origin,
    });
    id
}

/// Adds a painting on top of the others.
///
/// # Errors
///
/// Returns a [`PaintingError`] when the shape is not valid; the schematic is unchanged.
pub fn add_painting(s: &mut Schematic, shape: Shape) -> Result<PaintingId, PaintingError> {
    shape.validate()?;
    let id = PaintingId(s.allocate_id());
    s.paintings.push(Painting { id, shape });
    Ok(id)
}

/// Replaces the shape of a painting. Returns `false` when no painting has `id`.
///
/// # Errors
///
/// Returns a [`PaintingError`] when the shape is not valid; the schematic is unchanged.
pub fn set_painting(
    s: &mut Schematic,
    id: PaintingId,
    shape: Shape,
) -> Result<bool, PaintingError> {
    shape.validate()?;
    Ok(match s.paintings.iter_mut().find(|p| p.id == id) {
        Some(painting) => {
            painting.shape = shape;
            true
        }
        None => false,
    })
}

/// Replaces a component's designator, parameters and switch state (FR-013).
///
/// Returns `false` when no component has `id`.
pub fn set_component(
    s: &mut Schematic,
    id: ComponentId,
    designator: Option<Designator>,
    params: ComponentParams,
) -> bool {
    match s.component_mut(id) {
        Some(c) => {
            c.designator = designator;
            c.params = params;
            true
        }
        None => false,
    }
}

/// Sets one parameter of a component. Returns `false` when the component or key does not exist.
pub fn set_param(s: &mut Schematic, id: ComponentId, key: &str, value: Value) -> bool {
    s.component_mut(id)
        .is_some_and(|c| c.params.set(key, value))
}

/// Replaces the text of a text block. Returns `false` when it does not exist.
pub fn set_text(s: &mut Schematic, id: TextBlockId, text: impl Into<String>) -> bool {
    match s.text_blocks.iter_mut().find(|t| t.id == id) {
        Some(t) => {
            t.text = text.into();
            true
        }
        None => false,
    }
}

/// Puts the text of a label by hand, `offset` from its owner, brought within the limit.
///
/// Returns `false` when there is no such owner or it has no text, as a ground.
pub fn set_label_offset(s: &mut Schematic, owner: LabelOwner, offset: LabelOffset) -> bool {
    let offset = Some(offset.clamped());
    match owner {
        LabelOwner::Component(id) => s
            .component_mut(id)
            .filter(|c| !c.kind().is_ground())
            .map(|c| c.label_offset = offset)
            .is_some(),
        LabelOwner::Node(id) => s
            .labels
            .iter_mut()
            .find(|l| l.id == id)
            .map(|l| l.text_offset = offset)
            .is_some(),
    }
}

/// A set of selected items.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Selection {
    /// Selected components.
    pub components: BTreeSet<ComponentId>,
    /// Selected wires.
    pub wires: BTreeSet<WireId>,
    /// Selected labels.
    pub labels: BTreeSet<LabelId>,
    /// Selected text blocks.
    pub text_blocks: BTreeSet<TextBlockId>,
    /// Selected junctions.
    pub junctions: BTreeSet<GridPoint>,
    /// Selected paintings.
    pub paintings: BTreeSet<PaintingId>,
}

impl Selection {
    /// Returns `true` when nothing is selected.
    pub fn is_empty(&self) -> bool {
        self.components.is_empty()
            && self.wires.is_empty()
            && self.labels.is_empty()
            && self.text_blocks.is_empty()
            && self.junctions.is_empty()
            && self.paintings.is_empty()
    }

    /// Adds every item of `other`.
    pub fn extend(&mut self, other: &Selection) {
        self.components.extend(other.components.iter().copied());
        self.wires.extend(other.wires.iter().copied());
        self.labels.extend(other.labels.iter().copied());
        self.text_blocks.extend(other.text_blocks.iter().copied());
        self.junctions.extend(other.junctions.iter().copied());
        self.paintings.extend(other.paintings.iter().copied());
    }
}

/// Selects every item of the schematic.
pub fn select_all(s: &Schematic) -> Selection {
    Selection {
        components: s.components.iter().map(|c| c.id).collect(),
        wires: s.wires.iter().map(|w| w.id).collect(),
        labels: s.labels.iter().map(|l| l.id).collect(),
        text_blocks: s.text_blocks.iter().map(|t| t.id).collect(),
        junctions: s.junctions.iter().copied().collect(),
        paintings: s.paintings.iter().map(|p| p.id).collect(),
    }
}

/// Moves the selected items by `delta`. Unselected wires attached to moved terminals stay
/// attached: their end points follow and an orthogonal bend is inserted (FR-019).
pub fn move_items(s: &mut Schematic, sel: &Selection, delta: GridPoint) {
    if delta == GridPoint::default() {
        return;
    }
    let mut moved_points: HashMap<GridPoint, GridPoint> = HashMap::new();
    for c in s
        .components
        .iter_mut()
        .filter(|c| sel.components.contains(&c.id))
    {
        for t in c.terminal_points() {
            moved_points.insert(t, t + delta);
        }
        c.position = c.position + delta;
    }
    transform_selected_non_components(s, sel, |p| p + delta);
    let offset = PaintPoint::from_grid(delta);
    transform_paintings(s, sel, |shape| geometry::translated(shape, offset));
    reattach(s, &moved_points, sel);
}

/// Rotates each selected component 90° about its own origin, keeping attached wires attached,
/// and each selected painting about its own box.
pub fn rotate_items(s: &mut Schematic, sel: &Selection) {
    reorient(s, sel, Orientation::rotated);
    transform_paintings(s, sel, geometry::rotated);
}

/// Mirrors each selected component horizontally about its own origin, keeping wires attached,
/// and each selected painting about its own box.
pub fn mirror_items(s: &mut Schematic, sel: &Selection) {
    reorient(s, sel, Orientation::mirrored_on_screen);
    transform_paintings(s, sel, geometry::mirrored);
}

fn transform_paintings(s: &mut Schematic, sel: &Selection, f: impl Fn(&Shape) -> Shape) {
    for p in s
        .paintings
        .iter_mut()
        .filter(|p| sel.paintings.contains(&p.id))
    {
        p.shape = f(&p.shape);
    }
}

fn reorient(s: &mut Schematic, sel: &Selection, f: impl Fn(Orientation) -> Orientation) {
    let mut moved_points: HashMap<GridPoint, GridPoint> = HashMap::new();
    for c in s
        .components
        .iter_mut()
        .filter(|c| sel.components.contains(&c.id))
    {
        let before = c.terminal_points();
        c.orientation = f(c.orientation);
        let after = c.terminal_points();
        for (b, a) in before.into_iter().zip(after) {
            if a != b {
                moved_points.insert(b, a);
            }
        }
    }
    reattach(s, &moved_points, &Selection::default());
}

fn transform_selected_non_components(
    s: &mut Schematic,
    sel: &Selection,
    f: impl Fn(GridPoint) -> GridPoint,
) {
    for w in s.wires.iter_mut().filter(|w| sel.wires.contains(&w.id)) {
        let points: Vec<GridPoint> = w.points().iter().map(|&p| f(p)).collect();
        if let Ok(moved) = Wire::new(w.id, &points) {
            *w = moved;
        }
    }
    for l in s.labels.iter_mut().filter(|l| sel.labels.contains(&l.id)) {
        l.anchor = f(l.anchor);
    }
    for t in s
        .text_blocks
        .iter_mut()
        .filter(|t| sel.text_blocks.contains(&t.id))
    {
        t.position = f(t.position);
    }
    for j in s.junctions.iter_mut() {
        if sel.junctions.contains(j) {
            *j = f(*j);
        }
    }
}

/// Moves the end points of unselected wires that sit on moved terminal points, inserting a bend
/// so that the wire stays orthogonal.
fn reattach(s: &mut Schematic, moved: &HashMap<GridPoint, GridPoint>, sel: &Selection) {
    if moved.is_empty() {
        return;
    }
    for w in s.wires.iter_mut().filter(|w| !sel.wires.contains(&w.id)) {
        let mut points = w.points().to_vec();
        let mut changed = false;
        let last = points.len() - 1;
        if let Some(&to) = moved.get(&points[last]) {
            stretch_end(&mut points, to);
            changed = true;
        }
        if let Some(&to) = moved.get(&points[0]) {
            points.reverse();
            stretch_end(&mut points, to);
            points.reverse();
            changed = true;
        }
        if changed {
            let simplified = simplify(&points);
            if let Ok(new_wire) = Wire::new(w.id, &simplified) {
                *w = new_wire;
            }
        }
    }
}

/// Moves the last point of an orthogonal polyline to `to`, inserting a bend after the
/// previous point so that every segment stays horizontal or vertical.
fn stretch_end(points: &mut Vec<GridPoint>, to: GridPoint) {
    let n = points.len();
    let prev = points[n - 2];
    let old_end = points[n - 1];
    let bend = if prev.y == old_end.y {
        // Was horizontal: keep the horizontal run from prev, then go vertical into `to`.
        GridPoint::new(to.x, prev.y)
    } else {
        GridPoint::new(prev.x, to.y)
    };
    points[n - 1] = bend;
    points.push(to);
}

/// Deletes the selected items. Wires attached to deleted components remain, dangling (US6).
pub fn delete_items(s: &mut Schematic, sel: &Selection) {
    s.components.retain(|c| !sel.components.contains(&c.id));
    s.wires.retain(|w| !sel.wires.contains(&w.id));
    s.labels.retain(|l| !sel.labels.contains(&l.id));
    s.text_blocks.retain(|t| !sel.text_blocks.contains(&t.id));
    s.junctions.retain(|j| !sel.junctions.contains(j));
    s.paintings.retain(|p| !sel.paintings.contains(&p.id));
}

/// Copied items, independent of the schematic they came from.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ClipboardContent {
    /// Copied components.
    pub components: Vec<Component>,
    /// Copied wires.
    pub wires: Vec<Wire>,
    /// Copied labels.
    pub labels: Vec<NodeLabel>,
    /// Copied text blocks.
    pub text_blocks: Vec<TextBlock>,
    /// Copied junctions.
    pub junctions: Vec<GridPoint>,
    /// Copied paintings, in drawing order.
    pub paintings: Vec<Painting>,
}

impl ClipboardContent {
    /// Returns `true` when the clipboard holds nothing.
    pub fn is_empty(&self) -> bool {
        self.components.is_empty()
            && self.wires.is_empty()
            && self.labels.is_empty()
            && self.text_blocks.is_empty()
            && self.junctions.is_empty()
            && self.paintings.is_empty()
    }
}

/// Copies the selected items.
pub fn copy_items(s: &Schematic, sel: &Selection) -> ClipboardContent {
    ClipboardContent {
        components: s
            .components
            .iter()
            .filter(|c| sel.components.contains(&c.id))
            .cloned()
            .collect(),
        wires: s
            .wires
            .iter()
            .filter(|w| sel.wires.contains(&w.id))
            .cloned()
            .collect(),
        labels: s
            .labels
            .iter()
            .filter(|l| sel.labels.contains(&l.id))
            .cloned()
            .collect(),
        text_blocks: s
            .text_blocks
            .iter()
            .filter(|t| sel.text_blocks.contains(&t.id))
            .cloned()
            .collect(),
        junctions: s
            .junctions
            .iter()
            .filter(|j| sel.junctions.contains(j))
            .copied()
            .collect(),
        paintings: s
            .paintings
            .iter()
            .filter(|p| sel.paintings.contains(&p.id))
            .cloned()
            .collect(),
    }
}

/// Pastes clipboard content offset by `offset`. Components get new unique designators and keep
/// their parameters. Returns the selection of the pasted items.
pub fn paste(s: &mut Schematic, clip: &ClipboardContent, offset: GridPoint) -> Selection {
    let mut sel = Selection::default();
    for c in &clip.components {
        let mut c = c.clone();
        c.id = ComponentId(s.allocate_id());
        c.position = c.position + offset;
        if let Some(prefix) = c.kind().prefix() {
            c.designator = Some(Designator::next_free(prefix, s.taken_designators()));
        }
        // A kept sense source name stays only while it is free.
        if c.params.sense_name().is_some_and(|name| {
            s.taken_designators()
                .iter()
                .any(|taken| name.eq_ignore_case(taken))
        }) {
            c.params.set_sense(None);
        }
        sel.components.insert(c.id);
        s.components.push(c);
    }
    for w in &clip.wires {
        let points: Vec<GridPoint> = w.points().iter().map(|&p| p + offset).collect();
        if let Ok(id) = add_wire(s, &points) {
            sel.wires.insert(id);
        }
    }
    for l in &clip.labels {
        let id = add_label(s, l.anchor + offset, l.name.clone());
        sel.labels.insert(id);
    }
    for t in &clip.text_blocks {
        let id = add_text_block(s, t.position + offset, t.text.clone(), t.origin);
        sel.text_blocks.insert(id);
    }
    for &j in &clip.junctions {
        add_junction(s, j + offset);
        sel.junctions.insert(j + offset);
    }
    // On top of the others, in the order they were drawn.
    for p in &clip.paintings {
        let shape = geometry::translated(&p.shape, PaintPoint::from_grid(offset));
        // A moved copy of a valid shape is valid.
        if let Ok(id) = add_painting(s, shape) {
            sel.paintings.insert(id);
        }
    }
    sel
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::connectivity::Connectivity;
    use crate::document::Document;

    fn p(x: i32, y: i32) -> GridPoint {
        GridPoint::new(x, y)
    }

    #[test]
    fn a_label_offset_is_clamped_and_ground_has_no_label() {
        let mut s = Schematic::default();
        let at = GridPoint::new(0, 0);
        let r = place_component(&mut s, ComponentKind::Resistor, at, Orientation::default());
        let g = place_component(&mut s, ComponentKind::Ground, at, Orientation::default());
        let far = LabelOffset { x: 5000, y: -5000 };
        assert!(set_label_offset(&mut s, LabelOwner::Component(r), far));
        assert_eq!(
            s.components[0].label_offset,
            Some(LabelOffset {
                x: LabelOffset::LIMIT,
                y: -LabelOffset::LIMIT
            })
        );
        assert!(!set_label_offset(&mut s, LabelOwner::Component(g), far));
        assert!(!set_label_offset(
            &mut s,
            LabelOwner::Node(LabelId(99)),
            far
        ));
    }

    #[test]
    fn copies_and_undo_keep_each_ground_kind() {
        for kind in ComponentKind::ALL.into_iter().filter(|k| k.is_ground()) {
            let mut doc = Document::default();
            let id = doc.apply(|s| place_component(s, kind, p(0, 0), Orientation::default()));
            let sel = Selection {
                components: [id].into(),
                ..Selection::default()
            };
            let clip = copy_items(&doc.schematic, &sel);
            doc.apply(|s| paste(s, &clip, p(5, 0)));
            let kinds: Vec<_> = doc.schematic.components.iter().map(|c| c.kind()).collect();
            assert_eq!(kinds, [kind, kind]);
            assert!(doc.undo());
            assert_eq!(doc.schematic.components[0].kind(), kind);
            let far = LabelOffset { x: 1, y: 1 };
            assert!(!set_label_offset(
                &mut doc.schematic,
                LabelOwner::Component(id),
                far
            ));
        }
    }

    #[test]
    fn place_assigns_lowest_free_designator() {
        let mut s = Schematic::default();
        let r1 = place_component(
            &mut s,
            ComponentKind::Resistor,
            p(0, 0),
            Orientation::default(),
        );
        let r2 = place_component(
            &mut s,
            ComponentKind::Resistor,
            p(10, 0),
            Orientation::default(),
        );
        assert_eq!(
            s.component(r1)
                .unwrap()
                .designator
                .as_ref()
                .unwrap()
                .as_str(),
            "R1"
        );
        assert_eq!(
            s.component(r2)
                .unwrap()
                .designator
                .as_ref()
                .unwrap()
                .as_str(),
            "R2"
        );
        let sel = Selection {
            components: [r1].into(),
            ..Selection::default()
        };
        delete_items(&mut s, &sel);
        let r = place_component(
            &mut s,
            ComponentKind::Resistor,
            p(0, 0),
            Orientation::default(),
        );
        assert_eq!(
            s.component(r)
                .unwrap()
                .designator
                .as_ref()
                .unwrap()
                .as_str(),
            "R1"
        );
        let g = place_component(
            &mut s,
            ComponentKind::Ground,
            p(0, 5),
            Orientation::default(),
        );
        assert!(s.component(g).unwrap().designator.is_none());
    }

    #[test]
    fn add_wire_validates() {
        let mut s = Schematic::default();
        assert!(add_wire(&mut s, &[p(0, 0), p(3, 0), p(3, 3)]).is_ok());
        assert!(add_wire(&mut s, &[p(0, 0), p(3, 3)]).is_err());
    }

    /// R1 at (0,0) has terminals (-2,0) and (2,0); a wire runs from (2,0) to (6,0).
    fn resistor_with_wire() -> (Schematic, ComponentId, WireId) {
        let mut s = Schematic::default();
        let r = place_component(
            &mut s,
            ComponentKind::Resistor,
            p(0, 0),
            Orientation::default(),
        );
        let w = add_wire(&mut s, &[p(2, 0), p(6, 0)]).unwrap();
        (s, r, w)
    }

    fn wire(s: &Schematic, id: WireId) -> &Wire {
        s.wires.iter().find(|w| w.id == id).unwrap()
    }

    #[test]
    fn move_stretches_attached_wires() {
        let (mut s, r, w) = resistor_with_wire();
        let sel = Selection {
            components: [r].into(),
            ..Selection::default()
        };
        move_items(&mut s, &sel, p(0, 3));
        let terminal = s.component(r).unwrap().terminal_points()[1];
        assert_eq!(terminal, p(2, 3));
        let w = wire(&s, w);
        assert!(w.points().contains(&p(2, 3)));
        assert!(w.points().contains(&p(6, 0)));
        // Every segment is orthogonal (Wire::new would have failed otherwise) and connected.
        let conn = Connectivity::build(&s, &Default::default());
        assert_eq!(conn.net_of_point(p(6, 0)), conn.net_of_point(p(2, 3)));
    }

    #[test]
    fn rotate_and_mirror_keep_wires_attached() {
        let (mut s, r, w) = resistor_with_wire();
        let sel = Selection {
            components: [r].into(),
            ..Selection::default()
        };
        rotate_items(&mut s, &sel);
        let t = s.component(r).unwrap().terminal_points();
        assert!(t.iter().any(|&q| wire(&s, w).points().contains(&q)));
        mirror_items(&mut s, &sel);
        let t = s.component(r).unwrap().terminal_points();
        assert!(t.iter().any(|&q| wire(&s, w).points().contains(&q)));
        assert!(wire(&s, w).points().contains(&p(6, 0)));
    }

    #[test]
    fn delete_leaves_dangling_wires() {
        let (mut s, r, w) = resistor_with_wire();
        let sel = Selection {
            components: [r].into(),
            ..Selection::default()
        };
        delete_items(&mut s, &sel);
        assert!(s.components.is_empty());
        assert!(s.wires.iter().any(|x| x.id == w));
    }

    #[test]
    fn copy_paste_gets_new_designators_same_params() {
        let (mut s, r, _) = resistor_with_wire();
        assert!(set_param(&mut s, r, "r", Value::new("4.7k")));
        let sel = Selection {
            components: [r].into(),
            ..Selection::default()
        };
        let clip = copy_items(&s, &sel);
        let pasted = paste(&mut s, &clip, p(2, 2));
        let new_id = *pasted.components.iter().next().unwrap();
        let c = s.component(new_id).unwrap();
        assert_eq!(c.designator.as_ref().unwrap().as_str(), "R2");
        assert_eq!(c.params.get("r").unwrap().as_str(), "4.7k");
        assert_eq!(c.position, p(2, 2));
    }

    #[test]
    fn new_designators_skip_elements_written_in_text_blocks() {
        let mut s = Schematic::default();
        add_text_block(
            &mut s,
            p(0, 9),
            "* X9 comment\n  x1 a b sub\nR1 a 0 1k\n.tran 1u 1m",
            TextOrigin::User,
        );
        assert!(s.taken_designators().contains(&"x1"));
        let r = place_component(&mut s, ComponentKind::Resistor, p(0, 0), Default::default());
        assert_eq!(
            s.component(r)
                .unwrap()
                .designator
                .as_ref()
                .unwrap()
                .as_str(),
            "R2"
        );
        let clip = copy_items(
            &s,
            &Selection {
                components: [r].into(),
                ..Selection::default()
            },
        );
        add_text_block(&mut s, p(0, 20), "R3 b 0 1k", TextOrigin::User);
        let pasted = paste(&mut s, &clip, p(0, 4));
        let id = *pasted.components.iter().next().unwrap();
        assert_eq!(
            s.component(id)
                .unwrap()
                .designator
                .as_ref()
                .unwrap()
                .as_str(),
            "R4"
        );
    }

    #[test]
    fn pasting_keeps_a_sense_name_only_while_it_is_free() {
        let mut s = Schematic::default();
        let f = place_component(&mut s, ComponentKind::Cccs, p(0, 0), Default::default());
        let sense = Designator::new("Vsense", 'V').unwrap();
        s.component_mut(f)
            .unwrap()
            .params
            .set_sense(Some(sense.clone()));
        let only = Selection {
            components: [f].into(),
            ..Selection::default()
        };
        let clip = copy_items(&s, &only);
        // Copy: the original still holds the name.
        let pasted = paste(&mut s, &clip, p(0, 8));
        let copy = *pasted.components.iter().next().unwrap();
        assert_eq!(s.component(copy).unwrap().params.sense_name(), None);
        // Cut: the name is free again.
        delete_items(
            &mut s,
            &Selection {
                components: [f, copy].into(),
                ..Selection::default()
            },
        );
        let pasted = paste(&mut s, &clip, p(0, 16));
        let back = *pasted.components.iter().next().unwrap();
        assert_eq!(s.component(back).unwrap().params.sense_name(), Some(&sense));
        // A new voltage source does not take the kept name's number.
        let mut t = Schematic::default();
        let f = place_component(&mut t, ComponentKind::Ccvs, p(0, 0), Default::default());
        t.component_mut(f)
            .unwrap()
            .params
            .set_sense(Some(Designator::new("V1", 'V').unwrap()));
        let v = place_component(
            &mut t,
            ComponentKind::DcVoltageSource,
            p(9, 0),
            Default::default(),
        );
        assert_eq!(
            t.component(v)
                .unwrap()
                .designator
                .as_ref()
                .unwrap()
                .as_str(),
            "V2"
        );
    }

    /// The point five units away from a terminal, straight out of the symbol.
    fn stub_end(terminal: GridPoint, offset: GridPoint) -> GridPoint {
        if offset.x != 0 {
            terminal + GridPoint::new(5 * offset.x.signum(), 0)
        } else if offset.y != 0 {
            terminal + GridPoint::new(0, 5 * offset.y.signum())
        } else {
            terminal + GridPoint::new(0, 5)
        }
    }

    /// Every editor operation works for every component kind (FR-018 of feature 002).
    #[test]
    fn every_kind_supports_every_edit() {
        for kind in ComponentKind::ALL {
            let mut doc = crate::document::Document::new();
            let (id, wires) = doc.apply(|s| {
                let id = place_component(s, kind, p(0, 0), Default::default());
                if kind == ComponentKind::Nmos {
                    s.component_mut(id).unwrap().params.set_bulk_exposed(true);
                }
                let c = s.component(id).unwrap().clone();
                let wires: Vec<WireId> = c
                    .terminal_points()
                    .into_iter()
                    .zip(c.params.terminals())
                    .map(|(t, terminal)| add_wire(s, &[t, stub_end(t, terminal.offset)]).unwrap())
                    .collect();
                (id, wires)
            });
            let original = doc.schematic.component(id).unwrap().params.clone();
            let only = Selection {
                components: [id].into(),
                ..Selection::default()
            };
            let attached = |s: &Schematic, what: &str| {
                let c = s.component(id).unwrap();
                for (point, wire_id) in c.terminal_points().into_iter().zip(&wires) {
                    let (a, b) = wire(s, *wire_id).ends();
                    assert!(a == point || b == point, "{kind:?} after {what}: {point:?}");
                }
                assert_eq!(c.params, original, "{kind:?} after {what}");
            };
            doc.apply(|s| move_items(s, &only, p(3, 4)));
            attached(&doc.schematic, "move");
            for _ in 0..4 {
                doc.apply(|s| rotate_items(s, &only));
                attached(&doc.schematic, "rotate");
            }
            doc.apply(|s| mirror_items(s, &only));
            attached(&doc.schematic, "mirror");

            let clip = copy_items(&doc.schematic, &only);
            let pasted = doc.apply(|s| paste(s, &clip, p(0, 30)));
            let copy = *pasted.components.iter().next().unwrap();
            let copied = doc.schematic.component(copy).unwrap();
            assert_eq!(copied.params, original, "{kind:?} after paste");
            if let Some(designator) = &copied.designator {
                assert_ne!(
                    Some(designator),
                    doc.schematic.component(id).unwrap().designator.as_ref(),
                    "{kind:?}"
                );
            }

            let before_delete = doc.schematic.clone();
            doc.apply(|s| delete_items(s, &only));
            assert!(doc.schematic.component(id).is_none(), "{kind:?}");
            assert_eq!(doc.schematic.wires.len(), wires.len(), "{kind:?}");
            doc.undo();
            assert!(
                doc.schematic.content_eq(&before_delete),
                "{kind:?} after undo"
            );
            doc.redo();
            assert!(doc.schematic.component(id).is_none(), "{kind:?} after redo");
        }
    }

    #[test]
    fn paintings_are_added_on_top_and_replaced() {
        use crate::painting::{PaintPoint, PaintingError, Stroke};
        let line = |x| Shape::Line {
            a: PaintPoint::new(0, 0),
            b: PaintPoint::new(x, 0),
            stroke: Stroke::default(),
        };
        let mut s = Schematic::default();
        let first = add_painting(&mut s, line(10)).unwrap();
        let second = add_painting(&mut s, line(20)).unwrap();
        assert_eq!(
            s.paintings.iter().map(|p| p.id).collect::<Vec<_>>(),
            [first, second]
        );
        assert_eq!(
            add_painting(&mut s, line(0)),
            Err(PaintingError::SamePoints)
        );
        assert_eq!(set_painting(&mut s, first, line(30)), Ok(true));
        assert_eq!(s.paintings[0].shape, line(30));
        assert_eq!(
            set_painting(&mut s, first, line(0)),
            Err(PaintingError::SamePoints)
        );
        assert_eq!(s.paintings[0].shape, line(30));
        assert_eq!(set_painting(&mut s, PaintingId(99), line(5)), Ok(false));
        assert!(
            !Selection {
                paintings: [first].into(),
                ..Selection::default()
            }
            .is_empty()
        );
    }

    #[test]
    fn paintings_are_selected_by_select_all_and_deleted() {
        use crate::painting::{PaintPoint, Stroke};
        let mut s = Schematic::default();
        let ids: Vec<PaintingId> = (1..4)
            .map(|i| {
                let line = Shape::Line {
                    a: PaintPoint::new(0, 0),
                    b: PaintPoint::new(i * 10, 0),
                    stroke: Stroke::default(),
                };
                add_painting(&mut s, line).unwrap()
            })
            .collect();
        assert_eq!(select_all(&s).paintings, ids.iter().copied().collect());
        let sel = Selection {
            paintings: [ids[1]].into(),
            ..Selection::default()
        };
        delete_items(&mut s, &sel);
        let left: Vec<PaintingId> = s.paintings.iter().map(|p| p.id).collect();
        assert_eq!(left, [ids[0], ids[2]]);
    }

    #[test]
    fn paintings_move_turn_mirror_and_paste() {
        use crate::painting::Stroke;
        let line = |a: (i32, i32), b: (i32, i32)| Shape::Line {
            a: PaintPoint::new(a.0, a.1),
            b: PaintPoint::new(b.0, b.1),
            stroke: Stroke::default(),
        };
        let mut s = Schematic::default();
        let moved = add_painting(&mut s, line((0, 0), (40, 0))).unwrap();
        let other = add_painting(&mut s, line((0, 50), (40, 50))).unwrap();
        let sel = Selection {
            paintings: [moved].into(),
            ..Selection::default()
        };
        move_items(&mut s, &sel, GridPoint::new(1, 2));
        assert_eq!(s.paintings[0].shape, line((10, 20), (50, 20)));
        rotate_items(&mut s, &sel);
        assert_eq!(s.paintings[0].shape, line((30, 0), (30, 40)));
        rotate_items(&mut s, &sel);
        mirror_items(&mut s, &sel);
        assert_eq!(s.paintings[0].shape, line((10, 20), (50, 20)));
        assert_eq!(s.paintings[1].shape, line((0, 50), (40, 50)), "unselected");

        let both = Selection {
            paintings: [other, moved].into(),
            ..Selection::default()
        };
        let clip = copy_items(&s, &both);
        assert!(!clip.is_empty());
        let pasted = paste(&mut s, &clip, GridPoint::new(2, 2));
        assert_eq!(s.paintings.len(), 4);
        assert_eq!(s.paintings[2].shape, line((30, 40), (70, 40)));
        assert_eq!(s.paintings[3].shape, line((20, 70), (60, 70)));
        assert_eq!(
            pasted.paintings,
            [s.paintings[2].id, s.paintings[3].id].into()
        );
        assert!(!pasted.paintings.contains(&moved));
    }

    #[test]
    fn select_all_covers_everything() {
        let (mut s, _, _) = resistor_with_wire();
        add_label(&mut s, p(6, 0), NodeName::new("out").unwrap());
        add_text_block(&mut s, p(0, 10), ".op", TextOrigin::User);
        add_junction(&mut s, p(4, 0));
        let sel = select_all(&s);
        assert_eq!(sel.components.len(), 1);
        assert_eq!(sel.wires.len(), 1);
        assert_eq!(sel.labels.len(), 1);
        assert_eq!(sel.text_blocks.len(), 1);
        assert_eq!(sel.junctions.len(), 1);
        delete_items(&mut s, &sel);
        assert!(s.content_eq(&Schematic::default()));
    }
}
