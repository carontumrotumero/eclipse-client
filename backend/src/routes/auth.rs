use axum::extract::State;
use axum::Json;
use uuid::Uuid;

use crate::auth::{hash_password, issue_token, verify_password, Role};
use crate::error::AppError;
use crate::models::{AdminLoginRequest, LoginRequest, RegisterRequest, TokenResponse};
use crate::state::AppState;

/// Non-premium registration: Eclipse Studio's own accounts, separate UUID
/// namespace from premium/Mojang accounts (spec section 7).
pub async fn register(
    State(state): State<AppState>,
    Json(body): Json<RegisterRequest>,
) -> Result<Json<TokenResponse>, AppError> {
    if body.username.trim().len() < 3 {
        return Err(AppError::BadRequest("el nombre de usuario debe tener al menos 3 caracteres".into()));
    }
    if body.password.len() < 8 {
        return Err(AppError::BadRequest("la contrasena debe tener al menos 8 caracteres".into()));
    }

    let id = Uuid::new_v4().to_string();
    let hash = hash_password(&body.password)?;

    sqlx::query("INSERT INTO accounts (id, kind, username, password_hash) VALUES (?, 'non_premium', ?, ?)")
        .bind(&id)
        .bind(&body.username)
        .bind(&hash)
        .execute(&state.db)
        .await
        .map_err(|_| AppError::Conflict("ese nombre de usuario ya esta en uso".into()))?;

    let token = issue_token(&id, Role::User, &state.jwt_secret)?;
    Ok(Json(TokenResponse { token, account_id: id }))
}

pub async fn login(
    State(state): State<AppState>,
    Json(body): Json<LoginRequest>,
) -> Result<Json<TokenResponse>, AppError> {
    let row: Option<(String, String)> = sqlx::query_as(
        "SELECT id, password_hash FROM accounts WHERE username = ? AND kind = 'non_premium'",
    )
    .bind(&body.username)
    .fetch_optional(&state.db)
    .await?;

    let (id, hash) = row.ok_or(AppError::Unauthorized)?;
    if !verify_password(&body.password, &hash)? {
        return Err(AppError::Unauthorized);
    }

    let token = issue_token(&id, Role::User, &state.jwt_secret)?;
    Ok(Json(TokenResponse { token, account_id: id }))
}

/// Premium login goes through Microsoft/Mojang's official OAuth device-code
/// flow, which needs a registered Azure application and its client secret.
/// Those credentials aren't configured in this environment, so this is
/// intentionally left unimplemented rather than faking a session.
pub async fn premium_exchange() -> Result<Json<TokenResponse>, AppError> {
    Err(AppError::NotImplemented(
        "el login premium (Microsoft/Mojang) requiere credenciales OAuth de Azure que aun no estan configuradas".into(),
    ))
}

pub async fn admin_login(
    State(state): State<AppState>,
    Json(body): Json<AdminLoginRequest>,
) -> Result<Json<TokenResponse>, AppError> {
    let expected_user = std::env::var("ADMIN_USERNAME").unwrap_or_else(|_| "admin".to_string());
    let expected_hash = std::env::var("ADMIN_PASSWORD_HASH").map_err(|_| {
        AppError::Internal("ADMIN_PASSWORD_HASH no esta configurado en el entorno".into())
    })?;

    if body.username != expected_user || !verify_password(&body.password, &expected_hash)? {
        return Err(AppError::Unauthorized);
    }

    let token = issue_token(&expected_user, Role::Admin, &state.jwt_secret)?;
    Ok(Json(TokenResponse { token, account_id: expected_user }))
}
