use std::time::Instant;

use axum::{
    Json, Router,
    extract::State,
    http::StatusCode,
    routing::get,
};
use serde_json::{Value, json};

use crate::config::AppState;
use crate::features::auth::routes::auth_routes;

pub fn create_router(state: AppState) -> Router {
    Router::new()
        .route("/", get(root))
        .route("/health", get(health_check))
        .nest("/auth", auth_routes())
        .with_state(state)
}

async fn root() -> &'static str {
    "Welcome to Rust API Boilerplate"
}

async fn health_check(State(state): State<AppState>) -> (StatusCode, Json<Value>) {
    let pool = &state.pool;
    let started = Instant::now();
    let db_up = sqlx::query("SELECT 1").execute(pool).await.is_ok();
    let latency_ms = started.elapsed().as_millis() as u64;

    let code = if db_up {
        StatusCode::OK
    } else {
        StatusCode::SERVICE_UNAVAILABLE
    };

    let body = json!({
        "status": if db_up { "ok" } else { "degraded" },
        "database": {
            "status": if db_up { "up" } else { "down" },
            "latency_ms": latency_ms,
            "pool_size": pool.size(),
        }
    });

    (code, Json(body))
}
