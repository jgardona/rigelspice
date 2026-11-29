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
use resvg::usvg::{Group, Node, Options, Rect, Tree};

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

/// The size of the repository thumbnail, for the GitHub social preview.
const THUMBNAIL: (u32, u32) = (1280, 640);
/// The largest file GitHub accepts for the preview.
const THUMBNAIL_BYTES: u64 = 1_000_000;
/// The margin that previews may cut from the thumbnail.
const MARGIN: f32 = 40.0;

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

/// Every text below a group, one string for each run of characters.
fn texts(group: &Group) -> Vec<String> {
    group
        .children()
        .iter()
        .flat_map(|node| match node {
            Node::Group(group) => texts(group),
            Node::Text(text) => text.chunks().iter().map(|c| c.text().to_owned()).collect(),
            _ => Vec::new(),
        })
        .collect()
}

#[test]
fn the_thumbnail_image_shows_its_source() {
    let tree = source("thumbnail.svg");
    let (width, height) = THUMBNAIL;
    assert_eq!(
        (tree.size().width(), tree.size().height()),
        (width as f32, height as f32)
    );
    write_or_compare(&render(&tree, width, height), "thumbnail.png");
    let bytes = fs::metadata(repo_path(&format!("{FOLDER}/thumbnail.png")))
        .expect("the thumbnail")
        .len();
    assert!(bytes < THUMBNAIL_BYTES, "thumbnail.png has {bytes} bytes");
}

#[test]
fn the_thumbnail_keeps_what_matters_inside_the_margin() {
    let tree = source("thumbnail.svg");
    let essential = bounds(&tree, "essential");
    let (width, height) = (THUMBNAIL.0 as f32, THUMBNAIL.1 as f32);
    assert!(
        essential.left() >= MARGIN
            && essential.top() >= MARGIN
            && essential.right() <= width - MARGIN
            && essential.bottom() <= height - MARGIN,
        "essential covers {essential:?}"
    );
    let Some(Node::Group(group)) = tree.node_by_id("essential") else {
        panic!("essential is not a group");
    };
    let texts = texts(group);
    assert!(
        texts.iter().any(|t| t == "RigelSpice"),
        "the name is not in {texts:?}"
    );
    for star in STARS {
        let star_bounds = bounds(&tree, star);
        assert!(
            star_bounds.left() >= essential.left() && star_bounds.right() <= essential.right(),
            "{star} is outside essential"
        );
    }
}

#[test]
fn the_thumbnail_shows_orion_with_rigel_standing_out() {
    check_stars("thumbnail.svg");
}
