//! Shared helpers: the app under test, JSON requests, a local fixture server and run polling.

use std::time::Duration;

use axum::{
    Json, Router,
    body::Body,
    http::{Request, StatusCode},
    routing::get,
};
use http_body_util::BodyExt as _;
use req_health_api::{AppState, build_app, execution::Executor};
use req_health_runner::{HttpRunner, Limits};
use serde_json::{Value, json};
use sqlx::PgPool;
use tokio::net::TcpListener;
use tower::ServiceExt as _;

/// The state the app is built from; kept so a test can "restart" on the same database.
pub fn state(pool: PgPool) -> AppState {
    let limits = Limits {
        timeout: Duration::from_secs(2),
        ..Limits::default()
    };
    let runner = HttpRunner::new(limits).expect("the HTTP runner builds");
    AppState::new(pool, Executor::new(runner, 4))
}

pub fn app(pool: PgPool) -> Router {
    build(state(pool))
}

pub fn build(state: AppState) -> Router {
    build_app(state)
}

/// Sends a request and returns the status and the body (JSON, or a JSON string for plain text).
pub async fn send(
    app: &Router,
    method: &str,
    uri: &str,
    body: Option<Value>,
) -> (StatusCode, Value) {
    let request = Request::builder().method(method).uri(uri);
    let request = match body {
        Some(body) => request
            .header("content-type", "application/json")
            .body(Body::from(body.to_string())),
        None => request.body(Body::empty()),
    }
    .expect("a valid request");

    let response = app
        .clone()
        .oneshot(request)
        .await
        .expect("the router answers");
    let status = response.status();
    let bytes = response
        .into_body()
        .collect()
        .await
        .expect("a readable body")
        .to_bytes();
    let body = serde_json::from_slice(&bytes)
        .unwrap_or_else(|_| Value::String(String::from_utf8_lossy(&bytes).into_owned()));
    (status, body)
}

/// Creates a project and returns its id.
pub async fn project(app: &Router) -> String {
    let (status, body) = send(
        app,
        "POST",
        "/api/v1/projects",
        Some(json!({ "name": "yRest" })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{body}");
    id_of(&body)
}

/// Creates a check in a project and returns its id.
pub async fn check(app: &Router, project_id: &str, body: Value) -> String {
    let uri = format!("/api/v1/projects/{project_id}/checks");
    let (status, body) = send(app, "POST", &uri, Some(body)).await;
    assert_eq!(status, StatusCode::CREATED, "{body}");
    id_of(&body)
}

pub fn id_of(body: &Value) -> String {
    body["id"].as_str().expect("an id").to_owned()
}

/// Polls a run until it leaves `queued` and `running`, for at most five seconds.
pub async fn finished(app: &Router, run_id: &str) -> Value {
    let uri = format!("/api/v1/runs/{run_id}");
    for _ in 0..250 {
        let (_, run) = send(app, "GET", &uri, None).await;
        if matches!(run["status"].as_str(), Some("completed" | "interrupted")) {
            return run;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    panic!("run {run_id} did not finish in 5 s");
}

/// A local server for checks to call: `/ok` (JSON), `/down` (503), `/odd` (799, an unregistered
/// status) and `/slow` (300 ms).
pub async fn fixture() -> String {
    let routes = Router::new()
        .route(
            "/ok",
            get(|| async { Json(json!({ "status": "ok", "data": [1, 2] })) }),
        )
        .route(
            "/down",
            get(|| async { (StatusCode::SERVICE_UNAVAILABLE, "maintenance") }),
        )
        .route(
            "/odd",
            get(|| async {
                (
                    StatusCode::from_u16(799).expect("799 is a valid status"),
                    "odd",
                )
            }),
        )
        .route(
            "/slow",
            get(|| async {
                tokio::time::sleep(Duration::from_millis(300)).await;
                "late"
            }),
        );
    let listener = TcpListener::bind("127.0.0.1:0").await.expect("a free port");
    let addr = listener.local_addr().expect("a bound address");
    tokio::spawn(async move { axum::serve(listener, routes).await });
    format!("http://{addr}")
}
