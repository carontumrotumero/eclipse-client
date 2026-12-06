//! Turns a `ResolvedProfile` (see `mojang.rs`) into files on disk plus a
//! per-instance `launch.json`, ready for `java::launch_instance`.

use std::fs;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter};

use crate::models::{InstallPhase, InstallProgressEvent, Loader};
use crate::mojang::{self, ResolvedProfile};
use crate::storage::AppDirs;

#[derive(Debug, Serialize, Deserialize)]
pub struct LaunchConfig {
    pub main_class: String,
    pub classpath: Vec<String>,
    pub natives_dir: String,
    pub assets_dir: String,
    pub asset_index_id: String,
    pub game_args_template: Vec<String>,
    pub jvm_args_template: Vec<String>,
    pub mc_version: String,
    pub memory_mb: u32,
}

#[derive(Debug, Deserialize)]
struct AssetIndex {
    objects: std::collections::HashMap<String, AssetObject>,
}

#[derive(Debug, Deserialize)]
struct AssetObject {
    hash: String,
}

fn emit(app: &AppHandle, instance_id: &str, progress: f32, total: u64, done: u64, message: &str) {
    let _ = app.emit(
        "install-progress",
        InstallProgressEvent {
            instance_id: instance_id.to_string(),
            phase: InstallPhase::Downloading,
            progress,
            downloaded_bytes: done,
            total_bytes: total,
            message: Some(message.to_string()),
        },
    );
}

/// Downloads everything `ResolvedProfile` points at (client jar, libraries,
/// natives, asset index + objects) into shared, version-keyed cache dirs,
/// then writes the instance's `launch.json`.
pub async fn prepare_instance(
    app: &AppHandle,
    dirs: &AppDirs,
    instance_id: &str,
    mc_version: &str,
    loader: &Loader,
    memory_mb: u32,
) -> Result<(), String> {
    let client = reqwest::Client::builder()
        .user_agent("EclipseClient/0.1")
        .build()
        .map_err(|e| e.to_string())?;

    emit(app, instance_id, 0.0, 0, 0, "Resolviendo version de Minecraft");

    let forge_ctx = if matches!(loader.kind, crate::models::LoaderKind::Forge) {
        let java = crate::java::detect_java_installations()
            .into_iter()
            .next()
            .ok_or_else(|| {
                "se necesita una instalacion de Java para preparar una instancia Forge y no se encontro ninguna".to_string()
            })?;
        Some((dirs.cache_dir.clone(), java.path))
    } else {
        None
    };
    let forge_ref = forge_ctx
        .as_ref()
        .map(|(cache_dir, java_path)| mojang::ForgeContext { cache_dir, java_path });

    let profile: ResolvedProfile = mojang::resolve_profile(&client, mc_version, loader, forge_ref).await?;

    let libraries_dir = dirs.cache_dir.join("libraries");
    let versions_dir = dirs.cache_dir.join("versions").join(mc_version);
    let natives_dir = dirs.cache_dir.join("natives").join(mc_version);
    let assets_dir = dirs.cache_dir.join("assets");
    fs::create_dir_all(&natives_dir).map_err(|e| e.to_string())?;

    let client_jar_path = versions_dir.join(format!("{mc_version}.jar"));
    mojang::ensure_file(
        &client,
        &profile.client_jar.url,
        &client_jar_path,
        profile.client_jar.sha1.as_deref(),
    )
    .await?;

    let total_libs = profile.libraries.len() as u64;
    let mut classpath: Vec<String> = vec![client_jar_path.display().to_string()];

    for (i, lib) in profile.libraries.iter().enumerate() {
        emit(
            app,
            instance_id,
            (i as f32 / total_libs.max(1) as f32) * 60.0,
            total_libs,
            i as u64,
            &format!("Descargando libreria {}/{}", i + 1, total_libs),
        );

        let dest = libraries_dir.join(&lib.rel_path);
        mojang::ensure_file(&client, &lib.url, &dest, lib.sha1.as_deref()).await?;

        if lib.is_native {
            mojang::extract_native_jar(&dest, &natives_dir)?;
        } else {
            classpath.push(dest.display().to_string());
        }
    }

    emit(app, instance_id, 65.0, 0, 0, "Descargando indice de assets");
    let index_dest = assets_dir.join("indexes").join(format!("{}.json", profile.asset_index_id));
    mojang::ensure_file(&client, &profile.asset_index_url, &index_dest, None).await?;

    let index_raw = fs::read_to_string(&index_dest).map_err(|e| e.to_string())?;
    let index: AssetIndex = serde_json::from_str(&index_raw).map_err(|e| e.to_string())?;

    let total_assets = index.objects.len() as u64;
    for (i, (_name, obj)) in index.objects.iter().enumerate() {
        if i % 25 == 0 {
            emit(
                app,
                instance_id,
                70.0 + (i as f32 / total_assets.max(1) as f32) * 30.0,
                total_assets,
                i as u64,
                &format!("Descargando assets {}/{}", i, total_assets),
            );
        }
        let rel = mojang::asset_object_rel_path(&obj.hash);
        let dest = assets_dir.join("objects").join(&rel);
        let url = format!(
            "https://resources.download.minecraft.net/{}/{}",
            &obj.hash[0..2],
            obj.hash
        );
        mojang::ensure_file(&client, &url, &dest, Some(&obj.hash)).await?;
    }

    let launch_config = LaunchConfig {
        main_class: profile.main_class,
        classpath,
        natives_dir: natives_dir.display().to_string(),
        assets_dir: assets_dir.display().to_string(),
        asset_index_id: profile.asset_index_id,
        game_args_template: profile.game_args,
        jvm_args_template: profile.jvm_args,
        mc_version: mc_version.to_string(),
        memory_mb,
    };

    let instance_dir = dirs.instance_dir(instance_id);
    fs::create_dir_all(&instance_dir).map_err(|e| e.to_string())?;
    let launch_json_path: PathBuf = instance_dir.join("launch.json");
    fs::write(&launch_json_path, serde_json::to_string_pretty(&launch_config).map_err(|e| e.to_string())?)
        .map_err(|e| e.to_string())?;

    emit(app, instance_id, 100.0, 0, 0, "Version lista para jugar");
    Ok(())
}
