//! HTTP handlers of `/api/v1/checks/{id}/runs` and `/api/v1/runs/{id}`.

use axum::{Json, extract::State, http::StatusCode};
use req_health_contracts::runs::{RunPage, RunResponse};
use serde::Deserialize;
use uuid::Uuid;

use super::models::RunId;
use crate::{
    error::AppError,
    features::checks::CheckId,
    http::extract::{ApiPath, ApiQuery},
    state::AppState,
    validation::ValidationError,
};

/// Runs per history page when `limit` is absent, and the most a page may hold.
const DEFAULT_PAGE: u32 = 20;
const MAX_PAGE: u32 = 100;

/// `?limit=20&before=<run id>`
#[derive(Debug, Deserialize)]
pub struct HistoryQuery {
    limit: Option<u32>,
    before: Option<Uuid>,
}

/// `POST /checks/{id}/runs`: queues a manual run and answers `202` at once; follow it with
/// `GET /runs/{id}`.
pub async fn request(
    State(state): State<AppState>,
    ApiPath(check_id): ApiPath<Uuid>,
) -> Result<(StatusCode, Json<RunResponse>), AppError> {
    let run = state.runs.request(CheckId(check_id)).await?;
    Ok((StatusCode::ACCEPTED, Json(run.into())))
}

/// `GET /checks/{id}/runs`: the check's history, newest first.
pub async fn history(
    State(state): State<AppState>,
    ApiPath(check_id): ApiPath<Uuid>,
    ApiQuery(query): ApiQuery<HistoryQuery>,
) -> Result<Json<RunPage>, AppError> {
    let limit = query.limit.unwrap_or(DEFAULT_PAGE);
    if !(1..=MAX_PAGE).contains(&limit) {
        return Err(ValidationError(format!("limit must be between 1 and {MAX_PAGE}")).into());
    }
    let page = state
        .runs
        .history(CheckId(check_id), limit, query.before.map(RunId))
        .await?;
    Ok(Json(page.into()))
}

/// `GET /runs/{id}`: a run's progress and, once completed, its result.
pub async fn get(
    State(state): State<AppState>,
    ApiPath(id): ApiPath<Uuid>,
) -> Result<Json<RunResponse>, AppError> {
    let run = state.runs.get(RunId(id)).await?;
    Ok(Json(run.into()))
}
