use axum::{Json, extract::State, http::StatusCode};
use serde_json::{Value, json};

use crate::config::AppState;
use crate::features::auth::dto::AuthPayload;
use crate::features::auth::services::AuthService;
use crate::lib::response::ApiResponse;

pub async fn login(
    State(state): State<AppState>,
    Json(payload): Json<AuthPayload>,
) -> ApiResponse<Value> {
    match AuthService::login(
        &state.pool,
        &state.jwt_secret,
        &payload.email,
        &payload.password,
    )
    .await
    {
        Ok(token) => {
            ApiResponse::success(StatusCode::OK, "Login berhasil", json!({ "token": token }))
        }
        Err(message) => ApiResponse::unauthorized(message),
    }
}

pub async fn register(
    State(state): State<AppState>,
    Json(payload): Json<AuthPayload>,
) -> ApiResponse<Value> {
    match AuthService::register(&state.pool, &payload.email, &payload.password).await {
        Ok(message) => ApiResponse::created(message, json!({ "email": payload.email })),
        Err(message) => ApiResponse::bad_request(message),
    }
}
