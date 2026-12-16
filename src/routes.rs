use axum::{Json, Router, routing::get};
use serde_json::{Value, json};

pub fn create_router() -> Router {
    Router::new()
        .route("/", get(root))
        .route("/health", get(health_check))
}

async fn root() -> &'static str {
    "Welcome to Rust API Boilerplate"
}

async fn health_check() -> Json<Value> {
    Json(json!({ "status": "ok" }))
}

