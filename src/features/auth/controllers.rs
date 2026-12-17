use axum::{Json, extract::State, http::StatusCode};
use serde::{Deserialize, Serialize};

use crate::config::AppState;

use super::services::AuthService;

#[derive(Deserialize)]
pub struct AuthPayload {
    pub email: String,
    pub password: String,
}

#[derive(Serialize)]
pub struct AuthResponse {
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub token: Option<String>,
}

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
