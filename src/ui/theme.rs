//! The look that the whole application shares: its font, text sizes and control sizes
//! (spec 005, contracts/ui.md, "Typography", and data-model.md, "Text scale").

use std::sync::Arc;

use eframe::egui::{self, FontData, FontDefinitions, FontFamily, FontId, Style, TextStyle, vec2};

/// The name under which Noto Sans is registered.
pub const NOTO_SANS: &str = "NotoSans-Regular";

/// Noto Sans, compiled into the application so that it looks the same everywhere. Its license is
/// beside the file.
const NOTO_SANS_FILE: &[u8] = include_bytes!("../../assets/fonts/noto-sans/NotoSans-Regular.ttf");

/// The default fixed-width font, which has the arrows that the proportional fonts lack.
const FIXED_WIDTH: &str = "Hack";

/// The fonts of the application: Noto Sans comes first for proportional text, and the default
/// fonts follow for the characters that it lacks, with the fixed-width font last. Fixed-width
/// text keeps its fonts.
pub fn font_definitions() -> FontDefinitions {
    let mut fonts = FontDefinitions::default();
    fonts.font_data.insert(
        NOTO_SANS.to_owned(),
        Arc::new(FontData::from_static(NOTO_SANS_FILE)),
    );
    let proportional = fonts.families.entry(FontFamily::Proportional).or_default();
    proportional.insert(0, NOTO_SANS.to_owned());
    proportional.push(FIXED_WIDTH.to_owned());
    fonts
}

/// The least and the greatest text size in points.
const SMALLEST_SIZE: f32 = 8.0;
const LARGEST_SIZE: f32 = 32.0;

/// How much larger than the body text the titles are.
const TITLE_RATIO: f32 = 4.0 / 3.0;

/// The text sizes of the interface, in points, each between 8 and 32.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TextScale {
    small: f32,
    body: f32,
    monospace: f32,
}

/// The sizes of desktops whose settings are not read.
impl Default for TextScale {
    fn default() -> Self {
        Self {
            small: 13.0,
            body: 15.0,
            monospace: 15.0,
        }
    }
}

impl TextScale {
    /// A scale with these sizes for secondary notes, for body text and buttons, and for
    /// fixed-width text. Each is limited to between 8 and 32 points; one that is not a finite
    /// number takes its default.
    pub fn new(small: f32, body: f32, monospace: f32) -> Self {
        let default = Self::default();
        let limited = |size: f32, otherwise: f32| {
            if size.is_finite() {
                size.clamp(SMALLEST_SIZE, LARGEST_SIZE)
            } else {
                otherwise
            }
        };
        Self {
            small: limited(small, default.small),
            body: limited(body, default.body),
            monospace: limited(monospace, default.monospace),
        }
    }

    /// The size of secondary notes.
    pub fn small(self) -> f32 {
        self.small
    }

    /// The size of body text and buttons.
    pub fn body(self) -> f32 {
        self.body
    }

    /// The size of fixed-width text.
    pub fn monospace(self) -> f32 {
        self.monospace
    }

    /// The size of titles, which follows the body text.
    pub fn heading(self) -> f32 {
        self.body * TITLE_RATIO
    }
}

/// Sets the text sizes and the control sizes that go with them.
fn apply_sizes(style: &mut Style, scale: TextScale) {
    for (text, size, family) in [
        (TextStyle::Small, scale.small(), FontFamily::Proportional),
        (TextStyle::Body, scale.body(), FontFamily::Proportional),
        (TextStyle::Button, scale.body(), FontFamily::Proportional),
        (
            TextStyle::Monospace,
            scale.monospace(),
            FontFamily::Monospace,
        ),
        (
            TextStyle::Heading,
            scale.heading(),
            FontFamily::Proportional,
        ),
    ] {
        style.text_styles.insert(text, FontId::new(size, family));
    }
    let spacing = &mut style.spacing;
    spacing.item_spacing = vec2(8.0, 4.0);
    spacing.button_padding = vec2(8.0, 4.0);
    spacing.interact_size = vec2(44.0, 24.0);
    spacing.icon_width = 18.0;
    spacing.icon_width_inner = 10.0;
    spacing.icon_spacing = 6.0;
}

/// Gives `ctx` the look of the application at these text sizes, in the light and in the dark
/// theme.
pub fn install(ctx: &egui::Context, scale: TextScale) {
    ctx.set_fonts(font_definitions());
    ctx.all_styles_mut(|style| apply_sizes(style, scale));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_default_scale_is_that_of_desktops_other_than_kde() {
        let scale = TextScale::default();
        assert_eq!(scale.small(), 13.0);
        assert_eq!(scale.body(), 15.0);
        assert_eq!(scale.monospace(), 15.0);
        assert_eq!(scale.heading(), 20.0);
    }

    #[test]
    fn sizes_are_limited_and_the_title_follows_the_body() {
        let scale = TextScale::new(2.0, 90.0, f32::INFINITY);
        assert_eq!(scale.small(), 8.0);
        assert_eq!(scale.body(), 32.0);
        assert_eq!(scale.monospace(), 15.0, "not a size: the default");
        assert_eq!(scale.heading(), 32.0 * 4.0 / 3.0);
        let nothing = TextScale::new(f32::NAN, f32::NAN, f32::NAN);
        assert_eq!(nothing, TextScale::default());
    }
}
