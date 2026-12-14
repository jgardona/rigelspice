//! Changes to a symbol: adding, selecting, moving, turning, resizing and copying its items and
//! pins (feature 034, User Story 1). The check before saving is [`Symbol::validate`].

use std::collections::BTreeSet;

use super::geometry::{self, Primitive, to_grid};
use super::{
    Align, FULL_TURN, Item, MAX_COORDINATE, MAX_ITEMS, MAX_PINS, Pin, Point, Symbol, SymbolError,
    UNITS_PER_GRID,
};

/// The step that the points of drawn items snap to, in symbol units. Pins snap to
/// [`UNITS_PER_GRID`].
pub const FINE_STEP: i32 = 10;

/// The width of a character as a part of the text height, to find a text under the pointer.
const CHARACTER_WIDTH: f32 = 0.55;

/// The items and pins that are selected, by their place in the symbol.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Selection {
    /// Drawn items.
    pub items: BTreeSet<usize>,
    /// Pins.
    pub pins: BTreeSet<usize>,
}

impl Selection {
    /// Whether nothing is selected.
    pub fn is_empty(&self) -> bool {
        self.items.is_empty() && self.pins.is_empty()
    }

    /// Only the element that `hit` names.
    pub fn of(hit: Hit) -> Self {
        let mut selection = Self::default();
        selection.toggle(hit);
        selection
    }

    /// Whether the element is selected.
    pub fn contains(&self, hit: Hit) -> bool {
        match hit {
            Hit::Item(i) => self.items.contains(&i),
            Hit::Pin(i) => self.pins.contains(&i),
        }
    }

    /// Selects the element, or deselects it when it is selected.
    pub fn toggle(&mut self, hit: Hit) {
        let (set, i) = match hit {
            Hit::Item(i) => (&mut self.items, i),
            Hit::Pin(i) => (&mut self.pins, i),
        };
        if !set.remove(&i) {
            set.insert(i);
        }
    }

    /// Everything of `symbol`.
    pub fn all(symbol: &Symbol) -> Self {
        Self {
            items: (0..symbol.items.len()).collect(),
            pins: (0..symbol.pins.len()).collect(),
        }
    }

    /// The step that a move of the selection goes by: pins stay on the grid.
    pub fn step(&self) -> i32 {
        if self.pins.is_empty() {
            FINE_STEP
        } else {
            UNITS_PER_GRID
        }
    }
}

/// An element under the pointer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hit {
    /// The drawn item at this place.
    Item(usize),
    /// The pin at this place.
    Pin(usize),
}

/// Items and pins taken from a symbol.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Clip {
    items: Vec<Item>,
    pins: Vec<Pin>,
}

impl Clip {
    /// Whether there is nothing to paste.
    pub fn is_empty(&self) -> bool {
        self.items.is_empty() && self.pins.is_empty()
    }
}

/// The multiple of `step` nearest to `value` symbol units, halves going up.
pub fn snap(value: f32, step: i32) -> i32 {
    let step = step.max(1);
    let steps = (value / step as f32 + 0.5).floor() as i32;
    steps
        .saturating_mul(step)
        .clamp(-MAX_COORDINATE, MAX_COORDINATE)
}

/// Adds a drawn item on top of the others and returns its place.
///
/// # Errors
///
/// Returns [`SymbolError`] when the item cannot be drawn or the symbol is full.
pub fn add_item(symbol: &mut Symbol, item: Item) -> Result<usize, SymbolError> {
    item.validate()?;
    if symbol.items.len() >= MAX_ITEMS {
        return Err(SymbolError::TooManyItems);
    }
    symbol.items.push(item);
    Ok(symbol.items.len() - 1)
}

/// Adds a pin at the end of the pin order and returns its place.
///
/// # Errors
///
/// Returns [`SymbolError::TooManyPins`] when the symbol is full.
pub fn add_pin(symbol: &mut Symbol, pin: Pin) -> Result<usize, SymbolError> {
    if symbol.pins.len() >= MAX_PINS {
        return Err(SymbolError::TooManyPins);
    }
    symbol.pins.push(pin);
    Ok(symbol.pins.len() - 1)
}

/// The label offset and alignment of a new pin whose name is on the `side` of its point.
pub fn label_beside(side: Align) -> Point {
    const AWAY: i32 = 2 * FINE_STEP;
    match side {
        Align::Center => Point::new(0, 0),
        Align::Left => Point::new(AWAY, 0),
        Align::Right => Point::new(-AWAY, 0),
        Align::Top => Point::new(0, AWAY),
        Align::Bottom => Point::new(0, -AWAY),
    }
}

/// Moves the pin at `from` to the place `to` of the pin order, and returns its new place.
pub fn reorder_pin(symbol: &mut Symbol, from: usize, to: usize) -> usize {
    if from >= symbol.pins.len() {
        return from;
    }
    let pin = symbol.pins.remove(from);
    let to = to.min(symbol.pins.len());
    symbol.pins.insert(to, pin);
    to
}

/// Removes the selected items and pins.
pub fn delete(symbol: &mut Symbol, selection: &Selection) {
    fn keep<T>(list: &mut Vec<T>, gone: &BTreeSet<usize>) {
        let mut i = 0;
        list.retain(|_| {
            let keep = !gone.contains(&i);
            i += 1;
            keep
        });
    }
    keep(&mut symbol.items, &selection.items);
    keep(&mut symbol.pins, &selection.pins);
}

/// Calls `change` on every point of an item.
fn each_point(item: &mut Item, mut change: impl FnMut(&mut Point)) {
    match item {
        Item::Line { a, b }
        | Item::Rect { a, b, .. }
        | Item::Ellipse { a, b, .. }
        | Item::Arc { a, b, .. }
        | Item::Coil { a, b }
        | Item::Zigzag { a, b } => {
            change(a);
            change(b);
        }
        Item::Triangle { p, q, r, .. } => {
            change(p);
            change(q);
            change(r);
        }
        Item::Text { at, .. } => change(at),
    }
}

/// The points of the selected items and pins.
fn selected_points<'a>(
    symbol: &'a Symbol,
    selection: &'a Selection,
) -> impl Iterator<Item = Point> + 'a {
    let items = selection.items.iter().filter_map(|&i| symbol.items.get(i));
    let pins = selection.pins.iter().filter_map(|&i| symbol.pins.get(i));
    items.flat_map(Item::points).chain(pins.map(|p| p.at))
}

/// The two opposite corners around the points of the selection.
fn extent(symbol: &Symbol, selection: &Selection) -> Option<(Point, Point)> {
    selected_points(symbol, selection).fold(None, |extent, p| {
        let (low, high) = extent.unwrap_or((p, p));
        Some((
            Point::new(low.x.min(p.x), low.y.min(p.y)),
            Point::new(high.x.max(p.x), high.y.max(p.y)),
        ))
    })
}

/// Moves the selection by `delta`. The movement stops where a point would leave the allowed
/// range. Returns the movement made.
pub fn translate(symbol: &mut Symbol, selection: &Selection, delta: Point) -> Point {
    let Some((low, high)) = extent(symbol, selection) else {
        return Point::default();
    };
    let limit = |d: i32, low: i32, high: i32| {
        let least = (-MAX_COORDINATE).saturating_sub(low).min(0);
        let most = MAX_COORDINATE.saturating_sub(high).max(0);
        d.clamp(least, most)
    };
    let delta = Point::new(limit(delta.x, low.x, high.x), limit(delta.y, low.y, high.y));
    let shift = |p: &mut Point| {
        p.x += delta.x;
        p.y += delta.y;
    };
    for &i in &selection.items {
        if let Some(item) = symbol.items.get_mut(i) {
            each_point(item, shift);
        }
    }
    for &i in &selection.pins {
        if let Some(pin) = symbol.pins.get_mut(i) {
            shift(&mut pin.at);
        }
    }
    delta
}

/// The grid point that the selection turns about, so that pins stay on the grid.
fn pivot(symbol: &Symbol, selection: &Selection) -> Option<Point> {
    let (low, high) = extent(symbol, selection)?;
    let middle = |a: i32, b: i32| snap((a as f32 + b as f32) / 2.0, UNITS_PER_GRID);
    Some(Point::new(middle(low.x, high.x), middle(low.y, high.y)))
}

/// The side that `align` is on after a quarter turn clockwise.
fn turned(align: Align) -> Align {
    match align {
        Align::Center => Align::Center,
        Align::Left => Align::Top,
        Align::Top => Align::Right,
        Align::Right => Align::Bottom,
        Align::Bottom => Align::Left,
    }
}

/// The side that `align` is on after mirroring left to right.
fn mirrored_side(align: Align) -> Align {
    match align {
        Align::Left => Align::Right,
        Align::Right => Align::Left,
        other => other,
    }
}

fn clamped(p: Point) -> Point {
    let range = |v: i32| v.clamp(-MAX_COORDINATE, MAX_COORDINATE);
    Point::new(range(p.x), range(p.y))
}

/// Turns the selection by a quarter turn clockwise about its middle.
pub fn rotate(symbol: &mut Symbol, selection: &Selection) {
    let Some(c) = pivot(symbol, selection) else {
        return;
    };
    // With y downwards, (x, y) → (−y, x) turns clockwise.
    let turn = |p: &mut Point| *p = clamped(Point::new(c.x - (p.y - c.y), c.y + (p.x - c.x)));
    for &i in &selection.items {
        let Some(item) = symbol.items.get_mut(i) else {
            continue;
        };
        each_point(item, turn);
        match item {
            // Angles grow counterclockwise.
            Item::Arc { start, .. } => *start = (*start - FULL_TURN / 4).rem_euclid(FULL_TURN),
            Item::Text { align, .. } => *align = turned(*align),
            _ => {}
        }
    }
    for &i in &selection.pins {
        if let Some(pin) = symbol.pins.get_mut(i) {
            turn(&mut pin.at);
            pin.label = Point::new(-pin.label.y, pin.label.x);
            pin.align = turned(pin.align);
        }
    }
}

/// Mirrors the selection left to right about its middle.
pub fn mirror(symbol: &mut Symbol, selection: &Selection) {
    let Some(c) = pivot(symbol, selection) else {
        return;
    };
    let flip = |p: &mut Point| *p = clamped(Point::new(2 * c.x - p.x, p.y));
    for &i in &selection.items {
        let Some(item) = symbol.items.get_mut(i) else {
            continue;
        };
        each_point(item, flip);
        match item {
            Item::Arc { start, span, .. } => {
                *start = (FULL_TURN / 2 - *start).rem_euclid(FULL_TURN);
                *span = -*span;
            }
            // The bumps are to the left of the direction of travel, which mirroring turns
            // into the right: exchanging the ends travels the other way.
            Item::Coil { a, b } | Item::Zigzag { a, b } => std::mem::swap(a, b),
            Item::Text { align, .. } => *align = mirrored_side(*align),
            _ => {}
        }
    }
    for &i in &selection.pins {
        if let Some(pin) = symbol.pins.get_mut(i) {
            flip(&mut pin.at);
            pin.label.x = -pin.label.x;
            pin.align = mirrored_side(pin.align);
        }
    }
}

/// The points of an item that can be dragged, in the order of their handle numbers: the ends of
/// a line, the corners of a triangle or of the box of the other items. A text has none.
pub fn handles(item: &Item) -> Vec<Point> {
    match item {
        Item::Line { a, b } => vec![*a, *b],
        Item::Triangle { p, q, r, .. } => vec![*p, *q, *r],
        Item::Rect { a, b, .. }
        | Item::Ellipse { a, b, .. }
        | Item::Arc { a, b, .. }
        | Item::Coil { a, b }
        | Item::Zigzag { a, b } => vec![
            Point::new(a.x.min(b.x), a.y.min(b.y)),
            Point::new(a.x.max(b.x), a.y.min(b.y)),
            Point::new(a.x.max(b.x), a.y.max(b.y)),
            Point::new(a.x.min(b.x), a.y.max(b.y)),
        ],
        Item::Text { .. } => Vec::new(),
    }
}

/// `item` with its handle number `handle` dragged to `to`, or `None` when that leaves nothing
/// that can be drawn.
pub fn resized(item: &Item, handle: usize, to: Point) -> Option<Item> {
    let corner = *handles(item).get(handle)?;
    let mut out = item.clone();
    match &mut out {
        Item::Line { a, b } => *[a, b].into_iter().nth(handle)? = to,
        Item::Triangle { p, q, r, .. } => *[p, q, r].into_iter().nth(handle)? = to,
        // The two points keep their parts, which give a coil its direction.
        Item::Rect { a, b, .. }
        | Item::Ellipse { a, b, .. }
        | Item::Arc { a, b, .. }
        | Item::Coil { a, b }
        | Item::Zigzag { a, b } => {
            if a.x == corner.x {
                a.x = to.x;
            } else {
                b.x = to.x;
            }
            if a.y == corner.y {
                a.y = to.y;
            } else {
                b.y = to.y;
            }
        }
        Item::Text { .. } => return None,
    }
    out.validate().ok().map(|()| out)
}

/// The distance from `p` to the segment from `a` to `b`.
fn distance(p: (f32, f32), a: (f32, f32), b: (f32, f32)) -> f32 {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let length = dx * dx + dy * dy;
    let t = if length > 0.0 {
        (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / length).clamp(0.0, 1.0)
    } else {
        0.0
    };
    (p.0 - a.0 - t * dx).hypot(p.1 - a.1 - t * dy)
}

/// Whether `p` is inside the polygon, by the even-odd rule.
fn inside_polygon(p: (f32, f32), polygon: &[(f32, f32)]) -> bool {
    let next = polygon.iter().cycle().skip(1);
    polygon
        .iter()
        .zip(next)
        .filter(|&(a, b)| {
            (a.1 > p.1) != (b.1 > p.1) && p.0 < a.0 + (p.1 - a.1) / (b.1 - a.1) * (b.0 - a.0)
        })
        .count()
        % 2
        == 1
}

/// The corners around a text, in grid units, estimated from its length.
fn text_box(at: (f32, f32), text: &str, size: f32, align: Align) -> ((f32, f32), (f32, f32)) {
    let width = text.chars().count() as f32 * size * CHARACTER_WIDTH;
    let x = match align {
        Align::Left => at.0,
        Align::Right => at.0 - width,
        _ => at.0 - width / 2.0,
    };
    let y = match align {
        Align::Top => at.1,
        Align::Bottom => at.1 - size,
        _ => at.1 - size / 2.0,
    };
    ((x, y), (x + width, y + size))
}

fn touches(primitive: &Primitive, p: (f32, f32), tolerance: f32) -> bool {
    match primitive {
        Primitive::Line(points) => points
            .windows(2)
            .any(|s| distance(p, s[0], s[1]) <= tolerance),
        Primitive::Fill(points) => inside_polygon(p, points),
        Primitive::Text {
            at,
            text,
            size,
            align,
        } => {
            let (low, high) = text_box(*at, text, *size, *align);
            p.0 >= low.0 - tolerance
                && p.0 <= high.0 + tolerance
                && p.1 >= low.1 - tolerance
                && p.1 <= high.1 + tolerance
        }
    }
}

/// The element at `p`, in grid units, within `tolerance` of it. Pins come first, then the items
/// from the top.
pub fn hit(symbol: &Symbol, p: (f32, f32), tolerance: f32) -> Option<Hit> {
    let near = |at: Point| {
        let at = to_grid(at);
        (at.0 - p.0).hypot(at.1 - p.1) <= tolerance
    };
    if let Some(i) = symbol.pins.iter().rposition(|pin| near(pin.at)) {
        return Some(Hit::Pin(i));
    }
    symbol
        .items
        .iter()
        .rposition(|item| {
            geometry::primitives(item)
                .iter()
                .any(|primitive| touches(primitive, p, tolerance))
        })
        .map(Hit::Item)
}

/// The elements entirely inside the rectangle with the opposite corners `a` and `b`, in grid
/// units.
pub fn inside(symbol: &Symbol, a: (f32, f32), b: (f32, f32)) -> Selection {
    let (low, high) = ((a.0.min(b.0), a.1.min(b.1)), (a.0.max(b.0), a.1.max(b.1)));
    let within = |p: (f32, f32)| p.0 >= low.0 && p.0 <= high.0 && p.1 >= low.1 && p.1 <= high.1;
    let item_within = |item: &Item| {
        geometry::primitives(item)
            .iter()
            .all(|primitive| match primitive {
                Primitive::Line(points) | Primitive::Fill(points) => {
                    points.iter().all(|&p| within(p))
                }
                Primitive::Text {
                    at,
                    text,
                    size,
                    align,
                } => {
                    let (from, to) = text_box(*at, text, *size, *align);
                    within(from) && within(to)
                }
            })
    };
    Selection {
        items: (0..symbol.items.len())
            .filter(|&i| item_within(&symbol.items[i]))
            .collect(),
        pins: (0..symbol.pins.len())
            .filter(|&i| within(to_grid(symbol.pins[i].at)))
            .collect(),
    }
}

/// The selected items and pins.
pub fn copy(symbol: &Symbol, selection: &Selection) -> Clip {
    Clip {
        items: selection
            .items
            .iter()
            .filter_map(|&i| symbol.items.get(i).cloned())
            .collect(),
        pins: selection
            .pins
            .iter()
            .filter_map(|&i| symbol.pins.get(i).cloned())
            .collect(),
    }
}

/// Adds copies of the clip moved by `offset`, and returns them as the selection.
///
/// # Errors
///
/// Returns [`SymbolError`] when the symbol cannot hold them; it is then unchanged.
pub fn paste(symbol: &mut Symbol, clip: &Clip, offset: Point) -> Result<Selection, SymbolError> {
    if symbol.items.len() + clip.items.len() > MAX_ITEMS {
        return Err(SymbolError::TooManyItems);
    }
    if symbol.pins.len() + clip.pins.len() > MAX_PINS {
        return Err(SymbolError::TooManyPins);
    }
    let selection = Selection {
        items: (symbol.items.len()..symbol.items.len() + clip.items.len()).collect(),
        pins: (symbol.pins.len()..symbol.pins.len() + clip.pins.len()).collect(),
    };
    symbol.items.extend(clip.items.iter().cloned());
    symbol.pins.extend(clip.pins.iter().cloned());
    translate(symbol, &selection, offset);
    Ok(selection)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(x: i32, y: i32) -> Point {
        Point::new(x, y)
    }

    fn pin(name: &str, x: i32, y: i32) -> Pin {
        Pin {
            name: name.to_owned(),
            at: p(x, y),
            label: label_beside(Align::Left),
            align: Align::Left,
            show: true,
        }
    }

    fn rect(a: Point, b: Point) -> Item {
        Item::Rect {
            a,
            b,
            filled: false,
        }
    }

    fn sample() -> Symbol {
        let mut s = Symbol::new("s");
        add_item(&mut s, rect(p(0, 0), p(200, 400))).unwrap();
        add_item(
            &mut s,
            Item::Line {
                a: p(200, 200),
                b: p(400, 200),
            },
        )
        .unwrap();
        add_pin(&mut s, pin("a", 400, 200)).unwrap();
        add_pin(&mut s, pin("b", 0, 0)).unwrap();
        s
    }

    #[test]
    fn adding_checks_the_item_and_the_limits() {
        let mut s = Symbol::new("s");
        assert!(add_item(&mut s, rect(p(0, 0), p(0, 10))).is_err());
        assert!(s.items.is_empty());
        for i in 0..MAX_PINS {
            add_pin(&mut s, pin("", i as i32 * 100, 0)).unwrap();
        }
        assert_eq!(
            add_pin(&mut s, pin("", 0, 100)),
            Err(SymbolError::TooManyPins)
        );
    }

    #[test]
    fn deleting_removes_only_the_selection() {
        let mut s = sample();
        let selection = Selection {
            items: [0].into(),
            pins: [1].into(),
        };
        delete(&mut s, &selection);
        assert_eq!(s.items.len(), 1);
        assert_eq!(s.pins.len(), 1);
        assert_eq!(s.pins[0].name, "a");
    }

    #[test]
    fn moving_stops_at_the_range() {
        let mut s = sample();
        let all = Selection::all(&s);
        assert_eq!(translate(&mut s, &all, p(100, -100)), p(100, -100));
        assert_eq!(s.pins[0].at, p(500, 100));
        let moved = translate(&mut s, &all, p(1_000_000, 0));
        assert_eq!(moved, p(MAX_COORDINATE - 500, 0));
        assert_eq!(s.validate(), Ok(()));
    }

    #[test]
    fn four_turns_and_two_mirrors_give_the_same_symbol() {
        let mut s = sample();
        s.items.push(Item::Arc {
            a: p(0, 0),
            b: p(200, 400),
            start: 100,
            span: 1000,
        });
        s.items.push(Item::Coil {
            a: p(0, 0),
            b: p(400, 200),
        });
        s.items.push(Item::Text {
            at: p(100, 0),
            text: "t".into(),
            size: 100,
            align: Align::Left,
        });
        let start = s.clone();
        let all = Selection::all(&s);
        for _ in 0..4 {
            rotate(&mut s, &all);
            assert_eq!(s.validate(), Ok(()));
        }
        // The pivot is a grid point near the middle, so the symbol may have moved as a whole.
        let back = Point::new(
            start.pins[0].at.x - s.pins[0].at.x,
            start.pins[0].at.y - s.pins[0].at.y,
        );
        translate(&mut s, &all, back);
        assert_eq!(s, start);
        mirror(&mut s, &all);
        mirror(&mut s, &all);
        assert_eq!(s, start);
    }

    #[test]
    fn a_mirrored_drawing_is_the_mirror_image() {
        let mut s = Symbol::new("s");
        s.items = vec![
            Item::Coil {
                a: p(-200, -100),
                b: p(200, 100),
            },
            Item::Coil {
                a: p(-100, -200),
                b: p(100, 200),
            },
            Item::Arc {
                a: p(-200, -100),
                b: p(200, 100),
                start: 30 * 16,
                span: 90 * 16,
            },
        ];
        let before: Vec<_> = s.items.iter().map(geometry::primitives).collect();
        let all = Selection::all(&s);
        mirror(&mut s, &all);
        for (item, before) in s.items.iter().zip(before) {
            let (Primitive::Line(now), Primitive::Line(was)) =
                (&geometry::primitives(item)[0], &before[0])
            else {
                panic!("lines expected")
            };
            for q in was {
                assert!(
                    now.iter()
                        .any(|r| (r.0 + q.0).abs() < 1e-3 && (r.1 - q.1).abs() < 1e-3),
                    "{item:?}: no mirror image of {q:?}"
                );
            }
        }
    }

    #[test]
    fn a_turn_takes_right_to_down() {
        let mut s = Symbol::new("s");
        s.pins = vec![pin("a", 0, 0), pin("b", 200, 0)];
        let all = Selection::all(&s);
        rotate(&mut s, &all);
        assert_eq!((s.pins[0].at, s.pins[1].at), (p(100, -100), p(100, 100)));
        assert_eq!(s.pins[0].align, Align::Top);
        assert_eq!(s.pins[0].label, p(0, 20));
    }

    #[test]
    fn handles_resize_without_exchanging_the_points() {
        let coil = Item::Coil {
            a: p(400, 100),
            b: p(0, -100),
        };
        // Handle 1 is the top right corner: x of `a`, y of `b`.
        assert_eq!(
            resized(&coil, 1, p(600, -200)),
            Some(Item::Coil {
                a: p(600, 100),
                b: p(0, -200)
            })
        );
        assert_eq!(resized(&coil, 0, p(400, 0)), None, "no width left");
        let line = Item::Line {
            a: p(0, 0),
            b: p(100, 0),
        };
        assert_eq!(
            resized(&line, 1, p(100, 100)),
            Some(Item::Line {
                a: p(0, 0),
                b: p(100, 100)
            })
        );
        assert_eq!(resized(&line, 2, p(0, 0)), None);
    }

    #[test]
    fn hit_finds_pins_then_the_topmost_item() {
        let s = sample();
        assert_eq!(hit(&s, (4.0, 2.0), 0.3), Some(Hit::Pin(0)));
        assert_eq!(hit(&s, (3.0, 2.1), 0.3), Some(Hit::Item(1)));
        assert_eq!(hit(&s, (2.0, 3.0), 0.3), Some(Hit::Item(0)));
        assert_eq!(hit(&s, (1.0, 2.0), 0.3), None, "inside an empty rectangle");
    }

    #[test]
    fn an_area_takes_what_lies_inside_it() {
        let s = sample();
        let selection = inside(&s, (4.5, 3.0), (1.5, 1.0));
        assert_eq!(selection.items, [1].into());
        assert_eq!(selection.pins, [0].into());
    }

    #[test]
    fn pasting_adds_moved_copies_or_nothing() {
        let mut s = sample();
        let clip = copy(&s, &Selection::all(&s));
        let pasted = paste(&mut s, &clip, p(100, 100)).unwrap();
        assert_eq!(pasted.items, [2, 3].into());
        assert_eq!(s.pins[2].at, p(500, 300));
        assert_eq!(s.pins[2].name, "a");
        let full = s.clone();
        for i in s.pins.len()..MAX_PINS {
            add_pin(&mut s, pin("", i as i32 * 100, 900)).unwrap();
        }
        let before = s.clone();
        assert_eq!(
            paste(&mut s, &copy(&full, &Selection::all(&full)), p(0, 0)),
            Err(SymbolError::TooManyPins)
        );
        assert_eq!(s, before);
    }

    #[test]
    fn the_pin_order_can_be_changed() {
        let mut s = sample();
        assert_eq!(reorder_pin(&mut s, 1, 0), 0);
        assert_eq!(s.pins[0].name, "b");
        assert_eq!(reorder_pin(&mut s, 0, 99), 1);
        assert_eq!(s.pins[1].name, "b");
    }

    #[test]
    fn saving_is_refused_for_pins_at_one_point_or_off_the_grid() {
        let mut s = sample();
        add_pin(&mut s, pin("c", 0, 0)).unwrap();
        assert_eq!(
            s.validate(),
            Err(SymbolError::SamePoint("b".into(), "c".into()))
        );
        s.pins[2].at = p(10, 0);
        assert_eq!(s.validate(), Err(SymbolError::OffGrid("c".into())));
    }

    #[test]
    fn snapping_goes_to_the_nearest_step() {
        assert_eq!(snap(149.0, 100), 100);
        assert_eq!(snap(150.0, 100), 200);
        assert_eq!(snap(-14.0, 10), -10);
        assert_eq!(snap(1e12, 10), MAX_COORDINATE);
    }
}
