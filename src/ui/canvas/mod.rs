//! The schematic canvas (editor space): view transform, grid, drawing and interaction.

pub mod interaction;
mod painting_tools;
pub mod probe;
pub mod symbols;
pub mod text;
pub mod text_block;

use eframe::egui::{Pos2, Rect, Vec2, pos2, vec2};
use rigelspice_core::geometry::GridPoint;

pub use interaction::{CanvasOutput, CanvasState, PlaceKind, Tool};
pub use probe::{
    LabelStyle, MarkerShape, ProbeClick, ProbeMarker, ProbeMode, ProbeNote, ProbeTarget,
};

/// Grid-to-screen transform: `screen = origin + offset + grid · zoom`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct View {
    /// Screen offset of grid point (0, 0) from the canvas rectangle's top-left corner.
    pub offset: Vec2,
    /// Pixels per grid unit.
    pub zoom: f32,
}

impl Default for View {
    fn default() -> Self {
        Self {
            offset: vec2(80.0, 80.0),
            zoom: 12.0,
        }
    }
}

/// Smallest zoom in pixels per grid unit.
pub const MIN_ZOOM: f32 = 3.0;
/// Largest zoom in pixels per grid unit.
pub const MAX_ZOOM: f32 = 80.0;

impl View {
    /// Maps a (fractional) grid position to the screen.
    pub fn to_screen(&self, canvas: Rect, grid: Vec2) -> Pos2 {
        canvas.min + self.offset + grid * self.zoom
    }

    /// Maps a grid point to the screen.
    pub fn point_to_screen(&self, canvas: Rect, p: GridPoint) -> Pos2 {
        self.to_screen(canvas, vec2(p.x as f32, p.y as f32))
    }

    /// Maps a screen position to fractional grid coordinates.
    pub fn to_grid(&self, canvas: Rect, screen: Pos2) -> Vec2 {
        (screen - canvas.min - self.offset) / self.zoom
    }

    /// Maps a screen position to the nearest grid point (FR-017).
    pub fn screen_to_grid_snapped(&self, canvas: Rect, screen: Pos2) -> GridPoint {
        let g = self.to_grid(canvas, screen);
        GridPoint::new(round_half_up(g.x), round_half_up(g.y))
    }

    /// Zooms by `factor` keeping the grid position under `anchor` fixed.
    pub fn zoom_around(&mut self, canvas: Rect, anchor: Pos2, factor: f32) {
        let before = self.to_grid(canvas, anchor);
        self.zoom = (self.zoom * factor).clamp(MIN_ZOOM, MAX_ZOOM);
        let after = self.to_screen(canvas, before);
        self.offset += anchor - after;
    }

    /// Sets the view so that the grid rectangle `[min, max]` fills `canvas` with a margin.
    pub fn fit(&mut self, canvas: Rect, min: Vec2, max: Vec2) {
        let size = (max - min).max(vec2(4.0, 4.0)) + vec2(8.0, 8.0);
        let zoom = (canvas.width() / size.x).min(canvas.height() / size.y);
        self.zoom = zoom.clamp(MIN_ZOOM, MAX_ZOOM);
        let center = (min + max) / 2.0;
        self.offset = canvas.size() / 2.0 - center * self.zoom;
    }
}

/// Rounds to the nearest integer, halves going up (towards +∞), so that snapping is consistent
/// for negative coordinates.
pub fn round_half_up(v: f32) -> i32 {
    (v + 0.5).floor() as i32
}

/// Converts a grid point to a fractional grid vector.
pub fn gv(p: GridPoint) -> Vec2 {
    vec2(p.x as f32, p.y as f32)
}

/// Convenience for building a screen rectangle from two grid corners.
pub fn grid_rect(view: &View, canvas: Rect, a: Vec2, b: Vec2) -> Rect {
    Rect::from_two_pos(view.to_screen(canvas, a), view.to_screen(canvas, b))
}

/// Returns a canvas rectangle anchored at the origin (for tests).
pub fn test_canvas() -> Rect {
    Rect::from_min_size(pos2(0.0, 0.0), vec2(800.0, 600.0))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn transform_round_trip() {
        let canvas = Rect::from_min_size(pos2(10.0, 20.0), vec2(500.0, 400.0));
        let view = View {
            offset: vec2(33.0, -7.0),
            zoom: 9.5,
        };
        for p in [
            GridPoint::new(0, 0),
            GridPoint::new(-7, 12),
            GridPoint::new(40, -3),
        ] {
            let screen = view.point_to_screen(canvas, p);
            assert_eq!(view.screen_to_grid_snapped(canvas, screen), p);
        }
    }

    #[test]
    fn snapping_rounds_to_nearest_including_halves_and_negatives() {
        let canvas = test_canvas();
        let view = View {
            offset: vec2(0.0, 0.0),
            zoom: 10.0,
        };
        let snap = |x: f32, y: f32| view.screen_to_grid_snapped(canvas, pos2(x, y));
        assert_eq!(snap(14.0, 16.0), GridPoint::new(1, 2));
        assert_eq!(snap(15.0, 25.0), GridPoint::new(2, 3), "halves go up");
        assert_eq!(snap(-14.0, -16.0), GridPoint::new(-1, -2));
        assert_eq!(
            snap(-15.0, -5.0),
            GridPoint::new(-1, 0),
            "halves go up for negatives"
        );
    }

    #[test]
    fn zoom_keeps_anchor_fixed() {
        let canvas = test_canvas();
        let mut view = View::default();
        let anchor = pos2(300.0, 200.0);
        let before = view.to_grid(canvas, anchor);
        view.zoom_around(canvas, anchor, 1.7);
        let after = view.to_grid(canvas, anchor);
        assert!((before - after).length() < 1e-4);
    }

    #[test]
    fn fit_centers_content() {
        let canvas = test_canvas();
        let mut view = View::default();
        view.fit(canvas, vec2(-10.0, -10.0), vec2(10.0, 10.0));
        let center = view.to_screen(canvas, vec2(0.0, 0.0));
        assert!((center - canvas.center()).length() < 1e-3);
    }
}
