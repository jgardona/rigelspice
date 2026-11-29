//! Text of the drawing at any zoom.
//!
//! egui keeps an image of every glyph at every font size it has drawn, and starts over when that
//! atlas is nearly full, which stalls the frame. A zoom would need a new size at every step, so
//! while the zoom changes, text is laid out with one of a few font sizes and scaled to the size
//! wanted. Once the zoom rests, text is laid out at its exact size, which is sharper.

use eframe::egui::emath::TSTransform;
use eframe::egui::epaint::TextShape;
use eframe::egui::{Align2, Color32, Context, FontFamily, FontId, Id, Painter, Pos2, Rect};

/// How long, in seconds, the zoom must stay unchanged before text is drawn at its exact size.
pub const SETTLE: f64 = 0.25;
/// The largest font that text at rest is laid out with, in points; larger text is scaled up from
/// it.
const LARGEST_FONT: f32 = 96.0;

/// The font sizes that glyphs are rendered with, in points, from the smallest. They are close
/// together where text is small, since small glyphs look rough when scaled far and take little
/// room in the atlas. Larger text is scaled up from the largest, which keeps the atlas small.
const FONT_SIZES: [f32; 18] = [
    3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 14.0, 16.0, 19.0, 23.0, 28.0, 34.0, 42.0,
    52.0,
];

/// Follows the zoom from frame to frame to tell whether it is moving.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ZoomMotion {
    zoom: Option<f32>,
    changed: Option<f64>,
}

impl ZoomMotion {
    /// Takes note of the zoom of the frame at time `now`, in seconds, and returns whether it is
    /// moving: it changed less than [`SETTLE`] ago. The first zoom seen is no change.
    pub fn update(&mut self, zoom: f32, now: f64) -> bool {
        if self.zoom.replace(zoom).is_some_and(|before| before != zoom) {
            self.changed = Some(now);
        }
        self.changed.is_some_and(|at| now - at < SETTLE)
    }

    /// Takes note of a zoom that was reached at once, as by Fit View: it is at rest.
    pub fn jump(&mut self, zoom: f32) {
        self.zoom = Some(zoom);
        self.changed = None;
    }
}

fn moving_id() -> Id {
    Id::unique("canvas_zoom_moving")
}

/// Records for the text drawn from now on whether the zoom is moving.
pub fn set_moving(ctx: &Context, moving: bool) {
    ctx.data_mut(|data| data.insert_temp(moving_id(), moving));
}

/// The font size to lay out text of `wanted` points with, now.
pub fn raster_size(ctx: &Context, wanted: f32) -> f32 {
    if ctx.data(|data| data.get_temp(moving_id()).unwrap_or(false)) {
        font_size(wanted)
    } else {
        wanted.min(LARGEST_FONT)
    }
}

/// The font size to lay out text of `wanted` points with while the zoom moves: the smallest that
/// is not smaller, so that glyphs are scaled down and stay sharp, or the largest there is.
pub fn font_size(wanted: f32) -> f32 {
    let [.., largest] = FONT_SIZES;
    FONT_SIZES
        .into_iter()
        .find(|&size| size >= wanted)
        .unwrap_or(largest)
}

/// Draws `text` in a font of `size` points, placed at `at` as `align` says, and returns the area
/// it covers. Nothing is drawn when that area is out of sight.
pub fn draw(
    painter: &Painter,
    at: Pos2,
    align: Align2,
    text: &str,
    family: FontFamily,
    size: f32,
    color: Color32,
) -> Rect {
    if size <= 0.0 || text.is_empty() {
        return Rect::from_min_max(at, at);
    }
    let font = raster_size(painter.ctx(), size);
    let scale = size / font;
    let galley = painter.layout_no_wrap(text.to_owned(), FontId::new(font, family), color);
    let area = align.anchor_size(at, galley.size() * scale);
    if painter.clip_rect().intersects(area) {
        let mut shape = TextShape::new(Pos2::ZERO, galley, color);
        // Scaled about its own corner, then moved to its place.
        shape.transform(TSTransform::new(area.min.to_vec2(), scale));
        painter.add(shape);
    }
    area
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_is_scaled_down_from_the_next_font_size() {
        assert_eq!(font_size(0.5), 3.0);
        assert_eq!(font_size(12.0), 12.0);
        assert_eq!(font_size(12.1), 14.0);
        assert_eq!(font_size(500.0), 52.0);
    }

    #[test]
    fn text_is_never_shrunk_far() {
        for i in 60..1040 {
            let wanted = i as f32 * 0.05;
            let scale = wanted / font_size(wanted);
            // From the smallest size on, glyphs keep at least three quarters of their size.
            assert!((0.74..=1.0).contains(&scale), "{wanted}: {scale}");
        }
    }

    #[test]
    fn a_zoom_moves_from_a_change_until_it_rests() {
        let mut motion = ZoomMotion::default();
        assert!(!motion.update(12.0, 0.0), "the first frame");
        assert!(motion.update(12.4, 1.0), "the first change");
        assert!(motion.update(12.8, 1.02));
        assert!(motion.update(12.8, 1.2), "a short pause");
        assert!(!motion.update(12.8, 1.02 + SETTLE), "at rest");
        assert!(motion.update(8.0, 3.0), "the next change");
        motion.jump(5.0);
        assert!(!motion.update(5.0, 3.01), "Fit View");
    }

    #[test]
    fn a_zoom_needs_few_font_sizes() {
        let mut sizes: Vec<u32> = (0..2000)
            .map(|i| font_size(i as f32 * 0.05).to_bits())
            .collect();
        sizes.dedup();
        assert_eq!(sizes.len(), FONT_SIZES.len());
    }
}
