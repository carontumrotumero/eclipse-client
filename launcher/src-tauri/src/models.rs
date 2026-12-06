use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum LoaderKind {
    Vanilla,
    Fabric,
    Forge,
    Neoforge,
    Quilt,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Loader {
    pub kind: LoaderKind,
    pub version: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum InstanceStatus {
    UpToDate,
    UpdateAvailable,
    Downloading,
    Installing,
    Repairing,
    Error,
    NotInstalled,
    Suspended,
    Maintenance,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Availability {
    Active,
    Maintenance,
    Suspended,
}

/// Local record for an instance, persisted in `instances.json`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InstanceMeta {
    pub id: String,
    pub slug: String,
    pub name: String,
    pub tagline: String,
    pub description: String,
    pub logo_url: String,
    pub background_url: String,
    pub minecraft_version: String,
    pub loader: Loader,
    pub modpack_version: String,
    pub mod_count: Option<u32>,
    pub java_version: u32,
    pub recommended_memory_mb: u32,
    pub download_size_bytes: u64,
    pub status: InstanceStatus,
    pub availability: Availability,
    /// URL to this instance's signed manifest (section 3/6 of the spec).
    pub manifest_url: Option<String>,
}

/// A single file entry inside a published manifest.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ManifestFile {
    pub path: String,
    pub sha256: String,
    pub size: u64,
    pub url: String,
}

/// The signed manifest published for one instance (section 3/6/11).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InstanceManifest {
    pub instance_id: String,
    pub modpack_version: String,
    pub minecraft_version: String,
    pub loader: Loader,
    pub java_version: u32,
    pub recommended_memory_mb: u32,
    pub files: Vec<ManifestFile>,
    pub allowed_resource_packs: Option<Vec<String>>,
    pub forbidden_files: Option<Vec<String>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JavaInstallation {
    pub path: String,
    pub version: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct AppDirsDto {
    pub data_dir: String,
    pub cache_dir: String,
    pub config_dir: String,
    pub logs_dir: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum InstallPhase {
    Checking,
    Downloading,
    Verifying,
    Extracting,
    Done,
    Error,
}

#[derive(Debug, Clone, Serialize)]
pub struct InstallProgressEvent {
    pub instance_id: String,
    pub phase: InstallPhase,
    pub progress: f32,
    pub downloaded_bytes: u64,
    pub total_bytes: u64,
    pub message: Option<String>,
}
