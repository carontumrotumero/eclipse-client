//! Talks to the Eclipse Studio backend (the axum API in `backend/`) to keep
//! the local instance list in sync: names, descriptions, versions and
//! whether a manifest has been published, without needing a new launcher
//! release for every content change (spec section 9/11).

use serde::Deserialize;

use crate::models::{Availability, InstanceMeta, InstanceStatus, Loader};

#[derive(Debug, Deserialize)]
pub struct BackendInstanceDto {
    id: String,
    slug: String,
    name: String,
    tagline: String,
    description: String,
    logo_url: String,
    background_url: String,
    minecraft_version: String,
    loader: Loader,
    modpack_version: String,
    mod_count: Option<i64>,
    java_version: i64,
    recommended_memory_mb: i64,
    download_size_bytes: i64,
    availability: Availability,
    has_manifest: bool,
}

pub async fn fetch_instances(client: &reqwest::Client, backend_url: &str) -> Result<Vec<BackendInstanceDto>, String> {
    let url = format!("{}/api/instances", backend_url.trim_end_matches('/'));
    client
        .get(&url)
        .send()
        .await
        .map_err(|e| format!("no se pudo contactar el backend ({url}): {e}"))?
        .json::<Vec<BackendInstanceDto>>()
        .await
        .map_err(|e| format!("respuesta invalida del backend: {e}"))
}

/// Merges fresh data from the backend into the locally persisted instance
/// list. Anything install-state related (which `status` an instance is in
/// right now) is kept from the local copy; everything else — content,
/// versions, availability, whether a manifest exists — comes from the
/// backend and overwrites the local value.
pub fn merge(local: &[InstanceMeta], backend_url: &str, fetched: Vec<BackendInstanceDto>) -> Vec<InstanceMeta> {
    fetched
        .into_iter()
        .map(|b| {
            let existing = local.iter().find(|i| i.slug == b.slug);

            let status = match b.availability {
                Availability::Active => {
                    let previously_installed = existing
                        .map(|e| matches!(e.status, InstanceStatus::UpToDate | InstanceStatus::UpdateAvailable))
                        .unwrap_or(false);
                    let version_changed =
                        existing.map(|e| e.modpack_version != b.modpack_version).unwrap_or(false);

                    match existing {
                        Some(_) if previously_installed && version_changed => InstanceStatus::UpdateAvailable,
                        Some(e) => e.status.clone(),
                        None => InstanceStatus::NotInstalled,
                    }
                }
                Availability::Maintenance => InstanceStatus::Maintenance,
                Availability::Suspended => InstanceStatus::Suspended,
            };

            let manifest_url = b
                .has_manifest
                .then(|| format!("{}/api/instances/{}/manifest", backend_url.trim_end_matches('/'), b.slug));

            InstanceMeta {
                id: b.id,
                slug: b.slug,
                name: b.name,
                tagline: b.tagline,
                description: b.description,
                logo_url: b.logo_url,
                background_url: b.background_url,
                minecraft_version: b.minecraft_version,
                loader: b.loader,
                modpack_version: b.modpack_version,
                mod_count: b.mod_count.map(|n| n.max(0) as u32),
                java_version: b.java_version.max(0) as u32,
                recommended_memory_mb: b.recommended_memory_mb.max(0) as u32,
                download_size_bytes: b.download_size_bytes.max(0) as u64,
                status,
                availability: b.availability,
                manifest_url,
            }
        })
        .collect()
}
