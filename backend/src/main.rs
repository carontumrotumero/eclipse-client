mod auth;
mod db;
mod error;
mod models;
mod routes;
mod state;

use std::net::SocketAddr;

use tower_http::cors::CorsLayer;
use tower_http::trace::TraceLayer;

use state::AppState;

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env().add_directive("eclipse_backend=info".parse().unwrap()))
        .init();

    let database_url = std::env::var("DATABASE_URL").unwrap_or_else(|_| "sqlite://data/eclipse.db".to_string());
    let jwt_secret = std::env::var("JWT_SECRET").unwrap_or_else(|_| {
        tracing::warn!("JWT_SECRET no configurado, usando uno temporal (NO usar en produccion)");
        "eclipse-studio-dev-secret-change-me".to_string()
    });

    if let Some(parent) = std::path::Path::new(database_url.trim_start_matches("sqlite://")).parent() {
        let _ = std::fs::create_dir_all(parent);
    }

    let db = db::connect(&database_url).await.expect("no se pudo conectar/migrar la base de datos");

    let state = AppState { db, jwt_secret };

    let app = routes::router()
        .with_state(state)
        .layer(CorsLayer::permissive())
        .layer(TraceLayer::new_for_http());

    let addr: SocketAddr = std::env::var("BIND_ADDR")
        .unwrap_or_else(|_| "0.0.0.0:8787".to_string())
        .parse()
        .expect("BIND_ADDR invalido");

    tracing::info!("Eclipse backend escuchando en {addr}");
    let listener = tokio::net::TcpListener::bind(addr).await.expect("no se pudo abrir el puerto");
    axum::serve(listener, app).await.expect("error sirviendo la API");
}
