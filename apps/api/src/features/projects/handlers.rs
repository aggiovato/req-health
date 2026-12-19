//! HTTP handlers of `/api/v1/projects`: extract, call the service, answer. Nothing else.

use axum::{Json, extract::State, http::StatusCode};
use req_health_contracts::{
    Items,
    projects::{CreateProjectRequest, ProjectResponse, UpdateProjectRequest},
};
use uuid::Uuid;

use super::models::{NewProject, ProjectChanges, ProjectId};
use crate::{
    error::AppError,
    http::extract::{ApiJson, ApiPath},
    state::AppState,
};

/// `GET /projects`: every project, by name.
pub async fn list(State(state): State<AppState>) -> Result<Json<Items<ProjectResponse>>, AppError> {
    let projects = state.projects.list().await?;
    Ok(Json(Items {
        items: projects.into_iter().map(ProjectResponse::from).collect(),
    }))
}

/// `POST /projects`: creates a project.
pub async fn create(
    State(state): State<AppState>,
    ApiJson(request): ApiJson<CreateProjectRequest>,
) -> Result<(StatusCode, Json<ProjectResponse>), AppError> {
    let project = state
        .projects
        .create(NewProject::try_from(request)?)
        .await?;
    Ok((StatusCode::CREATED, Json(project.into())))
}

/// `GET /projects/{id}`
pub async fn get(
    State(state): State<AppState>,
    ApiPath(id): ApiPath<Uuid>,
) -> Result<Json<ProjectResponse>, AppError> {
    let project = state.projects.get(ProjectId(id)).await?;
    Ok(Json(project.into()))
}

/// `PATCH /projects/{id}`: renames, describes, archives or restores a project.
pub async fn update(
    State(state): State<AppState>,
    ApiPath(id): ApiPath<Uuid>,
    ApiJson(request): ApiJson<UpdateProjectRequest>,
) -> Result<Json<ProjectResponse>, AppError> {
    let changes = ProjectChanges::try_from(request)?;
    let project = state.projects.update(ProjectId(id), changes).await?;
    Ok(Json(project.into()))
}
