//! The trace colors of both themes (spec 004, contracts/trace-colors.md).

use eframe::egui::Color32;
use rigelspice_core::signal::selection::ColorSlot;

/// Colors on the dark plot background.
const DARK: [Color32; ColorSlot::COUNT] = [
    Color32::from_rgb(0x06, 0xd2, 0x64),
    Color32::from_rgb(0x12, 0x94, 0xf9),
    Color32::from_rgb(0xc9, 0x8a, 0x0e),
    Color32::from_rgb(0xf7, 0x04, 0xdf),
    Color32::from_rgb(0xea, 0x07, 0x2f),
    Color32::from_rgb(0x38, 0xf5, 0xff),
    Color32::from_rgb(0xf0, 0xe3, 0x14),
    Color32::from_rgb(0xd9, 0x9e, 0xee),
    Color32::from_rgb(0x15, 0x8b, 0x5a),
    Color32::from_rgb(0x97, 0x5b, 0x99),
];

/// Colors on the white plot background.
const LIGHT: [Color32; ColorSlot::COUNT] = [
    Color32::from_rgb(0x1c, 0xa3, 0x6b),
    Color32::from_rgb(0x13, 0x15, 0xfd),
    Color32::from_rgb(0xd3, 0x79, 0x1c),
    Color32::from_rgb(0xe1, 0x3f, 0xd1),
    Color32::from_rgb(0xcb, 0x05, 0x46),
    Color32::from_rgb(0x47, 0x83, 0xf7),
    Color32::from_rgb(0x27, 0x62, 0x03),
    Color32::from_rgb(0x83, 0x14, 0xc4),
    Color32::from_rgb(0x0d, 0x4f, 0x88),
    Color32::from_rgb(0x69, 0x19, 0x36),
];

/// How opaque the cursor lines are.
const CURSOR_OPACITY: f32 = 0.8;

/// The color of the cursor lines: light on the dark plot, dark on the white one.
pub(super) fn cursor(dark_mode: bool) -> Color32 {
    let base = if dark_mode {
        Color32::WHITE
    } else {
        Color32::BLACK
    };
    base.gamma_multiply(CURSOR_OPACITY)
}

/// The color of a slot in the theme in use.
pub(super) fn color(slot: ColorSlot, dark_mode: bool) -> Color32 {
    let palette = if dark_mode { &DARK } else { &LIGHT };
    palette[slot.index()]
}

#[cfg(test)]
mod tests {
    use super::*;

    /// WCAG 2 relative luminance.
    fn luminance(c: Color32) -> f64 {
        let linear = |v: u8| {
            let v = f64::from(v) / 255.0;
            if v <= 0.040_45 {
                v / 12.92
            } else {
                ((v + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * linear(c.r()) + 0.7152 * linear(c.g()) + 0.0722 * linear(c.b())
    }

    fn contrast(a: Color32, b: Color32) -> f64 {
        let (a, b) = (luminance(a), luminance(b));
        (a.max(b) + 0.05) / (a.min(b) + 0.05)
    }

    #[test]
    fn both_palettes_differ_and_stand_out_from_the_plot() {
        // contracts/trace-colors.md: at least 3:1 against the plot background of the theme.
        for (palette, background) in [(DARK, Color32::from_gray(10)), (LIGHT, Color32::WHITE)] {
            for (i, &color) in palette.iter().enumerate() {
                let ratio = contrast(color, background);
                assert!(ratio >= 3.0, "{color:?} on {background:?}: {ratio:.2}");
                assert!(!palette[..i].contains(&color), "{color:?} occurs twice");
            }
        }
    }

    #[test]
    fn the_first_dark_color_is_the_green_of_the_render_tests() {
        assert_eq!(DARK[0], Color32::from_rgb(0x06, 0xd2, 0x64));
    }
}
