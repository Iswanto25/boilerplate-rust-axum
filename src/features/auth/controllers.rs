use axum::{Json, extract::State, http::StatusCode};
use serde::{Deserialize, Serialize};
use sqlx::PgPool;

use super::services::AuthService;

#[derive(Deserialize)]
pub struct AuthPayload {
    pub email: String,
    pub password: String,
}

#[derive(Serialize)]
pub struct AuthResponse {
    pub message: String,
}

pub async fn login(
    State(pool): State<PgPool>,
    Json(payload): Json<AuthPayload>,
) -> (StatusCode, Json<AuthResponse>) {
    match AuthService::login(&pool, &payload.email, &payload.password).await {
        Ok(message) => (StatusCode::OK, Json(AuthResponse { message })),
        Err(message) => (StatusCode::UNAUTHORIZED, Json(AuthResponse { message })),
    }
}

pub async fn register(Json(payload): Json<AuthPayload>) -> (StatusCode, Json<AuthResponse>) {
    match AuthService::register(&payload.email, &payload.password).await {
        Ok(message) => (StatusCode::CREATED, Json(AuthResponse { message })),
        Err(message) => (StatusCode::BAD_REQUEST, Json(AuthResponse { message })),
    }
}
