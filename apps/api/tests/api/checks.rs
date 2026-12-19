use axum::http::StatusCode;
use serde_json::json;
use sqlx::PgPool;

use crate::common::{app, check, project, send};

#[sqlx::test]
async fn a_check_without_rules_expects_200(pool: PgPool) {
    let app = app(pool);
    let project_id = project(&app).await;
    let id = check(
        &app,
        &project_id,
        json!({ "name": "Health", "url": "http://127.0.0.1:3000/health" }),
    )
    .await;

    let (status, body) = send(&app, "GET", &format!("/api/v1/checks/{id}"), None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["method"], "GET");
    assert_eq!(body["revision"], 1);
    assert_eq!(body["enabled"], true);
    assert_eq!(
        body["assertions"],
        json!([{ "type": "status_in", "codes": [200], "severity": "error" }])
    );

    let uri = format!("/api/v1/projects/{project_id}/checks");
    let (_, list) = send(&app, "GET", &uri, None).await;
    assert_eq!(list["items"][0]["id"], id.as_str());
}

#[sqlx::test]
async fn invalid_rules_and_urls_are_rejected_by_the_domain(pool: PgPool) {
    let app = app(pool);
    let project_id = project(&app).await;
    let uri = format!("/api/v1/projects/{project_id}/checks");

    let pointer = json!({
        "name": "Products",
        "url": "https://api.example.com/products",
        "assertions": [{ "type": "field_exists", "pointer": "data" }]
    });
    let (status, body) = send(&app, "POST", &uri, Some(pointer)).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert!(
        body["error"]["message"]
            .as_str()
            .unwrap()
            .starts_with("assertions[0]:"),
        "{body}"
    );

    let ftp = json!({ "name": "Files", "url": "ftp://example.com/" });
    let (status, _) = send(&app, "POST", &uri, Some(ftp)).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);

    let secret = json!({ "name": "Admin", "url": "https://admin:s3cret@api.example.com/" });
    let (status, body) = send(&app, "POST", &uri, Some(secret)).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert!(!body.to_string().contains("s3cret"), "{body}");
}

#[sqlx::test]
async fn an_archived_project_takes_no_new_checks(pool: PgPool) {
    let app = app(pool);
    let project_id = project(&app).await;
    let archive = json!({ "archived": true });
    send(
        &app,
        "PATCH",
        &format!("/api/v1/projects/{project_id}"),
        Some(archive),
    )
    .await;

    let uri = format!("/api/v1/projects/{project_id}/checks");
    let new_check = json!({ "name": "Health", "url": "http://127.0.0.1:3000/health" });
    let (status, body) = send(&app, "POST", &uri, Some(new_check)).await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(body["error"]["code"], "PROJECT_ARCHIVED");
}

#[sqlx::test]
async fn editing_the_request_starts_a_new_revision(pool: PgPool) {
    let app = app(pool);
    let project_id = project(&app).await;
    let id = check(
        &app,
        &project_id,
        json!({ "name": "Health", "url": "http://127.0.0.1:3000/health" }),
    )
    .await;
    let uri = format!("/api/v1/checks/{id}");

    let (_, renamed) = send(&app, "PATCH", &uri, Some(json!({ "name": "Liveness" }))).await;
    assert_eq!(renamed["revision"], 1);

    let (_, moved) = send(&app, "PATCH", &uri, Some(json!({ "method": "HEAD" }))).await;
    assert_eq!(moved["revision"], 2);
    assert_eq!(moved["method"], "HEAD");
    assert_eq!(moved["name"], "Liveness");
}
