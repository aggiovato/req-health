//! Paths of the projects feature, relative to `/api/v1`.

use axum::{Router, routing::get};

use super::handlers;
use crate::state::AppState;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/projects", get(handlers::list).post(handlers::create))
        .route("/projects/{id}", get(handlers::get).patch(handlers::update))
}
