use axum::{Router, routing::post};
use sqlx::PgPool;

use super::controllers;

pub fn auth_routes() -> Router<PgPool> {
    Router::new()
        .route("/login", post(controllers::login))
        .route("/register", post(controllers::register))
}
