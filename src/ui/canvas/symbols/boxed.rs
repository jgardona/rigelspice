//! The file components (feature 023): a generated box with named pins (research R8), a symbol
//! of the gallery, or a symbol from a symbol file (feature 034).

use eframe::egui::{Align2, Vec2, vec2};
use rigelspice_core::gallery::{Draw, GallerySymbol};
use rigelspice_core::schematic::{BOX_HALF_WIDTH, ComponentParams};
use rigelspice_core::symbol::{Symbol, geometry};

use super::{Pen, custom};

/// The most characters of a pin name shown inside the box.
const NAME_LENGTH: usize = 6;
/// The size of pin names in grid units.
const NAME_SIZE: f32 = 0.6;
/// The size of the word in the middle of the box.
const WORD_SIZE: f32 = 0.9;

/// The word that tells the boxes apart.
fn word(params: &ComponentParams) -> String {
    match params {
        ComponentParams::SpiceNetlist(_) => "net".to_owned(),
        ComponentParams::SpiceGeneric(d) => d.letter().to_string(),
        ComponentParams::XspiceGeneric(_) => "A".to_owned(),
        _ => "lib".to_owned(),
    }
}

/// The gallery symbol a component is drawn with.
fn gallery_of(params: &ComponentParams) -> Option<&'static GallerySymbol> {
    match params {
        ComponentParams::SpiceLibrary(d) => d.symbol(),
        _ => None,
    }
}

/// The symbol from a file a component is drawn with.
fn file_of(params: &ComponentParams) -> Option<&Symbol> {
    match params {
        ComponentParams::SpiceLibrary(d) => d.file_symbol().map(AsRef::as_ref),
        _ => None,
    }
}

/// The half height of the box: one unit beyond its outermost pins.
fn half_height(params: &ComponentParams) -> f32 {
    let rows = params.terminals().len().div_ceil(2).max(1);
    rows as f32
}

/// Half extent and center of the symbol before orientation.
pub(super) fn bounds(params: &ComponentParams) -> (Vec2, Vec2) {
    if let Some(symbol) = file_of(params) {
        let (low, high) = geometry::bounds(symbol).unwrap_or_default();
        let (low, high) = (vec2(low.0, low.1), vec2(high.0, high.1));
        return ((high - low) / 2.0, (high + low) / 2.0);
    }
    let Some(symbol) = gallery_of(params) else {
        let half_width = if params.terminals().is_empty() {
            BOX_HALF_WIDTH
        } else {
            BOX_HALF_WIDTH + 1
        };
        return (vec2(half_width as f32, half_height(params)), Vec2::ZERO);
    };
    let points = symbol
        .shapes
        .iter()
        .flat_map(|shape| match shape {
            Draw::Line(p) | Draw::Fill(p) => p.to_vec(),
            Draw::Circle(x, y, r) => vec![(x - r, y - r), (x + r, y + r)],
            Draw::Text(x, y, _) => vec![(*x, *y)],
        })
        .chain(symbol.terminals.iter().map(|&(x, y)| (x as f32, y as f32)));
    let mut low = vec2(f32::MAX, f32::MAX);
    let mut high = vec2(f32::MIN, f32::MIN);
    for (x, y) in points {
        low = low.min(vec2(x, y));
        high = high.max(vec2(x, y));
    }
    ((high - low) / 2.0, (high + low) / 2.0)
}

/// Draws a gallery symbol.
pub fn gallery(pen: &Pen<'_>, symbol: &GallerySymbol) {
    for shape in symbol.shapes {
        match shape {
            Draw::Line(points) => pen.polyline(points),
            Draw::Fill(points) => pen.fill(points),
            Draw::Circle(x, y, r) => pen.circle((*x, *y), *r),
            Draw::Text(x, y, text) => pen.text((*x, *y), NAME_SIZE, text),
        }
    }
}

fn shortened(name: &str) -> String {
    if name.chars().count() <= NAME_LENGTH {
        return name.to_owned();
    }
    let mut short: String = name.chars().take(NAME_LENGTH - 1).collect();
    short.push('…');
    short
}

/// Draws the symbol of a file component.
pub(super) fn draw(pen: &Pen<'_>, params: &ComponentParams) {
    if let Some(symbol) = gallery_of(params) {
        gallery(pen, symbol);
        return;
    }
    if let Some(symbol) = file_of(params) {
        custom::draw(pen, symbol);
        return;
    }
    let (w, h) = (BOX_HALF_WIDTH as f32, half_height(params));
    pen.polyline(&[(-w, -h), (w, -h), (w, h), (-w, h), (-w, -h)]);
    pen.text((0.0, 0.0), WORD_SIZE, &word(params));
    for terminal in params.terminals() {
        let (x, y) = (terminal.offset.x as f32, terminal.offset.y as f32);
        let side = x.signum();
        pen.line((side * w, y), (x, y));
        pen.pin_name(
            (side * (w - 0.2), y),
            side,
            NAME_SIZE,
            &shortened(&terminal.name),
        );
    }
}

/// Where a pin name is anchored, from the screen direction that points out of the box.
pub(super) fn alignment(outward: Vec2) -> Align2 {
    if outward.x.abs() >= outward.y.abs() {
        if outward.x < 0.0 {
            Align2::LEFT_CENTER
        } else {
            Align2::RIGHT_CENTER
        }
    } else if outward.y < 0.0 {
        Align2::CENTER_TOP
    } else {
        Align2::CENTER_BOTTOM
    }
}
