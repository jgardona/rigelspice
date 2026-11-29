//! Feature 006, US1: the rules of the user manual (contracts/manual.md). They need neither a
//! graphics adapter nor ngspice.

#[path = "common/assets.rs"]
mod assets;

use std::collections::{BTreeSet, HashMap};
use std::fs;
use std::path::{Component, Path, PathBuf};

use assets::repo_path;
use pulldown_cmark::{Event, Options, Parser, Tag, TagEnd};
use rigelspice::ui::component_bar::PanelGroup;
use rigelspice::ui::menu;

const MANUAL: &str = "docs/manual";
const CONTENTS: &str = "README.md";
const EXAMPLES: [&str; 3] = ["amplifier.cir", "rc-lowpass.cir", "rectifier.cir"];

/// A link or image of a page.
struct Reference {
    target: String,
    /// The text alternative; `None` for a link.
    alt: Option<String>,
}

/// A parsed page.
struct Page {
    name: String,
    source: String,
    references: Vec<Reference>,
    anchors: BTreeSet<String>,
}

/// The anchor GitHub gives to a heading with this text.
fn anchor(heading: &str) -> String {
    heading
        .to_lowercase()
        .chars()
        .filter_map(|c| match c {
            ' ' => Some('-'),
            '-' | '_' => Some(c),
            c if c.is_alphanumeric() => Some(c),
            _ => None,
        })
        .collect()
}

fn parse(path: &Path) -> Page {
    let name = path.file_name().unwrap().to_string_lossy().into_owned();
    let source = fs::read_to_string(path).unwrap_or_else(|e| panic!("{name}: {e}"));
    let mut references = Vec::new();
    let mut anchors = BTreeSet::new();
    let mut seen: HashMap<String, usize> = HashMap::new();
    let mut heading: Option<String> = None;
    let mut image: Option<Reference> = None;
    for event in Parser::new_ext(&source, Options::ENABLE_TABLES) {
        match event {
            Event::Start(Tag::Heading { .. }) => heading = Some(String::new()),
            Event::End(TagEnd::Heading(_)) => {
                let base = anchor(&heading.take().unwrap_or_default());
                let count = seen.entry(base.clone()).or_insert(0);
                anchors.insert(match *count {
                    0 => base,
                    n => format!("{base}-{n}"),
                });
                *count += 1;
            }
            Event::Start(Tag::Link { dest_url, .. }) => references.push(Reference {
                target: dest_url.into_string(),
                alt: None,
            }),
            Event::Start(Tag::Image { dest_url, .. }) => {
                image = Some(Reference {
                    target: dest_url.into_string(),
                    alt: Some(String::new()),
                });
            }
            Event::End(TagEnd::Image) => references.extend(image.take()),
            Event::Text(text) | Event::Code(text) => {
                if let Some(alt) = image.as_mut().and_then(|i| i.alt.as_mut()) {
                    alt.push_str(&text);
                } else if let Some(h) = heading.as_mut() {
                    h.push_str(&text);
                }
            }
            _ => {}
        }
    }
    Page {
        name,
        source,
        references,
        anchors,
    }
}

fn pages() -> Vec<Page> {
    let mut paths: Vec<PathBuf> = fs::read_dir(repo_path(MANUAL))
        .expect("docs/manual exists")
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|e| e == "md"))
        .collect();
    paths.sort();
    assert!(!paths.is_empty(), "the manual has no pages");
    paths.iter().map(|path| parse(path)).collect()
}

fn page<'a>(pages: &'a [Page], name: &str) -> &'a Page {
    pages
        .iter()
        .find(|p| p.name == name)
        .unwrap_or_else(|| panic!("{MANUAL}/{name} is missing"))
}

fn is_web(target: &str) -> bool {
    target.starts_with("https://") || target.starts_with("http://")
}

/// The file part and the anchor of a target that is not a web address.
fn split(target: &str) -> (&str, Option<&str>) {
    match target.split_once('#') {
        Some((file, anchor)) => (file, Some(anchor)),
        None => (target, None),
    }
}

/// `target`, seen from the manual folder, as a path from the repository root; `None` when it
/// leaves the repository.
fn resolve(target: &str) -> Option<PathBuf> {
    let mut parts: Vec<&std::ffi::OsStr> = Path::new(MANUAL).iter().collect();
    for component in Path::new(target).components() {
        match component {
            Component::Normal(part) => parts.push(part),
            Component::ParentDir => {
                parts.pop()?;
            }
            Component::CurDir => {}
            Component::RootDir | Component::Prefix(_) => return None,
        }
    }
    Some(parts.iter().collect())
}

/// Whether the path exists with exactly this letter case.
fn exists_exactly(relative: &Path) -> bool {
    let mut at = repo_path("");
    for part in relative.iter() {
        let found = fs::read_dir(&at)
            .into_iter()
            .flatten()
            .any(|entry| entry.is_ok_and(|e| e.file_name() == part));
        if !found {
            return false;
        }
        at.push(part);
    }
    true
}

/// The pages that `page` links to.
fn linked(page: &Page) -> BTreeSet<&str> {
    page.references
        .iter()
        .filter(|r| r.alt.is_none() && !is_web(&r.target))
        .map(|r| split(&r.target).0)
        .collect()
}

#[track_caller]
fn assert_none(failures: Vec<String>) {
    assert!(failures.is_empty(), "\n{}", failures.join("\n"));
}

#[test]
fn rule_1_every_relative_target_exists() {
    let mut failures = Vec::new();
    for page in pages() {
        for r in page.references.iter().filter(|r| !is_web(&r.target)) {
            let file = split(&r.target).0;
            if !file.is_empty() && !resolve(file).is_some_and(|p| exists_exactly(&p)) {
                failures.push(format!("{}: missing target {}", page.name, r.target));
            }
        }
    }
    assert_none(failures);
}

#[test]
fn rule_2_every_anchor_matches_a_heading() {
    let pages = pages();
    let mut failures = Vec::new();
    for from in &pages {
        for r in from.references.iter().filter(|r| !is_web(&r.target)) {
            let (file, Some(wanted)) = split(&r.target) else {
                continue;
            };
            let name = if file.is_empty() { &from.name } else { file };
            let found = pages
                .iter()
                .any(|to| to.name == name && to.anchors.contains(wanted));
            if !found {
                failures.push(format!("{}: no heading for {}", from.name, r.target));
            }
        }
    }
    assert_none(failures);
}

#[test]
fn rule_3_no_target_leaves_the_repository() {
    let mut failures = Vec::new();
    for page in pages() {
        for r in page.references.iter().filter(|r| !is_web(&r.target)) {
            let file = split(&r.target).0;
            if file.contains(':') || resolve(file).is_none() {
                failures.push(format!("{}: {} is not relative", page.name, r.target));
            }
        }
    }
    assert_none(failures);
}

#[test]
fn rule_4_every_image_has_a_text_alternative() {
    let mut failures = Vec::new();
    for page in pages() {
        for r in &page.references {
            if r.alt.as_ref().is_some_and(|alt| alt.trim().is_empty()) {
                failures.push(format!("{}: {} has no text", page.name, r.target));
            }
        }
    }
    assert_none(failures);
}

#[test]
fn rule_5_the_table_of_contents_and_the_pages_link_each_other() {
    let pages = pages();
    let contents = linked(page(&pages, CONTENTS));
    let mut failures = Vec::new();
    for other in pages.iter().filter(|p| p.name != CONTENTS) {
        if !contents.contains(other.name.as_str()) {
            failures.push(format!("{CONTENTS} does not link {}", other.name));
        }
        if !linked(other).contains(CONTENTS) {
            failures.push(format!("{} does not link back", other.name));
        }
    }
    assert_none(failures);
}

#[test]
fn rule_6_images_are_all_used_and_every_page_has_one() {
    let pages = pages();
    let mut failures = Vec::new();
    let mut used = BTreeSet::new();
    for page in &pages {
        let images: Vec<&Reference> = page.references.iter().filter(|r| r.alt.is_some()).collect();
        if images.is_empty() {
            failures.push(format!("{} has no image", page.name));
        }
        used.extend(images.iter().filter_map(|r| resolve(&r.target)));
    }
    let folder = format!("{MANUAL}/images");
    for entry in fs::read_dir(repo_path(&folder)).expect("docs/manual/images exists") {
        let image = Path::new(&folder).join(entry.unwrap().file_name());
        if !used.contains(&image) {
            failures.push(format!("{} is not used", image.display()));
        }
    }
    assert_none(failures);
}

#[test]
fn rule_7_every_panel_item_is_explained() {
    let pages = pages();
    let components = &page(&pages, "components.md").source;
    let editing = &page(&pages, "editing.md").source;
    let paintings = &page(&pages, "paintings.md").source;
    let mut failures = Vec::new();
    for item in PanelGroup::ALL.into_iter().flat_map(PanelGroup::items) {
        let name = format!("**{}**", item.name());
        let explained = [components, editing, paintings]
            .iter()
            .any(|source| source.contains(&name));
        if !explained {
            failures.push(format!(
                "none of components.md, editing.md and paintings.md has {name}"
            ));
        }
    }
    assert_none(failures);
}

#[test]
fn rule_8_every_shortcut_is_listed() {
    let pages = pages();
    let shortcuts = &page(&pages, "shortcuts.md").source;
    let panel = PanelGroup::ALL
        .into_iter()
        .flat_map(PanelGroup::items)
        .filter_map(|item| item.shortcut().map(str::to_owned));
    let failures = menu::shortcut_texts()
        .into_iter()
        .chain(panel)
        .filter(|key| !shortcuts.contains(&format!("`{key}`")))
        .map(|key| format!("shortcuts.md does not list `{key}`"))
        .collect();
    assert_none(failures);
}

/// The three numbers of a version.
fn numbers(version: &str) -> Option<[u32; 3]> {
    let mut parts = version.split('.').map(|n| n.parse().ok());
    let out = [parts.next()??, parts.next()??, parts.next()??];
    parts.next().is_none().then_some(out)
}

#[test]
fn rule_9_the_manual_states_its_version() {
    let pages = pages();
    let stated = page(&pages, CONTENTS)
        .source
        .split_once("Describes RigelSpice ")
        .map(|(_, rest)| {
            rest.chars()
                .take_while(|c| c.is_ascii_digit() || *c == '.')
                .collect::<String>()
        })
        .expect("README.md says `Describes RigelSpice X.Y.Z`");
    let stated = numbers(stated.trim_end_matches('.')).expect("a version X.Y.Z");
    let current = numbers(env!("CARGO_PKG_VERSION")).expect("a version X.Y.Z");
    assert_eq!(
        stated[..2],
        current[..2],
        "the manual describes another series"
    );
    assert!(
        stated[2] <= current[2],
        "the manual describes a later version"
    );
}

#[test]
fn rule_10_every_example_loads_without_warnings() {
    for name in EXAMPLES {
        let path = repo_path(&format!("{MANUAL}/examples/{name}"));
        let loaded =
            rigelspice_core::document::io::load(&path).unwrap_or_else(|e| panic!("{name}: {e}"));
        assert!(loaded.warnings.is_empty(), "{name}: {:?}", loaded.warnings);
        assert!(loaded.import_report.is_none(), "{name} was imported");
    }
}

#[test]
fn rule_11_the_repository_front_page_links_the_manual() {
    let readme = fs::read_to_string(repo_path("README.md")).unwrap();
    assert!(readme.contains("](docs/manual/README.md)"));
}
