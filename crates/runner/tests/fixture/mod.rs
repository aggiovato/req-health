//! A local HTTP server with one route per scenario the runner must tell apart. Deterministic: no
//! public API, no fixed sleeps in the assertions.

use std::time::Duration;

use axum::{
    Router,
    extract::Path,
    http::{StatusCode, header},
    response::IntoResponse,
    routing::get,
};
use tokio::net::TcpListener;

/// Starts the fixture on a free loopback port and returns its base URL (`http://127.0.0.1:PORT`).
pub async fn start() -> String {
    let app = Router::new()
        .route(
            "/ok",
            get(|| async {
                (
                    [(header::CONTENT_TYPE, "application/json")],
                    r#"{"data":[1,2]}"#,
                )
            }),
        )
        .route("/status/{code}", get(status))
        .route("/slow/{millis}", get(slow))
        .route("/invalid-json", get(|| async { "{ not json" }))
        .route("/big", get(|| async { "x".repeat(64 * 1024) }))
        .route(
            "/redirect",
            get(|| async { (StatusCode::FOUND, [(header::LOCATION, "/ok")]) }),
        );

    let listener = TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind a loopback port");
    let addr = listener.local_addr().expect("local address");
    tokio::spawn(async move { axum::serve(listener, app).await.expect("fixture server") });
    format!("http://{addr}")
}

async fn status(Path(code): Path<u16>) -> impl IntoResponse {
    StatusCode::from_u16(code).unwrap_or(StatusCode::BAD_REQUEST)
}

async fn slow(Path(millis): Path<u64>) -> &'static str {
    tokio::time::sleep(Duration::from_millis(millis)).await;
    "late"
}
