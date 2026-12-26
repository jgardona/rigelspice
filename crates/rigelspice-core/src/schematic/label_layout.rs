//! Where the labels of a drawing are written (feature 037).
//!
//! The solver knows only boxes, in grid units. The application measures the text, lists for every
//! label the places it may take, in order of preference, and describes what labels must not cover.
//! See `specs/037-label-overlap-avoidance/contracts/label-placement.md`.

use std::collections::HashMap;

use super::{ComponentId, LabelId};
use crate::geometry::{GridPoint, Segment};

/// Half the width that a wire keeps free.
const WIRE_HALF: f32 = 0.1;
/// Half the size that a junction dot keeps free.
const DOT_HALF: f32 = 0.2;
/// How far two boxes must reach into each other, on both axes, to overlap.
const TOUCH: f32 = 0.02;
/// The size of a cell of the obstacle index.
const CELL: f32 = 8.0;

/// An upright box.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Area {
    /// Smallest coordinates.
    pub min: (f32, f32),
    /// Greatest coordinates.
    pub max: (f32, f32),
}

impl Area {
    /// The box from `min` with the size `size`.
    pub fn from_min_size(min: (f32, f32), size: (f32, f32)) -> Self {
        Self {
            min,
            max: (min.0 + size.0, min.1 + size.1),
        }
    }

    /// The box with its center at `center` and the size `size`.
    pub fn from_center_size(center: (f32, f32), size: (f32, f32)) -> Self {
        Self::from_min_size((center.0 - size.0 / 2.0, center.1 - size.1 / 2.0), size)
    }

    /// The center of the box.
    pub fn center(&self) -> (f32, f32) {
        (
            (self.min.0 + self.max.0) / 2.0,
            (self.min.1 + self.max.1) / 2.0,
        )
    }

    /// Returns `true` when the point lies in the box or on its edge.
    pub fn contains(&self, p: (f32, f32)) -> bool {
        p.0 >= self.min.0 && p.0 <= self.max.0 && p.1 >= self.min.1 && p.1 <= self.max.1
    }

    /// The area shared with `other`, or zero when the two only touch.
    pub fn overlap(&self, other: &Area) -> f32 {
        let w = self.max.0.min(other.max.0) - self.min.0.max(other.min.0);
        let h = self.max.1.min(other.max.1) - self.min.1.max(other.min.1);
        if w > TOUCH && h > TOUCH { w * h } else { 0.0 }
    }

    /// The distance between the two boxes; zero when they touch or overlap.
    pub fn distance(&self, other: &Area) -> f32 {
        let dx = (other.min.0 - self.max.0)
            .max(self.min.0 - other.max.0)
            .max(0.0);
        let dy = (other.min.1 - self.max.1)
            .max(self.min.1 - other.max.1)
            .max(0.0);
        dx.hypot(dy)
    }

    fn holds(&self, other: &Area) -> bool {
        self.min.0 <= other.min.0 + TOUCH
            && self.min.1 <= other.min.1 + TOUCH
            && self.max.0 >= other.max.0 - TOUCH
            && self.max.1 >= other.max.1 - TOUCH
    }
}

/// Whose text a label is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum LabelOwner {
    /// The designator and value of a component, or the name of a meter.
    Component(ComponentId),
    /// The name of a node label.
    Node(LabelId),
}

/// One label to place.
#[derive(Clone, Debug, PartialEq)]
pub struct LabelRequest {
    /// Whose text it is.
    pub owner: LabelOwner,
    /// The places it may take, the preferred one first.
    pub candidates: Vec<Area>,
    /// What the text inks within a place, as boxes relative to its smallest corner, such as one
    /// per line. Empty: the whole place.
    pub parts: Vec<Area>,
    /// Set for a place chosen by hand: the first candidate is taken whatever lies there.
    pub fixed: bool,
    /// The symbol of the owner, to which the label must stay nearer than to any other. `None`
    /// for a node label, which belongs to a point.
    pub symbol: Option<Area>,
    /// The order in which labels that must move choose: owner position `(y, x)`, kind, text.
    pub order_key: (i32, i32, u8, String),
}

impl LabelRequest {
    /// What the label inks when it takes `area`.
    pub fn ink(&self, area: Area) -> impl Iterator<Item = Area> {
        let whole = self.parts.is_empty().then_some(area);
        let (x, y) = area.min;
        let parts = self.parts.iter().map(move |part| Area {
            min: (x + part.min.0, y + part.min.1),
            max: (x + part.max.0, y + part.max.1),
        });
        whole.into_iter().chain(parts)
    }
}

/// What labels must not cover.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Obstacles {
    /// Wire segments.
    pub wires: Vec<Segment>,
    /// Junction dots.
    pub dots: Vec<GridPoint>,
    /// Component symbols.
    pub symbols: Vec<Area>,
    /// Anything else, such as text blocks.
    pub boxes: Vec<Area>,
}

/// Where a label goes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Placement {
    /// Whose text it is.
    pub owner: LabelOwner,
    /// The area it takes.
    pub area: Area,
}

/// Boxes sorted into cells, so that a candidate is compared with its neighbors only.
#[derive(Default)]
struct Index {
    areas: Vec<Area>,
    cells: HashMap<(i32, i32), Vec<usize>>,
}

impl Index {
    fn cells_of(area: &Area) -> impl Iterator<Item = (i32, i32)> + use<> {
        let cell = |v: f32| (v / CELL).floor() as i32;
        let (x0, x1) = (cell(area.min.0), cell(area.max.0));
        let (y0, y1) = (cell(area.min.1), cell(area.max.1));
        (x0..=x1).flat_map(move |x| (y0..=y1).map(move |y| (x, y)))
    }

    fn add(&mut self, area: Area) {
        let i = self.areas.len();
        self.areas.push(area);
        for cell in Self::cells_of(&area) {
            self.cells.entry(cell).or_default().push(i);
        }
    }

    /// The boxes in the cells that `area` reaches, each once, in the order they were added.
    fn near(&self, area: &Area) -> Vec<Area> {
        let mut found: Vec<usize> = Self::cells_of(area)
            .filter_map(|cell| self.cells.get(&cell))
            .flatten()
            .copied()
            .collect();
        found.sort_unstable();
        found.dedup();
        found.into_iter().map(|i| self.areas[i]).collect()
    }

    fn overlap(&self, area: &Area) -> f32 {
        self.near(area).iter().map(|a| a.overlap(area)).sum()
    }

    fn is_free(&self, area: &Area) -> bool {
        self.overlap(area) == 0.0
    }
}

struct Board<'a> {
    obstacles: Index,
    labels: Index,
    symbols: &'a [Area],
    symbol_index: Index,
}

impl Board<'_> {
    fn is_free(&self, request: &LabelRequest, area: Area) -> bool {
        request
            .ink(area)
            .all(|part| self.obstacles.is_free(&part) && self.labels.is_free(&part))
    }

    /// Whether another symbol is nearer to `area` than the label's own.
    fn strays(&self, area: &Area, own: &Area) -> bool {
        let reach = area.distance(own);
        // Anything nearer than the own symbol lies within that distance.
        let around = Area {
            min: (area.min.0 - reach, area.min.1 - reach),
            max: (area.max.0 + reach, area.max.1 + reach),
        };
        !self.symbols.is_empty()
            && self
                .symbol_index
                .near(&around)
                .iter()
                .any(|other| !own.holds(other) && area.distance(other) < reach - TOUCH)
    }

    /// The candidate of `request` to use: the first free one, else the one that covers least.
    fn choose(&self, request: &LabelRequest) -> Option<Area> {
        let free = request.candidates.iter().enumerate().find(|(i, area)| {
            self.is_free(request, **area)
                && (*i == 0 || !request.symbol.is_some_and(|own| self.strays(area, &own)))
        });
        if let Some((_, &area)) = free {
            return Some(area);
        }
        let cost = |area: &Area| {
            request.ink(*area).fold((0.0, 0.0), |(a, b), part| {
                (
                    a + self.labels.overlap(&part),
                    b + self.obstacles.overlap(&part),
                )
            })
        };
        request.candidates.iter().copied().min_by(|a, b| {
            let (a, b) = (cost(a), cost(b));
            a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1))
        })
    }
}

/// Places every label. The result does not depend on the order of the lists it is given, and is
/// sorted by owner. A request without a candidate has no placement.
pub fn place(requests: &[LabelRequest], obstacles: &Obstacles) -> Vec<Placement> {
    let mut boxes: Vec<Area> = obstacles
        .wires
        .iter()
        .map(|w| {
            let (a, b) = (w.a(), w.b());
            Area {
                min: (
                    a.x.min(b.x) as f32 - WIRE_HALF,
                    a.y.min(b.y) as f32 - WIRE_HALF,
                ),
                max: (
                    a.x.max(b.x) as f32 + WIRE_HALF,
                    a.y.max(b.y) as f32 + WIRE_HALF,
                ),
            }
        })
        .collect();
    boxes.extend(obstacles.dots.iter().map(|d| {
        Area::from_center_size((d.x as f32, d.y as f32), (2.0 * DOT_HALF, 2.0 * DOT_HALF))
    }));
    boxes.extend(&obstacles.symbols);
    boxes.extend(&obstacles.boxes);
    // Sorted, so that sums of overlaps are the same whatever order the lists are in.
    boxes.sort_by(|a, b| {
        a.min
            .0
            .total_cmp(&b.min.0)
            .then(a.min.1.total_cmp(&b.min.1))
            .then(a.max.0.total_cmp(&b.max.0))
            .then(a.max.1.total_cmp(&b.max.1))
    });

    let mut board = Board {
        obstacles: Index::default(),
        labels: Index::default(),
        symbols: &obstacles.symbols,
        symbol_index: Index::default(),
    };
    for area in boxes {
        board.obstacles.add(area);
    }
    for &area in &obstacles.symbols {
        board.symbol_index.add(area);
    }

    let mut order: Vec<&LabelRequest> = requests.iter().collect();
    order.sort_by(|a, b| a.order_key.cmp(&b.order_key).then(a.owner.cmp(&b.owner)));

    let mut placed: Vec<Placement> = Vec::with_capacity(order.len());
    let mut take = |board: &mut Board<'_>, request: &LabelRequest, area| {
        for part in request.ink(area) {
            board.labels.add(part);
        }
        placed.push(Placement {
            owner: request.owner,
            area,
        });
    };
    // Places chosen by hand come first, then preferred places that are free, so that a label
    // that can stay is never pushed by one that has to move.
    for request in order.iter().filter(|r| r.fixed) {
        if let Some(&area) = request.candidates.first() {
            take(&mut board, request, area);
        }
    }
    let mut rest = Vec::new();
    for request in order.iter().filter(|r| !r.fixed) {
        match request.candidates.first() {
            Some(&area) if board.is_free(request, area) => take(&mut board, request, area),
            _ => rest.push(*request),
        }
    }
    for request in rest {
        if let Some(area) = board.choose(request) {
            take(&mut board, request, area);
        }
    }
    placed.sort_by_key(|p| p.owner);
    placed
}

#[cfg(test)]
mod tests {
    use super::*;

    fn area(x: f32, y: f32) -> Area {
        Area::from_min_size((x, y), (2.0, 1.0))
    }

    fn request(id: u64, candidates: &[Area]) -> LabelRequest {
        LabelRequest {
            owner: LabelOwner::Component(ComponentId(id)),
            candidates: candidates.to_vec(),
            parts: Vec::new(),
            fixed: false,
            symbol: None,
            order_key: (0, i32::try_from(id).unwrap(), 0, String::new()),
        }
    }

    fn areas(requests: &[LabelRequest], obstacles: &Obstacles) -> Vec<Area> {
        place(requests, obstacles).iter().map(|p| p.area).collect()
    }

    fn p(x: i32, y: i32) -> GridPoint {
        GridPoint::new(x, y)
    }

    #[test]
    fn the_first_free_candidate_wins() {
        let (a, b, c) = (area(0.0, 0.0), area(0.0, 5.0), area(0.0, 10.0));
        let taken = Obstacles {
            boxes: vec![a],
            ..Obstacles::default()
        };
        assert_eq!(areas(&[request(1, &[a, b, c])], &taken), [b]);
    }

    #[test]
    fn touching_edges_is_free() {
        let a = area(0.0, 0.0);
        let beside = Obstacles {
            boxes: vec![area(2.0, 0.0), area(0.0, 1.0)],
            ..Obstacles::default()
        };
        assert_eq!(areas(&[request(1, &[a, area(0.0, 5.0)])], &beside), [a]);
    }

    #[test]
    fn every_kind_of_obstacle_blocks() {
        let (a, b) = (area(0.0, 0.0), area(0.0, 5.0));
        let wire = Segment::new(p(1, -3), p(1, 3)).unwrap();
        let kinds = [
            Obstacles {
                wires: vec![wire],
                ..Obstacles::default()
            },
            Obstacles {
                dots: vec![p(1, 1)],
                ..Obstacles::default()
            },
            Obstacles {
                symbols: vec![area(1.0, 0.5)],
                ..Obstacles::default()
            },
            Obstacles {
                boxes: vec![area(1.0, 0.5)],
                ..Obstacles::default()
            },
        ];
        for obstacles in kinds {
            assert_eq!(areas(&[request(1, &[a, b])], &obstacles), [b]);
        }
        let other = [request(1, &[a]), request(2, &[a, b])];
        assert_eq!(areas(&other, &Obstacles::default()), [a, b]);
    }

    #[test]
    fn a_label_that_can_stay_is_not_pushed_by_one_that_moves() {
        let (a, b, c) = (area(0.0, 0.0), area(0.0, 5.0), area(0.0, 10.0));
        let taken = Obstacles {
            boxes: vec![a],
            ..Obstacles::default()
        };
        // The first in order would like `b`, which is the second one's own place.
        let requests = [request(1, &[a, b, c]), request(2, &[b, c])];
        assert_eq!(areas(&requests, &taken), [c, b]);
    }

    #[test]
    fn only_what_is_inked_has_to_be_clear() {
        let (a, b) = (area(0.0, 0.0), area(0.0, 5.0));
        let obstacles = Obstacles {
            boxes: vec![Area::from_min_size((1.0, 0.0), (1.0, 0.5))],
            ..Obstacles::default()
        };
        // A short first line and a long second one leave the upper right corner blank.
        let mut lines = request(1, &[a, b]);
        lines.parts = vec![
            Area::from_min_size((0.0, 0.0), (1.0, 0.5)),
            Area::from_min_size((0.0, 0.5), (2.0, 0.5)),
        ];
        assert_eq!(areas(&[lines], &obstacles), [a]);
        assert_eq!(areas(&[request(1, &[a, b])], &obstacles), [b]);
    }

    #[test]
    fn a_label_does_not_stray_to_another_symbol() {
        let own = Area::from_min_size((0.0, 0.0), (2.0, 2.0));
        let other = Area::from_min_size((0.0, 7.0), (2.0, 2.0));
        let near_other = area(0.0, 5.5);
        let near_own = area(3.0, 0.0);
        let blocked = area(0.0, -2.0);
        let mut r = request(1, &[blocked, near_other, near_own]);
        r.symbol = Some(own);
        let obstacles = Obstacles {
            symbols: vec![own, other],
            boxes: vec![blocked],
            ..Obstacles::default()
        };
        assert_eq!(areas(&[r], &obstacles), [near_own]);
    }

    #[test]
    fn without_a_free_place_the_least_covering_one_is_taken() {
        let (a, b) = (area(0.0, 0.0), area(10.0, 0.0));
        // Both are covered: `a` by another label, `b` by an obstacle.
        let obstacles = Obstacles {
            boxes: vec![b],
            ..Obstacles::default()
        };
        let requests = [request(1, &[a]), request(2, &[a, b])];
        assert_eq!(areas(&requests, &obstacles), [a, b]);
        // Less obstacle wins, then the earlier one.
        let half = area(11.0, 0.0);
        assert_eq!(areas(&[request(1, &[b, half])], &obstacles), [half]);
        let twice = Obstacles {
            boxes: vec![a, b],
            ..Obstacles::default()
        };
        assert_eq!(areas(&[request(1, &[b, a])], &twice), [b]);
    }

    #[test]
    fn a_fixed_label_keeps_its_place() {
        let a = area(0.0, 0.0);
        let mut fixed = request(2, &[a]);
        fixed.fixed = true;
        let obstacles = Obstacles {
            boxes: vec![a],
            ..Obstacles::default()
        };
        let moved = request(1, &[a, area(0.0, 5.0)]);
        assert_eq!(areas(&[moved, fixed], &obstacles), [area(0.0, 5.0), a]);
    }

    #[test]
    fn the_order_of_the_lists_does_not_matter() {
        let slots: Vec<Area> = (0..6).map(|i| area(0.0, i as f32 * 3.0)).collect();
        let mut requests: Vec<_> = (1..=5).map(|i| request(i, &slots)).collect();
        let mut obstacles = Obstacles {
            boxes: vec![slots[0], slots[2]],
            ..Obstacles::default()
        };
        let first = place(&requests, &obstacles);
        requests.reverse();
        obstacles.boxes.reverse();
        assert_eq!(place(&requests, &obstacles), first);
        assert_eq!(first.len(), 5, "every label has a place");
    }
}
