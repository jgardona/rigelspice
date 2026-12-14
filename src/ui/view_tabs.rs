//! The tabs above the canvas that choose between the schematic and the Symbol Editor (feature
//! 034, contracts/user-interface.md, "Tabs"). They look like the tabs of the bottom panel.

use eframe::egui::scroll_area::ScrollBarVisibility;
use eframe::egui::{Color32, Frame, Margin, ScrollArea, Ui, Visuals};

/// The view that the central area shows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ViewTab {
    /// The circuit.
    #[default]
    Schematics,
    /// The open symbol.
    SymbolEditor,
}

impl ViewTab {
    /// Both views, in tab order.
    pub const ALL: [Self; 2] = [Self::Schematics, Self::SymbolEditor];

    /// The text of the tab.
    pub fn label(self) -> &'static str {
        match self {
            Self::Schematics => "Schematics",
            Self::SymbolEditor => "Symbol Editor",
        }
    }
}

/// The background of the tab bar: gray in the light theme, the color of the panels in the dark
/// one. Without it the window would show through, which is black.
pub fn bar_color(visuals: &Visuals) -> Color32 {
    if visuals.dark_mode {
        visuals.panel_fill
    } else {
        Color32::from_gray(222)
    }
}

/// Shows the tabs and returns whether another view was chosen.
pub fn show(ui: &mut Ui, shown: &mut ViewTab) -> bool {
    let before = *shown;
    Frame::new()
        .inner_margin(Margin::symmetric(5, 1))
        .show(ui, |ui| {
            // Tabs that do not fit beside a wide plot pane scroll, and never widen the area
            // under them.
            ScrollArea::horizontal()
                .id_salt("view_tabs")
                // The default keeps 64 points, which a narrow area may not have.
                .min_scrolled_width(0.0)
                .scroll_bar_visibility(ScrollBarVisibility::AlwaysHidden)
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        for tab in ViewTab::ALL {
                            if ui.selectable_label(*shown == tab, tab.label()).clicked() {
                                *shown = tab;
                            }
                        }
                    });
                });
        });
    before != *shown
}
