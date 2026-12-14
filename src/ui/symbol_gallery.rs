//! The window that shows the symbol gallery for a part (feature 023, contracts/
//! user-interface.md, "Gallery").

use eframe::egui::{
    self, Key, Modifiers, Rect, Role, Sense, Stroke, StrokeKind, Ui, Vec2, WidgetInfo, vec2,
};
use rigelspice_core::gallery::{self, GallerySymbol};
use rigelspice_core::geometry::Orientation;

use super::canvas::symbols::{Pen, boxed};
use super::modal::{self, DialogSize};

/// The side of a preview in points.
const PREVIEW: f32 = 84.0;
/// The widest part of a gallery symbol in grid units.
const SYMBOL_SPAN: f32 = 7.0;

/// What happened in the gallery.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Choice {
    /// Still open.
    Open,
    /// Closed without a choice.
    Cancelled,
    /// The box, or a symbol.
    Chosen(Option<&'static GallerySymbol>),
    /// **From file…** was pressed; the window stays open until a symbol file is taken.
    FromFile,
}

fn preview(ui: &mut Ui, symbol: Option<&'static GallerySymbol>, selected: bool) -> bool {
    let name = symbol.map_or("Box", |s| s.title);
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(PREVIEW), Sense::click());
    response.widget_info(|| WidgetInfo::selected(Role::Button, true, selected, name));
    if ui.is_rect_visible(rect) {
        let visuals = ui.style().interact_selectable(&response, selected);
        ui.painter().rect(
            rect,
            visuals.corner_radius,
            visuals.weak_bg_fill,
            visuals.bg_stroke,
            StrokeKind::Inside,
        );
        let stroke = Stroke::new(1.4, visuals.fg_stroke.color);
        match symbol {
            Some(symbol) => {
                let pen = Pen::new(
                    ui.painter(),
                    rect.center(),
                    PREVIEW / SYMBOL_SPAN,
                    Orientation::default(),
                    stroke,
                );
                boxed::gallery(&pen, symbol);
            }
            None => {
                let body = Rect::from_center_size(rect.center(), vec2(0.45, 0.6) * PREVIEW);
                ui.painter()
                    .rect_stroke(body, 0.0, stroke, StrokeKind::Middle);
            }
        }
    }
    if selected && ui.input(|i| i.key_pressed(Key::ArrowLeft) || i.key_pressed(Key::ArrowRight)) {
        response.scroll_to_me(None);
    }
    response.on_hover_text(name).clicked()
}

/// Shows the gallery for a part of `pins` pins. `cursor` is the highlighted entry, 0 for the
/// box. `problem` says why the last symbol file cannot be used.
pub fn show(ctx: &egui::Context, pins: usize, cursor: &mut usize, problem: Option<&str>) -> Choice {
    let entries: Vec<Option<&'static GallerySymbol>> = std::iter::once(None)
        .chain(gallery::fitting(pins).map(Some))
        .collect();
    let mut choice = Choice::Open;
    ctx.input_mut(|i| {
        if i.consume_key(Modifiers::NONE, Key::Escape) {
            choice = Choice::Cancelled;
        }
        if i.consume_key(Modifiers::NONE, Key::ArrowRight) {
            *cursor += 1;
        }
        if i.consume_key(Modifiers::NONE, Key::ArrowLeft) {
            *cursor = cursor.saturating_sub(1);
        }
        *cursor = (*cursor).min(entries.len() - 1);
        if i.consume_key(Modifiers::NONE, Key::Enter) {
            choice = Choice::Chosen(entries[*cursor]);
        }
    });
    modal::show(
        ctx,
        egui::Id::unique("symbol_gallery"),
        "Symbol gallery",
        DialogSize::Short { width: 440.0 },
        &mut choice,
        |ui, choice| {
            ui.horizontal_wrapped(|ui| {
                for (i, &symbol) in entries.iter().enumerate() {
                    if preview(ui, symbol, i == *cursor) {
                        *choice = Choice::Chosen(symbol);
                    }
                }
            });
            ui.label(entries[*cursor].map_or("Box", |s| s.title));
            if let Some(problem) = problem {
                ui.scope(|ui| {
                    ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Wrap);
                    ui.colored_label(ui.visuals().error_fg_color, problem);
                });
            }
        },
        |ui, choice| {
            if ui.add(modal::button("Close")).clicked() {
                *choice = Choice::Cancelled;
            }
            if ui.add(modal::button("From file…")).clicked() {
                *choice = Choice::FromFile;
            }
        },
    );
    choice
}
