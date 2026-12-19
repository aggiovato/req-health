//! Paths of the runs feature, relative to `/api/v1`.

use axum::{
    Router,
    routing::{get, post},
};

use super::handlers;
use crate::state::AppState;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route(
            "/checks/{id}/runs",
            post(handlers::request).get(handlers::history),
        )
        .route("/runs/{id}", get(handlers::get))
}
