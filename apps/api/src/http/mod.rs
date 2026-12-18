//! HTTP composition: the one place that mounts every feature's routes and the shared layers.
//! Handlers live with their feature; this module only wires them.

mod health;

use axum::{Router, routing::get};
use tower_http::trace::TraceLayer;

/// The full router of the API. Feature routers are nested under `/api/v1` as they arrive.
pub fn router() -> Router {
    Router::new()
        .route("/health", get(health::live))
        .layer(TraceLayer::new_for_http())
}

#[cfg(test)]
mod tests {
    use axum::{body::Body, http::Request, http::StatusCode};
    use http_body_util::BodyExt as _;
    use tower::ServiceExt as _;

    #[tokio::test]
    async fn health_answers_ok() {
        let response = super::router()
            .oneshot(Request::get("/health").body(Body::empty()).unwrap())
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::OK);
        let body = response.into_body().collect().await.unwrap().to_bytes();
        assert_eq!(&body[..], b"ok");
    }
}
