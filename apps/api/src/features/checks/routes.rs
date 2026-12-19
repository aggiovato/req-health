//! Paths of the checks feature, relative to `/api/v1`.

use axum::{Router, routing::get};

use super::handlers;
use crate::state::AppState;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route(
            "/projects/{id}/checks",
            get(handlers::list).post(handlers::create),
        )
        .route("/checks/{id}", get(handlers::get).patch(handlers::update))
}
