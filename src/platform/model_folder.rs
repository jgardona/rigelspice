//! Where the bundled model library is (feature 036, research R7).

use std::path::{Path, PathBuf};

/// The places looked at, in order: `models` beside the program, `../share/rigelspice/models`
/// beside it (an installed package), and the `models` folder of the source tree the program was
/// built from, which `cargo run` and `cargo install --path .` use.
pub fn candidates() -> Vec<PathBuf> {
    let mut out = Vec::new();
    if let Some(dir) = std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(Path::to_path_buf))
    {
        out.push(dir.join("models"));
        out.push(dir.join("../share/rigelspice/models"));
    }
    out.push(Path::new(env!("CARGO_MANIFEST_DIR")).join("models"));
    out
}

/// The first of `candidates` that is a folder.
pub fn first_folder(candidates: &[PathBuf]) -> Option<PathBuf> {
    candidates.iter().find(|p| p.is_dir()).cloned()
}

/// The bundled model library folder, if it can be found.
pub fn model_folder() -> Option<PathBuf> {
    first_folder(&candidates())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("rigelspice-mf-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        dir
    }

    #[test]
    fn the_first_existing_folder_wins_in_order() {
        let root = temp("order");
        let (a, b, c) = (root.join("a"), root.join("b"), root.join("c"));
        std::fs::create_dir_all(&b).unwrap();
        std::fs::create_dir_all(&c).unwrap();
        assert_eq!(
            first_folder(&[a.clone(), b.clone(), c.clone()]),
            Some(b.clone())
        );
        assert_eq!(first_folder(&[c.clone(), b]), Some(c));
        std::fs::write(&a, "a file, not a folder").unwrap();
        assert_eq!(first_folder(&[a]), None);
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn nothing_found_gives_none() {
        assert_eq!(first_folder(&[temp("missing")]), None);
        assert_eq!(first_folder(&[]), None);
    }

    #[test]
    fn the_places_are_beside_the_program_then_the_source_tree() {
        let c = candidates();
        assert_eq!(c.len(), 3);
        assert!(c[0].ends_with("models"));
        assert!(c[1].ends_with("share/rigelspice/models"));
        assert_eq!(c[2], Path::new(env!("CARGO_MANIFEST_DIR")).join("models"));
    }
}
