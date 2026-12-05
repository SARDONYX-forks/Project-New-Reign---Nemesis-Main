//! GUI settings, stored as `nemesis_app.json` next to the executable.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

pub const PLATFORMS: [&str; 5] = ["win32", "amd64", "ps3", "ps4", "360"];

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModEntry {
    pub code: String,
    pub checked: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    /// Skyrim `Data` directory. Empty: detected from the executable path.
    pub data_dir: String,
    /// Output directory. Empty: the `Data` directory.
    pub stage_dir: String,
    /// Directory with `mods`, `behavior_templates`, `alternate_animations`.
    /// Empty: the directory of this executable.
    pub engine_dir: String,
    pub platform: String,
    pub width: f32,
    pub height: f32,
    /// Mod order (lowest priority first) and whether each mod is active.
    pub mods: Vec<ModEntry>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            data_dir: String::new(),
            stage_dir: String::new(),
            engine_dir: String::new(),
            platform: "win32".to_owned(),
            width: 900.0,
            height: 750.0,
            mods: Vec::new(),
        }
    }
}

pub fn exe_dir() -> PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(Path::to_path_buf))
        .unwrap_or_else(|| PathBuf::from("."))
}

impl Config {
    fn path() -> PathBuf {
        exe_dir().join("nemesis_app.json")
    }

    pub fn load() -> Self {
        let mut config: Self = std::fs::read_to_string(Self::path())
            .ok()
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default();

        if !PLATFORMS.contains(&config.platform.as_str()) {
            config.platform = Self::default().platform;
        }

        if config.data_dir.is_empty()
            && let Some(data_dir) = detect_data_dir(&exe_dir()) {
                config.data_dir = data_dir.to_string_lossy().into_owned();
            }

        config
    }

    pub fn save(&self) -> std::io::Result<()> {
        let text = serde_json::to_string_pretty(self).map_err(std::io::Error::other)?;
        std::fs::write(Self::path(), text)
    }

    pub fn engine_dir(&self) -> PathBuf {
        if self.engine_dir.is_empty() {
            exe_dir()
        } else {
            PathBuf::from(&self.engine_dir)
        }
    }
}

/// The nearest ancestor named `Data` (case-insensitive), as Nemesis is installed inside it.
fn detect_data_dir(start: &Path) -> Option<PathBuf> {
    start
        .ancestors()
        .find(|dir| dir.file_name().is_some_and(|name| name.eq_ignore_ascii_case("data")))
        .map(Path::to_path_buf)
}
