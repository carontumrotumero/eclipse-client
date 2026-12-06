use std::fs;
use std::path::PathBuf;

use tauri::{AppHandle, Manager};

use crate::models::{AppDirsDto, InstanceMeta};

/// Per-instance and per-kind directories, kept out of the launcher's own
/// install folder and organized by user/instance (spec section 6).
#[derive(Clone)]
pub struct AppDirs {
    /// Downloaded instance files (mods, configs, worlds), one subfolder per instance.
    pub data_dir: PathBuf,
    /// Disposable: can be wiped without touching configs or saves.
    pub cache_dir: PathBuf,
    /// Launcher-level configuration (instances.json, settings.json).
    pub config_dir: PathBuf,
    /// Launcher and per-instance logs.
    pub logs_dir: PathBuf,
}

impl AppDirs {
    pub fn resolve(app: &AppHandle) -> Result<Self, String> {
        let base = app
            .path()
            .app_data_dir()
            .map_err(|e| format!("no se pudo resolver app_data_dir: {e}"))?;

        let dirs = Self {
            data_dir: base.join("instances"),
            cache_dir: base.join("cache"),
            config_dir: base.join("config"),
            logs_dir: base.join("logs"),
        };
        dirs.ensure_all()?;
        Ok(dirs)
    }

    fn ensure_all(&self) -> Result<(), String> {
        for dir in [&self.data_dir, &self.cache_dir, &self.config_dir, &self.logs_dir] {
            fs::create_dir_all(dir).map_err(|e| format!("no se pudo crear {dir:?}: {e}"))?;
        }
        Ok(())
    }

    pub fn instance_dir(&self, instance_id: &str) -> PathBuf {
        self.data_dir.join(instance_id)
    }

    #[allow(dead_code)]
    pub fn instance_cache_dir(&self, instance_id: &str) -> PathBuf {
        self.cache_dir.join(instance_id)
    }

    /// Mods are kept inside the cache area (not the obvious install folder),
    /// matching "mover la carpeta mods a cache" from the spec.
    #[allow(dead_code)]
    pub fn instance_mods_dir(&self, instance_id: &str) -> PathBuf {
        self.instance_cache_dir(instance_id).join("mods")
    }

    pub fn instances_manifest_path(&self) -> PathBuf {
        self.config_dir.join("instances.json")
    }

    pub fn to_dto(&self) -> AppDirsDto {
        AppDirsDto {
            data_dir: self.data_dir.display().to_string(),
            cache_dir: self.cache_dir.display().to_string(),
            config_dir: self.config_dir.display().to_string(),
            logs_dir: self.logs_dir.display().to_string(),
        }
    }
}

/// Reads `instances.json`, seeding it with sane defaults on first run.
pub fn load_instances(dirs: &AppDirs) -> Result<Vec<InstanceMeta>, String> {
    let path = dirs.instances_manifest_path();
    if !path.exists() {
        let seeded = crate::seed::default_instances();
        save_instances(dirs, &seeded)?;
        return Ok(seeded);
    }

    let raw = fs::read_to_string(&path).map_err(|e| format!("no se pudo leer instances.json: {e}"))?;
    serde_json::from_str(&raw).map_err(|e| format!("instances.json invalido: {e}"))
}

pub fn save_instances(dirs: &AppDirs, instances: &[InstanceMeta]) -> Result<(), String> {
    let path = dirs.instances_manifest_path();
    let raw = serde_json::to_string_pretty(instances)
        .map_err(|e| format!("no se pudo serializar instances.json: {e}"))?;
    fs::write(&path, raw).map_err(|e| format!("no se pudo escribir instances.json: {e}"))
}
