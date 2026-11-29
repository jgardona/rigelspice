//! Pixel tests of the paintings on the canvas (feature 007, FR-015 to FR-017).
//!
//! The application is rendered offscreen by the real renderer, so these tests need a graphics
//! adapter (hardware or software). Run them with
//! `cargo test --features render-tests --test painting_render`.
//!
//! Expected colors come from the blending of a translucent color over an opaque one,
//! `color · a + background · (1 − a)`, with `a` the alpha as a byte divided by 255.

#![cfg(feature = "render-tests")]

mod common;

use common::{FakeBrowser, FakeDialogs, FakeSimulator, Fixture, TempDir};
use eframe::egui::{self, Theme, vec2};
use egui_kittest::Harness;
use rigelspice::app::RigelApp;
use rigelspice::settings::Settings;
use rigelspice::ui::canvas::View;
use rigelspice::ui::canvas::symbols::Palette;
use rigelspice_core::geometry::{GridPoint, Orientation};
use rigelspice_core::painting::{
    Alpha, Area, Fill, FillPattern, HeadSize, HeadStyle, Ink, InkColor, LineWidth, PaintPoint,
    Picture, Shape, Stroke,
};
use rigelspice_core::schematic::ComponentKind;
use rigelspice_core::schematic::edit::{add_painting, place_component};

/// A picture of the window.
struct Shot {
    width: usize,
    pixels: Vec<[u8; 4]>,
}

impl Shot {
    fn at(&self, (x, y): (usize, usize)) -> [u8; 3] {
        let [r, g, b, _] = self.pixels[y * self.width + x];
        [r, g, b]
    }
}

/// The application in the dark theme at one pixel per point.
fn app() -> Fixture {
    let sim = FakeSimulator::default();
    let dialogs = FakeDialogs::default();
    let browser = FakeBrowser::default();
    let app = RigelApp::new(
        Box::new(sim.clone()),
        Box::new(dialogs.clone()),
        Settings::default(),
    );
    let mut harness = Harness::builder()
        .with_size(vec2(1000.0, 700.0))
        .with_pixels_per_point(1.0)
        .with_accessibility_check(false)
        .wgpu()
        .build_ui_state(|ui: &mut egui::Ui, app: &mut RigelApp| app.show(ui), app);
    harness.ctx.set_theme(Theme::Dark);
    harness.run_steps(4);
    Fixture {
        harness,
        sim,
        dialogs,
        browser,
    }
}

fn render(f: &mut Fixture) -> Shot {
    f.frames(3);
    let image = f.harness.render().expect("offscreen rendering");
    Shot {
        width: image.width() as usize,
        pixels: image.pixels().map(|p| p.0).collect(),
    }
}

/// The pixel `(dx, dy)` away from the pixel of a grid point.
fn pixel(f: &Fixture, x: i32, y: i32, dx: i32, dy: i32) -> (usize, usize) {
    let p = f.grid_to_screen(GridPoint::new(x, y));
    let at = |v: f32, d: i32| usize::try_from(v.floor() as i32 + d).expect("on screen");
    (at(p.x, dx), at(p.y, dy))
}

fn units(x: i32, y: i32) -> PaintPoint {
    PaintPoint::from_grid(GridPoint::new(x, y))
}

fn ink(rgb: [u8; 3], alpha: i64) -> Ink {
    Ink {
        color: InkColor::Rgb(rgb[0], rgb[1], rgb[2]),
        alpha: Alpha::new(alpha).expect("a percentage"),
    }
}

/// A rectangle with an invisible line and a filling.
fn area(from: (i32, i32), to: (i32, i32), fill: Ink, pattern: FillPattern) -> Shape {
    Shape::Rectangle {
        area: Area::new(units(from.0, from.1), units(to.0, to.1)),
        stroke: Stroke {
            ink: ink([0, 0, 0], 0),
            ..Stroke::default()
        },
        fill: Fill {
            enabled: true,
            ink: fill,
            pattern,
        },
    }
}

fn add(f: &mut Fixture, shape: Shape) {
    f.app_mut()
        .doc
        .apply(|s| add_painting(s, shape))
        .expect("a valid shape");
}

/// `color` with an alpha of `percent` over `background`.
fn blended(color: [u8; 3], percent: u32, background: [u8; 3]) -> [u8; 3] {
    let alpha = ((percent * 255 + 50) / 100) as f32 / 255.0;
    std::array::from_fn(|i| {
        (f32::from(color[i]) * alpha + f32::from(background[i]) * (1.0 - alpha)).round() as u8
    })
}

#[track_caller]
fn assert_near(found: [u8; 3], expected: [u8; 3], tolerance: u8) {
    let close = found
        .iter()
        .zip(expected)
        .all(|(&a, b)| a.abs_diff(b) <= tolerance);
    assert!(close, "{found:?} instead of {expected:?}");
}

fn background() -> [u8; 3] {
    let color = Palette::for_dark_mode(true).background;
    [color.r(), color.g(), color.b()]
}

const RED: [u8; 3] = [200, 0, 0];

#[test]
fn a_half_transparent_fill_blends_with_what_is_below() {
    let mut f = app();
    f.app_mut().doc.apply(|s| {
        place_component(
            s,
            ComponentKind::Resistor,
            GridPoint::new(20, 20),
            Orientation::default(),
        );
    });
    let below = render(&mut f);
    add(
        &mut f,
        area((10, 10), (30, 30), ink(RED, 50), FillPattern::Solid),
    );
    let shot = render(&mut f);
    // Between grid points, over the background only.
    let empty = pixel(&f, 14, 14, 5, 5);
    assert_near(below.at(empty), background(), 1);
    assert_near(shot.at(empty), blended(RED, 50, background()), 2);
    // The lead of the resistor stays visible through the area.
    let lead = pixel(&f, 18, 20, 6, 0);
    assert!(below.at(lead)[0] > 100, "{:?}", below.at(lead));
    assert_near(shot.at(lead), blended(RED, 50, below.at(lead)), 2);
    let difference = shot.at(lead)[1].abs_diff(shot.at(empty)[1]);
    assert!(difference > 30, "{difference}");
}

#[test]
fn crossed_lines_are_as_opaque_at_their_crossings() {
    let mut f = app();
    add(
        &mut f,
        area((10, 10), (30, 30), ink(RED, 50), FillPattern::Cross),
    );
    let shot = render(&mut f);
    // The lines of the tile are 3 pixels from the corner of the shape, and every 8 after it.
    let at = |dx, dy| shot.at(pixel(&f, 10, 10, dx, dy));
    let expected = blended(RED, 50, background());
    for (dx, dy) in [(19, 19), (21, 19), (19, 21)] {
        assert_near(at(dx, dy), expected, 2);
    }
    assert_near(at(21, 21), background(), 1);
}

#[test]
fn the_head_of_an_arrow_is_as_opaque_as_its_shaft() {
    let mut f = app();
    for (y, head_style) in [(10, HeadStyle::TwoLines), (20, HeadStyle::Filled)] {
        add(
            &mut f,
            Shape::Arrow {
                a: units(10, y),
                b: units(30, y),
                stroke: Stroke {
                    ink: ink(RED, 50),
                    width: LineWidth::new(6).expect("a width"),
                    ..Stroke::default()
                },
                head_length: HeadSize::new(40).expect("a size"),
                head_width: HeadSize::new(20).expect("a size"),
                head_style,
            },
        );
    }
    let shot = render(&mut f);
    let expected = blended(RED, 50, background());
    for y in [10, 20] {
        // The middle of the shaft, and where the shaft runs into the head.
        for (x, dx) in [(15, 5), (29, 5), (30, -2)] {
            assert_near(shot.at(pixel(&f, x, y, dx, 1)), expected, 2);
        }
    }
}

#[test]
fn a_default_color_stands_out_in_both_themes() {
    let mut f = app();
    add(
        &mut f,
        Shape::Line {
            a: units(10, 10),
            b: units(30, 10),
            stroke: Stroke {
                width: LineWidth::new(5).expect("a width"),
                ..Stroke::default()
            },
        },
    );
    for theme in [Theme::Dark, Theme::Light] {
        f.harness.ctx.set_theme(theme);
        let shot = render(&mut f);
        let line = shot.at(pixel(&f, 15, 10, 5, 0));
        let beside = shot.at(pixel(&f, 15, 14, 5, 5));
        let difference = line[1].abs_diff(beside[1]);
        assert!(difference > 120, "{theme:?}: {line:?} on {beside:?}");
    }
}

#[test]
fn paintings_look_the_same_after_saving_and_reopening() {
    let mut f = app();
    add(
        &mut f,
        area((10, 10), (30, 30), ink(RED, 35), FillPattern::DiagonalCross),
    );
    add(
        &mut f,
        Shape::Ellipse {
            area: Area::new(units(15, 15), units(40, 35)),
            stroke: Stroke {
                ink: ink([0, 160, 255], 60),
                width: LineWidth::new(8).expect("a width"),
                ..Stroke::default()
            },
            fill: Fill {
                enabled: true,
                ink: ink([255, 200, 0], 25),
                ..Fill::default()
            },
        },
    );
    let before = render(&mut f);
    let dir = TempDir::new("render");
    let path = dir.path().join("drawing.cir");
    f.dialogs.save.lock().expect("lock").push_back(path.clone());
    assert!(f.app_mut().save());
    f.app_mut().open_path(&path);
    f.frames(2);
    // Opening fits the view; look from where the first picture was taken.
    f.app_mut().canvas.view = View::default();
    let after = render(&mut f);
    let canvas = f.app().canvas.canvas_rect.expect("canvas");
    let mut different = 0;
    for y in canvas.top() as usize + 1..canvas.bottom() as usize - 1 {
        for x in canvas.left() as usize + 1..canvas.right() as usize - 1 {
            different += usize::from(before.at((x, y)) != after.at((x, y)));
        }
    }
    assert_eq!(different, 0);
}

const GREEN: [u8; 3] = [0, 180, 0];
const BLUE: [u8; 3] = [0, 0, 220];

/// A picture with red, green and blue quarters, and a transparent one at the lower right.
fn quarters() -> Picture {
    let pixels = image::RgbaImage::from_fn(40, 40, |x, y| {
        let [r, g, b] = match (x < 20, y < 20) {
            (true, true) => RED,
            (false, true) => GREEN,
            (true, false) => BLUE,
            (false, false) => return image::Rgba([0, 0, 0, 0]),
        };
        image::Rgba([r, g, b, 255])
    });
    let mut bytes = std::io::Cursor::new(Vec::new());
    pixels
        .write_to(&mut bytes, image::ImageFormat::Png)
        .expect("encode");
    Picture::new(bytes.into_inner()).expect("a picture")
}

fn image_shape(picture: Picture, opacity: i64, orientation: Orientation) -> Shape {
    Shape::Image {
        area: Area::new(units(10, 10), units(30, 30)),
        picture,
        opacity: Alpha::new(opacity).expect("a percentage"),
        keep_aspect: true,
        orientation,
    }
}

/// The colors in the middle of the quarters of the image: upper left, upper right, lower right
/// and lower left.
fn quarter_colors(f: &mut Fixture) -> [[u8; 3]; 4] {
    let shot = render(f);
    [(15, 15), (25, 15), (25, 25), (15, 25)].map(|(x, y)| shot.at(pixel(f, x, y, 5, 5)))
}

#[test]
fn a_picture_has_a_uniform_opacity_and_keeps_its_transparent_parts() {
    let mut f = app();
    add(&mut f, image_shape(quarters(), 50, Orientation::default()));
    let [red, green, clear, blue] = quarter_colors(&mut f);
    assert_near(red, blended(RED, 50, background()), 3);
    assert_near(green, blended(GREEN, 50, background()), 3);
    assert_near(blue, blended(BLUE, 50, background()), 3);
    assert_near(clear, background(), 1);
}

#[test]
fn a_picture_turns_and_mirrors_with_its_orientation() {
    let upright = Orientation::default();
    // Clockwise from the upper left, with the transparent quarter as the background.
    let cases = [
        (upright, [Some(RED), Some(GREEN), None, Some(BLUE)]),
        (
            upright.rotated(),
            [Some(BLUE), Some(RED), Some(GREEN), None],
        ),
        (
            upright.mirrored_on_screen(),
            [Some(GREEN), Some(RED), Some(BLUE), None],
        ),
        (
            upright.mirrored_on_screen().rotated(),
            [None, Some(GREEN), Some(RED), Some(BLUE)],
        ),
    ];
    for (orientation, expected) in cases {
        let mut f = app();
        add(&mut f, image_shape(quarters(), 100, orientation));
        let found = quarter_colors(&mut f);
        for (color, expected) in found.into_iter().zip(expected) {
            assert_near(color, expected.unwrap_or_else(background), 3);
        }
    }
}

#[test]
fn a_picture_that_cannot_be_decoded_is_a_crossed_box() {
    let mut f = app();
    let broken = Picture::new(vec![1, 2, 3]).expect("bytes");
    add(&mut f, image_shape(broken, 100, Orientation::default()));
    let shot = render(&mut f);
    // On a diagonal of the box, and between the diagonals.
    let line = pixel(&f, 15, 15, 0, 0);
    let near_line = [(0, 0), (1, 0), (0, 1), (-1, 0)]
        .map(|(dx, dy)| shot.at(((line.0 as i32 + dx) as usize, (line.1 as i32 + dy) as usize)));
    assert!(near_line.iter().any(|c| c[1] > 120), "{near_line:?}");
    assert_near(shot.at(pixel(&f, 20, 13, 5, 5)), background(), 1);
}
