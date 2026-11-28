//! The component bar on the right (FR-007, FR-008).

use eframe::egui::{self, Sense, Ui};
use rigelspice_core::schematic::ComponentKind;

use super::canvas::PlaceKind;
use super::canvas::interaction::{CanvasState, Tool, ToolState};

/// Items offered by the bar, in display order.
pub fn items() -> Vec<PlaceKind> {
    ComponentKind::ALL
        .iter()
        .map(|&k| PlaceKind::Component(k))
        .chain(std::iter::once(PlaceKind::TextBlock))
        .collect()
}

/// Shows the bar. Clicking an item selects the place tool; dragging it onto the canvas places
/// it where it is dropped.
pub fn show(ui: &mut Ui, canvas: &mut CanvasState) {
    ui.heading("Components");
    ui.separator();
    egui::ScrollArea::vertical().show(ui, |ui| {
        for kind in items() {
            let selected = matches!(&canvas.tool.0, Tool::Place { kind: k, .. } if *k == kind);
            let response = ui
                .selectable_label(selected, kind.label())
                .interact(Sense::click_and_drag())
                .on_hover_text("Click, then click on the canvas; or drag onto the canvas");
            response.dnd_set_drag_payload(kind);
            if response.clicked() {
                if selected {
                    canvas.tool = ToolState(Tool::Select);
                } else {
                    canvas.start_placing(kind);
                }
            }
        }
        ui.separator();
        ui.label("Tools");
        let wire = matches!(canvas.tool.0, Tool::Wire { .. });
        if ui.selectable_label(wire, "Wire (W)").clicked() {
            canvas.tool = ToolState(Tool::Wire { points: Vec::new() });
        }
        let label = matches!(canvas.tool.0, Tool::Label);
        if ui.selectable_label(label, "Node Label (L)").clicked() {
            canvas.tool = ToolState(Tool::Label);
        }
        let select = matches!(canvas.tool.0, Tool::Select);
        if ui.selectable_label(select, "Select (Esc)").clicked() {
            canvas.tool = ToolState(Tool::Select);
        }
    });
}
