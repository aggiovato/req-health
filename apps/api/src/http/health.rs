//! Liveness of the process itself. Readiness (PostgreSQL reachable) gets its own endpoint once the
//! database arrives, so a slow database never reads as a dead process.

/// `GET /health`: the process is up and serving requests.
pub async fn live() -> &'static str {
    "ok"
}
