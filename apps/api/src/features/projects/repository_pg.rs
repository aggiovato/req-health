//! `ProjectRepository` on PostgreSQL. Reads and writes; no rules.

use sqlx::PgPool;
use time::OffsetDateTime;
use uuid::Uuid;

use super::{
    models::{NewProject, Project, ProjectId},
    repository::ProjectRepository,
};
use crate::db::StorageError;

#[derive(Debug, Clone)]
pub struct PgProjectRepository {
    pool: PgPool,
}

impl PgProjectRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

/// A `projects` row as SQLx reads it.
struct ProjectRow {
    id: Uuid,
    name: String,
    description: Option<String>,
    archived: bool,
    created_at: OffsetDateTime,
    updated_at: OffsetDateTime,
}

impl From<ProjectRow> for Project {
    fn from(row: ProjectRow) -> Self {
        Self {
            id: ProjectId(row.id),
            name: row.name,
            description: row.description,
            archived: row.archived,
            created_at: row.created_at,
            updated_at: row.updated_at,
        }
    }
}

impl ProjectRepository for PgProjectRepository {
    async fn insert(&self, id: ProjectId, project: &NewProject) -> Result<Project, StorageError> {
        let row = sqlx::query_as!(
            ProjectRow,
            "INSERT INTO projects (id, name, description) VALUES ($1, $2, $3)
             RETURNING id, name, description, archived, created_at, updated_at",
            id.0,
            project.name.as_str(),
            project.description.as_deref(),
        )
        .fetch_one(&self.pool)
        .await?;
        Ok(row.into())
    }

    async fn find(&self, id: ProjectId) -> Result<Option<Project>, StorageError> {
        let row = sqlx::query_as!(
            ProjectRow,
            "SELECT id, name, description, archived, created_at, updated_at
             FROM projects WHERE id = $1",
            id.0,
        )
        .fetch_optional(&self.pool)
        .await?;
        Ok(row.map(Project::from))
    }

    async fn list(&self) -> Result<Vec<Project>, StorageError> {
        let rows = sqlx::query_as!(
            ProjectRow,
            "SELECT id, name, description, archived, created_at, updated_at
             FROM projects ORDER BY lower(name), id",
        )
        .fetch_all(&self.pool)
        .await?;
        Ok(rows.into_iter().map(Project::from).collect())
    }

    async fn update(&self, project: &Project) -> Result<Project, StorageError> {
        let row = sqlx::query_as!(
            ProjectRow,
            "UPDATE projects SET name = $2, description = $3, archived = $4, updated_at = now()
             WHERE id = $1
             RETURNING id, name, description, archived, created_at, updated_at",
            project.id.0,
            project.name,
            project.description.as_deref(),
            project.archived,
        )
        .fetch_one(&self.pool)
        .await?;
        Ok(row.into())
    }
}
