//! Canvas tools and input handling (contracts/ui.md, "Canvas interactions").

use std::collections::{HashMap, HashSet};
use std::time::Duration;

use eframe::egui::{
    self, Color32, Key, PointerButton, Pos2, Rect, Sense, Stroke, StrokeKind, TextStyle, Ui, Vec2,
    vec2,
};
use rigelspice_core::document::Document;
use rigelspice_core::geometry::{GridPoint, Orientation, Segment};
use rigelspice_core::painting::draft::{Draft, PaintingTool};
use rigelspice_core::painting::geometry::Handle;
use rigelspice_core::painting::hit::{TextMetrics, painting_at};
use rigelspice_core::painting::{PaintPoint, PaintingId, Shape};
use rigelspice_core::schematic::edit::{
    self, Selection, add_junction, add_label, add_text_block, add_wire, place_component,
};
use rigelspice_core::schematic::label_layout::LabelOwner;
use rigelspice_core::schematic::{
    ComponentId, ComponentKind, LabelId, LabelOffset, NodeName, Schematic, TextBlockId, TextOrigin,
    WireId,
};

use super::labels::{self, LabelLayout};
use super::meter::{self, MeterOverlay};
use super::symbols::{self, Palette, symbol_center, symbol_half_extent, text_block_size};
use super::text::{self as canvas_text, ZoomMotion};
use super::text_block::TextEditState;
use super::{View, gv, painting_tools};
use crate::ui::modal;
use crate::ui::painting::{self, FontMetrics, PaintingCache};
use crate::ui::part_keys;

/// What the place tool puts down.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlaceKind {
    /// A component.
    Component(ComponentKind),
    /// A text block.
    TextBlock,
}

impl PlaceKind {
    /// Label shown in the component bar.
    pub fn label(self) -> &'static str {
        match self {
            PlaceKind::Component(k) => k.display_name(),
            PlaceKind::TextBlock => "Text Block",
        }
    }
}

/// The active canvas tool.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Tool {
    /// Select, move, open.
    Select,
    /// Place items of a kind with an orientation; stays active until Esc.
    Place {
        /// What to place.
        kind: PlaceKind,
        /// Orientation of the next placement.
        orientation: Orientation,
    },
    /// Draw a wire; `points` holds the corners placed so far.
    Wire {
        /// Corners so far.
        points: Vec<GridPoint>,
    },
    /// Place node labels.
    Label,
    /// Place paintings of one kind; stays active until Esc.
    Paint(Draft),
}

/// A hit-testable item.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Item {
    /// A component.
    Component(ComponentId),
    /// A wire.
    Wire(WireId),
    /// A node label.
    Label(LabelId),
    /// A text block.
    TextBlock(TextBlockId),
    /// A junction.
    Junction(GridPoint),
    /// A painting.
    Painting(PaintingId),
}

#[derive(Clone, Debug)]
enum Drag {
    Move {
        before: Box<Schematic>,
        last: GridPoint,
    },
    RubberBand {
        start: Pos2,
    },
    WireFromTerminal {
        start: GridPoint,
    },
    /// A handle of a painting is being dragged.
    Resize {
        id: PaintingId,
        handle: Handle,
        /// The shape when the drag began.
        original: Box<Shape>,
        before: Box<Schematic>,
    },
    Pan,
    /// The text of a label is being dragged.
    MoveText {
        owner: LabelOwner,
        /// The pointer when the drag began, in grid units.
        grab: Vec2,
        /// The center of the text then, from its owner, in grid units.
        center: Vec2,
        before: Box<Schematic>,
    },
}

/// Pending node label name prompt.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LabelPrompt {
    /// Where the label goes.
    pub at: GridPoint,
    /// Name typed so far.
    pub text: String,
    /// Validation message.
    pub error: Option<String>,
}

/// Canvas state kept across frames.
#[derive(Debug, Default)]
pub struct CanvasState {
    /// View transform.
    pub view: View,
    /// Active tool.
    pub tool: ToolState,
    /// Selected items.
    pub selection: Selection,
    drag: Option<Drag>,
    /// Grid point under the pointer.
    pub hover: Option<GridPoint>,
    /// Text block being edited.
    pub text_edit: Option<TextEditState>,
    /// Node label name prompt.
    pub label_prompt: Option<LabelPrompt>,
    /// Fit the view to the content on the next frame.
    pub fit_request: bool,
    /// Screen rectangle of the canvas in the last frame.
    pub canvas_rect: Option<Rect>,
    /// Where the labels of the drawing are.
    pub labels: LabelLayout,
    /// Set while another part of the window, such as an open list, has the keyboard.
    pub keyboard_taken: bool,
    /// The textures of the paintings.
    pub painting_cache: PaintingCache,
    /// Whether the zoom is moving, which decides how text is drawn.
    zoom_motion: ZoomMotion,
    /// What the meters show; the application sets it before every frame.
    pub meters: MeterOverlay,
}

/// Wrapper giving [`Tool`] a default.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ToolState(pub Tool);

impl Default for ToolState {
    fn default() -> Self {
        Self(Tool::Select)
    }
}

/// What the canvas asks the application to do.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CanvasOutput {
    /// Open the parameter popup of this component (FR-012).
    pub open_params: Option<ComponentId>,
    /// Open the properties dialog of this painting.
    pub open_painting: Option<PaintingId>,
    /// Describe a new painting at this point in a dialog.
    pub new_painting: Option<(PaintingTool, PaintPoint)>,
    /// A click of the Select tool or `Esc`: the meter clicked, or `None` for anything else.
    /// Drags, `Shift`+clicks, and clicks of other tools are not reported.
    pub meter_click: Option<Option<ComponentId>>,
    /// The same click or `Esc` for the probe (spec 028): the wire or the part clicked, or `None`
    /// for anything else, which includes a meter.
    pub probe_click: Option<Option<ProbeHit>>,
}

/// What a click of the Select tool can probe.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProbeHit {
    /// The net of this wire.
    Wire(WireId),
    /// The current of this part, which is not a meter.
    Part(ComponentId),
    /// The net of the wire that this node label is positioned on (spec 035).
    Label(LabelId),
}

impl CanvasState {
    /// Selects the place tool.
    pub fn start_placing(&mut self, kind: PlaceKind) {
        self.tool = ToolState(Tool::Place {
            kind,
            orientation: Orientation::default(),
        });
    }

    /// Returns to the select tool, committing a wire in progress.
    pub fn cancel_tool(&mut self, doc: &mut Document) {
        if let Tool::Wire { points } = &self.tool.0 {
            let points = points.clone();
            commit_wire(doc, &points);
        }
        self.tool = ToolState(Tool::Select);
    }

    /// Rotates the pending placement, or the selection.
    pub fn rotate(&mut self, doc: &mut Document) {
        match &mut self.tool.0 {
            Tool::Place { orientation, .. } => *orientation = orientation.rotated(),
            Tool::Paint(_) => {}
            _ if !self.selection.components.is_empty() || !self.selection.paintings.is_empty() => {
                let sel = self.selection.clone();
                doc.apply(|s| edit::rotate_items(s, &sel));
            }
            _ => {}
        }
    }

    /// Mirrors the pending placement, or the selection.
    pub fn mirror(&mut self, doc: &mut Document) {
        match &mut self.tool.0 {
            Tool::Place { orientation, .. } => *orientation = orientation.mirrored_on_screen(),
            Tool::Paint(_) => {}
            _ if !self.selection.components.is_empty() || !self.selection.paintings.is_empty() => {
                let sel = self.selection.clone();
                doc.apply(|s| edit::mirror_items(s, &sel));
            }
            _ => {}
        }
    }

    /// Drops selected items that no longer exist (after undo, delete or open).
    pub fn prune_selection(&mut self, s: &Schematic) {
        let sel = &mut self.selection;
        sel.components
            .retain(|id| s.components.iter().any(|c| c.id == *id));
        sel.wires.retain(|id| s.wires.iter().any(|w| w.id == *id));
        sel.labels.retain(|id| s.labels.iter().any(|l| l.id == *id));
        sel.text_blocks
            .retain(|id| s.text_blocks.iter().any(|t| t.id == *id));
        sel.junctions.retain(|j| s.junctions.contains(j));
        sel.paintings
            .retain(|id| s.paintings.iter().any(|p| p.id == *id));
        if let Some(edit) = &self.text_edit
            && !s.text_blocks.iter().any(|t| t.id == edit.id)
        {
            self.text_edit = None;
        }
    }

    /// Places an item at `at` (used by clicks and drag-and-drop).
    pub fn place(
        &mut self,
        doc: &mut Document,
        kind: PlaceKind,
        at: GridPoint,
        orientation: Orientation,
    ) {
        match kind {
            PlaceKind::Component(kind) => {
                let id = doc.apply(|s| place_component(s, kind, at, orientation));
                self.selection = Selection {
                    components: [id].into(),
                    ..Selection::default()
                };
            }
            PlaceKind::TextBlock => {
                let id = doc.apply(|s| add_text_block(s, at, ".tran 1u 1m", TextOrigin::User));
                self.selection = Selection {
                    text_blocks: [id].into(),
                    ..Selection::default()
                };
                self.text_edit = Some(TextEditState::new(id, ".tran 1u 1m"));
                self.tool = ToolState(Tool::Select);
            }
        }
    }
}

/// Builds an orthogonal path from `last` to `target`: straight when aligned, otherwise with one
/// corner (horizontal first).
pub fn orthogonal_path(last: GridPoint, target: GridPoint) -> Vec<GridPoint> {
    if last == target {
        Vec::new()
    } else if last.x == target.x || last.y == target.y {
        vec![target]
    } else {
        vec![GridPoint::new(target.x, last.y), target]
    }
}

/// Adds a wire through `points` and junctions where its ends land on another wire's interior.
pub fn commit_wire(doc: &mut Document, points: &[GridPoint]) {
    if points.len() < 2 {
        return;
    }
    let points = points.to_vec();
    doc.apply(|s| {
        let ends = [points[0], points[points.len() - 1]];
        let on_interior = |s: &Schematic, p: GridPoint| {
            s.wires
                .iter()
                .any(|w| w.segments().iter().any(|seg| seg.contains_interior(p)))
        };
        let junctions: Vec<GridPoint> = ends
            .iter()
            .copied()
            .filter(|&p| on_interior(s, p))
            .collect();
        if add_wire(s, &points).is_ok() {
            for j in junctions {
                add_junction(s, j);
            }
        }
    });
}

fn dist_to_segment(p: Vec2, seg: &Segment) -> f32 {
    let a = gv(seg.a());
    let b = gv(seg.b());
    let ab = b - a;
    let t = ((p - a).dot(ab) / ab.length_sq()).clamp(0.0, 1.0);
    (a + ab * t - p).length()
}

/// The label text at grid position `g`, unless the anchor dot of a node label is there, which
/// comes first.
fn text_at(s: &Schematic, labels: &LabelLayout, g: Vec2) -> Option<LabelOwner> {
    if anchor_at(s, g).is_some() {
        return None;
    }
    labels
        .placements()
        .iter()
        .rev()
        .find(|p| labels.is_on(p.owner, (g.x, g.y)))
        .map(|p| p.owner)
}

/// The node label whose anchor dot is at grid position `g`.
fn anchor_at(s: &Schematic, g: Vec2) -> Option<LabelId> {
    s.labels
        .iter()
        .rev()
        .find(|l| (g - gv(l.anchor)).length() <= 0.4)
        .map(|l| l.id)
}

/// Finds the topmost item at grid position `g`: a node label by its dot or name, a component by
/// its label or symbol, then junctions, wires and text blocks.
pub fn hit_test(s: &Schematic, labels: &LabelLayout, g: Vec2) -> Option<Item> {
    if let Some(id) = anchor_at(s, g) {
        return Some(Item::Label(id));
    }
    match text_at(s, labels, g) {
        Some(LabelOwner::Node(id)) => return Some(Item::Label(id)),
        Some(LabelOwner::Component(id)) => return Some(Item::Component(id)),
        None => {}
    }
    for c in s.components.iter().rev() {
        let half = symbol_half_extent(&c.params, c.orientation) + vec2(0.2, 0.2);
        let center = gv(c.position) + symbol_center(&c.params, c.orientation);
        let d = g - center;
        if d.x.abs() <= half.x && d.y.abs() <= half.y {
            return Some(Item::Component(c.id));
        }
    }
    for &j in s.junctions.iter().rev() {
        if (g - gv(j)).length() <= 0.4 {
            return Some(Item::Junction(j));
        }
    }
    for w in s.wires.iter().rev() {
        if w.segments()
            .iter()
            .any(|seg| dist_to_segment(g, seg) <= 0.4)
        {
            return Some(Item::Wire(w.id));
        }
    }
    for t in s.text_blocks.iter().rev() {
        let min = gv(t.position);
        let max = min + text_block_size(t);
        if g.x >= min.x && g.x <= max.x && g.y >= min.y && g.y <= max.y {
            return Some(Item::TextBlock(t.id));
        }
    }
    None
}

/// Finds what a click at grid position `g` selects: a circuit item, or else the topmost
/// painting.
fn item_at(
    s: &Schematic,
    labels: &LabelLayout,
    g: Vec2,
    metrics: &dyn TextMetrics,
) -> Option<Item> {
    let units = g * rigelspice_core::painting::UNITS_PER_GRID as f32;
    hit_test(s, labels, g)
        .or_else(|| painting_at(&s.paintings, (units.x, units.y), metrics).map(Item::Painting))
}

fn item_selection(item: Item) -> Selection {
    let mut sel = Selection::default();
    match item {
        Item::Component(id) => {
            sel.components.insert(id);
        }
        Item::Wire(id) => {
            sel.wires.insert(id);
        }
        Item::Label(id) => {
            sel.labels.insert(id);
        }
        Item::TextBlock(id) => {
            sel.text_blocks.insert(id);
        }
        Item::Junction(p) => {
            sel.junctions.insert(p);
        }
        Item::Painting(id) => {
            sel.paintings.insert(id);
        }
    }
    sel
}

fn is_selected(sel: &Selection, item: Item) -> bool {
    match item {
        Item::Component(id) => sel.components.contains(&id),
        Item::Wire(id) => sel.wires.contains(&id),
        Item::Label(id) => sel.labels.contains(&id),
        Item::TextBlock(id) => sel.text_blocks.contains(&id),
        Item::Junction(p) => sel.junctions.contains(&p),
        Item::Painting(id) => sel.paintings.contains(&id),
    }
}

/// Selects every item whose points all lie inside the grid rectangle `[min, max]`.
pub fn select_in_rect(s: &Schematic, min: Vec2, max: Vec2) -> Selection {
    let inside = |p: GridPoint| {
        let v = gv(p);
        v.x >= min.x && v.x <= max.x && v.y >= min.y && v.y <= max.y
    };
    Selection {
        components: s
            .components
            .iter()
            .filter(|c| inside(c.position))
            .map(|c| c.id)
            .collect(),
        wires: s
            .wires
            .iter()
            .filter(|w| w.points().iter().all(|&p| inside(p)))
            .map(|w| w.id)
            .collect(),
        labels: s
            .labels
            .iter()
            .filter(|l| inside(l.anchor))
            .map(|l| l.id)
            .collect(),
        text_blocks: s
            .text_blocks
            .iter()
            .filter(|t| inside(t.position))
            .map(|t| t.id)
            .collect(),
        junctions: s.junctions.iter().copied().filter(|&j| inside(j)).collect(),
        paintings: Default::default(),
    }
}

fn terminal_at(s: &Schematic, p: GridPoint) -> bool {
    s.components
        .iter()
        .any(|c| c.terminal_points().contains(&p))
}

/// Grid bounds of the whole schematic, for fit-to-view.
pub fn content_bounds(s: &Schematic) -> Option<(Vec2, Vec2)> {
    let mut points: Vec<Vec2> = Vec::new();
    for c in &s.components {
        let half = symbol_half_extent(&c.params, c.orientation);
        let center = gv(c.position) + symbol_center(&c.params, c.orientation);
        points.push(center - half);
        points.push(center + half);
    }
    for w in &s.wires {
        points.extend(w.points().iter().map(|&p| gv(p)));
    }
    for l in &s.labels {
        points.push(gv(l.anchor));
    }
    for t in &s.text_blocks {
        points.push(gv(t.position));
        points.push(gv(t.position) + text_block_size(t));
    }
    let first = *points.first()?;
    Some(
        points
            .iter()
            .fold((first, first), |(lo, hi), &p| (lo.min(p), hi.max(p))),
    )
}

/// Shows the canvas and handles its input.
pub fn show(
    ui: &mut Ui,
    state: &mut CanvasState,
    doc: &mut Document,
    palette: &Palette,
) -> CanvasOutput {
    let mut out = CanvasOutput::default();
    let (response, painter) = ui.allocate_painter(ui.available_size(), Sense::click_and_drag());
    let rect = response.rect;
    state.canvas_rect = Some(rect);
    painter.rect_filled(rect, 0.0, palette.background);

    let ctx = ui.ctx().clone();
    let metrics = FontMetrics::new(&ctx);
    if state.fit_request {
        state.fit_request = false;
        let content = content_bounds(&doc.schematic);
        if let Some((min, max)) = painting_tools::with_paintings(content, &doc.schematic, &metrics)
        {
            state.view.fit(rect, min, max);
            state.zoom_motion.jump(state.view.zoom);
        }
    }
    let view_before = state.view;
    state.labels.update(&painter, &doc.schematic, junction_dots);

    // --- Input -----------------------------------------------------------------------------
    let pointer = response.hover_pos();
    state.hover = pointer.map(|p| state.view.screen_to_grid_snapped(rect, p));
    let (shift, space, scroll) = ui.input(|i| {
        (
            i.modifiers.shift,
            i.key_down(Key::Space),
            i.smooth_scroll_delta.y,
        )
    });
    let keyboard_free = !state.keyboard_taken
        && !ui.ctx().egui_wants_keyboard_input()
        && state.text_edit.is_none()
        && state.label_prompt.is_none();

    if response.hovered()
        && scroll != 0.0
        && let Some(p) = pointer
    {
        state.view.zoom_around(rect, p, (scroll * 0.0015).exp());
    }

    if let Some(payload) = response.dnd_release_payload::<PlaceKind>()
        && let Some(at) = state.hover
    {
        state.place(doc, *payload, at, Orientation::default());
    }

    if keyboard_free {
        let (esc, w, l, part) = ui.input(|i| {
            (
                i.key_pressed(Key::Escape),
                i.key_pressed(Key::W) && i.modifiers.is_none(),
                i.key_pressed(Key::N) && i.modifiers.is_none(),
                // A part key, with no modifier held (feature 024).
                part_keys::FAMILIES
                    .iter()
                    .find(|(key, _)| i.key_pressed(*key) && i.modifiers.is_none())
                    .map(|(key, _)| *key),
            )
        });
        if esc {
            out.meter_click = Some(None);
            out.probe_click = Some(None);
            state.cancel_tool(doc);
        }
        if w {
            state.cancel_tool(doc);
            state.tool = ToolState(Tool::Wire { points: Vec::new() });
        }
        if l {
            state.cancel_tool(doc);
            state.tool = ToolState(Tool::Label);
        }
        if let Some(key) = part {
            let attached = match &state.tool.0 {
                Tool::Place {
                    kind: PlaceKind::Component(kind),
                    ..
                } => Some(*kind),
                _ => None,
            };
            if let Some(kind) = part_keys::next(key, attached) {
                // Ends a wire or a painting in progress without losing it, then attaches.
                state.cancel_tool(doc);
                state.start_placing(PlaceKind::Component(kind));
            }
        }
    }

    // Panning: middle drag, or Space + primary drag.
    if response.dragged_by(PointerButton::Middle)
        || (space && response.dragged_by(PointerButton::Primary))
    {
        state.view.offset += response.drag_delta();
        state.drag = Some(Drag::Pan);
    } else if matches!(state.drag, Some(Drag::Pan)) && response.drag_stopped() {
        state.drag = None;
    }

    // The second click of a double click, which opens the label of a meter, does not count.
    if state.tool.0 == Tool::Select
        && response.clicked_by(PointerButton::Primary)
        && !response.double_clicked()
        && !shift
        && !space
        && let Some(p) = pointer
    {
        let g = state.view.to_grid(rect, p);
        let on_text = matches!(
            text_at(&doc.schematic, &state.labels, g),
            Some(LabelOwner::Component(_))
        );
        let hit = item_at(&doc.schematic, &state.labels, g, &metrics).filter(|_| !on_text);
        let meter = match hit {
            Some(Item::Component(id)) => doc
                .schematic
                .component(id)
                .filter(|c| c.kind().is_meter())
                .map(|c| c.id),
            _ => None,
        };
        out.meter_click = Some(meter);
        out.probe_click = Some(match hit {
            Some(Item::Wire(id)) => Some(ProbeHit::Wire(id)),
            Some(Item::Label(id)) => Some(ProbeHit::Label(id)),
            Some(Item::Component(id)) if meter.is_none() => Some(ProbeHit::Part(id)),
            _ => None,
        });
    }
    let grid_of = |p: Pos2, view: &View| view.screen_to_grid_snapped(rect, p);
    let tool = state.tool.0.clone();
    match tool {
        Tool::Place { kind, orientation } => {
            if response.clicked_by(PointerButton::Primary)
                && let Some(at) = state.hover
            {
                state.place(doc, kind, at, orientation);
            }
        }
        Tool::Wire { mut points } => {
            if response.double_clicked() {
                commit_wire(doc, &points);
                state.tool = ToolState(Tool::Select);
            } else if response.clicked_by(PointerButton::Primary)
                && let Some(at) = state.hover
            {
                match points.last() {
                    None => points.push(at),
                    Some(&last) => points.extend(orthogonal_path(last, at)),
                }
                state.tool = ToolState(Tool::Wire { points });
            }
        }
        Tool::Label => {
            if response.clicked_by(PointerButton::Primary)
                && let Some(at) = state.hover
            {
                state.label_prompt = Some(LabelPrompt {
                    at,
                    text: String::new(),
                    error: None,
                });
            }
        }
        Tool::Paint(mut draft) => {
            if response.clicked_by(PointerButton::Primary)
                && let (Some(at), Some(p)) = (state.hover, pointer)
            {
                let exact = painting_tools::units(state.view, rect, p);
                out.new_painting =
                    painting_tools::click(&mut draft, doc, &mut state.selection, at, exact)
                        .map(|point| (draft.tool(), point));
                state.tool = ToolState(Tool::Paint(draft));
            }
        }
        Tool::Select => {
            if response.drag_started_by(PointerButton::Primary) && !space {
                let origin = ui
                    .input(|i| i.pointer.press_origin())
                    .or(pointer)
                    .unwrap_or(rect.center());
                let g_exact = state.view.to_grid(rect, origin);
                let g_snap = grid_of(origin, &state.view);
                let handle = painting_tools::handle_at(
                    &doc.schematic,
                    &state.selection,
                    state.view,
                    rect,
                    origin,
                );
                let hit = item_at(&doc.schematic, &state.labels, g_exact, &metrics);
                let on_terminal =
                    (g_exact - gv(g_snap)).length() < 0.45 && terminal_at(&doc.schematic, g_snap);
                let hit_selected = hit.is_some_and(|h| is_selected(&state.selection, h));
                // The handles of selected paintings come before everything else.
                if let Some((id, handle, original)) = handle {
                    state.drag = Some(Drag::Resize {
                        id,
                        handle,
                        original: Box::new(original),
                        before: Box::new(doc.schematic.clone()),
                    });
                } else if on_terminal && !hit_selected {
                    state.drag = Some(Drag::WireFromTerminal { start: g_snap });
                } else if let Some(h) = hit {
                    if !hit_selected {
                        state.selection = item_selection(h);
                    }
                    let text = text_at(&doc.schematic, &state.labels, g_exact)
                        .and_then(|owner| text_drag(&doc.schematic, &state.labels, owner, g_exact));
                    state.drag = text.or_else(|| {
                        Some(Drag::Move {
                            before: Box::new(doc.schematic.clone()),
                            last: g_snap,
                        })
                    });
                } else {
                    state.drag = Some(Drag::RubberBand { start: origin });
                }
            }
            if response.dragged_by(PointerButton::Primary)
                && let (Some(Drag::Move { last, .. }), Some(p)) = (state.drag.as_mut(), pointer)
            {
                let current = state.view.screen_to_grid_snapped(rect, p);
                let delta = current - *last;
                if delta != GridPoint::default() {
                    let sel = state.selection.clone();
                    edit::move_items(&mut doc.schematic, &sel, delta);
                    *last = current;
                }
            }
            // Also in the last frame of the drag, so that the shape ends under the pointer.
            if (response.dragged_by(PointerButton::Primary) || response.drag_stopped())
                && let Some(Drag::Resize {
                    id,
                    handle,
                    original,
                    ..
                }) = &state.drag
                && let Some(p) = pointer.or(ui.input(|i| i.pointer.latest_pos()))
            {
                let to = grid_of(p, &state.view);
                painting_tools::resize(&mut doc.schematic, *id, *handle, original, to);
            }
            if (response.dragged_by(PointerButton::Primary) || response.drag_stopped())
                && let Some(Drag::MoveText {
                    owner,
                    grab,
                    center,
                    before,
                }) = &state.drag
                && let Some(p) = pointer.or(ui.input(|i| i.pointer.latest_pos()))
            {
                let moved = state.view.to_grid(rect, p) - *grab;
                move_text(&mut doc.schematic, before, *owner, *center, moved);
            }
            if response.drag_stopped() {
                match state.drag.take() {
                    Some(
                        Drag::Move { before, .. }
                        | Drag::Resize { before, .. }
                        | Drag::MoveText { before, .. },
                    ) => {
                        doc.commit_snapshot(*before);
                    }
                    Some(Drag::RubberBand { start }) => {
                        if let Some(end) = pointer.or(ui.input(|i| i.pointer.latest_pos())) {
                            let a = state.view.to_grid(rect, start);
                            let b = state.view.to_grid(rect, end);
                            let (min, max) = (a.min(b), a.max(b));
                            let mut found = select_in_rect(&doc.schematic, min, max);
                            found.paintings =
                                painting_tools::inside(&doc.schematic, min, max, &metrics);
                            if shift {
                                state.selection.extend(&found);
                            } else {
                                state.selection = found;
                            }
                        }
                    }
                    Some(Drag::WireFromTerminal { start }) => {
                        if let Some(end) = pointer.or(ui.input(|i| i.pointer.latest_pos())) {
                            let end = grid_of(end, &state.view);
                            let mut points = vec![start];
                            points.extend(orthogonal_path(start, end));
                            commit_wire(doc, &points);
                        }
                    }
                    Some(Drag::Pan) | None => {}
                }
            }
            let on_handle = pointer.and_then(|p| {
                painting_tools::handle_at(&doc.schematic, &state.selection, state.view, rect, p)
            });
            if response.double_clicked()
                && let Some((id, ..)) = on_handle
            {
                out.open_painting = Some(id);
            } else if response.clicked_by(PointerButton::Primary) && on_handle.is_some() && !shift {
                // A click on a handle keeps the selection.
            } else if response.double_clicked()
                && let Some(p) = pointer
            {
                match item_at(
                    &doc.schematic,
                    &state.labels,
                    state.view.to_grid(rect, p),
                    &metrics,
                ) {
                    Some(Item::Component(id)) => {
                        // Ground has nothing to set.
                        let is_ground = doc
                            .schematic
                            .component(id)
                            .is_some_and(|c| c.kind() == ComponentKind::Ground);
                        if !is_ground {
                            out.open_params = Some(id);
                        }
                    }
                    Some(Item::TextBlock(id)) => {
                        if let Some(t) = doc.schematic.text_blocks.iter().find(|t| t.id == id) {
                            state.text_edit = Some(TextEditState::new(id, &t.text));
                        }
                    }
                    Some(Item::Painting(id)) => out.open_painting = Some(id),
                    _ => {}
                }
            } else if response.clicked_by(PointerButton::Primary)
                && let Some(p) = pointer
            {
                match item_at(
                    &doc.schematic,
                    &state.labels,
                    state.view.to_grid(rect, p),
                    &metrics,
                ) {
                    Some(h) if shift => {
                        let mut sel = state.selection.clone();
                        sel.extend(&item_selection(h));
                        state.selection = sel;
                    }
                    Some(h) => state.selection = item_selection(h),
                    None if !shift => state.selection = Selection::default(),
                    None => {}
                }
            }
        }
    }
    if state.view != view_before {
        ui.ctx().request_repaint();
    }

    // --- Drawing ---------------------------------------------------------------------------
    let now = ui.input(|i| i.time);
    let moving = state.zoom_motion.update(state.view.zoom, now);
    canvas_text::set_moving(&ctx, moving);
    if moving {
        // Another frame draws the text at its exact size once the zoom rests.
        ctx.request_repaint_after(Duration::from_secs_f64(canvas_text::SETTLE));
    }
    // Again, after the edits of this frame.
    state.labels.update(&painter, &doc.schematic, junction_dots);
    draw_grid(&painter, &state.view, rect, palette);
    let view = state.view;
    let s = &doc.schematic;
    let sel = &state.selection;
    meter::draw_glows(&painter, view, rect, &state.meters, palette.background);
    for t in &s.text_blocks {
        if state.text_edit.as_ref().is_some_and(|e| e.id == t.id) {
            continue;
        }
        symbols::draw_text_block(
            &painter,
            view,
            rect,
            t,
            palette,
            sel.text_blocks.contains(&t.id),
        );
    }
    for w in &s.wires {
        symbols::draw_wire(&painter, view, rect, w, palette, sel.wires.contains(&w.id));
    }
    for j in junction_dots(s) {
        let color = if sel.junctions.contains(&j) {
            palette.selected
        } else {
            palette.wire
        };
        symbols::draw_junction(&painter, view, rect, j, color);
    }
    let connected = connected_points(s);
    for c in &s.components {
        let own = state
            .meters
            .color_of(c.id)
            .map(|symbol| Palette { symbol, ..*palette });
        symbols::draw_component(
            &painter,
            view,
            rect,
            c,
            own.as_ref().unwrap_or(palette),
            sel.components.contains(&c.id),
            &connected,
        );
        if let Some(area) = state.labels.area(LabelOwner::Component(c.id)) {
            let color = if sel.components.contains(&c.id) {
                palette.selected
            } else {
                palette.text
            };
            symbols::draw_component_label(&painter, view, rect, c, area, color);
        }
    }
    meter::draw_values(&painter, view, rect, s, &state.meters, palette.text);
    for l in &s.labels {
        let Some(area) = state.labels.area(LabelOwner::Node(l.id)) else {
            continue;
        };
        symbols::draw_label(
            &painter,
            view,
            rect,
            l,
            area,
            palette,
            sel.labels.contains(&l.id),
            state.meters.label_color(l.anchor),
        );
    }
    // Paintings lie above the circuit, and the one being placed above them.
    let placing = match (&state.tool.0, state.hover, pointer) {
        (Tool::Paint(draft), Some(at), Some(p)) => {
            painting_tools::preview(draft, at, painting_tools::units(view, rect, p))
        }
        _ => Vec::new(),
    };
    painting::draw(
        &painter,
        &mut state.painting_cache,
        view,
        rect,
        s.paintings
            .iter()
            .map(|p| (p.id, &p.shape))
            .chain(placing.iter().map(|(id, shape)| (*id, shape))),
        palette.text,
    );
    let chosen = || s.paintings.iter().filter(|p| sel.paintings.contains(&p.id));
    for p in chosen() {
        painting::highlight(&painter, view, rect, &p.shape, palette.selected, &metrics);
    }
    for p in chosen() {
        painting_tools::draw_handles(&painter, view, rect, &p.shape, palette.selected);
    }

    // Previews.
    match (&state.tool.0, state.hover) {
        (
            Tool::Place {
                kind: PlaceKind::Component(kind),
                orientation,
            },
            Some(at),
        ) => {
            let ghost = rigelspice_core::schematic::Component {
                label_offset: None,
                id: ComponentId(0),
                designator: None,
                position: at,
                orientation: *orientation,
                params: rigelspice_core::schematic::ComponentParams::defaults(*kind),
            };
            let faded = Palette {
                symbol: palette.symbol.gamma_multiply(0.5),
                text: Color32::TRANSPARENT,
                ..*palette
            };
            symbols::draw_component(&painter, view, rect, &ghost, &faded, false, &HashSet::new());
        }
        (Tool::Wire { points }, hover) if !points.is_empty() => {
            let mut preview = points.clone();
            if let (Some(&last), Some(h)) = (points.last(), hover) {
                preview.extend(orthogonal_path(last, h));
            }
            symbols::draw_preview(&painter, view, rect, &preview, palette.wire);
        }
        _ => {}
    }
    match &state.drag {
        Some(Drag::RubberBand { start }) => {
            if let Some(p) = pointer {
                let r = Rect::from_two_pos(*start, p);
                painter.rect_filled(r, 0.0, palette.selected.gamma_multiply(0.08));
                painter.rect_stroke(
                    r,
                    0.0,
                    Stroke::new(1.0, palette.selected),
                    StrokeKind::Inside,
                );
            }
        }
        Some(Drag::WireFromTerminal { start }) => {
            if let Some(h) = state.hover {
                let mut preview = vec![*start];
                preview.extend(orthogonal_path(*start, h));
                symbols::draw_preview(&painter, view, rect, &preview, palette.wire);
            }
        }
        _ => {}
    }
    if let Some(h) = state.hover
        && !matches!(state.tool.0, Tool::Select)
    {
        let p = view.point_to_screen(rect, h);
        painter.line_segment(
            [p - vec2(5.0, 0.0), p + vec2(5.0, 0.0)],
            Stroke::new(1.0, palette.selected),
        );
        painter.line_segment(
            [p - vec2(0.0, 5.0), p + vec2(0.0, 5.0)],
            Stroke::new(1.0, palette.selected),
        );
    }
    let hint = match &state.tool.0 {
        Tool::Select => None,
        Tool::Place { kind, .. } => {
            let again = match kind {
                PlaceKind::Component(k) => part_keys::key_of(*k)
                    .filter(|(key, _)| {
                        part_keys::FAMILIES
                            .iter()
                            .any(|(f, family)| f == key && family.len() > 1)
                    })
                    .map(|(key, _)| format!(", {} again for the next", key.name())),
                PlaceKind::TextBlock => None,
            };
            Some(format!(
                "Placing {} — click to place, Ctrl+R rotate, Ctrl+M mirror{}, Esc to stop",
                kind.label(),
                again.unwrap_or_default()
            ))
        }
        Tool::Wire { .. } => {
            Some("Wire — click to add corners, double-click or Esc to finish".to_owned())
        }
        Tool::Label => Some("Label — click where the node label goes, Esc to stop".to_owned()),
        Tool::Paint(draft) => Some(painting_tools::hint(draft)),
    };
    if let Some(hint) = hint {
        // On a pill of the canvas color: a circuit that was moved under it must not hide it.
        let galley =
            painter.layout_no_wrap(hint, TextStyle::Body.resolve(ui.style()), palette.text);
        let at = rect.left_top() + vec2(8.0, 6.0);
        painter.rect_filled(
            Rect::from_min_size(at, galley.size()).expand(4.0),
            egui::CornerRadius::same(4),
            palette.background.gamma_multiply(0.92),
        );
        painter.galley(at, galley, palette.text);
    }

    super::text_block::show_editor(ui, state, doc, rect);
    show_label_prompt(ui, state, doc, rect);
    out
}

/// The points drawn as junction dots besides the explicit junctions: those where three or more
/// connections meet. A wire counts one where it ends and two where it bends or passes through,
/// and each component terminal counts one. What connects is decided as by
/// [`rigelspice_core::connectivity::Connectivity::build`], so a wire that only crosses another,
/// or turns over its middle, gets no dot.
fn implicit_junctions(s: &Schematic) -> Vec<GridPoint> {
    let mut arms: HashMap<GridPoint, usize> = HashMap::new();
    // the points that connect to a wire anywhere along it
    let mut attach: HashSet<GridPoint> = s.junctions.iter().copied().collect();
    // segments by the row or column they lie in, so that a point is compared with few of them
    let mut rows: HashMap<i32, Vec<Segment>> = HashMap::new();
    let mut columns: HashMap<i32, Vec<Segment>> = HashMap::new();
    for w in &s.wires {
        let points = w.points();
        for (i, &p) in points.iter().enumerate() {
            let end = i == 0 || i + 1 == points.len();
            *arms.entry(p).or_default() += if end { 1 } else { 2 };
        }
        let (a, b) = w.ends();
        attach.extend([a, b]);
        for segment in w.segments() {
            if segment.is_horizontal() {
                rows.entry(segment.a().y).or_default().push(segment);
            } else {
                columns.entry(segment.a().x).or_default().push(segment);
            }
        }
    }
    for p in s.components.iter().flat_map(|c| c.terminal_points()) {
        *arms.entry(p).or_default() += 1;
        attach.insert(p);
    }
    attach.extend(s.labels.iter().map(|l| l.anchor));
    for p in attach {
        let through = rows
            .get(&p.y)
            .into_iter()
            .chain(columns.get(&p.x))
            .flatten()
            .filter(|segment| segment.contains_interior(p))
            .count();
        if through > 0 {
            *arms.entry(p).or_default() += 2 * through;
        }
    }
    let mut out: Vec<GridPoint> = arms
        .into_iter()
        .filter_map(|(p, count)| (count >= 3).then_some(p))
        .collect();
    out.sort_unstable();
    out
}

/// Every junction dot of the drawing, joined implicitly or placed.
fn junction_dots(s: &Schematic) -> Vec<GridPoint> {
    let mut dots = implicit_junctions(s);
    dots.extend(s.junctions.iter().copied());
    dots
}

/// The start of a drag of the text of `owner`, with the pointer at `grab`.
fn text_drag(s: &Schematic, labels: &LabelLayout, owner: LabelOwner, grab: Vec2) -> Option<Drag> {
    let (x, y) = labels.area(owner)?.center();
    let origin = owner_origin(s, owner)?;
    Some(Drag::MoveText {
        owner,
        grab,
        center: vec2(x, y) - origin,
        before: Box::new(s.clone()),
    })
}

/// The point that the offset of a label is counted from.
fn owner_origin(s: &Schematic, owner: LabelOwner) -> Option<Vec2> {
    match owner {
        LabelOwner::Component(id) => s.component(id).map(|c| gv(c.position)),
        LabelOwner::Node(id) => s.labels.iter().find(|l| l.id == id).map(|l| gv(l.anchor)),
    }
}

/// Puts the text of `owner`, whose center was `center` from it, `moved` farther, in tenths of a
/// grid unit. A move of nothing restores what was there before, so that it records no step.
fn move_text(s: &mut Schematic, before: &Schematic, owner: LabelOwner, center: Vec2, moved: Vec2) {
    let units = LabelOffset::UNITS_PER_GRID as f32;
    if (moved * units).round() == Vec2::ZERO {
        s.clone_from(before);
        return;
    }
    let mut to = center + moved;
    if let LabelOwner::Component(id) = owner
        && let Some(c) = s.component(id)
    {
        to = labels::unorient(c.orientation, to);
    }
    let offset = LabelOffset {
        x: (to.x * units).round() as i32,
        y: (to.y * units).round() as i32,
    };
    edit::set_label_offset(s, owner, offset);
}

/// The component pins that something is attached to: a wire ending on or passing through the
/// pin, a net label anchored on it, or another component's pin at the same point.
fn connected_points(s: &Schematic) -> HashSet<GridPoint> {
    let mut touched: HashSet<GridPoint> = s.labels.iter().map(|l| l.anchor).collect();
    let mut rows: HashMap<i32, Vec<Segment>> = HashMap::new();
    let mut columns: HashMap<i32, Vec<Segment>> = HashMap::new();
    for w in &s.wires {
        touched.extend(w.points().iter().copied());
        for segment in w.segments() {
            if segment.is_horizontal() {
                rows.entry(segment.a().y).or_default().push(segment);
            } else {
                columns.entry(segment.a().x).or_default().push(segment);
            }
        }
    }
    let mut pins: HashMap<GridPoint, usize> = HashMap::new();
    for p in s.components.iter().flat_map(|c| c.terminal_points()) {
        *pins.entry(p).or_default() += 1;
    }
    pins.into_iter()
        .filter(|&(p, count)| {
            count > 1
                || touched.contains(&p)
                || rows
                    .get(&p.y)
                    .into_iter()
                    .chain(columns.get(&p.x))
                    .flatten()
                    .any(|segment| segment.contains(p))
        })
        .map(|(p, _)| p)
        .collect()
}

pub(crate) fn draw_grid(painter: &egui::Painter, view: &View, rect: Rect, palette: &Palette) {
    let step = if view.zoom >= 8.0 {
        1
    } else if view.zoom >= 4.0 {
        5
    } else {
        10
    };
    let min = view.to_grid(rect, rect.min);
    let max = view.to_grid(rect, rect.max);
    let (x0, x1) = (min.x.floor() as i32, max.x.ceil() as i32);
    let (y0, y1) = (min.y.floor() as i32, max.y.ceil() as i32);
    let start_x = x0 - x0.rem_euclid(step);
    let start_y = y0 - y0.rem_euclid(step);
    let mut y = start_y;
    while y <= y1 {
        let mut x = start_x;
        while x <= x1 {
            let p = view.point_to_screen(rect, GridPoint::new(x, y));
            let r = if x % (step * 5) == 0 && y % (step * 5) == 0 {
                1.5
            } else {
                0.8
            };
            painter.circle_filled(p, r, palette.grid);
            x += step;
        }
        y += step;
    }
}

/// The width of the content of the node label prompt.
const LABEL_PROMPT_WIDTH: f32 = 280.0;

fn show_label_prompt(ui: &mut Ui, state: &mut CanvasState, doc: &mut Document, rect: Rect) {
    let Some(prompt) = state.label_prompt.as_mut() else {
        return;
    };
    let pos = state.view.point_to_screen(rect, prompt.at) + vec2(10.0, 10.0);
    let mut commit = false;
    let mut cancel = false;
    egui::Window::new("Node label")
        .id(egui::Id::unique("node_label_prompt"))
        .frame(modal::frame(&ui.ctx().global_style()))
        .fixed_pos(pos)
        // A prompt beside a point near an edge moves inwards.
        .constrain_to(ui.ctx().content_rect())
        .collapsible(false)
        .resizable(false)
        .show(ui.ctx(), |ui| {
            ui.set_width(LABEL_PROMPT_WIDTH);
            ui.spacing_mut().interact_size.y = modal::BUTTON_SIZE.y;
            let edit = ui.add(
                egui::TextEdit::singleline(&mut prompt.text)
                    .hint_text("node name")
                    .desired_width(f32::INFINITY),
            );
            if !edit.has_focus() && prompt.text.is_empty() {
                edit.request_focus();
            }
            if edit.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
                commit = true;
            }
            if let Some(err) = &prompt.error {
                ui.colored_label(Color32::RED, err);
            }
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = modal::BUTTON_GAP;
                if modal::primary_button(ui, true, "OK").clicked() {
                    commit = true;
                }
                if ui.add(modal::button("Cancel")).clicked() {
                    cancel = true;
                }
            });
        });
    if ui.input(|i| i.key_pressed(Key::Escape)) {
        cancel = true;
    }
    if cancel {
        state.label_prompt = None;
    } else if commit {
        match NodeName::new(&prompt.text) {
            Ok(name) => {
                let at = prompt.at;
                doc.apply(|s| add_label(s, at, name));
                state.label_prompt = None;
            }
            Err(e) => prompt.error = Some(e.to_string()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rigelspice_core::schematic::edit::place_component;

    fn p(x: i32, y: i32) -> GridPoint {
        GridPoint::new(x, y)
    }

    #[test]
    fn connected_pins_are_those_with_something_attached() {
        let mut s = Schematic::default();
        let r = place_component(
            &mut s,
            ComponentKind::Resistor,
            p(0, 0),
            Orientation::default(),
        );
        let pins = s.components[0].terminal_points();
        assert_eq!(r, s.components[0].id);
        assert!(connected_points(&s).is_empty());
        // a wire ending on one pin, another wire passing through the other
        add_wire(&mut s, &[pins[0], p(pins[0].x - 4, pins[0].y)]).unwrap();
        add_wire(
            &mut s,
            &[p(pins[1].x, pins[1].y - 3), p(pins[1].x, pins[1].y + 3)],
        )
        .unwrap();
        let c = connected_points(&s);
        assert!(c.contains(&pins[0]) && c.contains(&pins[1]));
    }

    #[test]
    fn orthogonal_paths() {
        assert_eq!(orthogonal_path(p(0, 0), p(5, 0)), vec![p(5, 0)]);
        assert_eq!(orthogonal_path(p(0, 0), p(5, 3)), vec![p(5, 0), p(5, 3)]);
        assert!(orthogonal_path(p(1, 1), p(1, 1)).is_empty());
    }

    #[test]
    fn hit_testing_and_rubber_band() {
        let mut s = Schematic::default();
        let r = place_component(
            &mut s,
            ComponentKind::Resistor,
            p(0, 0),
            Orientation::default(),
        );
        add_wire(&mut s, &[p(2, 0), p(8, 0)]).unwrap();
        let labels = LabelLayout::default();
        let hit_test = |s: &Schematic, g| hit_test(s, &labels, g);
        assert_eq!(hit_test(&s, vec2(0.3, 0.2)), Some(Item::Component(r)));
        assert!(matches!(hit_test(&s, vec2(6.0, 0.1)), Some(Item::Wire(_))));
        assert_eq!(hit_test(&s, vec2(20.0, 20.0)), None);
        let sel = select_in_rect(&s, vec2(-1.0, -1.0), vec2(9.0, 1.0));
        assert_eq!(sel.components.len(), 1);
        assert_eq!(sel.wires.len(), 1);
    }

    #[test]
    fn committing_a_wire_onto_another_adds_a_junction() {
        let mut doc = Document::new();
        commit_wire(&mut doc, &[p(0, 0), p(10, 0)]);
        commit_wire(&mut doc, &[p(5, 5), p(5, 0)]);
        assert_eq!(doc.schematic.junctions, vec![p(5, 0)]);
        assert_eq!(implicit_junctions(&doc.schematic), vec![p(5, 0)]);
    }

    fn wired(paths: &[&[(i32, i32)]]) -> Schematic {
        let mut s = Schematic::default();
        for path in paths {
            let points: Vec<GridPoint> = path.iter().map(|&(x, y)| p(x, y)).collect();
            add_wire(&mut s, &points).unwrap();
        }
        s
    }

    /// A resistor whose terminals are at (-2, 0) and (2, 0).
    fn resistor(s: &mut Schematic) {
        place_component(s, ComponentKind::Resistor, p(0, 0), Orientation::default());
    }

    #[test]
    fn three_or_more_wire_ends_at_one_point_get_a_dot() {
        let three = wired(&[&[(0, 0), (5, 0)], &[(10, 0), (5, 0)], &[(5, 5), (5, 0)]]);
        assert_eq!(implicit_junctions(&three), vec![p(5, 0)]);
        let four = wired(&[
            &[(0, 0), (5, 0)],
            &[(10, 0), (5, 0)],
            &[(5, 5), (5, 0)],
            &[(5, -5), (5, 0)],
        ]);
        assert_eq!(implicit_junctions(&four), vec![p(5, 0)]);
    }

    #[test]
    fn two_wires_on_a_terminal_get_a_dot() {
        let mut s = wired(&[&[(2, 0), (6, 0)], &[(2, 0), (2, 4)]]);
        resistor(&mut s);
        assert_eq!(implicit_junctions(&s), vec![p(2, 0)]);
    }

    #[test]
    fn a_wire_through_a_terminal_gets_a_dot() {
        let mut s = wired(&[&[(2, -4), (2, 4)]]);
        resistor(&mut s);
        assert_eq!(implicit_junctions(&s), vec![p(2, 0)]);
    }

    #[test]
    fn a_wire_ending_on_a_bend_gets_a_dot() {
        let s = wired(&[&[(0, 0), (5, 0), (5, 5)], &[(10, 0), (5, 0)]]);
        assert_eq!(implicit_junctions(&s), vec![p(5, 0)]);
    }

    #[test]
    fn two_wires_bending_at_one_point_get_a_dot() {
        let s = wired(&[&[(0, 0), (5, 0), (5, 5)], &[(10, 0), (5, 0), (5, -5)]]);
        assert_eq!(implicit_junctions(&s), vec![p(5, 0)]);
    }

    #[test]
    fn a_label_that_joins_a_crossing_gets_a_dot() {
        let mut s = wired(&[&[(0, 0), (10, 0)], &[(5, -5), (5, 5)]]);
        add_label(&mut s, p(5, 0), NodeName::new("a").unwrap());
        assert_eq!(implicit_junctions(&s), vec![p(5, 0)]);
    }

    #[test]
    fn joints_of_two_and_crossings_get_no_dot() {
        let none: Vec<GridPoint> = Vec::new();
        // a corner of one wire
        assert_eq!(
            implicit_junctions(&wired(&[&[(0, 0), (5, 0), (5, 5)]])),
            none
        );
        // two ends that meet, in a line and at a right angle
        let line = wired(&[&[(0, 0), (5, 0)], &[(10, 0), (5, 0)]]);
        assert_eq!(implicit_junctions(&line), none);
        let angle = wired(&[&[(0, 0), (5, 0)], &[(5, 5), (5, 0)]]);
        assert_eq!(implicit_junctions(&angle), none);
        // two wires that only cross
        let cross = wired(&[&[(0, 0), (10, 0)], &[(5, -5), (5, 5)]]);
        assert_eq!(implicit_junctions(&cross), none);
        // a wire that turns over the middle of another does not connect to it
        let turn = wired(&[&[(0, 0), (10, 0)], &[(0, 5), (5, 5), (5, 0), (8, 0)]]);
        assert!(!implicit_junctions(&turn).contains(&p(5, 0)));
        // one wire on a terminal, and a label on the middle of one wire
        let mut s = wired(&[&[(2, 0), (6, 0)]]);
        resistor(&mut s);
        add_label(&mut s, p(4, 0), NodeName::new("a").unwrap());
        assert_eq!(implicit_junctions(&s), none);
    }
}
