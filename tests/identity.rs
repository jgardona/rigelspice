//! Feature 006, US2: the artwork of the application (research R3, data-model.md).
//!
//! The icon images are rendered from their SVG sources with only the bundled font, so that they
//! are the same everywhere. Without `RIGELSPICE_UPDATE_ASSETS=1` the committed images are only
//! compared with the sources:
//!
//! ```sh
//! RIGELSPICE_UPDATE_ASSETS=1 cargo test --test identity
//! ```

#[path = "common/assets.rs"]
mod assets;

use std::fs;

use assets::{repo_path, update_requested};
use resvg::tiny_skia::{Pixmap, Transform};
use resvg::usvg::{Options, Rect, Tree};

const FOLDER: &str = "assets/identity";
/// The largest difference of a color channel between a committed and a rendered image.
const TOLERANCE: u8 = 2;

/// Every icon image with the source it is rendered from.
const ICONS: [(u32, &str); 6] = [
    (16, "icon-small.svg"),
    (32, "icon-small.svg"),
    (48, "icon.svg"),
    (128, "icon.svg"),
    (256, "icon.svg"),
    (512, "icon.svg"),
];

/// The stars of Orion as they are named in the sources.
const STARS: [&str; 8] = [
    "star-meissa",
    "star-betelgeuse",
    "star-bellatrix",
    "star-mintaka",
    "star-alnilam",
    "star-alnitak",
    "star-saiph",
    "star-rigel",
];
const BELT: [&str; 3] = ["star-mintaka", "star-alnilam", "star-alnitak"];

fn source(name: &str) -> Tree {
    let path = repo_path(&format!("{FOLDER}/{name}"));
    let data = fs::read(&path).unwrap_or_else(|e| panic!("{name}: {e}"));
    let font = repo_path("assets/fonts/noto-sans/NotoSans-Regular.ttf");
    let mut options = Options::default();
    options
        .fontdb_mut()
        .load_font_data(fs::read(font).expect("the bundled font"));
    Tree::from_data(&data, &options).unwrap_or_else(|e| panic!("{name}: {e}"))
}

/// Renders a source at this size.
fn render(tree: &Tree, width: u32, height: u32) -> Pixmap {
    let mut pixmap = Pixmap::new(width, height).expect("a size above zero");
    let scale = Transform::from_scale(
        width as f32 / tree.size().width(),
        height as f32 / tree.size().height(),
    );
    resvg::render(tree, scale, &mut pixmap.as_mut());
    pixmap
}

/// Writes the image when asked to, and otherwise checks that the committed one shows the same.
fn write_or_compare(image: &Pixmap, name: &str) {
    let path = repo_path(&format!("{FOLDER}/{name}"));
    let encoded = image.encode_png().expect("encode");
    if update_requested() {
        fs::create_dir_all(path.parent().expect("a folder")).expect("create the folder");
        fs::write(&path, &encoded).expect("write the image");
    }
    let committed = fs::read(&path).unwrap_or_else(|e| panic!("{name}: {e}"));
    let committed = Pixmap::decode_png(&committed).expect("a PNG image");
    let rendered = Pixmap::decode_png(&encoded).expect("a PNG image");
    assert_eq!(
        (committed.width(), committed.height()),
        (rendered.width(), rendered.height()),
        "{name}"
    );
    let worst = committed
        .data()
        .iter()
        .zip(rendered.data())
        .map(|(a, b)| a.abs_diff(*b))
        .max()
        .unwrap_or(0);
    assert!(
        worst <= TOLERANCE,
        "{name} does not show its source (difference {worst}); regenerate it"
    );
}

fn bounds(tree: &Tree, id: &str) -> Rect {
    tree.node_by_id(id)
        .unwrap_or_else(|| panic!("no element {id}"))
        .abs_bounding_box()
        .unwrap_or_else(|| panic!("{id} covers nothing"))
}

fn center(rect: Rect) -> (f32, f32) {
    (
        (rect.left() + rect.right()) / 2.0,
        (rect.top() + rect.bottom()) / 2.0,
    )
}

/// The stars lie as in the sky, seen with north up, and Rigel stands out.
fn check_stars(name: &str) {
    let tree = source(name);
    let rigel = bounds(&tree, "star-rigel");
    for star in STARS {
        let other = bounds(&tree, star);
        if star != "star-rigel" {
            assert!(
                rigel.width() > other.width(),
                "{name}: {star} outshines Rigel"
            );
        }
    }
    let betelgeuse = center(bounds(&tree, "star-betelgeuse"));
    let rigel = center(rigel);
    for star in BELT {
        let belt = center(bounds(&tree, star));
        assert!(
            rigel.0 > belt.0 && rigel.1 > belt.1,
            "{name}: Rigel is not right of and below {star}"
        );
        assert!(
            betelgeuse.0 < belt.0 && betelgeuse.1 < belt.1,
            "{name}: Betelgeuse is not left of and above {star}"
        );
    }
}

#[test]
fn the_icon_images_show_their_sources() {
    for (size, name) in ICONS {
        let image = render(&source(name), size, size);
        write_or_compare(&image, &format!("icons/rigelspice-{size}.png"));
    }
}

#[test]
fn the_icon_shows_orion_with_rigel_standing_out() {
    check_stars("icon.svg");
}

#[test]
fn the_small_icon_keeps_rigel_and_the_belt() {
    let tree = source("icon-small.svg");
    let rigel = bounds(&tree, "star-rigel");
    for star in BELT {
        assert!(rigel.width() > bounds(&tree, star).width(), "{star}");
    }
}
