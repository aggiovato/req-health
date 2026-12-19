use axum::http::StatusCode;
use serde_json::{Value, json};
use sqlx::PgPool;

use crate::common::{app, build, check, finished, fixture, id_of, project, send, state};

/// Creates a check against the fixture and returns its id.
async fn fixture_check(app: &axum::Router, path: &str, assertions: Value) -> String {
    let base = fixture().await;
    let project_id = project(app).await;
    check(
        app,
        &project_id,
        json!({ "name": path, "url": format!("{base}{path}"), "assertions": assertions }),
    )
    .await
}

async fn run(app: &axum::Router, check_id: &str) -> (StatusCode, Value) {
    send(
        app,
        "POST",
        &format!("/api/v1/checks/{check_id}/runs"),
        None,
    )
    .await
}

#[sqlx::test]
async fn a_run_is_accepted_queued_and_completes_with_its_result(pool: PgPool) {
    let app = app(pool);
    let check_id = fixture_check(
        &app,
        "/ok",
        json!([
            { "type": "status_in", "codes": [200] },
            { "type": "field_type", "pointer": "/data", "expected": "array" },
            { "type": "field_equals", "pointer": "/status", "expected": "ok" }
        ]),
    )
    .await;

    let (status, accepted) = run(&app, &check_id).await;
    assert_eq!(status, StatusCode::ACCEPTED);
    assert_eq!(accepted["status"], "queued");
    assert_eq!(accepted["result"], json!(null));

    let done = finished(&app, &id_of(&accepted)).await;
    assert_eq!(done["status"], "completed");
    let result = &done["result"];
    assert_eq!(result["outcome"], "passed");
    assert_eq!(result["http_status"], 200);
    assert_eq!(result["failure"], json!(null));
    assert_eq!(result["assertions"].as_array().unwrap().len(), 3);
    assert!(done["started_at"].is_string() && done["finished_at"].is_string());
}

#[sqlx::test]
async fn a_503_is_a_failed_run_never_a_failure_of_reqhealth(pool: PgPool) {
    let app = app(pool);
    let check_id = fixture_check(
        &app,
        "/down",
        json!([{ "type": "status_in", "codes": [200] }]),
    )
    .await;

    let (status, accepted) = run(&app, &check_id).await;
    assert_eq!(status, StatusCode::ACCEPTED);

    let done = finished(&app, &id_of(&accepted)).await;
    assert_eq!(done["result"]["outcome"], "failed");
    assert_eq!(done["result"]["http_status"], 503);
    assert_eq!(
        done["result"]["assertions"][0]["verdict"],
        json!({ "status": "failed", "mismatch": { "kind": "status_not_allowed", "actual": 503 } })
    );
}

#[sqlx::test]
async fn an_unregistered_status_is_stored_and_the_check_stays_runnable(pool: PgPool) {
    let app = app(pool);
    let check_id = fixture_check(
        &app,
        "/odd",
        json!([{ "type": "status_in", "codes": [200] }]),
    )
    .await;

    let (_, accepted) = run(&app, &check_id).await;
    let done = finished(&app, &id_of(&accepted)).await;
    assert_eq!(done["status"], "completed");
    assert_eq!(done["result"]["http_status"], 799);
    assert_eq!(done["result"]["outcome"], "failed");

    let (again, _) = run(&app, &check_id).await;
    assert_eq!(again, StatusCode::ACCEPTED);
}

#[sqlx::test]
async fn a_check_runs_once_at_a_time(pool: PgPool) {
    let app = app(pool);
    let check_id = fixture_check(
        &app,
        "/slow",
        json!([{ "type": "status_in", "codes": [200] }]),
    )
    .await;

    let (first, accepted) = run(&app, &check_id).await;
    let (second, refused) = run(&app, &check_id).await;
    assert_eq!(first, StatusCode::ACCEPTED);
    assert_eq!(second, StatusCode::CONFLICT);
    assert_eq!(refused["error"]["code"], "RUN_IN_PROGRESS");

    finished(&app, &id_of(&accepted)).await;
    let (third, _) = run(&app, &check_id).await;
    assert_eq!(third, StatusCode::ACCEPTED);
}

#[sqlx::test]
async fn a_disabled_check_does_not_run(pool: PgPool) {
    let app = app(pool);
    let check_id = fixture_check(
        &app,
        "/ok",
        json!([{ "type": "status_in", "codes": [200] }]),
    )
    .await;
    let disable = json!({ "enabled": false });
    send(
        &app,
        "PATCH",
        &format!("/api/v1/checks/{check_id}"),
        Some(disable),
    )
    .await;

    let (status, body) = run(&app, &check_id).await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(body["error"]["code"], "CHECK_DISABLED");
}

#[sqlx::test]
async fn editing_a_check_never_rewrites_past_runs(pool: PgPool) {
    let app = app(pool);
    let check_id = fixture_check(
        &app,
        "/ok",
        json!([{ "type": "status_in", "codes": [200] }]),
    )
    .await;
    let (_, accepted) = run(&app, &check_id).await;
    let before = finished(&app, &id_of(&accepted)).await;

    let edit = json!({ "assertions": [{ "type": "status_in", "codes": [204] }] });
    send(
        &app,
        "PATCH",
        &format!("/api/v1/checks/{check_id}"),
        Some(edit),
    )
    .await;

    let (_, after) = send(
        &app,
        "GET",
        &format!("/api/v1/runs/{}", id_of(&accepted)),
        None,
    )
    .await;
    assert_eq!(after, before);
    assert_eq!(after["check_revision"], 1);
    assert_eq!(after["definition"]["assertions"][0]["codes"], json!([200]));
}

#[sqlx::test]
async fn history_pages_newest_first(pool: PgPool) {
    let app = app(pool);
    let check_id = fixture_check(
        &app,
        "/ok",
        json!([{ "type": "status_in", "codes": [200] }]),
    )
    .await;
    let mut ids = Vec::new();
    for _ in 0..3 {
        let (_, accepted) = run(&app, &check_id).await;
        ids.push(id_of(&finished(&app, &id_of(&accepted)).await));
    }

    let uri = format!("/api/v1/checks/{check_id}/runs?limit=2");
    let (status, first) = send(&app, "GET", &uri, None).await;
    assert_eq!(status, StatusCode::OK);
    let first_ids: Vec<&str> = first["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|run| run["id"].as_str().unwrap())
        .collect();
    assert_eq!(first_ids, [ids[2].as_str(), ids[1].as_str()]);

    let next = first["next_before"].as_str().unwrap();
    let (_, second) = send(&app, "GET", &format!("{uri}&before={next}"), None).await;
    assert_eq!(second["items"][0]["id"], ids[0].as_str());
    assert_eq!(second["next_before"], json!(null));

    let (status, body) = send(
        &app,
        "GET",
        &format!("/api/v1/checks/{check_id}/runs?limit=0"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(body["error"]["code"], "VALIDATION_FAILED");
}

#[sqlx::test]
async fn results_survive_a_restart_and_unfinished_runs_are_interrupted(pool: PgPool) {
    let app = app(pool.clone());
    let check_id = fixture_check(
        &app,
        "/ok",
        json!([{ "type": "status_in", "codes": [200] }]),
    )
    .await;
    let (_, accepted) = run(&app, &check_id).await;
    let completed = finished(&app, &id_of(&accepted)).await;

    // A run the previous process left in flight.
    let (_, second) = run(&app, &check_id).await;
    let left_running = finished(&app, &id_of(&second)).await;
    sqlx::query(
        "UPDATE check_runs SET status = 'running', finished_at = NULL, outcome = NULL,
         warnings = NULL, http_status = NULL, duration_us = NULL, results = NULL
         WHERE id = $1::uuid",
    )
    .bind(id_of(&left_running))
    .execute(&pool)
    .await
    .unwrap();

    // "Restart": a new state on the same database, recovering as `main` does.
    let restarted = state(pool);
    let recovery = restarted.runs.recover().await.unwrap();
    assert_eq!(recovery.interrupted, 1);
    let app = build(restarted);

    let (_, kept) = send(
        &app,
        "GET",
        &format!("/api/v1/runs/{}", id_of(&completed)),
        None,
    )
    .await;
    assert_eq!(kept, completed);

    let (_, interrupted) = send(
        &app,
        "GET",
        &format!("/api/v1/runs/{}", id_of(&left_running)),
        None,
    )
    .await;
    assert_eq!(interrupted["status"], "interrupted");
    assert_eq!(interrupted["result"], json!(null));
}
