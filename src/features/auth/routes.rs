use axum::{Router, routing::post};

use crate::config::AppState;

use super::controllers;

pub fn auth_routes() -> Router<AppState> {
    Router::new()
        .route("/login", post(controllers::login))
        .route("/register", post(controllers::register))
}
