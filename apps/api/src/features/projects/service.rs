//! Project use cases: create, read, list and change (including archiving).

use super::{
    errors::ProjectError,
    models::{NewProject, Project, ProjectChanges, ProjectId},
    repository::ProjectRepository,
};

#[derive(Debug, Clone)]
pub struct ProjectService<R> {
    repository: R,
}

impl<R: ProjectRepository> ProjectService<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }

    pub async fn create(&self, project: NewProject) -> Result<Project, ProjectError> {
        Ok(self
            .repository
            .insert(ProjectId::generate(), &project)
            .await?)
    }

    pub async fn get(&self, id: ProjectId) -> Result<Project, ProjectError> {
        self.repository
            .find(id)
            .await?
            .ok_or(ProjectError::NotFound)
    }

    pub async fn list(&self) -> Result<Vec<Project>, ProjectError> {
        Ok(self.repository.list().await?)
    }

    pub async fn update(
        &self,
        id: ProjectId,
        changes: ProjectChanges,
    ) -> Result<Project, ProjectError> {
        let project = self.get(id).await?.with(changes);
        Ok(self.repository.update(&project).await?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{features::projects::fake::FakeProjects, validation::Name};

    fn service() -> ProjectService<FakeProjects> {
        ProjectService::new(FakeProjects::default())
    }

    fn new_project(name: &str) -> NewProject {
        NewProject {
            name: Name::parse("name", name).unwrap(),
            description: None,
        }
    }

    #[tokio::test]
    async fn creates_and_reads_a_project() {
        let service = service();
        let created = service.create(new_project("yRest")).await.unwrap();

        assert_eq!(service.get(created.id).await.unwrap(), created);
        assert!(!created.archived);
    }

    #[tokio::test]
    async fn a_missing_project_is_not_found() {
        let result = service().get(ProjectId::generate()).await;
        assert!(matches!(result, Err(ProjectError::NotFound)));
    }

    #[tokio::test]
    async fn archiving_keeps_the_other_fields() {
        let service = service();
        let created = service.create(new_project("yRest")).await.unwrap();
        let changes = ProjectChanges {
            archived: Some(true),
            ..ProjectChanges::default()
        };

        let updated = service.update(created.id, changes).await.unwrap();
        assert!(updated.archived);
        assert_eq!(updated.name, "yRest");
    }

    #[tokio::test]
    async fn changing_a_missing_project_is_not_found() {
        let result = service()
            .update(ProjectId::generate(), ProjectChanges::default())
            .await;
        assert!(matches!(result, Err(ProjectError::NotFound)));
    }
}
