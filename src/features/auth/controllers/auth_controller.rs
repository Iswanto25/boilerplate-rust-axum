use axum::{Json, extract::State, http::StatusCode};

use crate::config::AppState;

use crate::features::auth::dto::{AuthPayload, AuthResponse};
use crate::features::auth::services::AuthService;

pub async fn login(
    State(state): State<AppState>,
    Json(payload): Json<AuthPayload>,
) -> (StatusCode, Json<AuthResponse>) {
    match AuthService::login(
        &state.pool,
        &state.jwt_secret,
        &payload.email,
        &payload.password,
    )
    .await
    {
        Ok(token) => (
            StatusCode::OK,
            Json(AuthResponse {
                message: "Login berhasil".to_string(),
                token: Some(token),
            }),
        ),
        Err(message) => (
            StatusCode::UNAUTHORIZED,
            Json(AuthResponse {
                message,
                token: None,
            }),
        ),
    }
}

pub async fn register(
    State(state): State<AppState>,
    Json(payload): Json<AuthPayload>,
) -> (StatusCode, Json<AuthResponse>) {
    match AuthService::register(&state.pool, &payload.email, &payload.password).await {
        Ok(message) => (
            StatusCode::CREATED,
            Json(AuthResponse {
                message,
                token: None,
            }),
        ),
        Err(message) => (
            StatusCode::BAD_REQUEST,
            Json(AuthResponse {
                message,
                token: None,
            }),
        ),
    }
}
