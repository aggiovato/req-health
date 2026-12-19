use axum::http::StatusCode;
use serde_json::Value;
use sqlx::PgPool;

use crate::common::{app, send};

#[sqlx::test]
async fn the_process_is_live_and_the_database_ready(pool: PgPool) {
    let app = app(pool);

    let (status, body) = send(&app, "GET", "/health", None).await;
    assert_eq!((status, body), (StatusCode::OK, Value::from("ok")));

    let (status, body) = send(&app, "GET", "/health/ready", None).await;
    assert_eq!((status, body), (StatusCode::OK, Value::from("ok")));
}
