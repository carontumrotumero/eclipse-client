use std::fs;
use std::sync::Mutex;

use serde::Deserialize;
use tauri::{AppHandle, State};

use crate::backend_client;
use crate::installer;
use crate::java;
use crate::models::{AppDirsDto, InstanceManifest, InstanceMeta, InstanceStatus, JavaInstallation};
use crate::settings::{self, Settings};
use crate::storage::{self, AppDirs};

pub struct AppState {
    pub dirs: Mutex<AppDirs>,
}

#[tauri::command]
pub fn get_app_dirs(state: State<AppState>) -> AppDirsDto {
    state.dirs.lock().unwrap().to_dto()
}

#[tauri::command]
pub fn list_instances(state: State<AppState>) -> Result<Vec<InstanceMeta>, String> {
    let dirs = state.dirs.lock().unwrap();
    storage::load_instances(&dirs)
}

#[tauri::command]
pub fn detect_java() -> Vec<JavaInstallation> {
    java::detect_java_installations()
}

#[tauri::command]
pub fn get_settings(state: State<AppState>) -> Settings {
    settings::load(&state.dirs.lock().unwrap())
}

#[tauri::command]
pub fn update_settings(state: State<AppState>, settings: Settings) -> Result<Settings, String> {
    let dirs = state.dirs.lock().unwrap();
    settings::save(&dirs, &settings)?;
    Ok(settings)
}

/// Refreshes the local instance list from the backend (names, versions,
/// availability, whether a manifest is published) and persists the merge.
/// Install-lifecycle state (`status`) for instances already known locally
/// is preserved; see `backend_client::merge`.
#[tauri::command]
pub async fn sync_instances(state: State<'_, AppState>) -> Result<Vec<InstanceMeta>, String> {
    let dirs = state.dirs.lock().unwrap().clone();
    let backend_url = settings::load(&dirs).backend_url;

    let client = reqwest::Client::builder()
        .user_agent("EclipseClient/0.1")
        .timeout(std::time::Duration::from_secs(10))
        .build()
        .map_err(|e| e.to_string())?;

    let local = storage::load_instances(&dirs)?;
    let fetched = backend_client::fetch_instances(&client, &backend_url).await?;
    let merged = backend_client::merge(&local, &backend_url, fetched);
    storage::save_instances(&dirs, &merged)?;
    Ok(merged)
}

/// Fetches a manifest by URL. Instances with no `manifest_url` configured
/// yet (no backend wired) fail loudly instead of pretending to install.
async fn fetch_manifest(url: &str) -> Result<InstanceManifest, String> {
    let resp = reqwest::get(url)
        .await
        .map_err(|e| format!("no se pudo contactar el servidor de manifiestos: {e}"))?;
    if !resp.status().is_success() {
        return Err(format!("el servidor respondio {} al pedir el manifiesto", resp.status()));
    }
    resp.json::<InstanceManifest>()
        .await
        .map_err(|e| format!("manifiesto invalido: {e}"))
}

#[tauri::command]
pub async fn start_install(app: AppHandle, state: State<'_, AppState>, instance_id: String) -> Result<(), String> {
    let dirs = state.dirs.lock().unwrap().clone();
    let mut instances = storage::load_instances(&dirs)?;
    let meta = instances
        .iter_mut()
        .find(|i| i.id == instance_id)
        .ok_or_else(|| format!("instancia desconocida: {instance_id}"))?;

    let manifest_url = meta
        .manifest_url
        .clone()
        .ok_or_else(|| "esta instancia aun no tiene un manifiesto publicado".to_string())?;

    meta.status = InstanceStatus::Installing;
    storage::save_instances(&dirs, &instances)?;

    let manifest = fetch_manifest(&manifest_url).await?;
    let result = installer::install_instance(app, &dirs, &manifest).await;

    let mut instances = storage::load_instances(&dirs)?;
    if let Some(meta) = instances.iter_mut().find(|i| i.id == instance_id) {
        meta.status = if result.is_ok() { InstanceStatus::UpToDate } else { InstanceStatus::Error };
        meta.modpack_version = manifest.modpack_version.clone();
    }
    storage::save_instances(&dirs, &instances)?;

    result
}

#[tauri::command]
pub async fn start_repair(app: AppHandle, state: State<'_, AppState>, instance_id: String) -> Result<Vec<String>, String> {
    let dirs = state.dirs.lock().unwrap().clone();
    let instances = storage::load_instances(&dirs)?;
    let meta = instances
        .iter()
        .find(|i| i.id == instance_id)
        .ok_or_else(|| format!("instancia desconocida: {instance_id}"))?;

    let manifest_url = meta
        .manifest_url
        .clone()
        .ok_or_else(|| "esta instancia aun no tiene un manifiesto publicado".to_string())?;

    let manifest = fetch_manifest(&manifest_url).await?;
    let problems = installer::verify_instance(&dirs, &manifest);

    if !problems.is_empty() {
        installer::install_instance(app, &dirs, &manifest).await?;
    }

    Ok(problems)
}

#[derive(Debug, Deserialize)]
pub struct LaunchRequest {
    pub instance_id: String,
    pub java_path: String,
    /// Non-premium (offline) username to play as; ignored once premium
    /// accounts are wired in. Defaults to "Jugador" if empty.
    pub username: Option<String>,
}

/// Downloads/verifies everything the resolved Minecraft+loader version
/// needs and writes the instance's `launch.json`. Must run at least once
/// (and again after an update) before `launch_instance` can succeed.
#[tauri::command]
pub async fn prepare_launch(app: AppHandle, state: State<'_, AppState>, instance_id: String) -> Result<(), String> {
    let dirs = state.dirs.lock().unwrap().clone();
    let instances = storage::load_instances(&dirs)?;
    let meta = instances
        .iter()
        .find(|i| i.id == instance_id)
        .ok_or_else(|| format!("instancia desconocida: {instance_id}"))?;

    crate::prepare::prepare_instance(
        &app,
        &dirs,
        &instance_id,
        &meta.minecraft_version,
        &meta.loader,
        meta.recommended_memory_mb,
    )
    .await
}

/// Launch reads the per-instance `launch.json` written by `prepare_launch`;
/// until that has run it fails with a clear message rather than faking
/// success.
#[tauri::command]
pub fn launch_instance(state: State<AppState>, req: LaunchRequest) -> Result<u32, String> {
    let dirs = state.dirs.lock().unwrap();
    let instance_dir = dirs.instance_dir(&req.instance_id);
    let launch_cfg_path = instance_dir.join("launch.json");

    if !launch_cfg_path.exists() {
        return Err(
            "esta instancia todavia no esta lista para jugar: ejecuta prepare_launch (instalar/actualizar) primero".into(),
        );
    }

    let raw = fs::read_to_string(&launch_cfg_path).map_err(|e| e.to_string())?;
    let cfg: crate::prepare::LaunchConfig = serde_json::from_str(&raw).map_err(|e| e.to_string())?;

    fs::create_dir_all(&instance_dir).map_err(|e| e.to_string())?;

    let username = req.username.filter(|u| !u.trim().is_empty()).unwrap_or_else(|| "Jugador".to_string());
    let uuid = crate::mojang::offline_uuid(&username);
    let classpath = cfg.classpath.join(crate::mojang::classpath_separator());

    let substitute = |token: &str| -> String {
        match token {
            "${auth_player_name}" => username.clone(),
            "${auth_uuid}" => uuid.clone(),
            "${auth_access_token}" => "0".to_string(),
            "${auth_xuid}" => "0".to_string(),
            "${user_type}" => "legacy".to_string(),
            "${version_name}" => cfg.mc_version.clone(),
            "${version_type}" => "release".to_string(),
            "${game_directory}" => instance_dir.display().to_string(),
            "${assets_root}" => cfg.assets_dir.clone(),
            "${game_assets}" => cfg.assets_dir.clone(),
            "${assets_index_name}" => cfg.asset_index_id.clone(),
            "${natives_directory}" => cfg.natives_dir.clone(),
            "${launcher_name}" => "EclipseClient".to_string(),
            "${launcher_version}" => env!("CARGO_PKG_VERSION").to_string(),
            "${classpath}" => classpath.clone(),
            "${clientid}" => "-".to_string(),
            other => other.to_string(),
        }
    };

    let jvm_args: Vec<String> = cfg.jvm_args_template.iter().map(|a| substitute(a)).collect();
    let game_args: Vec<String> = cfg.game_args_template.iter().map(|a| substitute(a)).collect();

    java::launch_instance(java::LaunchOptions {
        java_path: &req.java_path,
        working_dir: &instance_dir,
        memory_mb: cfg.memory_mb,
        main_class: &cfg.main_class,
        classpath: &classpath,
        jvm_args: &jvm_args,
        game_args: &game_args,
    })
}

#[tauri::command]
pub fn clear_cache(state: State<AppState>) -> Result<(), String> {
    let dirs = state.dirs.lock().unwrap();
    if dirs.cache_dir.exists() {
        fs::remove_dir_all(&dirs.cache_dir).map_err(|e| e.to_string())?;
    }
    fs::create_dir_all(&dirs.cache_dir).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn open_logs_dir(app: AppHandle, state: State<AppState>) -> Result<(), String> {
    let path = state.dirs.lock().unwrap().logs_dir.clone();
    tauri_plugin_opener::open_path(path.display().to_string(), None::<String>).map_err(|e| e.to_string())?;
    let _ = app;
    Ok(())
}
