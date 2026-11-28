//! Pure editing operations on a [`Schematic`].
//!
//! Every function mutates the schematic it is given and performs no I/O. Undo is provided by
//! [`crate::document::Document::apply`], which snapshots the schematic around these calls.

use std::collections::{BTreeSet, HashMap};

use crate::geometry::{GeometryError, GridPoint, Orientation};
use crate::units::Value;

use super::{
    Component, ComponentId, ComponentKind, ComponentParams, Designator, LabelId, NodeLabel,
    NodeName, Schematic, TextBlock, TextBlockId, TextOrigin, Wire, WireId, simplify,
};

/// Places a new component with default parameters and the lowest unused designator (FR-009).
pub fn place_component(
    s: &mut Schematic,
    kind: ComponentKind,
    at: GridPoint,
    orientation: Orientation,
) -> ComponentId {
    let designator = kind
        .letter()
        .map(|letter| Designator::next_free(letter, s.designators()));
    let id = ComponentId(s.allocate_id());
    s.components.push(Component {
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
}

impl Selection {
    /// Returns `true` when nothing is selected.
    pub fn is_empty(&self) -> bool {
        self.components.is_empty()
            && self.wires.is_empty()
            && self.labels.is_empty()
            && self.text_blocks.is_empty()
            && self.junctions.is_empty()
    }

    /// Adds every item of `other`.
    pub fn extend(&mut self, other: &Selection) {
        self.components.extend(other.components.iter().copied());
        self.wires.extend(other.wires.iter().copied());
        self.labels.extend(other.labels.iter().copied());
        self.text_blocks.extend(other.text_blocks.iter().copied());
        self.junctions.extend(other.junctions.iter().copied());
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
    reattach(s, &moved_points, sel);
}

/// Rotates each selected component 90° about its own origin, keeping attached wires attached.
pub fn rotate_items(s: &mut Schematic, sel: &Selection) {
    reorient(s, sel, Orientation::rotated);
}

/// Mirrors each selected component horizontally about its own origin, keeping wires attached.
pub fn mirror_items(s: &mut Schematic, sel: &Selection) {
    reorient(s, sel, Orientation::mirrored_on_screen);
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
}

impl ClipboardContent {
    /// Returns `true` when the clipboard holds nothing.
    pub fn is_empty(&self) -> bool {
        self.components.is_empty()
            && self.wires.is_empty()
            && self.labels.is_empty()
            && self.text_blocks.is_empty()
            && self.junctions.is_empty()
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
        if let Some(letter) = c.kind().letter() {
            c.designator = Some(Designator::next_free(letter, s.designators()));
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
    sel
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::connectivity::Connectivity;

    fn p(x: i32, y: i32) -> GridPoint {
        GridPoint::new(x, y)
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
