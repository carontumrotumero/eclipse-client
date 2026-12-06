use axum::extract::{Path, State};
use axum::Json;
use serde_json::{json, Value};
use sqlx::FromRow;
use uuid::Uuid;

use crate::auth::AdminClaims;
use crate::error::AppError;
use crate::models::{InstanceDto, InstanceLoaderDto, PublishManifestRequest, UpsertInstanceRequest};
use crate::state::AppState;

const INSTANCE_COLUMNS: &str = "id, slug, name, tagline, description, logo_url, background_url,
    minecraft_version, loader_kind, loader_version, modpack_version, mod_count,
    java_version, recommended_memory_mb, download_size_bytes, availability, manifest_json";

#[derive(FromRow)]
struct InstanceRow {
    id: String,
    slug: String,
    name: String,
    tagline: String,
    description: String,
    logo_url: String,
    background_url: String,
    minecraft_version: String,
    loader_kind: String,
    loader_version: String,
    modpack_version: String,
    mod_count: Option<i64>,
    java_version: i64,
    recommended_memory_mb: i64,
    download_size_bytes: i64,
    availability: String,
    manifest_json: Option<String>,
}

impl From<InstanceRow> for InstanceDto {
    fn from(r: InstanceRow) -> Self {
        InstanceDto {
            id: r.id,
            slug: r.slug,
            name: r.name,
            tagline: r.tagline,
            description: r.description,
            logo_url: r.logo_url,
            background_url: r.background_url,
            minecraft_version: r.minecraft_version,
            loader: InstanceLoaderDto { kind: r.loader_kind, version: r.loader_version },
            modpack_version: r.modpack_version,
            mod_count: r.mod_count,
            java_version: r.java_version,
            recommended_memory_mb: r.recommended_memory_mb,
            download_size_bytes: r.download_size_bytes,
            availability: r.availability,
            has_manifest: r.manifest_json.is_some(),
        }
    }
}

async fn fetch_one_by_id(db: &sqlx::SqlitePool, id: &str) -> Result<InstanceRow, AppError> {
    let query = format!("SELECT {INSTANCE_COLUMNS} FROM instances WHERE id = ?");
    sqlx::query_as::<_, InstanceRow>(&query)
        .bind(id)
        .fetch_optional(db)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("instancia desconocida: {id}")))
}

/// Launcher-facing listing: every instance regardless of availability, so
/// the UI can show "suspendida"/"mantenimiento" states (spec section 2/3).
pub async fn list_public(State(state): State<AppState>) -> Result<Json<Vec<InstanceDto>>, AppError> {
    let query = format!("SELECT {INSTANCE_COLUMNS} FROM instances ORDER BY name");
    let rows = sqlx::query_as::<_, InstanceRow>(&query).fetch_all(&state.db).await?;
    Ok(Json(rows.into_iter().map(InstanceDto::from).collect()))
}

pub async fn get_manifest(
    State(state): State<AppState>,
    Path(slug): Path<String>,
) -> Result<Json<Value>, AppError> {
    let manifest_json: Option<String> =
        sqlx::query_scalar("SELECT manifest_json FROM instances WHERE slug = ?")
            .bind(&slug)
            .fetch_optional(&state.db)
            .await?
            .ok_or_else(|| AppError::NotFound(format!("instancia desconocida: {slug}")))?;

    let manifest = manifest_json
        .ok_or_else(|| AppError::NotFound("esta instancia aun no tiene un manifiesto publicado".into()))?;

    serde_json::from_str(&manifest).map(Json).map_err(|e| AppError::Internal(e.to_string()))
}

pub async fn admin_list(
    State(state): State<AppState>,
    _admin: AdminClaims,
) -> Result<Json<Vec<InstanceDto>>, AppError> {
    list_public(State(state)).await
}

pub async fn admin_summary(
    State(state): State<AppState>,
    _admin: AdminClaims,
) -> Result<Json<Value>, AppError> {
    let instances: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM instances").fetch_one(&state.db).await?;
    let accounts: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM accounts").fetch_one(&state.db).await?;
    let alerts: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM eac_alerts WHERE reviewed = 0")
        .fetch_one(&state.db)
        .await?;
    let news: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM news").fetch_one(&state.db).await?;

    Ok(Json(json!({
        "instances": instances,
        "accounts": accounts,
        "pending_eac_alerts": alerts,
        "news": news,
    })))
}

pub async fn admin_create(
    State(state): State<AppState>,
    _admin: AdminClaims,
    Json(body): Json<UpsertInstanceRequest>,
) -> Result<Json<InstanceDto>, AppError> {
    let id = Uuid::new_v4().to_string();
    let availability = body.availability.unwrap_or_else(|| "active".to_string());

    sqlx::query(
        r#"INSERT INTO instances (
            id, slug, name, tagline, description, logo_url, background_url,
            minecraft_version, loader_kind, loader_version, modpack_version,
            mod_count, java_version, recommended_memory_mb, download_size_bytes, availability
        ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)"#,
    )
    .bind(&id)
    .bind(&body.slug)
    .bind(&body.name)
    .bind(body.tagline.unwrap_or_default())
    .bind(body.description.unwrap_or_default())
    .bind(body.logo_url.unwrap_or_default())
    .bind(body.background_url.unwrap_or_default())
    .bind(&body.minecraft_version)
    .bind(&body.loader.kind)
    .bind(&body.loader.version)
    .bind(body.modpack_version.unwrap_or_else(|| "0.0.0".to_string()))
    .bind(body.mod_count)
    .bind(body.java_version.unwrap_or(17))
    .bind(body.recommended_memory_mb.unwrap_or(4096))
    .bind(body.download_size_bytes.unwrap_or(0))
    .bind(availability)
    .execute(&state.db)
    .await
    .map_err(|e| AppError::Conflict(format!("no se pudo crear la instancia (slug duplicado?): {e}")))?;

    Ok(Json(fetch_one_by_id(&state.db, &id).await?.into()))
}

pub async fn admin_update(
    State(state): State<AppState>,
    _admin: AdminClaims,
    Path(id): Path<String>,
    Json(body): Json<UpsertInstanceRequest>,
) -> Result<Json<InstanceDto>, AppError> {
    let availability = body.availability.unwrap_or_else(|| "active".to_string());

    let result = sqlx::query(
        r#"UPDATE instances SET
            slug = ?, name = ?, tagline = ?, description = ?, logo_url = ?, background_url = ?,
            minecraft_version = ?, loader_kind = ?, loader_version = ?, modpack_version = ?,
            mod_count = ?, java_version = ?, recommended_memory_mb = ?, download_size_bytes = ?,
            availability = ?, updated_at = datetime('now')
           WHERE id = ?"#,
    )
    .bind(&body.slug)
    .bind(&body.name)
    .bind(body.tagline.unwrap_or_default())
    .bind(body.description.unwrap_or_default())
    .bind(body.logo_url.unwrap_or_default())
    .bind(body.background_url.unwrap_or_default())
    .bind(&body.minecraft_version)
    .bind(&body.loader.kind)
    .bind(&body.loader.version)
    .bind(body.modpack_version.unwrap_or_else(|| "0.0.0".to_string()))
    .bind(body.mod_count)
    .bind(body.java_version.unwrap_or(17))
    .bind(body.recommended_memory_mb.unwrap_or(4096))
    .bind(body.download_size_bytes.unwrap_or(0))
    .bind(availability)
    .bind(&id)
    .execute(&state.db)
    .await?;

    if result.rows_affected() == 0 {
        return Err(AppError::NotFound(format!("instancia desconocida: {id}")));
    }

    Ok(Json(fetch_one_by_id(&state.db, &id).await?.into()))
}

pub async fn admin_delete(
    State(state): State<AppState>,
    _admin: AdminClaims,
    Path(id): Path<String>,
) -> Result<Json<Value>, AppError> {
    let result = sqlx::query("DELETE FROM instances WHERE id = ?")
        .bind(&id)
        .execute(&state.db)
        .await?;
    if result.rows_affected() == 0 {
        return Err(AppError::NotFound(format!("instancia desconocida: {id}")));
    }
    Ok(Json(json!({ "ok": true })))
}

/// Publishes a signed manifest for an instance (spec section 3/6/9). The
/// signature/authenticity scheme itself is left for a follow-up: this
/// stores whatever JSON the panel sends and serves it to launchers as-is.
pub async fn admin_publish_manifest(
    State(state): State<AppState>,
    _admin: AdminClaims,
    Path(id): Path<String>,
    Json(body): Json<PublishManifestRequest>,
) -> Result<Json<Value>, AppError> {
    let manifest_json = serde_json::to_string(&body.manifest).map_err(|e| AppError::BadRequest(e.to_string()))?;

    let result = sqlx::query("UPDATE instances SET manifest_json = ?, updated_at = datetime('now') WHERE id = ?")
        .bind(manifest_json)
        .bind(&id)
        .execute(&state.db)
        .await?;

    if result.rows_affected() == 0 {
        return Err(AppError::NotFound(format!("instancia desconocida: {id}")));
    }

    Ok(Json(json!({ "ok": true })))
}
