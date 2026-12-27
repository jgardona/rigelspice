//! The component panel on the right: every component, tool and painting as an icon, in named
//! groups (feature 002, FR-001 to FR-008, and feature 007; contracts/ui.md).

use eframe::egui::{self, Role, Sense, StrokeKind, Ui, WidgetInfo, vec2};
use rigelspice_core::painting::draft::{Draft, PaintingTool};
use rigelspice_core::schematic::ComponentKind;

use super::canvas::PlaceKind;
use super::canvas::interaction::{CanvasState, Tool, ToolState};
use super::icons;
use super::part_keys;

/// Side of a panel button, in points.
pub const BUTTON_SIZE: f32 = 40.0;

/// Gap between panel buttons, in points.
const GAP: f32 = 4.0;
/// Buttons in a full row of the panel.
const COLUMNS: u8 = 6;
/// Space above and below a group heading.
const GROUP_SPACING: f32 = 1.0;

/// A tool that places nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToolKind {
    /// Select, move and open.
    Select,
    /// Draw wires.
    Wire,
    /// Place node labels.
    Label,
}

/// An entry of the panel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PanelItem {
    /// Switches the canvas tool.
    Tool(ToolKind),
    /// Places something, by click or drag.
    Place(PlaceKind),
    /// Places a painting, by clicks on the canvas.
    Paint(PaintingTool),
}

impl PanelItem {
    /// The name shown in the tooltip and given to assistive technology.
    pub fn name(self) -> &'static str {
        match self {
            PanelItem::Tool(ToolKind::Select) => "Select",
            PanelItem::Tool(ToolKind::Wire) => "Wire",
            PanelItem::Tool(ToolKind::Label) => "Node Label",
            PanelItem::Place(kind) => kind.label(),
            PanelItem::Paint(tool) => tool.name(),
        }
    }

    /// The keyboard shortcut, if the item has one.
    pub fn shortcut(self) -> Option<&'static str> {
        match self {
            PanelItem::Tool(ToolKind::Select) => Some("Esc"),
            PanelItem::Tool(ToolKind::Wire) => Some("W"),
            PanelItem::Tool(ToolKind::Label) => Some("N"),
            PanelItem::Place(PlaceKind::Component(kind)) => {
                part_keys::key_of(kind).map(|(key, _)| key.name())
            }
            PanelItem::Place(_) | PanelItem::Paint(_) => None,
        }
    }

    /// How many times the key is pressed to attach this item: a family of kinds cycles.
    fn presses(self) -> usize {
        match self {
            PanelItem::Place(PlaceKind::Component(kind)) => {
                part_keys::key_of(kind).map_or(1, |(_, presses)| presses)
            }
            _ => 1,
        }
    }

    /// The tooltip: the name and the shortcut.
    pub fn tooltip(self) -> String {
        match self.shortcut() {
            Some(key) if self.presses() > 1 => {
                format!("{} ({key}, press {} times)", self.name(), self.presses())
            }
            Some(key) => format!("{} ({key})", self.name()),
            None => self.name().to_owned(),
        }
    }

    /// Whether the canvas tool is the one this item stands for.
    pub fn is_active(self, tool: &Tool) -> bool {
        match (self, tool) {
            (PanelItem::Tool(ToolKind::Select), Tool::Select)
            | (PanelItem::Tool(ToolKind::Wire), Tool::Wire { .. })
            | (PanelItem::Tool(ToolKind::Label), Tool::Label) => true,
            (PanelItem::Place(wanted), Tool::Place { kind, .. }) => wanted == *kind,
            (PanelItem::Paint(wanted), Tool::Paint(draft)) => wanted == draft.tool(),
            _ => false,
        }
    }

    /// Makes the canvas use this item. Choosing the placed item again returns to Select.
    fn choose(self, canvas: &mut CanvasState) {
        match self {
            PanelItem::Tool(ToolKind::Select) => canvas.tool = ToolState(Tool::Select),
            PanelItem::Tool(ToolKind::Wire) => {
                canvas.tool = ToolState(Tool::Wire { points: Vec::new() });
            }
            PanelItem::Tool(ToolKind::Label) => canvas.tool = ToolState(Tool::Label),
            PanelItem::Place(kind) => {
                if self.is_active(&canvas.tool.0) {
                    canvas.tool = ToolState(Tool::Select);
                } else {
                    canvas.start_placing(kind);
                }
            }
            PanelItem::Paint(tool) => {
                canvas.tool = ToolState(if self.is_active(&canvas.tool.0) {
                    Tool::Select
                } else {
                    Tool::Paint(Draft::new(tool))
                });
            }
        }
    }
}

/// A named group of panel items.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PanelGroup {
    /// Select, wire, node label and text block.
    Tools,
    /// Passive elements and ground.
    Passives,
    /// Independent and behavioral sources.
    Sources,
    /// Diodes and transistors.
    Semiconductors,
    /// Controlled sources, switches and the op-amp.
    Controlled,
    /// Components whose behavior comes from a file or typed entries.
    Files,
    /// Drawings that annotate the circuit.
    Paintings,
}

/// The group of a component kind and its position within the group.
fn slot(kind: ComponentKind) -> (PanelGroup, u8) {
    use PanelGroup::*;
    match kind {
        ComponentKind::Resistor => (Passives, 0),
        ComponentKind::Capacitor => (Passives, 1),
        ComponentKind::PolarizedCapacitor => (Passives, 2),
        ComponentKind::Inductor => (Passives, 3),
        ComponentKind::Ground => (Passives, 4),
        ComponentKind::ChassisGround => (Passives, 5),
        ComponentKind::DigitalGround => (Passives, 6),
        ComponentKind::Transformer => (Passives, 7),
        ComponentKind::SymmetricTransformer => (Passives, 8),
        ComponentKind::MutualInductors => (Passives, 9),
        ComponentKind::MutualInductors3 => (Passives, 10),
        ComponentKind::TransmissionLine => (Passives, 11),
        ComponentKind::TransmissionLine4 => (Passives, 12),
        ComponentKind::DcVoltageSource => (Sources, 0),
        ComponentKind::AcVoltageSource => (Sources, 1),
        ComponentKind::PulseVoltageSource => (Sources, 2),
        ComponentKind::PwlVoltageSource => (Sources, 3),
        ComponentKind::DcCurrentSource => (Sources, 4),
        ComponentKind::AcCurrentSource => (Sources, 5),
        ComponentKind::PulseCurrentSource => (Sources, 6),
        ComponentKind::PwlCurrentSource => (Sources, 7),
        ComponentKind::BehavioralVoltageSource => (Sources, 8),
        ComponentKind::BehavioralCurrentSource => (Sources, 9),
        ComponentKind::Vcvs => (Controlled, 0),
        ComponentKind::Vccs => (Controlled, 1),
        ComponentKind::Cccs => (Controlled, 2),
        ComponentKind::Ccvs => (Controlled, 3),
        ComponentKind::OpAmp => (Controlled, 6),
        ComponentKind::VoltageSwitch => (Controlled, 4),
        ComponentKind::CurrentSwitch => (Controlled, 5),
        ComponentKind::Diode => (Semiconductors, 0),
        ComponentKind::ZenerDiode => (Semiconductors, 1),
        ComponentKind::SchottkyDiode => (Semiconductors, 2),
        ComponentKind::Led => (Semiconductors, 3),
        ComponentKind::Npn => (Semiconductors, 4),
        ComponentKind::Pnp => (Semiconductors, 5),
        ComponentKind::Nmos => (Semiconductors, 6),
        ComponentKind::Pmos => (Semiconductors, 7),
        ComponentKind::Njfet => (Semiconductors, 8),
        ComponentKind::Pjfet => (Semiconductors, 9),
        // Among the tools, which `PanelGroup::items` lists by hand.
        ComponentKind::SpiceLibrary => (Files, 0),
        ComponentKind::SpiceNetlist => (Files, 1),
        ComponentKind::SpiceGeneric => (Files, 2),
        ComponentKind::XspiceGeneric => (Files, 3),
        ComponentKind::Voltmeter => (Tools, 0),
        ComponentKind::Ammeter => (Tools, 1),
    }
}

impl PanelGroup {
    /// Every group, in display order.
    pub const ALL: [PanelGroup; 7] = [
        PanelGroup::Tools,
        PanelGroup::Passives,
        PanelGroup::Sources,
        PanelGroup::Semiconductors,
        PanelGroup::Controlled,
        PanelGroup::Files,
        PanelGroup::Paintings,
    ];

    /// The heading of the group.
    pub fn title(self) -> &'static str {
        match self {
            PanelGroup::Tools => "Tools",
            PanelGroup::Passives => "Passives",
            PanelGroup::Sources => "Sources",
            PanelGroup::Semiconductors => "Semiconductors",
            PanelGroup::Controlled => "Controlled",
            PanelGroup::Files => "File components",
            PanelGroup::Paintings => "Paintings",
        }
    }

    /// The items of the group, in display order.
    pub fn items(self) -> Vec<PanelItem> {
        if self == PanelGroup::Tools {
            return vec![
                PanelItem::Tool(ToolKind::Select),
                PanelItem::Tool(ToolKind::Wire),
                PanelItem::Tool(ToolKind::Label),
                PanelItem::Place(PlaceKind::Component(ComponentKind::Voltmeter)),
                PanelItem::Place(PlaceKind::Component(ComponentKind::Ammeter)),
                PanelItem::Place(PlaceKind::TextBlock),
            ];
        }
        if self == PanelGroup::Paintings {
            return PaintingTool::ALL.map(PanelItem::Paint).to_vec();
        }
        let mut kinds: Vec<(u8, ComponentKind)> = ComponentKind::ALL
            .into_iter()
            .filter_map(|kind| {
                let (group, position) = slot(kind);
                (group == self).then_some((position, kind))
            })
            .collect();
        kinds.sort_by_key(|&(position, _)| position);
        kinds
            .into_iter()
            .map(|(_, kind)| PanelItem::Place(PlaceKind::Component(kind)))
            .collect()
    }
}

/// One icon button. Clicking chooses the item; a placeable item can also be dragged onto the
/// canvas.
fn button(ui: &mut Ui, canvas: &mut CanvasState, item: PanelItem) {
    let (rect, response) =
        ui.allocate_exact_size(vec2(BUTTON_SIZE, BUTTON_SIZE), Sense::click_and_drag());
    if let PanelItem::Place(kind) = item {
        response.dnd_set_drag_payload(kind);
    }
    if response.clicked() {
        item.choose(canvas);
    }
    let selected = item.is_active(&canvas.tool.0);
    response
        .widget_info(|| WidgetInfo::selected(Role::Button, ui.is_enabled(), selected, item.name()));
    if ui.is_rect_visible(rect) {
        // The theme's widget colors keep the icon legible in every state (FR-007).
        let visuals = ui.style().interact_selectable(&response, selected);
        ui.painter().rect(
            rect,
            visuals.corner_radius,
            visuals.weak_bg_fill,
            visuals.bg_stroke,
            StrokeKind::Inside,
        );
        icons::draw(ui.painter(), rect, item, visuals.fg_stroke.color);
    }
    response.on_hover_text(item.tooltip());
}

/// The room left above and to the left of the panel's content, in points.
const PADDING: f32 = 5.0;

/// The width of the panel, frame and separator included: a full row of buttons fits exactly.
///
/// The panel must be given this width exactly, not as a default: a width that egui stored in an
/// earlier session would win over a default and leave room that no button can use.
pub fn panel_width(style: &egui::Style) -> f32 {
    width_of_columns(style, COLUMNS)
}

/// The width of a right panel laid out as this one, with `columns` buttons to a row.
pub(crate) fn width_of_columns(style: &egui::Style, columns: u8) -> f32 {
    let row = f32::from(columns) * BUTTON_SIZE + f32::from(columns - 1) * GAP;
    let margins = egui::Frame::side_top_panel(style).total_margin().sum().x;
    let separator = style.visuals.widgets.noninteractive.bg_stroke.width;
    PADDING + row + margins + separator
}

/// Shows the panel.
pub fn show(ui: &mut Ui, canvas: &mut CanvasState) {
    // A little room above and to the left of the heading and the buttons.
    egui::Frame::new()
        .inner_margin(egui::Margin {
            left: PADDING as i8,
            top: PADDING as i8,
            ..egui::Margin::ZERO
        })
        .show(ui, |ui| show_contents(ui, canvas));
}

/// The heading and the groups of the panel.
fn show_contents(ui: &mut Ui, canvas: &mut CanvasState) {
    ui.heading("Components");
    ui.separator();
    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            // Close rows keep every component in view in a window 720 points high.
            ui.spacing_mut().item_spacing.y = GROUP_SPACING;
            for group in PanelGroup::ALL {
                let items = group.items();
                if items.is_empty() {
                    continue;
                }
                ui.label(group.title());
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = vec2(GAP, GAP);
                    for item in items {
                        button(ui, canvas, item);
                    }
                });
            }
        });
}
