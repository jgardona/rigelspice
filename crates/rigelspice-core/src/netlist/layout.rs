//! Deterministic automatic placement of imported elements (research R6).
//!
//! Components go on a grid in netlist order, wrapping after ⌈√n⌉ columns. Every terminal gets a
//! one-unit stub wire ending in a node label named after the original node, or in a ground
//! symbol for node `0`/`gnd`. The layout never overlaps and always gives the same result for
//! the same input.

use crate::geometry::{GridPoint, Orientation};
use crate::schematic::designator::is_ground_name;
use crate::schematic::edit::{add_label, add_wire};
use crate::schematic::{
    Component, ComponentId, ComponentKind, ComponentParams, NodeName, Schematic,
};

use super::elements::ParsedElement;

/// Horizontal distance between placed components, in grid units.
pub const PITCH_X: i32 = 12;
/// Vertical distance between placed components, in grid units.
pub const PITCH_Y: i32 = 10;

/// Returns the number of grid columns used for `n` components.
pub fn columns(n: usize) -> usize {
    let mut c = 1;
    while c * c < n {
        c += 1;
    }
    c
}

/// Returns the origin of the `index`-th of `n` components placed from `origin`.
pub fn grid_position(origin: GridPoint, index: usize, n: usize) -> GridPoint {
    let cols = columns(n);
    let col = (index % cols) as i32;
    let row = (index / cols) as i32;
    GridPoint::new(origin.x + 3 + col * PITCH_X, origin.y + 3 + row * PITCH_Y)
}

/// Returns the y coordinate just below the rows used by `n` components placed from `origin`.
pub fn bottom(origin: GridPoint, n: usize) -> i32 {
    let rows = n.div_ceil(columns(n).max(1)) as i32;
    origin.y + rows * PITCH_Y + 1
}

fn outward(offset: GridPoint) -> GridPoint {
    if offset.x.abs() >= offset.y.abs() {
        GridPoint::new(offset.x.signum(), 0)
    } else {
        GridPoint::new(0, offset.y.signum())
    }
}

/// Places `elements` starting at `origin`, with stubs and labels, and returns their ids.
///
/// Every node name must be a ground name or valid as a [`NodeName`]; the importer checks this
/// before calling. Invalid names are skipped (the terminal stays unconnected).
pub fn place(
    s: &mut Schematic,
    elements: Vec<ParsedElement>,
    origin: GridPoint,
) -> Vec<ComponentId> {
    let n = elements.len();
    let mut ids = Vec::with_capacity(n);
    for (index, element) in elements.into_iter().enumerate() {
        let position = grid_position(origin, index, n);
        let id = ComponentId(s.allocate_id());
        let component = Component {
            label_offset: None,
            id,
            designator: Some(element.designator),
            position,
            orientation: Orientation::default(),
            params: element.params,
        };
        let terminals: Vec<(GridPoint, GridPoint)> = component
            .params
            .terminals()
            .iter()
            .map(|t| (position + t.offset, outward(t.offset)))
            .collect();
        s.components.push(component);
        ids.push(id);
        for ((point, direction), node) in terminals.into_iter().zip(element.nodes) {
            let end = point + direction;
            if add_wire(s, &[point, end]).is_err() {
                continue;
            }
            if is_ground_name(&node) {
                let gid = ComponentId(s.allocate_id());
                s.components.push(Component {
                    label_offset: None,
                    id: gid,
                    designator: None,
                    position: end,
                    orientation: Orientation::default(),
                    params: ComponentParams::defaults(ComponentKind::Ground),
                });
            } else if let Ok(name) = NodeName::new(&node) {
                add_label(s, end, name);
            }
        }
    }
    ids
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn columns_grow_with_square_root() {
        assert_eq!(columns(1), 1);
        assert_eq!(columns(4), 2);
        assert_eq!(columns(5), 3);
        assert_eq!(columns(9), 3);
    }

    #[test]
    fn positions_do_not_overlap() {
        let o = GridPoint::new(0, 0);
        let n = 10;
        let mut seen = std::collections::HashSet::new();
        for i in 0..n {
            assert!(seen.insert(grid_position(o, i, n)));
        }
        assert!(bottom(o, n) > grid_position(o, n - 1, n).y + 3);
    }
}
