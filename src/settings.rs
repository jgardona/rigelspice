//! Application settings persisted between sessions (FR-034a, FR-041).

use std::path::PathBuf;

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
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            ngspice_path: None,
            dock_side: DockSide::Top,
            plot_size: 320.0,
            plot_visible: false,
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
        assert_eq!(Settings::load(None), s);
    }

    #[test]
    fn persistence_across_restart() {
        let mut storage = MemoryStorage::default();
        let settings = Settings {
            ngspice_path: Some(PathBuf::from("/opt/ngspice/bin/ngspice")),
            dock_side: DockSide::Right,
            plot_size: 321.0,
            plot_visible: true,
        };
        settings.save(&mut storage);
        // A "restart": a fresh load from the same storage.
        assert_eq!(Settings::load(Some(&storage)), settings);
    }
}
