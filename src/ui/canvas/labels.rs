//! The labels of the drawing: designators and values, meter names and node names (feature 037).
//!
//! Their text is measured here and the drawing described as boxes; where each one goes is decided
//! by [`rigelspice_core::schematic::label_layout`]. They are drawn and hit-tested where it puts
//! them.

use std::collections::HashMap;

use eframe::egui::{Color32, FontFamily, FontId, Painter, Vec2, vec2};
use rigelspice_core::geometry::{GridPoint, Orientation, Rotation};
use rigelspice_core::schematic::label_layout::{
    Area, LabelOwner, LabelRequest, Obstacles, Placement, place,
};
use rigelspice_core::schematic::{
    Component, ComponentKind, LabelOffset, NodeLabel, Schematic, TextBlock, Wire,
};

use super::gv;
use super::symbols::{
    COMPONENT_TEXT, LABEL_TEXT, drawn_extent, meter_body_extent, meter_extent, orient,
    symbol_center, symbol_half_extent, text_above, text_block_size, value_area,
};

/// The font size that text is measured with, in points. Measuring at one size gives the same
/// places at every zoom.
const MEASURE: f32 = 42.0;
/// Added to the width of a text, for the rounding of glyphs at other sizes.
const MARGIN: f32 = 0.05;
/// The blank part of a line of text above its letters and below them, in grid units, which the
/// area of a component's label leaves out.
pub(crate) const LINE_INSET: f32 = 0.2;
/// Between a symbol and a label beside it.
const SIDE_GAP: f32 = 0.4;
/// Between a symbol and a label above or below it.
const STACK_GAP: f32 = 0.3;
/// Between a meter and its name above or below it.
const METER_GAP: f32 = 0.2;
/// Between the anchor of a node label and its name.
const NODE_GAP: f32 = 0.3;
/// Between the text of a node name and the edge of the area it takes, which holds its frame.
pub const NODE_PAD: f32 = 0.1;
/// Half the size that the anchor dot of a node label keeps free.
const ANCHOR_HALF: f32 = 0.2;
/// How much farther out each further round of candidates lies.
const STEPS: [f32; 3] = [0.0, 1.0, 2.0];

/// The text of a component's label: the name of a meter, or designator and value. `None` for a
/// ground.
pub fn component_text(c: &Component) -> Option<String> {
    if c.kind() == ComponentKind::Ground {
        return None;
    }
    let designator = c
        .designator
        .as_ref()
        .map_or_else(String::new, ToString::to_string);
    if c.kind().is_meter() {
        Some(designator)
    } else {
        Some(format!("{designator}\n{}", c.params.main_value()))
    }
}

/// The inverse of [`orient`].
pub(crate) fn unorient(o: Orientation, v: Vec2) -> Vec2 {
    let v = match o.rotation {
        Rotation::R0 => v,
        Rotation::R90 => vec2(v.y, -v.x),
        Rotation::R180 => vec2(-v.x, -v.y),
        Rotation::R270 => vec2(-v.y, v.x),
    };
    if o.mirrored { vec2(-v.x, v.y) } else { v }
}

fn offset_vec(offset: LabelOffset) -> Vec2 {
    vec2(offset.x as f32, offset.y as f32) / LabelOffset::UNITS_PER_GRID as f32
}

fn area_of(min: Vec2, max: Vec2) -> Area {
    Area {
        min: (min.x, min.y),
        max: (max.x, max.y),
    }
}

/// A box of `size` whose horizontal position is given by its left edge and vertical one by its
/// top edge.
fn at(left: f32, top: f32, size: Vec2) -> Area {
    Area::from_min_size((left, top), (size.x, size.y))
}

/// What the lines of a component's label ink, relative to its area: lines of these widths, left
/// aligned, in a block of `height` whose blank top and bottom the area leaves out.
fn line_parts(widths: &[f32], height: f32) -> Vec<Area> {
    let line = height / widths.len().max(1) as f32;
    let inked = height - 2.0 * LINE_INSET;
    widths
        .iter()
        .enumerate()
        .map(|(i, &width)| {
            let top = (i as f32 * line - LINE_INSET).max(0.0);
            let bottom = ((i + 1) as f32 * line - LINE_INSET).min(inked);
            Area {
                min: (0.0, top),
                max: (width, bottom),
            }
        })
        .collect()
}

/// The places of a component's label, the preferred one first.
fn component_candidates(symbol: Area, above_first: bool, size: Vec2) -> Vec<Area> {
    let (cx, cy) = symbol.center();
    let (lo, hi) = (symbol.min, symbol.max);
    let mut out = Vec::new();
    for d in STEPS {
        let top = lo.1 - STACK_GAP - d - size.y;
        let bottom = hi.1 + STACK_GAP + d;
        let right = hi.0 + SIDE_GAP + d;
        let left = lo.0 - SIDE_GAP - d - size.x;
        let above = at(cx - size.x / 2.0, top, size);
        let below = at(cx - size.x / 2.0, bottom, size);
        let beside = [
            at(right, cy - size.y / 2.0, size),
            at(left, cy - size.y / 2.0, size),
        ];
        let aligned_stack = [top, bottom]
            .into_iter()
            .flat_map(|y| [at(lo.0, y, size), at(hi.0 - size.x, y, size)]);
        let aligned_side = [right, left]
            .into_iter()
            .flat_map(|x| [at(x, lo.1, size), at(x, hi.1 - size.y, size)]);
        if above_first {
            out.extend([above, below]);
            out.extend(beside);
            out.extend(aligned_stack);
        } else {
            out.extend(beside);
            out.extend([above, below]);
            out.extend(aligned_side);
        }
    }
    out
}

/// The places of a meter's name: above all of it, beside its body, below, then the corners.
fn meter_candidates(whole: Area, body: Area, size: Vec2) -> Vec<Area> {
    // Above and below, the name is centered on the body, not on the value area beside it.
    let (cx, body_y) = body.center();
    let mut out = Vec::new();
    for d in STEPS {
        let top = whole.min.1 - METER_GAP - d - size.y;
        let bottom = whole.max.1 + METER_GAP + d;
        let right = body.max.0 + SIDE_GAP + d;
        let left = body.min.0 - SIDE_GAP - d - size.x;
        out.extend([
            at(cx - size.x / 2.0, top, size),
            at(right, body_y - size.y / 2.0, size),
            at(left, body_y - size.y / 2.0, size),
            at(cx - size.x / 2.0, bottom, size),
            at(right, body.min.1 - size.y, size),
            at(left, body.min.1 - size.y, size),
            at(right, body.max.1, size),
            at(left, body.max.1, size),
        ]);
    }
    out
}

/// The places of a node name around its anchor: the four corners, then the four sides.
fn node_candidates(anchor: Vec2, size: Vec2) -> Vec<Area> {
    let mut out = Vec::new();
    for d in STEPS {
        // From the anchor to the near edge of the area.
        let gap = NODE_GAP - NODE_PAD + d;
        let right = anchor.x + gap;
        let left = anchor.x - gap - size.x;
        let above = anchor.y - gap - size.y;
        let below = anchor.y + gap;
        let middle_x = anchor.x - size.x / 2.0;
        let middle_y = anchor.y - size.y / 2.0;
        out.extend([
            at(right, above, size),
            at(left, above, size),
            at(right, below, size),
            at(left, below, size),
            at(right, middle_y, size),
            at(left, middle_y, size),
            at(middle_x, above, size),
            at(middle_x, below, size),
        ]);
    }
    out
}

/// The parts of a schematic that bear on the places of its labels.
#[derive(Debug, PartialEq)]
struct Drawing {
    components: Vec<Component>,
    wires: Vec<Wire>,
    junctions: Vec<GridPoint>,
    labels: Vec<NodeLabel>,
    text_blocks: Vec<TextBlock>,
}

impl Drawing {
    fn of(s: &Schematic) -> Self {
        Self {
            components: s.components.clone(),
            wires: s.wires.clone(),
            junctions: s.junctions.clone(),
            labels: s.labels.clone(),
            text_blocks: s.text_blocks.clone(),
        }
    }

    /// Whether this is still what `s` shows, without copying it.
    fn is(&self, s: &Schematic) -> bool {
        self.components == s.components
            && self.wires == s.wires
            && self.junctions == s.junctions
            && self.labels == s.labels
            && self.text_blocks == s.text_blocks
    }
}

/// The places of all labels of a drawing. They are worked out again only when something that
/// bears on them changes.
#[derive(Debug, Default)]
pub struct LabelLayout {
    /// The size of each text in ems of the font, by text and whether it is in the fixed font.
    sizes: HashMap<(String, bool), Vec2>,
    pixels_per_point: f32,
    /// What the places were worked out from; `None` when they have to be worked out again.
    drawing: Option<Drawing>,
    input: (Vec<LabelRequest>, Obstacles),
    placements: Vec<Placement>,
}

impl LabelLayout {
    /// The places, sorted by owner.
    pub fn placements(&self) -> &[Placement] {
        &self.placements
    }

    /// The area of one label.
    pub fn area(&self, owner: LabelOwner) -> Option<Area> {
        let i = self
            .placements
            .binary_search_by_key(&owner, |p| p.owner)
            .ok()?;
        Some(self.placements[i].area)
    }

    /// Whether the grid position `p` is on the text of the label of `owner`.
    pub fn is_on(&self, owner: LabelOwner, p: (f32, f32)) -> bool {
        self.request(owner)
            .zip(self.area(owner))
            .is_some_and(|(request, area)| request.ink(area).any(|part| part.contains(p)))
    }

    /// The places that a label may take, and whether it was put there by hand.
    pub fn request(&self, owner: LabelOwner) -> Option<&LabelRequest> {
        self.input.0.iter().find(|r| r.owner == owner)
    }

    /// What labels must not cover.
    pub fn obstacles(&self) -> &Obstacles {
        &self.input.1
    }

    fn size(&mut self, painter: &Painter, text: &str, fixed_width: bool, height: f32) -> Vec2 {
        let size = self
            .sizes
            .entry((text.to_owned(), fixed_width))
            .or_insert_with(|| {
                let family = if fixed_width {
                    FontFamily::Monospace
                } else {
                    FontFamily::Proportional
                };
                let font = FontId::new(MEASURE, family);
                painter
                    .layout_no_wrap(text.to_owned(), font, Color32::WHITE)
                    .size()
                    / MEASURE
            });
        *size * height + vec2(MARGIN, 0.0)
    }

    /// Places the labels of `s`, when it changed since the last call. `dots` gives the junction
    /// dots of a schematic.
    pub fn update(
        &mut self,
        painter: &Painter,
        s: &Schematic,
        dots: impl FnOnce(&Schematic) -> Vec<GridPoint>,
    ) {
        let pixels_per_point = painter.ctx().pixels_per_point();
        if pixels_per_point != self.pixels_per_point {
            self.pixels_per_point = pixels_per_point;
            self.sizes.clear();
            self.drawing = None;
        }
        if self.drawing.as_ref().is_some_and(|d| d.is(s)) {
            return;
        }
        let mut requests = Vec::new();
        let mut obstacles = Obstacles {
            wires: s.wires.iter().flat_map(|w| w.segments()).collect(),
            dots: dots(s),
            ..Obstacles::default()
        };
        for c in &s.components {
            self.component(painter, c, &mut requests, &mut obstacles);
        }
        for l in &s.labels {
            requests.push(self.node(painter, l));
            let a = gv(l.anchor);
            let half = Vec2::splat(ANCHOR_HALF);
            obstacles.boxes.push(area_of(a - half, a + half));
        }
        for t in &s.text_blocks {
            let min = gv(t.position);
            obstacles.boxes.push(area_of(min, min + text_block_size(t)));
        }
        self.placements = place(&requests, &obstacles);
        self.input = (requests, obstacles);
        self.drawing = Some(Drawing::of(s));
    }

    fn component(
        &mut self,
        painter: &Painter,
        c: &Component,
        requests: &mut Vec<LabelRequest>,
        obstacles: &mut Obstacles,
    ) {
        let position = gv(c.position);
        let translated = |min: Vec2, max: Vec2| area_of(position + min, position + max);
        let symbol = if c.kind().is_meter() {
            let body = meter_body_extent(c.orientation);
            let value = value_area(c.orientation);
            for part in [body, value] {
                obstacles
                    .symbols
                    .push(translated(part.min.to_vec2(), part.max.to_vec2()));
            }
            let whole = meter_extent(c.orientation);
            translated(whole.min.to_vec2(), whole.max.to_vec2())
        } else {
            let half = symbol_half_extent(&c.params, c.orientation);
            let center = symbol_center(&c.params, c.orientation);
            let symbol = translated(center - half, center + half);
            let (half, center) = drawn_extent(&c.params, c.orientation);
            obstacles
                .symbols
                .push(translated(center - half, center + half));
            symbol
        };
        let Some(text) = component_text(c) else {
            return;
        };
        let size = self.size(painter, &text, false, COMPONENT_TEXT);
        let widths: Vec<f32> = text
            .lines()
            .map(|line| self.size(painter, line, false, COMPONENT_TEXT).x)
            .collect();
        let parts = line_parts(&widths, size.y);
        let candidates = if let Some(offset) = c.label_offset {
            let center = position + orient(c.orientation, offset_vec(offset));
            vec![Area::from_center_size(
                (center.x, center.y),
                (size.x, size.y),
            )]
        } else if c.kind().is_meter() {
            let body = meter_body_extent(c.orientation);
            let body = translated(body.min.to_vec2(), body.max.to_vec2());
            meter_candidates(symbol, body, size)
        } else {
            component_candidates(symbol, text_above(&c.params, c.orientation), size)
        };
        // Only what is inked has to stay clear.
        let candidates = candidates
            .into_iter()
            .map(|a| Area {
                min: (a.min.0, a.min.1 + LINE_INSET),
                max: (a.max.0, a.max.1 - LINE_INSET),
            })
            .collect();
        requests.push(LabelRequest {
            owner: LabelOwner::Component(c.id),
            candidates,
            parts,
            fixed: c.label_offset.is_some(),
            symbol: Some(symbol),
            order_key: (c.position.y, c.position.x, 0, text),
        });
    }

    fn node(&mut self, painter: &Painter, l: &NodeLabel) -> LabelRequest {
        let text = l.name.as_str();
        let size = self.size(painter, text, true, LABEL_TEXT) + Vec2::splat(2.0 * NODE_PAD);
        let anchor = gv(l.anchor);
        let candidates = match l.text_offset {
            Some(offset) => {
                let center = anchor + offset_vec(offset);
                vec![Area::from_center_size(
                    (center.x, center.y),
                    (size.x, size.y),
                )]
            }
            None => node_candidates(anchor, size),
        };
        LabelRequest {
            owner: LabelOwner::Node(l.id),
            candidates,
            parts: Vec::new(),
            fixed: l.text_offset.is_some(),
            symbol: None,
            order_key: (l.anchor.y, l.anchor.x, 1, text.to_owned()),
        }
    }
}
