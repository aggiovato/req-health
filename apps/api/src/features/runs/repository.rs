//! Storage of runs, in the feature's own types. The table is also the queue (spec §12.2): a run is
//! `queued` until the executor claims it.

use std::future::Future;

use super::models::{NewRun, Run, RunId, RunReport};
use crate::{db::StorageError, features::checks::CheckId};

pub trait RunRepository: Clone + Send + Sync + 'static {
    /// Stores a `queued` run. `None` when the check already has an active (queued or running) run.
    fn insert(
        &self,
        run: &NewRun,
    ) -> impl Future<Output = Result<Option<Run>, StorageError>> + Send;

    fn find(&self, id: RunId) -> impl Future<Output = Result<Option<Run>, StorageError>> + Send;

    /// Up to `limit` runs of a check, newest first, older than `before` when given.
    fn list_for_check(
        &self,
        check_id: CheckId,
        limit: u32,
        before: Option<RunId>,
    ) -> impl Future<Output = Result<Vec<Run>, StorageError>> + Send;

    /// Moves a `queued` run to `running` and returns it; `None` when it is not queued any more.
    fn start(&self, id: RunId) -> impl Future<Output = Result<Option<Run>, StorageError>> + Send;

    /// Moves a `running` run to `completed` with its report.
    fn complete(
        &self,
        id: RunId,
        report: &RunReport,
    ) -> impl Future<Output = Result<(), StorageError>> + Send;

    /// Marks one `running` run as `interrupted` (its result could not be stored).
    fn interrupt(&self, id: RunId) -> impl Future<Output = Result<(), StorageError>> + Send;

    /// Marks every `running` run as `interrupted`; returns how many.
    fn interrupt_running(&self) -> impl Future<Output = Result<u64, StorageError>> + Send;

    /// The ids of every `queued` run, oldest first.
    fn queued(&self) -> impl Future<Output = Result<Vec<RunId>, StorageError>> + Send;
}
