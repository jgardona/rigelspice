//! The look that the whole application shares: its font, text sizes and control sizes
//! (spec 005, contracts/ui.md, "Typography", and data-model.md, "Text scale"), and the accent
//! colors of both themes (bug theme-accent-contrast).

use std::sync::Arc;

use eframe::egui::class::HasClasses as _;
use eframe::egui::style::{WidgetVisuals, Widgets};
use eframe::egui::theme::{DefaultStyle, StyleProvider};
use eframe::egui::widget_style::{StyleArgs, TextEditStyle, WidgetState};
use eframe::egui::{
    self, Color32, FontData, FontDefinitions, FontFamily, FontId, Stroke, Style, TextEdit,
    TextStyle, Ui, Visuals, vec2,
};

/// The name under which Noto Sans is registered.
pub const NOTO_SANS: &str = "NotoSans-Regular";

/// Noto Sans, compiled into the application so that it looks the same everywhere. Its license is
/// beside the file.
const NOTO_SANS_FILE: &[u8] = include_bytes!("../../assets/fonts/noto-sans/NotoSans-Regular.ttf");

/// The name under which the bold face of Noto Sans is registered, and of the font family that it
/// leads.
pub const NOTO_SANS_BOLD: &str = "NotoSans-Bold";

/// The bold face of Noto Sans, compiled in beside the regular one (spec 016).
const NOTO_SANS_BOLD_FILE: &[u8] = include_bytes!("../../assets/fonts/noto-sans/NotoSans-Bold.ttf");

/// The font family of bold text: the bold face first, then the fonts of proportional text for the
/// characters that it lacks.
pub fn bold_family() -> FontFamily {
    FontFamily::Name(NOTO_SANS_BOLD.into())
}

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
    let mut bold = vec![NOTO_SANS_BOLD.to_owned()];
    bold.extend(proportional.iter().cloned());
    fonts.font_data.insert(
        NOTO_SANS_BOLD.to_owned(),
        Arc::new(FontData::from_static(NOTO_SANS_BOLD_FILE)),
    );
    fonts.families.insert(bold_family(), bold);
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

/// The accent color: the borders of controls, the focused text field and the text cursor.
pub const ACCENT: Color32 = Color32::from_rgb(0x35, 0x84, 0xe4);
/// The darker accent that fills what has white text on it.
const FILL: Color32 = Color32::from_rgb(0x1c, 0x71, 0xd8);
/// [`FILL`] under the pointer.
const FILL_HOVERED: Color32 = Color32::from_rgb(0x1a, 0x5f, 0xb4);
/// [`FILL`] while pressed or with the keyboard focus.
const FILL_PRESSED: Color32 = Color32::from_rgb(0x15, 0x50, 0x8f);

/// The width of the border of a control at rest, and of one that is used.
const BORDER: f32 = 1.0;
const STRONG_BORDER: f32 = 1.5;
/// The width of the text cursor.
const TEXT_CURSOR: f32 = 2.0;

/// The accent colors that differ between the themes.
struct AccentColors {
    /// The inside of a button at rest.
    rest: Color32,
    /// The inside of a check box or radio button at rest.
    mark: Color32,
    /// The inside of a button under the pointer.
    hovered: Color32,
    /// The inside of a check box or radio button under the pointer.
    hovered_mark: Color32,
    /// The border under the pointer.
    hovered_border: Color32,
    /// The inside of a control while pressed or with the keyboard focus.
    pressed: Color32,
    /// The border then.
    pressed_border: Color32,
    /// Links.
    link: Color32,
}

const DARK: AccentColors = AccentColors {
    rest: Color32::from_rgb(0x1f, 0x34, 0x50),
    mark: Color32::from_rgb(0x3d, 0x6b, 0xa8),
    hovered: Color32::from_rgb(0x2a, 0x52, 0x8a),
    hovered_mark: Color32::from_rgb(0x4a, 0x82, 0xc8),
    hovered_border: Color32::from_rgb(0x62, 0xa0, 0xea),
    pressed: FILL,
    pressed_border: Color32::from_rgb(0x99, 0xc1, 0xf1),
    link: Color32::from_rgb(0x62, 0xa0, 0xea),
};

const LIGHT: AccentColors = AccentColors {
    rest: Color32::from_rgb(0xe8, 0xf1, 0xfd),
    mark: Color32::from_rgb(0x99, 0xc1, 0xf1),
    hovered: Color32::from_rgb(0xcd, 0xe1, 0xfa),
    hovered_mark: Color32::from_rgb(0x7f, 0xb0, 0xee),
    hovered_border: FILL,
    pressed: Color32::from_rgb(0xa9, 0xcb, 0xf5),
    pressed_border: FILL_HOVERED,
    link: FILL_HOVERED,
};

/// Fills a control and draws its border. The text color stays: egui also writes with it in text
/// fields, check marks and strong text.
fn paint(visuals: &mut WidgetVisuals, button: Color32, mark: Color32, border: Stroke) {
    visuals.weak_bg_fill = button;
    visuals.bg_fill = mark;
    visuals.bg_stroke = border;
}

/// Gives the controls of a theme the accent colors.
fn apply_colors(visuals: &mut Visuals) {
    let colors = if visuals.dark_mode { DARK } else { LIGHT };
    // The chosen tool, value or row, and selected text.
    visuals.selection.bg_fill = FILL;
    visuals.selection.stroke = Stroke::new(BORDER, Color32::WHITE);
    visuals.hyperlink_color = colors.link;
    visuals.text_cursor.stroke = Stroke::new(TEXT_CURSOR, ACCENT);

    let widgets = &mut visuals.widgets;
    let border = Stroke::new(BORDER, ACCENT);
    paint(&mut widgets.inactive, colors.rest, colors.mark, border);
    // An open menu button or list keeps the inside of its check boxes.
    let inside = widgets.open.bg_fill;
    paint(&mut widgets.open, colors.rest, inside, border);
    paint(
        &mut widgets.hovered,
        colors.hovered,
        colors.hovered_mark,
        Stroke::new(STRONG_BORDER, colors.hovered_border),
    );
    paint(
        &mut widgets.active,
        colors.pressed,
        colors.pressed,
        Stroke::new(STRONG_BORDER, colors.pressed_border),
    );
}

/// Fills buttons with the accent and writes on them in white, for the button that confirms a
/// dialog. A disabled button keeps the look that egui gives it.
pub fn fill_with_accent(widgets: &mut Widgets) {
    for (visuals, fill) in [
        (&mut widgets.inactive, FILL),
        (&mut widgets.hovered, FILL_HOVERED),
        (&mut widgets.active, FILL_PRESSED),
    ] {
        visuals.weak_bg_fill = fill;
        visuals.bg_fill = fill;
        visuals.fg_stroke.color = Color32::WHITE;
    }
}

/// Draws with egui's own widget colors, for what must not take the accent. The plot legend marks
/// each trace with a dot on the fill of a check box, which in the accent would look like a blue
/// trace.
pub fn with_stock_widgets<R>(ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> R {
    let accent = ui.visuals().widgets.clone();
    ui.visuals_mut().widgets = if ui.visuals().dark_mode {
        Widgets::dark()
    } else {
        Widgets::light()
    };
    let result = add(ui);
    ui.visuals_mut().widgets = accent;
    result
}

/// Text fields as egui draws them, but outlined in the accent while they have the keyboard.
/// egui would take the color of selected text, which is white.
struct AccentTextEdit;

impl StyleProvider<TextEditStyle> for AccentTextEdit {
    fn style(&mut self, args: &StyleArgs<'_>) -> TextEditStyle {
        let mut style: TextEditStyle = DefaultStyle.style(args);
        let read_only = args.classes.has_class(&TextEdit::CLASS_READ_ONLY);
        let outline = &mut style.atom_layout.frame.stroke.color;
        if args.state == WidgetState::Active && !read_only {
            *outline = ACCENT;
        } else if args.state != WidgetState::Hovered || read_only {
            // Neutral at rest, so that the field that has the keyboard stands out.
            *outline = args.style.visuals.widgets.noninteractive.bg_stroke.color;
        }
        style
    }
}

/// Gives `ctx` the look of the application at these text sizes, in the light and in the dark
/// theme.
pub fn install(ctx: &egui::Context, scale: TextScale) {
    ctx.set_fonts(font_definitions());
    ctx.all_styles_mut(|style| {
        apply_sizes(style, scale);
        apply_colors(&mut style.visuals);
    });
    ctx.replace_widget_theme::<TextEditStyle>(AccentTextEdit);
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

#[cfg(test)]
mod bold_tests {
    use super::*;

    #[test]
    fn the_bold_family_leads_with_the_bold_face_and_keeps_the_fallbacks() {
        let fonts = font_definitions();
        let family = fonts.families.get(&bold_family()).expect("bold family");
        assert_eq!(family.first().map(String::as_str), Some(NOTO_SANS_BOLD));
        assert!(family.iter().any(|f| f == NOTO_SANS));
        assert!(fonts.font_data.contains_key(NOTO_SANS_BOLD));
    }
}
