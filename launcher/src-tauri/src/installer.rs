use std::fs;
use std::io::Write;
use std::path::Path;

use futures_util::StreamExt;
use sha2::{Digest, Sha256};
use tauri::{AppHandle, Emitter};

use crate::models::{InstallPhase, InstallProgressEvent, InstanceManifest};
use crate::storage::AppDirs;

const MAX_RETRIES: u8 = 3;

fn emit(app: &AppHandle, event: InstallProgressEvent) {
    let _ = app.emit("install-progress", event);
}

pub fn sha256_file(path: &Path) -> Result<String, String> {
    let bytes = fs::read(path).map_err(|e| format!("no se pudo leer {path:?}: {e}"))?;
    let mut hasher = Sha256::new();
    hasher.update(&bytes);
    Ok(hex::encode(hasher.finalize()))
}

/// Downloads one file with retries, verifying its sha256 against the
/// manifest before accepting it (spec section 3/6/9: "verificar hashes").
async fn download_and_verify(
    client: &reqwest::Client,
    url: &str,
    dest: &Path,
    expected_sha256: &str,
    app: &AppHandle,
    instance_id: &str,
    total_bytes_so_far: &mut u64,
    total_bytes: u64,
) -> Result<(), String> {
    if let Some(parent) = dest.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }

    for attempt in 1..=MAX_RETRIES {
        let response = client
            .get(url)
            .send()
            .await
            .map_err(|e| format!("error de red descargando {url}: {e}"))?;

        if !response.status().is_success() {
            if attempt == MAX_RETRIES {
                return Err(format!("servidor respondio {} para {url}", response.status()));
            }
            continue;
        }

        let mut stream = response.bytes_stream();
        let mut file = fs::File::create(dest).map_err(|e| e.to_string())?;
        let mut written: u64 = 0;

        while let Some(chunk) = stream.next().await {
            let chunk = chunk.map_err(|e| format!("error leyendo stream: {e}"))?;
            file.write_all(&chunk).map_err(|e| e.to_string())?;
            written += chunk.len() as u64;

            emit(
                app,
                InstallProgressEvent {
                    instance_id: instance_id.to_string(),
                    phase: InstallPhase::Downloading,
                    progress: ((*total_bytes_so_far + written) as f32 / total_bytes.max(1) as f32) * 100.0,
                    downloaded_bytes: *total_bytes_so_far + written,
                    total_bytes,
                    message: None,
                },
            );
        }
        drop(file);

        let actual = sha256_file(dest)?;
        if actual.eq_ignore_ascii_case(expected_sha256) {
            *total_bytes_so_far += written;
            return Ok(());
        }

        if attempt == MAX_RETRIES {
            return Err(format!(
                "hash no coincide para {dest:?}: esperado {expected_sha256}, obtenido {actual}"
            ));
        }
    }

    Err(format!("no se pudo descargar {url} tras {MAX_RETRIES} intentos"))
}

/// Installs or updates an instance from its published manifest: downloads
/// every missing/changed file and verifies hashes before marking it ready.
pub async fn install_instance(
    app: AppHandle,
    dirs: &AppDirs,
    manifest: &InstanceManifest,
) -> Result<(), String> {
    let instance_id = &manifest.instance_id;
    let instance_dir = dirs.instance_dir(instance_id);
    fs::create_dir_all(&instance_dir).map_err(|e| e.to_string())?;

    emit(
        &app,
        InstallProgressEvent {
            instance_id: instance_id.clone(),
            phase: InstallPhase::Checking,
            progress: 0.0,
            downloaded_bytes: 0,
            total_bytes: manifest.files.iter().map(|f| f.size).sum(),
            message: Some("Comparando archivos locales con el manifiesto".into()),
        },
    );

    let total_bytes: u64 = manifest.files.iter().map(|f| f.size).sum();
    let mut downloaded_so_far: u64 = 0;

    let client = reqwest::Client::builder()
        .user_agent("EclipseClient/0.1")
        .build()
        .map_err(|e| e.to_string())?;

    for file in &manifest.files {
        let dest = instance_dir.join(&file.path);

        let needs_download = match (dest.exists(), sha256_file(&dest)) {
            (true, Ok(hash)) => !hash.eq_ignore_ascii_case(&file.sha256),
            _ => true,
        };

        if !needs_download {
            downloaded_so_far += file.size;
            continue;
        }

        download_and_verify(
            &client,
            &file.url,
            &dest,
            &file.sha256,
            &app,
            instance_id,
            &mut downloaded_so_far,
            total_bytes,
        )
        .await
        .map_err(|e| {
            emit(
                &app,
                InstallProgressEvent {
                    instance_id: instance_id.clone(),
                    phase: InstallPhase::Error,
                    progress: 0.0,
                    downloaded_bytes: downloaded_so_far,
                    total_bytes,
                    message: Some(e.clone()),
                },
            );
            e
        })?;
    }

    emit(
        &app,
        InstallProgressEvent {
            instance_id: instance_id.clone(),
            phase: InstallPhase::Done,
            progress: 100.0,
            downloaded_bytes: total_bytes,
            total_bytes,
            message: Some("Instalacion al dia".into()),
        },
    );

    Ok(())
}

/// Checks every file in the manifest against what's on disk without
/// downloading anything; used by "Reparar instalacion".
pub fn verify_instance(dirs: &AppDirs, manifest: &InstanceManifest) -> Vec<String> {
    let instance_dir = dirs.instance_dir(&manifest.instance_id);
    let mut problems = Vec::new();

    for file in &manifest.files {
        let path = instance_dir.join(&file.path);
        if !path.exists() {
            problems.push(format!("falta: {}", file.path));
            continue;
        }
        match sha256_file(&path) {
            Ok(hash) if hash.eq_ignore_ascii_case(&file.sha256) => {}
            Ok(_) => problems.push(format!("modificado: {}", file.path)),
            Err(e) => problems.push(format!("error leyendo {}: {e}", file.path)),
        }
    }

    problems
}
