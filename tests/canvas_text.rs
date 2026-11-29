//! The texts of the drawing keep their proportion to it at every zoom.

mod common;

use common::{Fixture, fixture_with_size, settle};
use eframe::egui::{self, Rect, vec2};
use rigelspice::ui::canvas::symbols::text_block_size;
use rigelspice::ui::canvas::text::font_size;
use rigelspice::ui::canvas::{MAX_ZOOM, MIN_ZOOM};
use rigelspice_core::geometry::{GridPoint, Orientation};
use rigelspice_core::schematic::edit::{add_label, add_text_block, place_component};
use rigelspice_core::schematic::{ComponentKind, NodeName, TextOrigin};

const LINES: [&str; 4] = [
    ".model QMOD_T1 npn (Is=1E-16 Nf=1 Nr=1 Ikf=0 Ikr=0 Vaf=0 Var=0 Ise=0 Ne=1.5 Nc=2",
    "+ Bf=100 Br=1 Rbm=0 Irb=0 Rc=0 Re=0 Rb=0 Cje=0 Vje=0.75 Mje=0.33 Cjc=1P Vjc=0.75",
    "+ WWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWW",
    ".control",
];
const LABEL: &str = "node_label_q";
const DESIGNATOR: &str = "R1\n1k";
const IMPORTED: &str = "imported";

/// A resistor, a node label and an imported text block.
fn drawing() -> Fixture {
    // Wide and high enough to show every text at the largest zoom; text out of sight is not
    // drawn.
    let mut f = fixture_with_size(4800.0, 1600.0);
    f.app_mut().doc.apply(|s| {
        place_component(
            s,
            ComponentKind::Resistor,
            GridPoint::new(0, 0),
            Orientation::default(),
        );
        add_label(
            s,
            GridPoint::new(20, 0),
            NodeName::new(LABEL).expect("a node name"),
        );
        add_text_block(
            s,
            GridPoint::new(0, 8),
            LINES.join("\n"),
            TextOrigin::Imported,
        );
    });
    settle(&mut f);
    f
}

/// Shows the drawing at `zoom` and returns where each of its texts is drawn.
fn texts(f: &mut Fixture, zoom: f32) -> Vec<(String, Rect)> {
    fn walk(shape: &egui::Shape, out: &mut Vec<(String, Rect)>) {
        match shape {
            egui::Shape::Vec(shapes) => shapes.iter().for_each(|s| walk(s, out)),
            egui::Shape::Text(t) => {
                out.push((t.galley.text().to_owned(), t.visual_bounding_rect()));
            }
            _ => {}
        }
    }
    let view = &mut f.app_mut().canvas.view;
    view.zoom = zoom;
    view.offset = vec2(60.0, 120.0);
    settle(f);
    let mut all = Vec::new();
    for clipped in &f.harness.output().shapes {
        walk(&clipped.shape, &mut all);
    }
    let wanted = [&LINES[..], &[LABEL, DESIGNATOR, IMPORTED]].concat();
    all.retain(|(text, _)| wanted.contains(&text.as_str()));
    assert_eq!(all.len(), wanted.len(), "at zoom {zoom}: {all:?}");
    all
}

fn size_of(texts: &[(String, Rect)], text: &str) -> Rect {
    texts
        .iter()
        .find(|(t, _)| t == text)
        .unwrap_or_else(|| panic!("`{text}` is not drawn"))
        .1
}

const ZOOMS: [f32; 6] = [MIN_ZOOM, 4.5, 6.0, 12.0, 40.0, MAX_ZOOM];

/// Regression: component values, node labels and text blocks had a smallest and a largest font,
/// so that they overlapped the drawing and each other when zoomed out.
#[test]
fn every_text_of_the_drawing_grows_and_shrinks_with_it() {
    let mut f = drawing();
    let reference_zoom = 12.0;
    let reference = texts(&mut f, reference_zoom);
    let mut failures = Vec::new();
    for zoom in ZOOMS {
        let drawn = texts(&mut f, zoom);
        for (text, at_reference) in &reference {
            let rect = size_of(&drawn, text);
            let expected = at_reference.size() * (zoom / reference_zoom);
            let allowed = expected * 0.12 + vec2(2.0, 2.0);
            let difference = (rect.size() - expected).abs();
            if difference.x > allowed.x || difference.y > allowed.y {
                let name: String = text.chars().take(20).collect();
                failures.push(format!(
                    "zoom {zoom}: `{name}` is {:?}, expected about {expected:?}",
                    rect.size()
                ));
            }
        }
    }
    assert!(failures.is_empty(), "\n{}", failures.join("\n"));
}

/// The font size that the first line of the text block was laid out with in the last frame.
fn font_of_first_line(f: &Fixture) -> f32 {
    fn walk(shape: &egui::Shape) -> Option<f32> {
        match shape {
            egui::Shape::Vec(shapes) => shapes.iter().find_map(walk),
            egui::Shape::Text(t) if t.galley.text() == LINES[0] => {
                t.galley.job.sections.first().map(|s| s.format.font_id.size)
            }
            _ => None,
        }
    }
    f.harness
        .output()
        .shapes
        .iter()
        .find_map(|clipped| walk(&clipped.shape))
        .expect("the line is drawn")
}

/// While the zoom moves, text is scaled from a few font sizes; at rest it has its exact size.
#[test]
fn text_has_its_exact_size_once_the_zoom_rests() {
    let mut f = drawing();
    let frame = |f: &mut Fixture, zoom: f32| {
        f.app_mut().canvas.view.zoom = zoom;
        f.harness.step();
    };
    for zoom in [20.0, 20.5, 21.0] {
        frame(&mut f, zoom);
    }
    let moving = font_of_first_line(&f);
    assert_eq!(moving, font_size(21.0 * 0.95), "while moving");
    // Half a second of frames.
    f.frames(30);
    let rested = font_of_first_line(&f);
    assert!((rested - 21.0 * 0.95).abs() < 1e-3, "at rest: {rested}");
}

#[test]
fn a_text_block_holds_its_lines_without_overlap_at_every_zoom() {
    let mut f = drawing();
    let block = f.app().doc.schematic.text_blocks[0].clone();
    let mut failures = Vec::new();
    for zoom in ZOOMS {
        let drawn = texts(&mut f, zoom);
        let canvas = f.app().canvas.canvas_rect.expect("the canvas");
        let view = f.app().canvas.view;
        let corner = view.point_to_screen(canvas, block.position);
        let frame = Rect::from_min_size(corner, text_block_size(&block) * zoom).expand(0.5);
        let lines: Vec<Rect> = LINES.iter().map(|l| size_of(&drawn, l)).collect();
        for (i, line) in lines.iter().enumerate() {
            if !frame.contains_rect(*line) {
                failures.push(format!(
                    "zoom {zoom}: line {i} {line:?} leaves the frame {frame:?}"
                ));
            }
        }
        for (i, pair) in lines.windows(2).enumerate() {
            // Glyphs are placed on whole pixels, which can move an edge by one.
            if pair[0].bottom() > pair[1].top() + 1.0 {
                failures.push(format!(
                    "zoom {zoom}: lines {i} and {} overlap: {pair:?}",
                    i + 1
                ));
            }
        }
    }
    assert!(failures.is_empty(), "\n{}", failures.join("\n"));
}
