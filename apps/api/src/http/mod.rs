//! HTTP composition: the one place that mounts every feature's routes and the shared layers.
//! Handlers live with their feature; this module only wires them.

pub mod extract;
mod health;

use axum::{Router, routing::get};
use tower_http::trace::TraceLayer;

use crate::{features, state::AppState};

/// The full router of the API: health checks at the root, features under `/api/v1`.
pub fn router(state: AppState) -> Router {
    let api = Router::new()
        .merge(features::projects::routes())
        .merge(features::checks::routes())
        .merge(features::runs::routes());

    Router::new()
        .route("/health", get(health::live))
        .route("/health/ready", get(health::ready))
        .nest("/api/v1", api)
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}
