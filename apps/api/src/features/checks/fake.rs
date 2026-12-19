//! An in-memory `CheckRepository` for unit tests of services.

use std::sync::{Arc, Mutex, MutexGuard};

use time::OffsetDateTime;

use super::{
    models::{Check, CheckId, NewCheck},
    repository::CheckRepository,
};
use crate::{db::StorageError, features::projects::ProjectId};

#[derive(Debug, Clone, Default)]
pub struct FakeChecks {
    checks: Arc<Mutex<Vec<Check>>>,
}

impl FakeChecks {
    fn stored(&self) -> MutexGuard<'_, Vec<Check>> {
        self.checks
            .lock()
            .expect("a test panicked while holding the fake's lock")
    }
}

#[expect(
    clippy::unused_async_trait_impl,
    reason = "the fake implements an async repository trait but answers from memory"
)]
impl CheckRepository for FakeChecks {
    async fn insert(
        &self,
        id: CheckId,
        project_id: ProjectId,
        check: &NewCheck,
    ) -> Result<Check, StorageError> {
        let now = OffsetDateTime::now_utc();
        let check = Check {
            id,
            project_id,
            name: check.name.as_str().to_owned(),
            description: check.description.clone(),
            definition: check.definition.clone(),
            enabled: true,
            revision: 1,
            created_at: now,
            updated_at: now,
        };
        self.stored().push(check.clone());
        Ok(check)
    }

    async fn find(&self, id: CheckId) -> Result<Option<Check>, StorageError> {
        Ok(self.stored().iter().find(|check| check.id == id).cloned())
    }

    async fn list_for_project(&self, project_id: ProjectId) -> Result<Vec<Check>, StorageError> {
        Ok(self
            .stored()
            .iter()
            .filter(|check| check.project_id == project_id)
            .cloned()
            .collect())
    }

    async fn update(&self, check: &Check) -> Result<Option<Check>, StorageError> {
        let mut stored = self.stored();
        let Some(slot) = stored
            .iter_mut()
            .find(|candidate| candidate.id == check.id && candidate.updated_at == check.updated_at)
        else {
            return Ok(None);
        };
        *slot = Check {
            updated_at: OffsetDateTime::now_utc(),
            ..check.clone()
        };
        Ok(Some(slot.clone()))
    }
}
