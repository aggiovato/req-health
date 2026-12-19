//! An in-memory `RunRepository` for unit tests of the run service.

use std::sync::{
    Arc, Mutex, MutexGuard,
    atomic::{AtomicBool, Ordering},
};

use time::OffsetDateTime;

use super::{
    models::{NewRun, Run, RunId, RunReport, RunState},
    repository::RunRepository,
};
use crate::{db::StorageError, features::checks::CheckId};

#[derive(Debug, Clone, Default)]
pub struct FakeRuns {
    runs: Arc<Mutex<Vec<Run>>>,
    /// When set, storing a result fails, as a database that refuses it would.
    refuses_results: Arc<AtomicBool>,
}

impl FakeRuns {
    pub fn refuse_results(&self) {
        self.refuses_results.store(true, Ordering::Relaxed);
    }

    fn stored(&self) -> MutexGuard<'_, Vec<Run>> {
        self.runs
            .lock()
            .expect("a test panicked while holding the fake's lock")
    }
}

#[expect(
    clippy::unused_async_trait_impl,
    reason = "the fake implements an async repository trait but answers from memory"
)]
impl RunRepository for FakeRuns {
    async fn insert(&self, run: &NewRun) -> Result<Option<Run>, StorageError> {
        let mut stored = self.stored();
        if stored
            .iter()
            .any(|other| other.check_id == run.check_id && other.state.status().is_active())
        {
            return Ok(None);
        }
        let run = Run {
            id: run.id,
            check_id: run.check_id,
            check_revision: run.check_revision,
            trigger: run.trigger,
            definition: run.definition.clone(),
            requested_at: OffsetDateTime::now_utc(),
            state: RunState::Queued,
        };
        stored.push(run.clone());
        Ok(Some(run))
    }

    async fn find(&self, id: RunId) -> Result<Option<Run>, StorageError> {
        Ok(self.stored().iter().find(|run| run.id == id).cloned())
    }

    async fn list_for_check(
        &self,
        check_id: CheckId,
        limit: u32,
        before: Option<RunId>,
    ) -> Result<Vec<Run>, StorageError> {
        let mut runs: Vec<Run> = self
            .stored()
            .iter()
            .filter(|run| run.check_id == check_id)
            .filter(|run| before.is_none_or(|before| run.id.0 < before.0))
            .cloned()
            .collect();
        runs.sort_by_key(|run| std::cmp::Reverse(run.id.0));
        runs.truncate(limit as usize);
        Ok(runs)
    }

    async fn start(&self, id: RunId) -> Result<Option<Run>, StorageError> {
        let mut stored = self.stored();
        let Some(run) = stored
            .iter_mut()
            .find(|run| run.id == id && run.state == RunState::Queued)
        else {
            return Ok(None);
        };
        run.state = RunState::Running {
            started_at: OffsetDateTime::now_utc(),
        };
        Ok(Some(run.clone()))
    }

    async fn complete(&self, id: RunId, report: &RunReport) -> Result<(), StorageError> {
        if self.refuses_results.load(Ordering::Relaxed) {
            return Err(StorageError::Corrupt("result refused".to_owned()));
        }
        for run in self.stored().iter_mut().filter(|run| run.id == id) {
            if let RunState::Running { started_at } = run.state {
                run.state = RunState::Completed {
                    started_at,
                    finished_at: OffsetDateTime::now_utc(),
                    report: report.clone(),
                };
            }
        }
        Ok(())
    }

    async fn interrupt(&self, id: RunId) -> Result<(), StorageError> {
        for run in self.stored().iter_mut().filter(|run| run.id == id) {
            if let RunState::Running { started_at } = run.state {
                run.state = RunState::Interrupted {
                    started_at,
                    finished_at: OffsetDateTime::now_utc(),
                };
            }
        }
        Ok(())
    }

    async fn interrupt_running(&self) -> Result<u64, StorageError> {
        let mut count = 0;
        for run in self.stored().iter_mut() {
            if let RunState::Running { started_at } = run.state {
                run.state = RunState::Interrupted {
                    started_at,
                    finished_at: OffsetDateTime::now_utc(),
                };
                count += 1;
            }
        }
        Ok(count)
    }

    async fn queued(&self) -> Result<Vec<RunId>, StorageError> {
        Ok(self
            .stored()
            .iter()
            .filter(|run| run.state == RunState::Queued)
            .map(|run| run.id)
            .collect())
    }
}
