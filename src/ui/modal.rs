//! The frame that every dialog shares: its width, border, backdrop, scrolling and buttons
//! (spec 005, contracts/ui.md, "Dialog frame").

use eframe::egui::{
    self, Button, Color32, Frame, Id, Label, Margin, Response, RichText, ScrollArea, Stroke, Style,
    TextStyle, Ui, Vec2, vec2,
};

use crate::ui::theme;

/// Margin in points between the border of a dialog and its content.
const MARGIN: i8 = 16;
/// Width in points of the border.
const BORDER: f32 = 1.5;
/// What the margin and the border take on each side.
const PAD: f32 = MARGIN as f32 + BORDER;
/// Room in points kept between a dialog and each edge of the window.
const WINDOW_GAP: f32 = 8.0;
/// The least width of a reading dialog.
const LEAST_READING_WIDTH: f32 = 420.0;
/// The part of the window that a reading dialog takes, in each direction.
const READING_FRACTION: f32 = 0.7;
/// The least height of the body, however small the window.
const LEAST_BODY: f32 = 40.0;
/// Room in points between the title, the body and the actions.
const PART_GAP: f32 = 8.0;

/// The least size of a button in a dialog.
pub const BUTTON_SIZE: Vec2 = vec2(88.0, 32.0);
/// Room in points between neighboring buttons.
pub const BUTTON_GAP: f32 = 8.0;
/// What dims the window behind a blocking dialog.
pub const BACKDROP: Color32 = Color32::from_black_alpha(140);

/// How large a dialog is. The window limits every size: a dialog never extends past it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum DialogSize {
    /// As wide and as high as the content, so that the margins are the same on all sides.
    Short {
        /// The greatest content width in points.
        width: f32,
    },
    /// 70% of the window in both directions, never narrower than 420 points.
    Reading,
}

impl DialogSize {
    /// The width of the content in a window of this width; for a short dialog, the greatest one.
    pub fn content_width(self, window_width: f32) -> f32 {
        let widest = window_width - 2.0 * WINDOW_GAP;
        let outer = match self {
            DialogSize::Short { width } => width + 2.0 * PAD,
            DialogSize::Reading => (READING_FRACTION * window_width).max(LEAST_READING_WIDTH),
        };
        (outer.min(widest) - 2.0 * PAD).max(0.0)
    }

    /// The greatest height of the whole dialog in a window of this height.
    pub fn max_height(self, window_height: f32) -> f32 {
        let highest = window_height - 2.0 * WINDOW_GAP;
        match self {
            DialogSize::Short { .. } => highest,
            DialogSize::Reading => (READING_FRACTION * window_height).min(highest),
        }
    }
}

/// The frame of a dialog: a margin around its content and a border that stands out from the
/// panels behind it.
pub fn frame(style: &Style) -> Frame {
    let visuals = &style.visuals;
    Frame::new()
        .inner_margin(Margin::same(MARGIN))
        .corner_radius(visuals.window_corner_radius)
        .shadow(visuals.popup_shadow)
        .fill(visuals.window_fill())
        .stroke(Stroke::new(
            BORDER,
            visuals.widgets.noninteractive.fg_stroke.color,
        ))
}

/// A button as large as dialogs have them.
pub fn button(label: impl Into<String>) -> Button<'static> {
    Button::new(label.into()).min_size(BUTTON_SIZE)
}

/// Adds the button that confirms a dialog, as large as the others and filled with the accent.
/// It takes clicks only while `enabled`.
pub fn primary_button(ui: &mut Ui, enabled: bool, label: impl Into<String>) -> Response {
    // The widget colors change for this button only. `Button::fill` would keep one color in
    // every state.
    let others = ui.visuals().widgets.clone();
    theme::fill_with_accent(&mut ui.visuals_mut().widgets);
    let response = ui.add_enabled(enabled, button(label));
    ui.visuals_mut().widgets = others;
    response
}

/// Shows a blocking dialog: its title, a `body` that scrolls when it does not fit, and a row of
/// `actions` that stays in view. Both closures work on `state`.
pub fn show<S>(
    ctx: &egui::Context,
    id: Id,
    title: &str,
    size: DialogSize,
    state: &mut S,
    body: impl FnOnce(&mut Ui, &mut S),
    actions: impl FnOnce(&mut Ui, &mut S),
) {
    // Taken anew every frame, so that the dialog follows the window.
    let window = ctx.content_rect();
    let width = size.content_width(window.width());
    let height = size.max_height(window.height()) - 2.0 * PAD;
    egui::Modal::new(id)
        .frame(frame(&ctx.global_style()))
        .backdrop_color(BACKDROP)
        .show(ctx, |ui| {
            // Set anew every frame, because an area offers its content no more than the size it
            // had in the last frame.
            match size {
                DialogSize::Short { .. } => ui.set_max_width(width),
                DialogSize::Reading => ui.set_width(width),
            }
            let top = ui.cursor().top();
            // One line, so that a long title never pushes the content out of the window; it is
            // shown in full on hover.
            ui.add(Label::new(RichText::new(title).heading()).truncate());
            ui.add_space(PART_GAP);
            let above = ui.cursor().top() - top;
            // Large text makes the buttons taller than their least height.
            let text = ui.text_style_height(&TextStyle::Button);
            let action = BUTTON_SIZE
                .y
                .max(text + 2.0 * ui.spacing().button_padding.y);
            let below = PART_GAP + action + 2.0 * ui.spacing().item_spacing.y;
            let room = (height - above - below).max(LEAST_BODY);
            let scroll = match size {
                DialogSize::Short { .. } => ScrollArea::vertical().auto_shrink([true, true]),
                DialogSize::Reading => ScrollArea::both().auto_shrink([false, false]),
            };
            // An area offers its content the size it had in the last frame; asking for the whole
            // room lets the body grow with its content and with the window.
            scroll
                .id_salt("dialog_body")
                .max_height(room)
                .min_scrolled_height(room)
                .show(ui, |ui| {
                    ui.spacing_mut().interact_size.y = BUTTON_SIZE.y;
                    body(ui, state);
                    follow_focus(ui, id);
                });
            ui.add_space(PART_GAP);
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing.x = BUTTON_GAP;
                actions(ui, state);
            });
        });
}

/// Scrolls to the widget that has just received the keyboard focus, if it is out of sight.
fn follow_focus(ui: &Ui, dialog: Id) {
    let focused = ui.memory(|m| m.focused());
    let key = dialog.with("focused");
    let before = ui.data_mut(|d| {
        let before = d.get_temp::<Option<Id>>(key).flatten();
        d.insert_temp(key, focused);
        before
    });
    if focused == before {
        return;
    }
    // A widget that is cut off lies in the scrolled body; the actions are never cut off.
    if let Some(response) = focused.and_then(|id| ui.ctx().read_response(id))
        && response.layer_id == ui.layer_id()
        && !response.interact_rect.contains_rect(response.rect)
    {
        ui.scroll_to_rect(response.rect, None);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{Color32, Theme};

    const PAD: f32 = 17.5;
    const GAP: f32 = 8.0;

    #[test]
    fn a_short_dialog_is_limited_by_its_own_width_and_the_window() {
        let width = |greatest, window| DialogSize::Short { width: greatest }.content_width(window);
        assert_eq!(width(440.0, 1280.0), 440.0);
        assert_eq!(width(200.0, 1280.0), 200.0);
        assert_eq!(width(520.0, 500.0), 500.0 - 2.0 * GAP - 2.0 * PAD);
    }

    #[test]
    fn a_reading_dialog_takes_most_of_the_window() {
        let width = |window| DialogSize::Reading.content_width(window);
        assert_eq!(width(1280.0), 0.7 * 1280.0 - 2.0 * PAD);
        assert_eq!(width(500.0), 420.0 - 2.0 * PAD);
        assert_eq!(width(300.0), 300.0 - 2.0 * GAP - 2.0 * PAD);
    }

    #[test]
    fn the_window_limits_the_height() {
        let short = DialogSize::Short { width: 440.0 };
        assert_eq!(short.max_height(420.0), 420.0 - 2.0 * GAP);
        assert_eq!(DialogSize::Reading.max_height(420.0), 0.7 * 420.0);
    }

    /// The WCAG relative luminance of an opaque color.
    fn luminance(color: Color32) -> f32 {
        let linear = |c: u8| {
            let c = f32::from(c) / 255.0;
            if c <= 0.040_45 {
                c / 12.92
            } else {
                ((c + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * linear(color.r()) + 0.7152 * linear(color.g()) + 0.0722 * linear(color.b())
    }

    #[test]
    fn the_border_stands_out_in_both_themes() {
        for theme in [Theme::Dark, Theme::Light] {
            let style = theme.default_style();
            let frame = frame(&style);
            assert_eq!(frame.inner_margin.left, 16);
            assert_eq!(frame.inner_margin.top, 16);
            assert_eq!(frame.stroke.width, 1.5);
            let (a, b) = (
                luminance(frame.stroke.color),
                luminance(style.visuals.panel_fill),
            );
            let contrast = (a.max(b) + 0.05) / (a.min(b) + 0.05);
            assert!(contrast >= 3.0, "{theme:?}: {contrast}");
        }
    }

    #[test]
    fn the_backdrop_dims_more_than_the_default() {
        assert_eq!(BACKDROP, Color32::from_black_alpha(140));
    }
}
