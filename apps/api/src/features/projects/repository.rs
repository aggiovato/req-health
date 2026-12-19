//! Storage of projects, in the feature's own types. `PgProjectRepository` implements it; the
//! service's unit tests use an in-memory fake.

use std::future::Future;

use super::models::{NewProject, Project, ProjectId};
use crate::db::StorageError;

pub trait ProjectRepository: Clone + Send + Sync + 'static {
    /// Stores a new project and returns it with its timestamps.
    fn insert(
        &self,
        id: ProjectId,
        project: &NewProject,
    ) -> impl Future<Output = Result<Project, StorageError>> + Send;

    fn find(
        &self,
        id: ProjectId,
    ) -> impl Future<Output = Result<Option<Project>, StorageError>> + Send;

    /// Every project, by name.
    fn list(&self) -> impl Future<Output = Result<Vec<Project>, StorageError>> + Send;

    /// Saves the editable fields and returns the project with its new `updated_at`.
    fn update(
        &self,
        project: &Project,
    ) -> impl Future<Output = Result<Project, StorageError>> + Send;
}
