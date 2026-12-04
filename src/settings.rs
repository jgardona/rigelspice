//! Application settings persisted between sessions (FR-034a, FR-041).

use std::path::PathBuf;

use eframe::egui::ThemePreference;
use rigelspice_core::sim::CompatMode;
use serde::{Deserialize, Serialize};

/// Storage key of the settings.
pub const SETTINGS_KEY: &str = "rigelspice.settings";

/// Where the plot pane is docked relative to the schematic.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum DockSide {
    /// Above the schematic (default).
    #[default]
    Top,
    /// Below the schematic.
    Bottom,
    /// Left of the schematic.
    Left,
    /// Right of the schematic.
    Right,
}

impl DockSide {
    /// Every side, in menu order.
    pub const ALL: [DockSide; 4] = [
        DockSide::Top,
        DockSide::Bottom,
        DockSide::Left,
        DockSide::Right,
    ];

    /// Menu label.
    pub fn label(self) -> &'static str {
        match self {
            DockSide::Top => "Dock Top",
            DockSide::Bottom => "Dock Bottom",
            DockSide::Left => "Dock Left",
            DockSide::Right => "Dock Right",
        }
    }

    /// Whether the pane is above or below (its size is a height).
    pub fn is_horizontal(self) -> bool {
        matches!(self, DockSide::Top | DockSide::Bottom)
    }
}

/// Which appearance the application has (feature 008).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum ThemeChoice {
    /// The theme the platform reports, and dark when it reports none, as on Linux (default).
    #[default]
    System,
    /// Light text on a dark background.
    Dark,
    /// Dark text on a light background.
    Light,
}

impl ThemeChoice {
    /// Every choice, in menu order.
    pub const ALL: [ThemeChoice; 3] = [ThemeChoice::System, ThemeChoice::Dark, ThemeChoice::Light];

    /// Menu label.
    pub fn label(self) -> &'static str {
        match self {
            ThemeChoice::System => "System",
            ThemeChoice::Dark => "Dark",
            ThemeChoice::Light => "Light",
        }
    }

    /// The choice as the user interface library takes it.
    pub fn preference(self) -> ThemePreference {
        match self {
            ThemeChoice::System => ThemePreference::System,
            ThemeChoice::Dark => ThemePreference::Dark,
            ThemeChoice::Light => ThemePreference::Light,
        }
    }
}

/// Persisted settings.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// ngspice executable; `None` searches `PATH`.
    pub ngspice_path: Option<PathBuf>,
    /// Plot pane dock side.
    pub dock_side: DockSide,
    /// Plot pane size in points (height when docked top/bottom, width otherwise).
    pub plot_size: f32,
    /// Whether the plot pane is shown.
    pub plot_visible: bool,
    /// Dark, light, or as the platform says.
    pub theme: ThemeChoice,
    /// The netlist dialect ngspice is told to read (spec 013).
    #[serde(with = "compat_code")]
    pub compat_mode: CompatMode,
    /// Whether the bottom panel is open; otherwise only its tabs show (feature 020).
    pub bottom_open: bool,
    /// Height of the open bottom panel, in points.
    pub bottom_height: f32,
}

/// The stored form of a compatibility mode: its code, or an empty text when none is set.
///
/// A name that is not known loads as [`CompatMode::NotSet`]. A failure would make
/// [`Settings::load`] drop every setting (spec 013, research R6).
mod compat_code {
    use rigelspice_core::sim::CompatMode;
    use serde::{Deserialize, Deserializer, Serializer};

    pub(super) fn serialize<S: Serializer>(
        mode: &CompatMode,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(mode.code().unwrap_or(""))
    }

    pub(super) fn deserialize<'de, D: Deserializer<'de>>(
        deserializer: D,
    ) -> Result<CompatMode, D::Error> {
        let code = String::deserialize(deserializer)?;
        Ok(CompatMode::from_code(&code).unwrap_or_default())
    }
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            ngspice_path: None,
            dock_side: DockSide::Top,
            plot_size: 320.0,
            plot_visible: false,
            theme: ThemeChoice::default(),
            compat_mode: CompatMode::default(),
            bottom_open: true,
            bottom_height: 200.0,
        }
    }
}

impl Settings {
    /// Loads settings from eframe storage, falling back to defaults.
    pub fn load(storage: Option<&dyn eframe::Storage>) -> Self {
        storage
            .and_then(|s| eframe::get_value(s, SETTINGS_KEY))
            .unwrap_or_default()
    }

    /// Writes settings to eframe storage.
    pub fn save(&self, storage: &mut dyn eframe::Storage) {
        eframe::set_value(storage, SETTINGS_KEY, self);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    #[derive(Default)]
    struct MemoryStorage(HashMap<String, String>);

    impl eframe::Storage for MemoryStorage {
        fn get_string(&self, key: &str) -> Option<String> {
            self.0.get(key).cloned()
        }
        fn set_string(&mut self, key: &str, value: String) {
            self.0.insert(key.to_owned(), value);
        }
        fn remove_string(&mut self, key: &str) {
            self.0.remove(key);
        }
        fn flush(&mut self) {}
    }

    #[test]
    fn defaults() {
        let s = Settings::default();
        assert_eq!(s.dock_side, DockSide::Top);
        assert_eq!(s.ngspice_path, None);
        assert_eq!(s.theme, ThemeChoice::System);
        assert_eq!(Settings::load(None), s);
    }

    #[test]
    fn settings_stored_without_a_theme_follow_the_system() {
        let mut storage = MemoryStorage::default();
        // As version 0.3.0 stored them.
        eframe::Storage::set_string(
            &mut storage,
            SETTINGS_KEY,
            "(ngspice_path:None,dock_side:Left,plot_size:300.0,plot_visible:true)".to_owned(),
        );
        let loaded = Settings::load(Some(&storage));
        assert_eq!(loaded.dock_side, DockSide::Left, "the rest is read");
        assert_eq!(loaded.theme, ThemeChoice::System);
    }

    #[test]
    fn settings_stored_without_a_bottom_panel_have_it_open() {
        // As version 0.5.1 stored them.
        let settings = loaded(
            "(ngspice_path:None,dock_side:Left,plot_size:320.0,plot_visible:false,theme:Light,\
             compat_mode:\"\")",
        );
        assert_eq!(settings.dock_side, DockSide::Left, "the rest is read");
        assert!(settings.bottom_open);
        assert_eq!(settings.bottom_height, 200.0);
    }

    #[test]
    fn each_choice_has_its_preference() {
        let preferences = ThemeChoice::ALL.map(ThemeChoice::preference);
        assert_eq!(
            preferences,
            [
                ThemePreference::System,
                ThemePreference::Dark,
                ThemePreference::Light
            ]
        );
    }

    #[test]
    fn persistence_across_restart() {
        let mut storage = MemoryStorage::default();
        let settings = Settings {
            ngspice_path: Some(PathBuf::from("/opt/ngspice/bin/ngspice")),
            dock_side: DockSide::Right,
            plot_size: 321.0,
            plot_visible: true,
            theme: ThemeChoice::Light,
            compat_mode: CompatMode::Spectre,
            bottom_open: false,
            bottom_height: 260.0,
        };
        settings.save(&mut storage);
        // A "restart": a fresh load from the same storage.
        assert_eq!(Settings::load(Some(&storage)), settings);
    }

    /// The settings loaded from this stored text.
    fn loaded(text: &str) -> Settings {
        let mut storage = MemoryStorage::default();
        eframe::Storage::set_string(&mut storage, SETTINGS_KEY, text.to_owned());
        Settings::load(Some(&storage))
    }

    /// Settings that differ from the defaults in what the tests below check.
    fn changed(compat_mode: CompatMode) -> Settings {
        Settings {
            ngspice_path: Some(PathBuf::from("/opt/ngspice/bin/ngspice")),
            dock_side: DockSide::Left,
            theme: ThemeChoice::Light,
            compat_mode,
            ..Settings::default()
        }
    }

    #[test]
    fn every_compatibility_mode_is_kept_as_its_code() {
        for mode in CompatMode::ALL {
            let mut storage = MemoryStorage::default();
            changed(mode).save(&mut storage);
            let text = &storage.0[SETTINGS_KEY];
            let code = mode.code().unwrap_or("");
            assert!(
                text.contains(&format!("compat_mode:\"{code}\"")),
                "{mode:?}: {text}"
            );
            assert_eq!(Settings::load(Some(&storage)), changed(mode), "{mode:?}");
        }
    }

    #[test]
    fn settings_stored_without_a_mode_have_none_and_keep_the_rest() {
        // As version 0.4.5 stored them.
        let settings = loaded(
            "(ngspice_path:Some(\"/opt/ngspice/bin/ngspice\"),dock_side:Left,plot_size:320.0,\
             plot_visible:false,theme:Light)",
        );
        assert_eq!(settings, changed(CompatMode::NotSet));
    }

    #[test]
    fn a_mode_that_is_not_known_is_none_and_loses_nothing_else() {
        for code in ["xyz", "", "eg"] {
            let settings = loaded(&format!(
                "(ngspice_path:Some(\"/opt/ngspice/bin/ngspice\"),dock_side:Left,\
                 plot_size:320.0,plot_visible:false,theme:Light,compat_mode:\"{code}\")",
            ));
            assert_eq!(settings, changed(CompatMode::NotSet), "{code:?}");
        }
    }
}
