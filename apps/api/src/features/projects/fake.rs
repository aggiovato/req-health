//! An in-memory `ProjectRepository` for unit tests of services.

use std::sync::{Arc, Mutex};

use time::OffsetDateTime;

use super::{
    models::{NewProject, Project, ProjectId},
    repository::ProjectRepository,
};
use crate::db::StorageError;

#[derive(Debug, Clone, Default)]
pub struct FakeProjects {
    projects: Arc<Mutex<Vec<Project>>>,
}

impl FakeProjects {
    fn stored(&self) -> std::sync::MutexGuard<'_, Vec<Project>> {
        self.projects
            .lock()
            .expect("a test panicked while holding the fake's lock")
    }
}

#[expect(
    clippy::unused_async_trait_impl,
    reason = "the fake implements an async repository trait but answers from memory"
)]
impl ProjectRepository for FakeProjects {
    async fn insert(&self, id: ProjectId, project: &NewProject) -> Result<Project, StorageError> {
        let now = OffsetDateTime::now_utc();
        let project = Project {
            id,
            name: project.name.as_str().to_owned(),
            description: project.description.clone(),
            archived: false,
            created_at: now,
            updated_at: now,
        };
        self.stored().push(project.clone());
        Ok(project)
    }

    async fn find(&self, id: ProjectId) -> Result<Option<Project>, StorageError> {
        Ok(self
            .stored()
            .iter()
            .find(|project| project.id == id)
            .cloned())
    }

    async fn list(&self) -> Result<Vec<Project>, StorageError> {
        Ok(self.stored().clone())
    }

    async fn update(&self, project: &Project) -> Result<Project, StorageError> {
        let mut stored = self.stored();
        let slot = stored
            .iter_mut()
            .find(|candidate| candidate.id == project.id)
            .ok_or_else(|| {
                StorageError::Corrupt("updated a project that does not exist".to_owned())
            })?;
        *slot = Project {
            updated_at: OffsetDateTime::now_utc(),
            ..project.clone()
        };
        Ok(slot.clone())
    }
}

/// Creates a project through the service, archived or not, for tests of other features.
pub async fn project(service: &super::ProjectService<FakeProjects>, archived: bool) -> ProjectId {
    use crate::validation::Name;

    let created = service
        .create(NewProject {
            name: Name::parse("name", "yRest").expect("a valid name"),
            description: None,
        })
        .await
        .expect("the fake stores projects");
    if archived {
        let changes = super::models::ProjectChanges {
            archived: Some(true),
            ..Default::default()
        };
        service
            .update(created.id, changes)
            .await
            .expect("the fake updates projects");
    }
    created.id
}
