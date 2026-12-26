//! Feature 009: the example circuits open as readable drawings (rule E11 of
//! specs/009-qucs-ngspice-examples/contracts/examples.md) and run from the application.
//!
//! With the `render-tests` feature, a picture of every example can be written to
//! `target/example-renders/` for review:
//!
//! ```sh
//! RIGELSPICE_RENDER_EXAMPLES=1 cargo test --features render-tests --test examples_layout
//! ```

mod common;

use std::fs;
use std::path::{Path, PathBuf};

use common::fixture;
use eframe::egui::{Key, Modifiers, Vec2, vec2};
use rigelspice::ui::canvas::symbols::{symbol_center, symbol_half_extent, text_block_size};
use rigelspice::ui::painting::FontMetrics;
use rigelspice_core::document::io::load;
use rigelspice_core::painting::hit::{TextMetrics, bounds};
use rigelspice_core::painting::{Shape, UNITS_PER_GRID};
use rigelspice_core::schematic::label_layout::Area;
use rigelspice_core::schematic::{ComponentKind, Schematic};

/// How far two boxes may reach into each other, in grid units.
const SLACK: f32 = 0.05;

/// The examples folder.
fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("examples")
}

/// Every example below the folder, sorted.
fn examples() -> Vec<PathBuf> {
    fn walk(folder: &Path, out: &mut Vec<PathBuf>) {
        for entry in fs::read_dir(folder).into_iter().flatten().flatten() {
            let path = entry.path();
            if path.is_dir() {
                walk(&path, out);
            } else if path.extension().is_some_and(|e| e == "cir") {
                out.push(path);
            }
        }
    }
    let mut out = Vec::new();
    walk(&root(), &mut out);
    out.sort();
    out
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Component,
    TextBlock,
    Text,
}

/// Something that takes room on the drawing, in grid units.
struct Item {
    kind: Kind,
    name: String,
    min: Vec2,
    max: Vec2,
}

fn items(s: &Schematic, metrics: &dyn TextMetrics) -> Vec<Item> {
    let grid = |x: i32, y: i32| vec2(x as f32, y as f32);
    let mut items = Vec::new();
    for c in &s.components {
        let half = symbol_half_extent(&c.params, c.orientation);
        let center = grid(c.position.x, c.position.y) + symbol_center(&c.params, c.orientation);
        let name = c.designator.as_ref().map_or_else(
            || format!("ground at {}, {}", c.position.x, c.position.y),
            ToString::to_string,
        );
        items.push(Item {
            kind: Kind::Component,
            name,
            min: center - half,
            max: center + half,
        });
    }
    for t in &s.text_blocks {
        let min = grid(t.position.x, t.position.y);
        items.push(Item {
            kind: Kind::TextBlock,
            name: format!("text block `{}`", t.text.lines().next().unwrap_or("")),
            min,
            max: min + text_block_size(t),
        });
    }
    for p in &s.paintings {
        if let Shape::Text { text, .. } = &p.shape {
            let b = bounds(&p.shape, metrics);
            let units = UNITS_PER_GRID as f32;
            items.push(Item {
                kind: Kind::Text,
                name: format!("text `{}`", text.lines().next().unwrap_or("")),
                min: vec2(b.min.0, b.min.1) / units,
                max: vec2(b.max.0, b.max.1) / units,
            });
        }
    }
    items
}

/// The pairs that must not cover each other and do: components with anything, and text blocks
/// with texts.
fn overlaps(items: &[Item]) -> Vec<String> {
    let mut failures = Vec::new();
    for (i, a) in items.iter().enumerate() {
        for b in &items[i + 1..] {
            let checked = a.kind == Kind::Component
                || b.kind == Kind::Component
                || a.kind != b.kind
                || a.kind == Kind::TextBlock
                || a.kind == Kind::Text;
            let reach = a.max.min(b.max) - a.min.max(b.min);
            if checked && reach.x > SLACK && reach.y > SLACK {
                failures.push(format!("E11: {} overlaps {}", a.name, b.name));
            }
        }
    }
    failures
}

#[test]
fn no_example_has_overlapping_items() {
    let mut f = fixture();
    f.frames(2);
    let metrics = FontMetrics::new(&f.harness.ctx);
    let mut failures = Vec::new();
    let files = examples();
    assert!(!files.is_empty(), "there is no example");
    for path in files {
        let name = path.strip_prefix(root()).expect("below the folder");
        let loaded = load(&path).unwrap_or_else(|e| panic!("{}: {e}", name.display()));
        failures.extend(
            overlaps(&items(&loaded.document.schematic, &metrics))
                .into_iter()
                .map(|o| format!("{}: {o}", name.display())),
        );
    }
    assert!(failures.is_empty(), "\n{}", failures.join("\n"));
}

#[test]
fn overlapping_items_are_found() {
    use rigelspice_core::geometry::{GridPoint, Orientation};
    use rigelspice_core::schematic::TextOrigin;
    use rigelspice_core::schematic::edit::{add_text_block, place_component};

    let f = {
        let mut f = fixture();
        f.frames(2);
        f
    };
    let metrics = FontMetrics::new(&f.harness.ctx);
    let mut s = Schematic::new("overlap");
    let place = |s: &mut Schematic, x| {
        place_component(
            s,
            ComponentKind::Resistor,
            GridPoint::new(x, 0),
            Orientation::default(),
        );
    };
    place(&mut s, 0);
    // Pins that touch do not overlap.
    place(&mut s, 4);
    assert_eq!(overlaps(&items(&s, &metrics)), Vec::<String>::new());
    place(&mut s, 5);
    assert_eq!(overlaps(&items(&s, &metrics)).len(), 1);
    add_text_block(&mut s, GridPoint::new(-2, 0), ".op", TextOrigin::User);
    assert!(overlaps(&items(&s, &metrics)).len() > 1);
}

#[test]
fn an_example_opens_and_runs_without_a_question() {
    let mut f = fixture();
    f.app_mut()
        .open_path(&root().join("general-electronics/schmitt-trigger.cir"));
    f.frames(4);
    assert!(f.app().dialog.is_none(), "{:?}", f.app().dialog);
    assert!(!f.app().doc.schematic.components.is_empty());
    f.key(Key::F5, Modifiers::NONE);
    f.frames(2);
    assert!(f.app().dialog.is_none(), "{:?}", f.app().dialog);
    assert_eq!(f.sim.runs(), 1);
    let requests = f.sim.requests.lock().expect("the requests");
    assert!(requests[0].netlist.contains("\n.control\n"));
}

/// Opens every example in the application, runs it with ngspice, and writes pictures of the
/// drawing and of the results for review.
#[cfg(feature = "render-tests")]
#[test]
fn render_the_examples() {
    use std::fs::File;
    use std::io::BufWriter;
    use std::thread::sleep;
    use std::time::{Duration, Instant};

    use common::{FakeBrowser, FakeDialogs, FakeSimulator, Fixture};
    use egui_kittest::Harness;
    use rigelspice::app::{RigelApp, RunState};
    use rigelspice::settings::Settings;
    use rigelspice_core::sim::ngspice::NgspiceSimulator;

    if std::env::var_os("RIGELSPICE_RENDER_EXAMPLES").is_none() {
        return;
    }
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("target/example-renders");
    fs::create_dir_all(&folder).expect("create the folder");
    for path in examples() {
        let dialogs = FakeDialogs::default();
        let settings = Settings {
            plot_visible: false,
            plot_size: 600.0,
            ..Settings::default()
        };
        let app = RigelApp::new(
            Box::new(NgspiceSimulator::new()),
            Box::new(dialogs.clone()),
            settings,
        );
        let mut harness = Harness::builder()
            .with_size(vec2(1600.0, 1200.0))
            .with_pixels_per_point(1.0)
            .with_accessibility_check(false)
            .with_max_steps(64)
            .with_step_dt(1.0 / 60.0)
            .wgpu()
            .build_ui_state(|ui: &mut egui::Ui, app: &mut RigelApp| app.show(ui), app);
        harness.ctx.set_theme(egui::Theme::Dark);
        harness.run_steps(4);
        let mut f = Fixture {
            harness,
            // Not used: the application has the real simulator.
            sim: FakeSimulator::default(),
            dialogs,
            browser: FakeBrowser::default(),
        };
        let name = path
            .strip_prefix(root())
            .expect("below the folder")
            .with_extension("")
            .to_string_lossy()
            .replace('/', "-");
        let picture = |f: &mut Fixture, suffix: &str| {
            let image = f.harness.render().expect("offscreen rendering");
            let file = File::create(folder.join(format!("{name}{suffix}.png")))
                .expect("create the picture");
            let mut encoder =
                png::Encoder::new(BufWriter::new(file), image.width(), image.height());
            encoder.set_color(png::ColorType::Rgba);
            encoder.set_depth(png::BitDepth::Eight);
            encoder
                .write_header()
                .and_then(|mut writer| writer.write_image_data(image.as_raw()))
                .expect("write the picture");
        };
        f.app_mut().open_path(&path);
        f.app_mut().canvas.fit_request = true;
        f.frames(6);
        picture(&mut f, "");

        f.app_mut().settings.plot_visible = true;
        f.key(Key::F5, Modifiers::NONE);
        assert!(f.app().dialog.is_none(), "{name}: {:?}", f.app().dialog);
        let start = Instant::now();
        while f.app().is_running() {
            assert!(
                start.elapsed() < Duration::from_secs(30),
                "{name}: too long"
            );
            sleep(Duration::from_millis(20));
            f.frames(1);
        }
        assert_eq!(f.app().run_state, RunState::Succeeded, "{name}");
        f.app_mut().canvas.fit_request = true;
        f.frames(6);
        picture(&mut f, "-run");
        let plots: Vec<String> = f
            .app()
            .last_success
            .as_ref()
            .and_then(|output| output.results.as_ref())
            .map(|results| {
                results
                    .plots
                    .iter()
                    .map(|p| format!("{} ({})", p.name, p.vectors.len()))
                    .collect()
            })
            .unwrap_or_default();
        println!("{name}: {plots:?}");
    }
}

/// Feature 037, SC-002: no label of an example covers a wire, a symbol, a text block or another
/// label, unless none of its places was free.
#[test]
fn no_label_of_an_example_covers_anything() {
    let mut f = fixture();
    f.frames(2);
    let mut failures = Vec::new();
    let mut checked = 0;
    for path in examples() {
        let name = path.strip_prefix(root()).expect("below the folder");
        let loaded = load(&path).unwrap_or_else(|e| panic!("{}: {e}", name.display()));
        f.app_mut().doc.schematic = loaded.document.schematic;
        f.frames(2);
        let layout = &f.app().canvas.labels;
        let obstacles = layout.obstacles();
        let mut blocks: Vec<Area> = obstacles
            .symbols
            .iter()
            .chain(&obstacles.boxes)
            .copied()
            .collect();
        blocks.extend(obstacles.wires.iter().map(|w| {
            let (a, b) = (w.a(), w.b());
            Area {
                min: (a.x.min(b.x) as f32 - 0.05, a.y.min(b.y) as f32 - 0.05),
                max: (a.x.max(b.x) as f32 + 0.05, a.y.max(b.y) as f32 + 0.05),
            }
        }));
        for label in layout.placements() {
            checked += 1;
            let request = layout.request(label.owner).expect("requested");
            let free = |area: &Area| {
                request.ink(*area).all(|part| {
                    blocks.iter().all(|b| part.overlap(b) == 0.0)
                        && layout
                            .placements()
                            .iter()
                            .filter(|o| o.owner != label.owner)
                            .all(|o| {
                                let other = layout.request(o.owner).expect("requested");
                                other.ink(o.area).all(|b| part.overlap(&b) == 0.0)
                            })
                })
            };
            if !free(&label.area) && request.candidates.iter().any(free) {
                failures.push(format!("{}: {}", name.display(), request.order_key.3));
            }
        }
    }
    assert!(checked > 0);
    assert!(failures.is_empty(), "\n{}", failures.join("\n"));
}
