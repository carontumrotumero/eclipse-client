use axum::extract::{Path, State};
use axum::Json;
use serde_json::{json, Value};
use sqlx::FromRow;
use uuid::Uuid;

use crate::auth::AdminClaims;
use crate::error::AppError;
use crate::models::{CreateEacAlertRequest, EacAlertDto, ReviewEacAlertRequest};
use crate::state::AppState;

const ALERT_COLUMNS: &str =
    "id, account_id, instance_id, kind, detail, file_path, result, reviewed, admin_notes, created_at";

#[derive(FromRow)]
struct AlertRow {
    id: String,
    account_id: Option<String>,
    instance_id: String,
    kind: String,
    detail: String,
    file_path: Option<String>,
    result: String,
    reviewed: i64,
    admin_notes: Option<String>,
    created_at: String,
}

impl From<AlertRow> for EacAlertDto {
    fn from(r: AlertRow) -> Self {
        EacAlertDto {
            id: r.id,
            account_id: r.account_id,
            instance_id: r.instance_id,
            kind: r.kind,
            detail: r.detail,
            file_path: r.file_path,
            result: r.result,
            reviewed: r.reviewed != 0,
            admin_notes: r.admin_notes,
            created_at: r.created_at,
        }
    }
}

const VALID_KINDS: &[&str] = &[
    "unknown_file",
    "modified_file",
    "missing_file",
    "forbidden_resource_pack",
    "check_error",
    "possible_manipulation",
];

/// Receives an EAC detection event from a running launcher (spec section 5).
/// No password/token values are accepted or stored here by design.
pub async fn create_alert(
    State(state): State<AppState>,
    Json(body): Json<CreateEacAlertRequest>,
) -> Result<Json<EacAlertDto>, AppError> {
    if !VALID_KINDS.contains(&body.kind.as_str()) {
        return Err(AppError::BadRequest(format!("tipo de alerta desconocido: {}", body.kind)));
    }

    let id = Uuid::new_v4().to_string();
    let result = body.result.unwrap_or_else(|| "informative".to_string());

    sqlx::query(
        "INSERT INTO eac_alerts (id, account_id, instance_id, kind, detail, file_path, result)
         VALUES (?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(&id)
    .bind(&body.account_id)
    .bind(&body.instance_id)
    .bind(&body.kind)
    .bind(body.detail.unwrap_or_default())
    .bind(&body.file_path)
    .bind(&result)
    .execute(&state.db)
    .await?;

    let query = format!("SELECT {ALERT_COLUMNS} FROM eac_alerts WHERE id = ?");
    let row = sqlx::query_as::<_, AlertRow>(&query).bind(&id).fetch_one(&state.db).await?;
    Ok(Json(row.into()))
}

pub async fn admin_list(
    State(state): State<AppState>,
    _admin: AdminClaims,
) -> Result<Json<Vec<EacAlertDto>>, AppError> {
    let query = format!("SELECT {ALERT_COLUMNS} FROM eac_alerts ORDER BY created_at DESC");
    let rows = sqlx::query_as::<_, AlertRow>(&query).fetch_all(&state.db).await?;
    Ok(Json(rows.into_iter().map(EacAlertDto::from).collect()))
}

pub async fn admin_review(
    State(state): State<AppState>,
    _admin: AdminClaims,
    Path(id): Path<String>,
    Json(body): Json<ReviewEacAlertRequest>,
) -> Result<Json<Value>, AppError> {
    let result = body.result.unwrap_or_else(|| "reviewed".to_string());

    let updated = sqlx::query(
        "UPDATE eac_alerts SET reviewed = 1, result = ?, admin_notes = ? WHERE id = ?",
    )
    .bind(&result)
    .bind(&body.admin_notes)
    .bind(&id)
    .execute(&state.db)
    .await?;

    if updated.rows_affected() == 0 {
        return Err(AppError::NotFound(format!("alerta desconocida: {id}")));
    }

    Ok(Json(json!({ "ok": true })))
}
