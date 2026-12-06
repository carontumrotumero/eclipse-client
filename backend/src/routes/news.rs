use axum::extract::{Path, Query, State};
use axum::Json;
use serde::Deserialize;
use serde_json::{json, Value};
use sqlx::FromRow;
use uuid::Uuid;

use crate::auth::AdminClaims;
use crate::error::AppError;
use crate::models::{NewsDto, UpsertNewsRequest};
use crate::state::AppState;

const NEWS_COLUMNS: &str =
    "id, instance_id, title, excerpt, body, image_url, link, featured, published_at";

#[derive(FromRow)]
struct NewsRow {
    id: String,
    instance_id: Option<String>,
    title: String,
    excerpt: String,
    body: String,
    image_url: String,
    link: Option<String>,
    featured: i64,
    published_at: String,
}

impl From<NewsRow> for NewsDto {
    fn from(r: NewsRow) -> Self {
        NewsDto {
            id: r.id,
            instance_id: r.instance_id,
            title: r.title,
            excerpt: r.excerpt,
            body: r.body,
            image_url: r.image_url,
            link: r.link,
            featured: r.featured != 0,
            published_at: r.published_at,
        }
    }
}

#[derive(Deserialize)]
pub struct NewsQuery {
    pub instance: Option<String>,
    pub limit: Option<i64>,
}

pub async fn list_public(
    State(state): State<AppState>,
    Query(q): Query<NewsQuery>,
) -> Result<Json<Vec<NewsDto>>, AppError> {
    let limit = q.limit.unwrap_or(50).clamp(1, 200);

    let rows = if let Some(slug) = q.instance {
        let query = format!(
            "SELECT {NEWS_COLUMNS} FROM news
             WHERE instance_id = (SELECT id FROM instances WHERE slug = ?)
             ORDER BY published_at DESC LIMIT ?"
        );
        sqlx::query_as::<_, NewsRow>(&query).bind(slug).bind(limit).fetch_all(&state.db).await?
    } else {
        let query = format!("SELECT {NEWS_COLUMNS} FROM news ORDER BY published_at DESC LIMIT ?");
        sqlx::query_as::<_, NewsRow>(&query).bind(limit).fetch_all(&state.db).await?
    };

    Ok(Json(rows.into_iter().map(NewsDto::from).collect()))
}

pub async fn admin_list(
    State(state): State<AppState>,
    _admin: AdminClaims,
) -> Result<Json<Vec<NewsDto>>, AppError> {
    let query = format!("SELECT {NEWS_COLUMNS} FROM news ORDER BY published_at DESC");
    let rows = sqlx::query_as::<_, NewsRow>(&query).fetch_all(&state.db).await?;
    Ok(Json(rows.into_iter().map(NewsDto::from).collect()))
}

pub async fn admin_create(
    State(state): State<AppState>,
    _admin: AdminClaims,
    Json(body): Json<UpsertNewsRequest>,
) -> Result<Json<NewsDto>, AppError> {
    let id = Uuid::new_v4().to_string();

    sqlx::query(
        "INSERT INTO news (id, instance_id, title, excerpt, body, image_url, link, featured)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(&id)
    .bind(&body.instance_id)
    .bind(&body.title)
    .bind(body.excerpt.unwrap_or_default())
    .bind(body.body.unwrap_or_default())
    .bind(body.image_url.unwrap_or_default())
    .bind(&body.link)
    .bind(body.featured.unwrap_or(false) as i64)
    .execute(&state.db)
    .await?;

    let query = format!("SELECT {NEWS_COLUMNS} FROM news WHERE id = ?");
    let row = sqlx::query_as::<_, NewsRow>(&query).bind(&id).fetch_one(&state.db).await?;
    Ok(Json(row.into()))
}

pub async fn admin_update(
    State(state): State<AppState>,
    _admin: AdminClaims,
    Path(id): Path<String>,
    Json(body): Json<UpsertNewsRequest>,
) -> Result<Json<NewsDto>, AppError> {
    let result = sqlx::query(
        "UPDATE news SET instance_id = ?, title = ?, excerpt = ?, body = ?, image_url = ?, link = ?, featured = ?
         WHERE id = ?",
    )
    .bind(&body.instance_id)
    .bind(&body.title)
    .bind(body.excerpt.unwrap_or_default())
    .bind(body.body.unwrap_or_default())
    .bind(body.image_url.unwrap_or_default())
    .bind(&body.link)
    .bind(body.featured.unwrap_or(false) as i64)
    .bind(&id)
    .execute(&state.db)
    .await?;

    if result.rows_affected() == 0 {
        return Err(AppError::NotFound(format!("noticia desconocida: {id}")));
    }

    let query = format!("SELECT {NEWS_COLUMNS} FROM news WHERE id = ?");
    let row = sqlx::query_as::<_, NewsRow>(&query).bind(&id).fetch_one(&state.db).await?;
    Ok(Json(row.into()))
}

pub async fn admin_delete(
    State(state): State<AppState>,
    _admin: AdminClaims,
    Path(id): Path<String>,
) -> Result<Json<Value>, AppError> {
    let result = sqlx::query("DELETE FROM news WHERE id = ?").bind(&id).execute(&state.db).await?;
    if result.rows_affected() == 0 {
        return Err(AppError::NotFound(format!("noticia desconocida: {id}")));
    }
    Ok(Json(json!({ "ok": true })))
}
