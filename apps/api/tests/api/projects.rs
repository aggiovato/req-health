use axum::http::StatusCode;
use serde_json::json;
use sqlx::PgPool;

use crate::common::{app, id_of, send};

#[sqlx::test]
async fn creates_reads_and_lists_projects(pool: PgPool) {
    let app = app(pool);
    let (status, created) = send(
        &app,
        "POST",
        "/api/v1/projects",
        Some(json!({ "name": "  yRest  ", "description": "Fake REST API" })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(created["name"], "yRest");
    assert_eq!(created["archived"], false);

    let id = id_of(&created);
    let (status, read) = send(&app, "GET", &format!("/api/v1/projects/{id}"), None).await;
    assert_eq!((status, &read), (StatusCode::OK, &created));

    let (_, list) = send(&app, "GET", "/api/v1/projects", None).await;
    assert_eq!(list["items"], json!([created]));
}

#[sqlx::test]
async fn archives_a_project_and_clears_its_description(pool: PgPool) {
    let app = app(pool);
    let (_, created) = send(
        &app,
        "POST",
        "/api/v1/projects",
        Some(json!({ "name": "yRest", "description": "old" })),
    )
    .await;
    let uri = format!("/api/v1/projects/{}", id_of(&created));

    let (status, updated) = send(
        &app,
        "PATCH",
        &uri,
        Some(json!({ "archived": true, "description": "" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(updated["archived"], true);
    assert_eq!(updated["description"], json!(null));
    assert_eq!(updated["name"], "yRest");
}

#[sqlx::test]
async fn errors_have_a_stable_code(pool: PgPool) {
    let app = app(pool);

    let missing = "/api/v1/projects/0190b0a0-0000-7000-8000-000000000000";
    let (status, body) = send(&app, "GET", missing, None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(body["error"]["code"], "PROJECT_NOT_FOUND");

    let (status, body) = send(
        &app,
        "POST",
        "/api/v1/projects",
        Some(json!({ "name": " " })),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(body["error"]["code"], "VALIDATION_FAILED");

    let (status, body) = send(&app, "GET", "/api/v1/projects/not-a-uuid", None).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(body["error"]["code"], "MALFORMED_REQUEST");
}
