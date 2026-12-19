//! What can go wrong with a check request, and the API error each case becomes.

use crate::{db::StorageError, error::AppError};

#[derive(Debug, thiserror::Error)]
pub enum CheckError {
    #[error("check not found")]
    NotFound,
    #[error("project not found")]
    ProjectNotFound,
    #[error("the project is archived")]
    ProjectArchived,
    #[error("the check changed while it was being edited")]
    Changed,
    #[error(transparent)]
    Storage(#[from] StorageError),
}

impl From<CheckError> for AppError {
    fn from(error: CheckError) -> Self {
        match error {
            CheckError::NotFound => Self::not_found("CHECK_NOT_FOUND", "check not found"),
            CheckError::ProjectNotFound => {
                Self::not_found("PROJECT_NOT_FOUND", "project not found")
            }
            CheckError::ProjectArchived => Self::conflict(
                "PROJECT_ARCHIVED",
                "the project is archived: restore it to add checks or run them",
            ),
            CheckError::Changed => Self::conflict(
                "CHECK_CHANGED",
                "the check changed while it was being edited: read it again and retry",
            ),
            CheckError::Storage(error) => error.into(),
        }
    }
}
