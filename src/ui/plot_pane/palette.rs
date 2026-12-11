//! The trace and cursor colors of both themes (spec 004, contracts/trace-colors.md; spec 027,
//! contracts/trace-colors.md, which replaces three trace colors that read as a cursor).

use eframe::egui::Color32;
use rigelspice_core::signal::selection::ColorSlot;

/// Colors on the dark plot background.
const DARK: [Color32; ColorSlot::COUNT] = [
    Color32::from_rgb(0x06, 0xd2, 0x64),
    Color32::from_rgb(0x12, 0x94, 0xf9),
    Color32::from_rgb(0x94, 0x3c, 0xfc),
    Color32::from_rgb(0xf7, 0x04, 0xdf),
    Color32::from_rgb(0xea, 0x07, 0x2f),
    Color32::from_rgb(0x38, 0xf5, 0xff),
    Color32::from_rgb(0xb8, 0xf8, 0x00),
    Color32::from_rgb(0xd9, 0x9e, 0xee),
    Color32::from_rgb(0x15, 0x8b, 0x5a),
    Color32::from_rgb(0x97, 0x5b, 0x99),
];

/// Colors on the white plot background.
const LIGHT: [Color32; ColorSlot::COUNT] = [
    Color32::from_rgb(0x1c, 0xa3, 0x6b),
    Color32::from_rgb(0x13, 0x15, 0xfd),
    Color32::from_rgb(0x14, 0x80, 0x9c),
    Color32::from_rgb(0xe1, 0x3f, 0xd1),
    Color32::from_rgb(0xcb, 0x05, 0x46),
    Color32::from_rgb(0x47, 0x83, 0xf7),
    Color32::from_rgb(0x27, 0x62, 0x03),
    Color32::from_rgb(0x83, 0x14, 0xc4),
    Color32::from_rgb(0x0d, 0x4f, 0x88),
    Color32::from_rgb(0x69, 0x19, 0x36),
];

/// The colors of the two cursors of each pair: X1 and Y1 take `first`, X2 and Y2 `second`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct CursorColors {
    /// The color of X1 and Y1.
    pub first: Color32,
    /// The color of X2 and Y2.
    pub second: Color32,
}

impl CursorColors {
    /// The color of the cursor at `index` of its pair: `first` for 0 and `second` for 1.
    pub(super) fn of(self, index: usize) -> Color32 {
        if index == 0 { self.first } else { self.second }
    }
}

/// The cursors on the dark plot: amber, and a light grey that no trace is near.
const DARK_CURSORS: CursorColors = CursorColors {
    first: Color32::from_rgb(0xf2, 0xb8, 0x24),
    second: Color32::from_rgb(0xcd, 0xd4, 0xd9),
};

/// The cursors on the white plot: a deep gold and a slate, dark enough to stand out from it.
const LIGHT_CURSORS: CursorColors = CursorColors {
    first: Color32::from_rgb(0x8f, 0x64, 0x00),
    second: Color32::from_rgb(0x34, 0x3c, 0x42),
};

/// The cursor colors of the theme in use (spec 027, FR-001).
pub(super) fn cursor_colors(dark_mode: bool) -> CursorColors {
    if dark_mode {
        DARK_CURSORS
    } else {
        LIGHT_CURSORS
    }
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

    /// The plot background of a theme.
    fn background(dark_mode: bool) -> Color32 {
        if dark_mode {
            Color32::from_gray(10)
        } else {
            Color32::WHITE
        }
    }

    /// Spec 027, FR-001 and FR-002: the colors of contracts/trace-colors.md, opaque, at least
    /// 4.5:1 against the plot.
    #[test]
    fn the_cursor_colors_are_opaque_and_stand_out_from_the_plot() {
        let expected = [
            (true, (0xf2, 0xb8, 0x24), (0xcd, 0xd4, 0xd9)),
            (false, (0x8f, 0x64, 0x00), (0x34, 0x3c, 0x42)),
        ];
        for (dark_mode, first, second) in expected {
            let colors = cursor_colors(dark_mode);
            assert_eq!(colors.first, Color32::from_rgb(first.0, first.1, first.2));
            assert_eq!(
                colors.second,
                Color32::from_rgb(second.0, second.1, second.2)
            );
            assert_eq!(colors.of(0), colors.first);
            assert_eq!(colors.of(1), colors.second);
            for color in [colors.first, colors.second] {
                assert_eq!(color.a(), 255, "{color:?} is opaque");
                let ratio = contrast(color, background(dark_mode));
                assert!(ratio >= 4.5, "{color:?}: {ratio:.2}");
            }
        }
    }

    /// A color in the OKLab space: lightness and the two opponent axes (Björn Ottosson, "A
    /// perceptual color space for image processing", 2020).
    fn oklab(c: Color32) -> [f64; 3] {
        let linear = |v: u8| {
            let v = f64::from(v) / 255.0;
            if v <= 0.040_45 {
                v / 12.92
            } else {
                ((v + 0.055) / 1.055).powf(2.4)
            }
        };
        let (r, g, b) = (linear(c.r()), linear(c.g()), linear(c.b()));
        let l = (0.412_221_470_8 * r + 0.536_332_536_3 * g + 0.051_445_992_9 * b).cbrt();
        let m = (0.211_903_498_2 * r + 0.680_699_545_1 * g + 0.107_396_956_6 * b).cbrt();
        let s = (0.088_302_461_9 * r + 0.281_718_837_6 * g + 0.629_978_700_5 * b).cbrt();
        [
            0.210_454_255_3 * l + 0.793_617_785_0 * m - 0.004_072_046_8 * s,
            1.977_998_495_1 * l - 2.428_592_205_0 * m + 0.450_593_709_9 * s,
            0.025_904_037_1 * l + 0.782_771_766_2 * m - 0.808_675_766_0 * s,
        ]
    }

    /// Chroma and hue in degrees (OKLCh).
    fn chroma_and_hue(c: Color32) -> (f64, f64) {
        let [_, a, b] = oklab(c);
        (a.hypot(b), b.atan2(a).to_degrees().rem_euclid(360.0))
    }

    fn distance(a: Color32, b: Color32) -> f64 {
        let (a, b) = (oklab(a), oklab(b));
        a.iter()
            .zip(&b)
            .map(|(x, y)| (x - y).powi(2))
            .sum::<f64>()
            .sqrt()
    }

    /// Spec 027, FR-014 and SC-007: no trace reads as a cursor. Every hue is at least 30° from
    /// the first cursor color and every chroma at least 0.06. Research R3 derived the values with
    /// the same formulas: the smallest hue gap is 41° (dark lime) and the smallest chroma 0.098
    /// (light teal).
    #[test]
    fn no_trace_color_reads_as_a_cursor() {
        for (palette, dark_mode) in [(DARK, true), (LIGHT, false)] {
            let (_, cursor_hue) = chroma_and_hue(cursor_colors(dark_mode).first);
            for color in palette {
                let (chroma, hue) = chroma_and_hue(color);
                let gap = (hue - cursor_hue)
                    .abs()
                    .min(360.0 - (hue - cursor_hue).abs());
                assert!(
                    gap >= 30.0,
                    "{color:?}: hue {hue:.0}° is {gap:.0}° off the cursor"
                );
                assert!(chroma >= 0.06, "{color:?}: chroma {chroma:.3}");
            }
        }
    }

    /// Spec 027, FR-015: the three replaced slots, each far from every other trace of its palette.
    #[test]
    fn the_replaced_trace_colors_stand_apart() {
        assert_eq!(DARK[2], Color32::from_rgb(0x94, 0x3c, 0xfc));
        assert_eq!(DARK[6], Color32::from_rgb(0xb8, 0xf8, 0x00));
        assert_eq!(LIGHT[2], Color32::from_rgb(0x14, 0x80, 0x9c));
        for (palette, slots) in [(DARK, &[2, 6][..]), (LIGHT, &[2][..])] {
            for &slot in slots {
                for (i, &other) in palette.iter().enumerate() {
                    if i != slot {
                        let d = distance(palette[slot], other);
                        assert!(d >= 0.1, "slot {slot} and {i}: {d:.3}");
                    }
                }
            }
        }
    }
}
