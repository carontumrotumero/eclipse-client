//! Resolves a Minecraft + loader combination into a concrete, launchable
//! profile: which libraries, which client jar, which assets, which main
//! class and which JVM/game arguments. Vanilla and Fabric are fully
//! implemented; Forge/NeoForge/Quilt are left as a documented gap (spec
//! section 3 allows each instance to declare its own loader, but Forge's
//! installer-based flow needs more plumbing than fits here).

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use serde::Deserialize;

use crate::models::{Loader, LoaderKind};

const MANIFEST_URL: &str = "https://piston-meta.mojang.com/mc/game/version_manifest_v2.json";

#[derive(Debug, Deserialize)]
struct VersionManifestRoot {
    versions: Vec<VersionManifestEntry>,
}

#[derive(Debug, Deserialize)]
struct VersionManifestEntry {
    id: String,
    url: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ArtifactDownload {
    #[serde(default)]
    pub path: Option<String>,
    pub url: String,
    #[serde(default)]
    pub sha1: Option<String>,
    #[serde(default)]
    pub size: Option<u64>,
}

#[derive(Debug, Clone, Deserialize)]
struct LibDownloads {
    #[serde(default)]
    artifact: Option<ArtifactDownload>,
    #[serde(default)]
    classifiers: Option<HashMap<String, ArtifactDownload>>,
}

#[derive(Debug, Clone, Deserialize)]
struct OsRule {
    #[serde(default)]
    name: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
struct RuleEntry {
    action: String,
    #[serde(default)]
    os: Option<OsRule>,
    #[serde(default)]
    features: Option<serde_json::Value>,
}

fn rules_allow(rules: &Option<Vec<RuleEntry>>) -> bool {
    let current_os = current_os_name();
    let Some(rules) = rules else { return true };

    let mut allowed = false;
    for rule in rules {
        if rule.features.is_some() {
            // Feature-gated entries (demo mode, custom resolution, quick
            // play, ...) aren't supported yet; never let them flip a rule on.
            continue;
        }
        let matches = match &rule.os {
            Some(os) => os.name.as_deref().map(|n| n == current_os).unwrap_or(true),
            None => true,
        };
        if matches {
            allowed = rule.action == "allow";
        }
    }
    allowed
}

fn current_os_name() -> &'static str {
    if cfg!(target_os = "windows") {
        "windows"
    } else if cfg!(target_os = "macos") {
        "osx"
    } else {
        "linux"
    }
}

#[derive(Debug, Clone, Deserialize)]
struct LibraryEntry {
    name: String,
    #[serde(default)]
    url: Option<String>,
    #[serde(default)]
    downloads: Option<LibDownloads>,
    #[serde(default)]
    rules: Option<Vec<RuleEntry>>,
    #[serde(default)]
    natives: Option<HashMap<String, String>>,
}

#[derive(Debug, Clone, Deserialize)]
struct AssetIndexRef {
    id: String,
    url: String,
    #[allow(dead_code)]
    #[serde(default)]
    sha1: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
struct DownloadsSection {
    client: ArtifactDownload,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(untagged)]
enum StringOrList {
    One(String),
    Many(Vec<String>),
}

impl StringOrList {
    fn into_vec(self) -> Vec<String> {
        match self {
            StringOrList::One(s) => vec![s],
            StringOrList::Many(v) => v,
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(untagged)]
enum ArgValue {
    Plain(String),
    Conditional { rules: Vec<RuleEntry>, value: StringOrList },
}

fn flatten_args(values: Vec<ArgValue>) -> Vec<String> {
    let mut out = Vec::new();
    for v in values {
        match v {
            ArgValue::Plain(s) => out.push(s),
            ArgValue::Conditional { rules, value } => {
                if rules_allow(&Some(rules)) {
                    out.extend(value.into_vec());
                }
            }
        }
    }
    out
}

#[derive(Debug, Clone, Deserialize, Default)]
struct ArgumentsSection {
    #[serde(default)]
    game: Vec<ArgValue>,
    #[serde(default)]
    jvm: Vec<ArgValue>,
}

#[derive(Debug, Clone, Deserialize)]
struct VersionJson {
    #[serde(rename = "mainClass")]
    main_class: String,
    #[serde(default)]
    arguments: Option<ArgumentsSection>,
    #[serde(default, rename = "minecraftArguments")]
    minecraft_arguments: Option<String>,
    #[serde(default)]
    libraries: Vec<LibraryEntry>,
    #[serde(default, rename = "assetIndex")]
    asset_index: Option<AssetIndexRef>,
    #[serde(default)]
    downloads: Option<DownloadsSection>,
}

/// Everything needed to launch, with OS rules already applied and Fabric
/// (if any) already merged on top of vanilla.
#[derive(Debug, Clone)]
pub struct ResolvedProfile {
    pub main_class: String,
    pub game_args: Vec<String>,
    pub jvm_args: Vec<String>,
    pub libraries: Vec<ResolvedLibrary>,
    pub client_jar: ArtifactDownload,
    pub asset_index_id: String,
    pub asset_index_url: String,
}

#[derive(Debug, Clone)]
pub struct ResolvedLibrary {
    /// Path relative to a shared `libraries/` cache dir, Maven-layout style.
    pub rel_path: String,
    pub url: String,
    pub sha1: Option<String>,
    pub is_native: bool,
}

fn maven_rel_path(coord: &str, classifier: Option<&str>, extension: &str) -> Option<String> {
    let parts: Vec<&str> = coord.split(':').collect();
    let (group, artifact, version) = match parts.as_slice() {
        [g, a, v] => (*g, *a, *v),
        [g, a, v, _] => (*g, *a, *v),
        _ => return None,
    };
    let group_path = group.replace('.', "/");
    let file = match classifier {
        Some(c) => format!("{artifact}-{version}-{c}.{extension}"),
        None => format!("{artifact}-{version}.{extension}"),
    };
    Some(format!("{group_path}/{artifact}/{version}/{file}"))
}

async fn fetch_json<T: for<'de> Deserialize<'de>>(client: &reqwest::Client, url: &str) -> Result<T, String> {
    client
        .get(url)
        .send()
        .await
        .map_err(|e| format!("no se pudo contactar {url}: {e}"))?
        .json::<T>()
        .await
        .map_err(|e| format!("respuesta invalida de {url}: {e}"))
}

async fn fetch_version_json(client: &reqwest::Client, mc_version: &str) -> Result<VersionJson, String> {
    let manifest: VersionManifestRoot = fetch_json(client, MANIFEST_URL).await?;
    let entry = manifest
        .versions
        .iter()
        .find(|v| v.id == mc_version)
        .ok_or_else(|| format!("version de Minecraft desconocida: {mc_version}"))?;
    fetch_json(client, &entry.url).await
}

fn resolve_libraries(entries: &[LibraryEntry]) -> Vec<ResolvedLibrary> {
    let mut out = Vec::new();
    let classifier_key = match current_os_name() {
        "windows" => "natives-windows",
        "osx" => "natives-macos",
        _ => "natives-linux",
    };

    for lib in entries {
        if !rules_allow(&lib.rules) {
            continue;
        }

        if let Some(downloads) = &lib.downloads {
            if let Some(artifact) = &downloads.artifact {
                if let Some(path) = &artifact.path {
                    out.push(ResolvedLibrary {
                        rel_path: path.clone(),
                        url: artifact.url.clone(),
                        sha1: artifact.sha1.clone(),
                        is_native: false,
                    });
                }
            }
            if let (Some(classifiers), Some(native_map)) = (&downloads.classifiers, &lib.natives) {
                let os_key = native_map.get(current_os_name()).map(|s| s.replace("${arch}", "64"));
                if let Some(key) = os_key {
                    if let Some(artifact) = classifiers.get(&key) {
                        if let Some(path) = &artifact.path {
                            out.push(ResolvedLibrary {
                                rel_path: path.clone(),
                                url: artifact.url.clone(),
                                sha1: artifact.sha1.clone(),
                                is_native: true,
                            });
                        }
                    }
                }
            }
            continue;
        }

        // Maven-style entry (typical of Fabric's loader profile): only a
        // `name` + repository base `url`, no explicit per-artifact hashes.
        if let Some(base_url) = &lib.url {
            if let Some(rel_path) = maven_rel_path(&lib.name, None, "jar") {
                let url = format!("{}/{rel_path}", base_url.trim_end_matches('/'));
                out.push(ResolvedLibrary { rel_path, url, sha1: None, is_native: false });
            }
        } else if lib.natives.is_some() {
            // Native-only maven entry with an explicit classifier suffix in `name`.
            if let Some(classifier) = native_map_classifier(lib, classifier_key) {
                if let Some(rel_path) = maven_rel_path(&lib.name, Some(&classifier), "jar") {
                    let url = format!("https://libraries.minecraft.net/{rel_path}");
                    out.push(ResolvedLibrary { rel_path, url, sha1: None, is_native: true });
                }
            }
        }
    }

    out
}

fn native_map_classifier(lib: &LibraryEntry, _classifier_key: &str) -> Option<String> {
    lib.natives.as_ref()?.get(current_os_name()).map(|s| s.replace("${arch}", "64"))
}

async fn fetch_fabric_profile(
    client: &reqwest::Client,
    mc_version: &str,
    loader_version: &str,
) -> Result<serde_json::Value, String> {
    let url = format!("https://meta.fabricmc.net/v2/versions/loader/{mc_version}/{loader_version}/profile/json");
    fetch_json(client, &url).await
}

/// Context only Forge needs: a real `--installClient` run of the official
/// installer, which has to write into the same shared cache that
/// `resolve_libraries`/`ensure_file` already read from.
pub struct ForgeContext<'a> {
    pub cache_dir: &'a Path,
    pub java_path: &'a str,
}

pub async fn resolve_profile(
    client: &reqwest::Client,
    mc_version: &str,
    loader: &Loader,
    forge_ctx: Option<ForgeContext<'_>>,
) -> Result<ResolvedProfile, String> {
    let vanilla = fetch_version_json(client, mc_version).await?;

    let (main_class, game_args, jvm_args, extra_libraries) = match loader.kind {
        LoaderKind::Vanilla => (
            vanilla.main_class.clone(),
            vanilla_game_args(&vanilla),
            vanilla_jvm_args(&vanilla),
            Vec::new(),
        ),
        LoaderKind::Fabric => {
            let profile = fetch_fabric_profile(client, mc_version, &loader.version).await?;
            let main_class = profile
                .get("mainClass")
                .and_then(|v| v.as_str())
                .ok_or("perfil de Fabric sin mainClass")?
                .to_string();

            let fabric_libs: Vec<LibraryEntry> = profile
                .get("libraries")
                .cloned()
                .map(serde_json::from_value)
                .transpose()
                .map_err(|e| format!("librerias de Fabric invalidas: {e}"))?
                .unwrap_or_default();

            let fabric_game_args: Vec<String> = profile
                .get("arguments")
                .and_then(|a| a.get("game"))
                .cloned()
                .map(serde_json::from_value::<Vec<ArgValue>>)
                .transpose()
                .map_err(|e| e.to_string())?
                .map(flatten_args)
                .unwrap_or_else(|| vanilla_game_args(&vanilla));

            (main_class, fabric_game_args, vanilla_jvm_args(&vanilla), fabric_libs)
        }
        LoaderKind::Forge => {
            let ctx = forge_ctx.ok_or_else(|| {
                "preparar una instancia Forge requiere Java instalado (para correr el instalador oficial)".to_string()
            })?;
            resolve_forge(client, &ctx, mc_version, &loader.version, &vanilla).await?
        }
        ref other => {
            return Err(format!(
                "loader no soportado todavia por el resolver: {other:?} (solo vanilla, fabric y forge por ahora)"
            ))
        }
    };

    let mut libraries = resolve_libraries(&vanilla.libraries);
    libraries.extend(resolve_libraries(&extra_libraries));

    let client_jar = vanilla
        .downloads
        .as_ref()
        .map(|d| d.client.clone())
        .ok_or("la version vanilla no tiene downloads.client")?;
    let asset_index = vanilla
        .asset_index
        .as_ref()
        .ok_or("la version vanilla no tiene assetIndex")?;

    Ok(ResolvedProfile {
        main_class,
        game_args,
        jvm_args,
        libraries,
        client_jar,
        asset_index_id: asset_index.id.clone(),
        asset_index_url: asset_index.url.clone(),
    })
}

/// Shells out to the official Forge installer in headless mode
/// (`--installClient`), pointed at our own shared cache so the jars it
/// writes (patched client, install-time libraries, the merged
/// `version.json`) land exactly where `resolve_libraries`/`ensure_file`
/// expect them — meaning the rest of the pipeline needs no Forge-specific
/// download or binpatch logic of its own; the official installer already
/// did all of that.
async fn resolve_forge(
    client: &reqwest::Client,
    ctx: &ForgeContext<'_>,
    mc_version: &str,
    forge_version: &str,
    vanilla: &VersionJson,
) -> Result<(String, Vec<String>, Vec<String>, Vec<LibraryEntry>), String> {
    let combined = format!("{mc_version}-{forge_version}");
    let installer_url = format!(
        "https://maven.minecraftforge.net/net/minecraftforge/forge/{combined}/forge-{combined}-installer.jar"
    );
    let installer_path = ctx.cache_dir.join("forge_installers").join(format!("{combined}-installer.jar"));
    ensure_file(client, &installer_url, &installer_path, None).await?;

    let versions_dir = ctx.cache_dir.join("versions");
    std::fs::create_dir_all(&versions_dir).map_err(|e| e.to_string())?;
    let before = list_version_dirs(&versions_dir)?;

    let java_path = ctx.java_path.to_string();
    let installer_path_owned = installer_path.clone();
    let root = ctx.cache_dir.to_path_buf();

    let output = tokio::task::spawn_blocking(move || {
        std::process::Command::new(&java_path)
            .arg("-jar")
            .arg(&installer_path_owned)
            .arg("--installClient")
            .arg(&root)
            .output()
    })
    .await
    .map_err(|e| format!("no se pudo correr el instalador de Forge: {e}"))?
    .map_err(|e| format!("no se pudo lanzar Java para el instalador de Forge: {e}"))?;

    if !output.status.success() {
        return Err(format!(
            "el instalador de Forge termino con error (codigo {:?}):\n{}",
            output.status.code(),
            String::from_utf8_lossy(&output.stderr)
        ));
    }

    let after = list_version_dirs(&versions_dir)?;
    let new_id = after
        .into_iter()
        .find(|id| !before.contains(id) && id != mc_version)
        .ok_or_else(|| {
            format!(
                "el instalador de Forge no genero una version nueva en {versions_dir:?} (salida: {})",
                String::from_utf8_lossy(&output.stdout)
            )
        })?;

    let json_path = versions_dir.join(&new_id).join(format!("{new_id}.json"));
    let raw = std::fs::read_to_string(&json_path)
        .map_err(|e| format!("no se encontro el version.json generado por Forge ({json_path:?}): {e}"))?;
    let forge_json: VersionJson =
        serde_json::from_str(&raw).map_err(|e| format!("version.json de Forge invalido: {e}"))?;

    let game_args = if forge_json.arguments.is_some() || forge_json.minecraft_arguments.is_some() {
        vanilla_game_args(&forge_json)
    } else {
        vanilla_game_args(vanilla)
    };
    let jvm_args = match &forge_json.arguments {
        Some(a) if !a.jvm.is_empty() => vanilla_jvm_args(&forge_json),
        _ => vanilla_jvm_args(vanilla),
    };

    Ok((forge_json.main_class.clone(), game_args, jvm_args, forge_json.libraries))
}

fn list_version_dirs(versions_dir: &Path) -> Result<std::collections::HashSet<String>, String> {
    Ok(std::fs::read_dir(versions_dir)
        .map_err(|e| format!("no se pudo leer {versions_dir:?}: {e}"))?
        .filter_map(|e| e.ok())
        .filter(|e| e.path().is_dir())
        .map(|e| e.file_name().to_string_lossy().to_string())
        .collect())
}

fn vanilla_game_args(v: &VersionJson) -> Vec<String> {
    if let Some(args) = &v.arguments {
        flatten_args(args.game.clone())
    } else if let Some(legacy) = &v.minecraft_arguments {
        legacy.split_whitespace().map(|s| s.to_string()).collect()
    } else {
        Vec::new()
    }
}

fn vanilla_jvm_args(v: &VersionJson) -> Vec<String> {
    if let Some(args) = &v.arguments {
        let flattened = flatten_args(args.jvm.clone());
        if !flattened.is_empty() {
            return flattened;
        }
    }
    // Pre-1.13 versions have no explicit JVM argument list; this mirrors
    // what the vanilla launcher hardcodes for them.
    vec![
        "-Djava.library.path=${natives_directory}".to_string(),
        "-cp".to_string(),
        "${classpath}".to_string(),
    ]
}

/// Downloads a file if it's missing (sha1 is checked when known).
pub async fn ensure_file(
    client: &reqwest::Client,
    url: &str,
    dest: &Path,
    expected_sha1: Option<&str>,
) -> Result<(), String> {
    if dest.exists() {
        if let Some(expected) = expected_sha1 {
            if let Ok(actual) = sha1_file(dest) {
                if actual.eq_ignore_ascii_case(expected) {
                    return Ok(());
                }
            }
        } else {
            return Ok(());
        }
    }

    if let Some(parent) = dest.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }

    let bytes = client
        .get(url)
        .send()
        .await
        .map_err(|e| format!("error de red descargando {url}: {e}"))?
        .bytes()
        .await
        .map_err(|e| format!("error leyendo {url}: {e}"))?;

    std::fs::write(dest, &bytes).map_err(|e| format!("no se pudo escribir {dest:?}: {e}"))
}

fn sha1_file(path: &Path) -> Result<String, String> {
    use sha1::{Digest, Sha1};
    let bytes = std::fs::read(path).map_err(|e| e.to_string())?;
    let mut hasher = Sha1::new();
    hasher.update(&bytes);
    Ok(hex::encode(hasher.finalize()))
}

/// Extracts a natives jar (everything except META-INF) into `dest_dir`.
pub fn extract_native_jar(jar_path: &Path, dest_dir: &Path) -> Result<(), String> {
    std::fs::create_dir_all(dest_dir).map_err(|e| e.to_string())?;
    let file = std::fs::File::open(jar_path).map_err(|e| e.to_string())?;
    let mut archive = zip::ZipArchive::new(file).map_err(|e| e.to_string())?;

    for i in 0..archive.len() {
        let mut entry = archive.by_index(i).map_err(|e| e.to_string())?;
        let name = entry.name().to_string();
        if name.starts_with("META-INF") || entry.is_dir() {
            continue;
        }
        let out_path = dest_dir.join(Path::new(&name).file_name().unwrap_or_default());
        let mut out_file = std::fs::File::create(&out_path).map_err(|e| e.to_string())?;
        std::io::copy(&mut entry, &mut out_file).map_err(|e| e.to_string())?;
    }
    Ok(())
}

pub fn classpath_separator() -> &'static str {
    if cfg!(target_os = "windows") { ";" } else { ":" }
}

/// Deterministic "offline" UUID for non-premium accounts, the same scheme
/// classic cracked/offline launchers use so a given username always maps
/// to the same UUID.
pub fn offline_uuid(username: &str) -> String {
    use md5::{Digest, Md5};
    let mut hasher = Md5::new();
    hasher.update(format!("OfflinePlayer:{username}").as_bytes());
    let mut bytes: [u8; 16] = hasher.finalize().into();
    bytes[6] = (bytes[6] & 0x0f) | 0x30; // version 3
    bytes[8] = (bytes[8] & 0x3f) | 0x80; // variant
    format!(
        "{:02x}{:02x}{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}{:02x}{:02x}{:02x}{:02x}",
        bytes[0], bytes[1], bytes[2], bytes[3], bytes[4], bytes[5], bytes[6], bytes[7],
        bytes[8], bytes[9], bytes[10], bytes[11], bytes[12], bytes[13], bytes[14], bytes[15]
    )
}

pub fn asset_object_rel_path(hash: &str) -> PathBuf {
    PathBuf::from(&hash[0..2]).join(hash)
}
