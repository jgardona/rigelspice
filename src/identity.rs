//! What identifies the application: where its manual is (feature 006), who wrote it and what it
//! uses (feature 017).

/// The author of RigelSpice.
pub const AUTHOR: &str = "Julio C. B. Gardona";
/// The license under which RigelSpice is distributed.
pub const LICENSE: &str = env!("CARGO_PKG_LICENSE");
/// The version of this build.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
/// What RigelSpice is, in one line.
pub const DESCRIPTION: &str = env!("CARGO_PKG_DESCRIPTION");

/// What sort of component is credited.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CreditKind {
    /// A program that RigelSpice runs.
    Program,
    /// A font that comes with RigelSpice.
    Font,
    /// A library that RigelSpice depends on directly.
    Library,
}

/// A third-party component that RigelSpice uses.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Credit {
    /// Its name; for a library, the name of its package.
    pub name: &'static str,
    /// What RigelSpice uses it for.
    pub role: &'static str,
    /// Its license.
    pub license: &'static str,
    /// What sort of component it is.
    pub kind: CreditKind,
}

const fn library(name: &'static str, role: &'static str, license: &'static str) -> Credit {
    Credit {
        name,
        role,
        license,
        kind: CreditKind::Library,
    }
}

const DUAL: &str = "MIT OR Apache-2.0";

/// Every credited component, in the order in which they are shown.
pub const CREDITS: &[Credit] = &[
    Credit {
        name: "ngspice",
        role: "Circuit simulator, installed separately",
        license: "Modified BSD and others",
        kind: CreditKind::Program,
    },
    Credit {
        name: "Noto Sans",
        role: "Text of the interface",
        license: "OFL-1.1",
        kind: CreditKind::Font,
    },
    library("eframe", "Application window and event loop", DUAL),
    library("egui", "User interface", DUAL),
    library("egui_plot", "Plots", DUAL),
    library("rfd", "File dialogs", "MIT"),
    library(
        "resvg",
        "SVG pictures and shape drawing",
        "Apache-2.0 OR MIT",
    ),
    library("image", "Reading pictures", DUAL),
    library("png", "Image export", DUAL),
    library("serde", "Reading and writing data", DUAL),
    library("serde_json", "Reading the model library", DUAL),
    library("base64", "Pictures in circuit files", DUAL),
    library("thiserror", "Error types", DUAL),
    library("webbrowser", "Opening the online manual", DUAL),
    library("zbus", "Desktop theme on Linux", "MIT"),
];

/// The address of the online user manual: the one of the main branch of the repository.
pub fn manual_url() -> String {
    concat!(
        env!("CARGO_PKG_REPOSITORY"),
        "/blob/master/docs/manual/README.md"
    )
    .to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_author_and_the_license_are_stated() {
        assert_eq!(AUTHOR, "Julio C. B. Gardona");
        assert_eq!(LICENSE, "GPL-3.0-or-later");
    }

    #[test]
    fn the_manual_is_on_the_main_branch_of_the_repository() {
        assert_eq!(
            manual_url(),
            "https://github.com/jgardona/rigelspice/blob/master/docs/manual/README.md"
        );
    }
}
