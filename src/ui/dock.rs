//! Docking of the plot pane next to the schematic (FR-034a, research R2).

use eframe::egui::{self, Panel, Ui};

use crate::settings::{DockSide, Settings};

/// Shows `content` in a resizable panel on the side chosen in `settings`, and records the
/// panel size back into `settings`. Must be called before the central panel.
///
/// With `fit` the panel is not resizable, takes only the room of its content and has its own id,
/// and the size the designer chose is neither used nor changed (spec 029): the pane that holds
/// only a results selector is as small as the selector.
pub fn show_plot_panel(
    ui: &mut Ui,
    settings: &mut Settings,
    fit: bool,
    content: impl FnOnce(&mut Ui),
) {
    if !settings.plot_visible {
        return;
    }
    if fit {
        let id = egui::Id::unique(("plot_pane_fit", format!("{:?}", settings.dock_side)));
        match settings.dock_side {
            DockSide::Top => Panel::top(id),
            DockSide::Bottom => Panel::bottom(id),
            DockSide::Left => Panel::left(id),
            DockSide::Right => Panel::right(id),
        }
        .resizable(false)
        .show(ui, content);
        return;
    }
    // The id includes the side so that each side keeps its own size state.
    let id = egui::Id::unique(("plot_pane", format!("{:?}", settings.dock_side)));
    let panel = match settings.dock_side {
        DockSide::Top => Panel::top(id),
        DockSide::Bottom => Panel::bottom(id),
        DockSide::Left => Panel::left(id),
        DockSide::Right => Panel::right(id),
    }
    .resizable(true)
    .default_size(settings.plot_size)
    .min_size(120.0);
    let response = panel.show(ui, content);
    let rect = response.response.rect;
    settings.plot_size = if settings.dock_side.is_horizontal() {
        rect.height()
    } else {
        rect.width()
    };
}
