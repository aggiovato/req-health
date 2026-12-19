//! What can go wrong with a run request, and the API error each case becomes. A missing check or
//! an archived project is the checks feature's error, reused so its code and copy live once.

use crate::{db::StorageError, error::AppError, features::checks::CheckError};

#[derive(Debug, thiserror::Error)]
pub enum RunError {
    #[error("run not found")]
    NotFound,
    #[error(transparent)]
    Check(#[from] CheckError),
    #[error("the check is disabled")]
    CheckDisabled,
    #[error("the check already has a queued or running run")]
    RunInProgress,
    #[error(transparent)]
    Storage(#[from] StorageError),
}

impl From<RunError> for AppError {
    fn from(error: RunError) -> Self {
        match error {
            RunError::NotFound => Self::not_found("RUN_NOT_FOUND", "run not found"),
            RunError::Check(error) => error.into(),
            RunError::CheckDisabled => Self::conflict(
                "CHECK_DISABLED",
                "the check is disabled: enable it to run it",
            ),
            RunError::RunInProgress => Self::conflict(
                "RUN_IN_PROGRESS",
                "the check already has a queued or running run",
            ),
            RunError::Storage(error) => error.into(),
        }
    }
}
