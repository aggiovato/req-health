//! What can go wrong with a project request, and the API error each case becomes.

use crate::{db::StorageError, error::AppError};

#[derive(Debug, thiserror::Error)]
pub enum ProjectError {
    #[error("project not found")]
    NotFound,
    #[error(transparent)]
    Storage(#[from] StorageError),
}

impl From<ProjectError> for AppError {
    fn from(error: ProjectError) -> Self {
        match error {
            ProjectError::NotFound => Self::not_found("PROJECT_NOT_FOUND", "project not found"),
            ProjectError::Storage(error) => error.into(),
        }
    }
}
