pub mod auth;
pub mod eac;
pub mod instances;
pub mod news;

use axum::routing::{get, patch, post, put};
use axum::Router;

use crate::state::AppState;

pub fn router() -> Router<AppState> {
    Router::new()
        // Público: lo que consume el launcher.
        .route("/api/instances", get(instances::list_public))
        .route("/api/instances/{slug}/manifest", get(instances::get_manifest))
        .route("/api/news", get(news::list_public))
        .route("/api/eac/alerts", post(eac::create_alert))
        .route("/api/auth/register", post(auth::register))
        .route("/api/auth/login", post(auth::login))
        .route("/api/auth/premium/exchange", post(auth::premium_exchange))
        // Panel admin: requiere JWT con rol admin.
        .route("/api/admin/login", post(auth::admin_login))
        .route("/api/admin/summary", get(instances::admin_summary))
        .route(
            "/api/admin/instances",
            get(instances::admin_list).post(instances::admin_create),
        )
        .route(
            "/api/admin/instances/{id}",
            put(instances::admin_update).delete(instances::admin_delete),
        )
        .route(
            "/api/admin/instances/{id}/manifest",
            put(instances::admin_publish_manifest),
        )
        .route(
            "/api/admin/news",
            get(news::admin_list).post(news::admin_create),
        )
        .route(
            "/api/admin/news/{id}",
            put(news::admin_update).delete(news::admin_delete),
        )
        .route("/api/admin/eac/alerts", get(eac::admin_list))
        .route("/api/admin/eac/alerts/{id}", patch(eac::admin_review))
}

