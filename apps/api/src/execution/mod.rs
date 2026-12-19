//! Execution capacity around `req-health-runner`: one shared HTTP runner and a global limit on
//! concurrent HTTP operations (spec §11.3). The runner crate owns the request itself (timeout, body
//! cap, measurement); this module only decides how many run at once.

use std::sync::Arc;

use req_health_domain::{observation::Observation, target::Target};
use req_health_runner::HttpRunner;
use tokio::sync::{OwnedSemaphorePermit, Semaphore};

/// Shared by every run. Cheap to clone.
#[derive(Debug, Clone)]
pub struct Executor {
    runner: HttpRunner,
    slots: Arc<Semaphore>,
}

/// A reserved execution slot; dropping it frees the slot.
#[derive(Debug)]
pub struct Slot(
    #[expect(dead_code, reason = "held only to keep the permit until it drops")]
    OwnedSemaphorePermit,
);

impl Executor {
    /// Concurrent HTTP operations across all checks (spec §11.3: 10 globally).
    pub const DEFAULT_CONCURRENCY: usize = 10;

    pub fn new(runner: HttpRunner, concurrency: usize) -> Self {
        Self {
            runner,
            slots: Arc::new(Semaphore::new(concurrency)),
        }
    }

    /// Waits for a free slot. `None` only if the executor was shut down (the semaphore is never
    /// closed today), in which case the caller leaves the run queued.
    pub async fn reserve(&self) -> Option<Slot> {
        Arc::clone(&self.slots).acquire_owned().await.ok().map(Slot)
    }

    /// One observation of `target`, within the runner's limits. Taking the [`Slot`] makes holding
    /// one a requirement, not a convention.
    pub async fn observe(&self, _slot: &Slot, target: &Target) -> Observation {
        self.runner.observe(target).await
    }
}
