//! HTTP handlers of `/api/v1/projects/{id}/checks` and `/api/v1/checks/{id}`.

use axum::{Json, extract::State, http::StatusCode};
use req_health_contracts::{
    Items,
    checks::{CheckResponse, CreateCheckRequest, UpdateCheckRequest},
};
use uuid::Uuid;

use super::models::{CheckChanges, CheckId, NewCheck};
use crate::{
    error::AppError,
    features::projects::ProjectId,
    http::extract::{ApiJson, ApiPath},
    state::AppState,
};

/// `GET /projects/{id}/checks`: the project's checks, oldest first.
pub async fn list(
    State(state): State<AppState>,
    ApiPath(project_id): ApiPath<Uuid>,
) -> Result<Json<Items<CheckResponse>>, AppError> {
    let checks = state.checks.list(ProjectId(project_id)).await?;
    Ok(Json(Items {
        items: checks.into_iter().map(CheckResponse::from).collect(),
    }))
}

/// `POST /projects/{id}/checks`: creates a check in the project.
pub async fn create(
    State(state): State<AppState>,
    ApiPath(project_id): ApiPath<Uuid>,
    ApiJson(request): ApiJson<CreateCheckRequest>,
) -> Result<(StatusCode, Json<CheckResponse>), AppError> {
    let check = state
        .checks
        .create(ProjectId(project_id), NewCheck::try_from(request)?)
        .await?;
    Ok((StatusCode::CREATED, Json(check.into())))
}

/// `GET /checks/{id}`
pub async fn get(
    State(state): State<AppState>,
    ApiPath(id): ApiPath<Uuid>,
) -> Result<Json<CheckResponse>, AppError> {
    let check = state.checks.get(CheckId(id)).await?;
    Ok(Json(check.into()))
}

/// `PATCH /checks/{id}`: edits, enables or disables a check.
pub async fn update(
    State(state): State<AppState>,
    ApiPath(id): ApiPath<Uuid>,
    ApiJson(request): ApiJson<UpdateCheckRequest>,
) -> Result<Json<CheckResponse>, AppError> {
    let changes = CheckChanges::try_from(request)?;
    let check = state.checks.update(CheckId(id), changes).await?;
    Ok(Json(check.into()))
}
