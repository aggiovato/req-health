//! Storage of checks, in the feature's own types.

use std::future::Future;

use super::models::{Check, CheckId, NewCheck};
use crate::{db::StorageError, features::projects::ProjectId};

pub trait CheckRepository: Clone + Send + Sync + 'static {
    /// Stores a new check (revision 1, enabled) and returns it with its timestamps.
    fn insert(
        &self,
        id: CheckId,
        project_id: ProjectId,
        check: &NewCheck,
    ) -> impl Future<Output = Result<Check, StorageError>> + Send;

    fn find(&self, id: CheckId)
    -> impl Future<Output = Result<Option<Check>, StorageError>> + Send;

    /// The checks of a project, oldest first.
    fn list_for_project(
        &self,
        project_id: ProjectId,
    ) -> impl Future<Output = Result<Vec<Check>, StorageError>> + Send;

    /// Saves the editable fields and the revision, only if the stored check is still the one read
    /// (same `updated_at`); returns it with its new `updated_at`, or `None` when it changed since.
    fn update(
        &self,
        check: &Check,
    ) -> impl Future<Output = Result<Option<Check>, StorageError>> + Send;
}
