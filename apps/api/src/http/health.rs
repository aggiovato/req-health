//! Liveness of the process and readiness of its database, apart, so a slow database never reads
//! as a dead process.

use axum::extract::State;

use crate::{error::AppError, state::AppState};

/// `GET /health`: the process is up and serving requests.
pub async fn live() -> &'static str {
    "ok"
}

/// `GET /health/ready`: PostgreSQL answers. `503 DATABASE_UNAVAILABLE` otherwise.
pub async fn ready(State(state): State<AppState>) -> Result<&'static str, AppError> {
    match sqlx::query("SELECT 1").execute(&state.pool).await {
        Ok(_) => Ok("ok"),
        Err(error) => {
            tracing::warn!(%error, "database not ready");
            Err(AppError::new(
                axum::http::StatusCode::SERVICE_UNAVAILABLE,
                "DATABASE_UNAVAILABLE",
                "the database is not reachable",
            ))
        }
    }
}
