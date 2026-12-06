use std::fs;

use serde::{Deserialize, Serialize};

use crate::storage::AppDirs;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Settings {
    /// Base URL of the Eclipse Studio backend (panel API). Instances,
    /// news and manifests are fetched from here.
    pub backend_url: String,
    pub music_muted: bool,
    pub videos_enabled: bool,
    pub volume: f32,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            backend_url: "http://localhost:8787".to_string(),
            music_muted: false,
            videos_enabled: true,
            volume: 0.4,
        }
    }
}

fn settings_path(dirs: &AppDirs) -> std::path::PathBuf {
    dirs.config_dir.join("settings.json")
}

pub fn load(dirs: &AppDirs) -> Settings {
    let path = settings_path(dirs);
    match fs::read_to_string(&path) {
        Ok(raw) => serde_json::from_str(&raw).unwrap_or_default(),
        Err(_) => Settings::default(),
    }
}

pub fn save(dirs: &AppDirs, settings: &Settings) -> Result<(), String> {
    let path = settings_path(dirs);
    let raw = serde_json::to_string_pretty(settings).map_err(|e| e.to_string())?;
    fs::write(&path, raw).map_err(|e| e.to_string())
}
