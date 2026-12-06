use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Serialize, Deserialize)]
pub struct InstanceLoaderDto {
    pub kind: String,
    pub version: String,
}

#[derive(Debug, Serialize)]
pub struct InstanceDto {
    pub id: String,
    pub slug: String,
    pub name: String,
    pub tagline: String,
    pub description: String,
    pub logo_url: String,
    pub background_url: String,
    pub minecraft_version: String,
    pub loader: InstanceLoaderDto,
    pub modpack_version: String,
    pub mod_count: Option<i64>,
    pub java_version: i64,
    pub recommended_memory_mb: i64,
    pub download_size_bytes: i64,
    pub availability: String,
    pub has_manifest: bool,
}

#[derive(Debug, Deserialize)]
pub struct UpsertInstanceRequest {
    pub slug: String,
    pub name: String,
    pub tagline: Option<String>,
    pub description: Option<String>,
    pub logo_url: Option<String>,
    pub background_url: Option<String>,
    pub minecraft_version: String,
    pub loader: InstanceLoaderDto,
    pub modpack_version: Option<String>,
    pub mod_count: Option<i64>,
    pub java_version: Option<i64>,
    pub recommended_memory_mb: Option<i64>,
    pub download_size_bytes: Option<i64>,
    pub availability: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct PublishManifestRequest {
    /// Free-form manifest body; validated structurally on the launcher side
    /// against `InstanceManifest`. Kept as raw JSON here so the panel can
    /// evolve the file-list format without a backend migration each time.
    pub manifest: Value,
}

#[derive(Debug, Serialize)]
pub struct NewsDto {
    pub id: String,
    pub instance_id: Option<String>,
    pub title: String,
    pub excerpt: String,
    pub body: String,
    pub image_url: String,
    pub link: Option<String>,
    pub featured: bool,
    pub published_at: String,
}

#[derive(Debug, Deserialize)]
pub struct UpsertNewsRequest {
    pub instance_id: Option<String>,
    pub title: String,
    pub excerpt: Option<String>,
    pub body: Option<String>,
    pub image_url: Option<String>,
    pub link: Option<String>,
    pub featured: Option<bool>,
}

#[derive(Debug, Deserialize)]
pub struct RegisterRequest {
    pub username: String,
    pub password: String,
}

#[derive(Debug, Deserialize)]
pub struct LoginRequest {
    pub username: String,
    pub password: String,
}

#[derive(Debug, Serialize)]
pub struct TokenResponse {
    pub token: String,
    pub account_id: String,
}

#[derive(Debug, Deserialize)]
pub struct AdminLoginRequest {
    pub username: String,
    pub password: String,
}

#[derive(Debug, Deserialize)]
pub struct CreateEacAlertRequest {
    pub account_id: Option<String>,
    pub instance_id: String,
    pub kind: String,
    pub detail: Option<String>,
    pub file_path: Option<String>,
    pub result: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct EacAlertDto {
    pub id: String,
    pub account_id: Option<String>,
    pub instance_id: String,
    pub kind: String,
    pub detail: String,
    pub file_path: Option<String>,
    pub result: String,
    pub reviewed: bool,
    pub admin_notes: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Deserialize)]
pub struct ReviewEacAlertRequest {
    pub result: Option<String>,
    pub admin_notes: Option<String>,
}
