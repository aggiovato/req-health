//! Check use cases: create one in a project, read, list and change it.

use super::{
    errors::CheckError,
    models::{Check, CheckChanges, CheckId, NewCheck},
    repository::CheckRepository,
};
use crate::features::projects::{ProjectId, ProjectRepository};

#[derive(Debug, Clone)]
pub struct CheckService<C, P> {
    checks: C,
    projects: P,
}

impl<C: CheckRepository, P: ProjectRepository> CheckService<C, P> {
    pub fn new(checks: C, projects: P) -> Self {
        Self { checks, projects }
    }

    /// Adds a check to a project that exists and is not archived.
    pub async fn create(
        &self,
        project_id: ProjectId,
        check: NewCheck,
    ) -> Result<Check, CheckError> {
        let project = self
            .projects
            .find(project_id)
            .await?
            .ok_or(CheckError::ProjectNotFound)?;
        if project.archived {
            return Err(CheckError::ProjectArchived);
        }
        Ok(self
            .checks
            .insert(CheckId::generate(), project_id, &check)
            .await?)
    }

    pub async fn get(&self, id: CheckId) -> Result<Check, CheckError> {
        self.checks.find(id).await?.ok_or(CheckError::NotFound)
    }

    /// The checks of a project that exists.
    pub async fn list(&self, project_id: ProjectId) -> Result<Vec<Check>, CheckError> {
        if self.projects.find(project_id).await?.is_none() {
            return Err(CheckError::ProjectNotFound);
        }
        Ok(self.checks.list_for_project(project_id).await?)
    }

    /// Applies `changes` to the check as read; refuses when another edit was saved in between, so
    /// neither edit is lost and no revision number names two definitions.
    pub async fn update(&self, id: CheckId, changes: CheckChanges) -> Result<Check, CheckError> {
        let check = self.get(id).await?.with(changes);
        self.checks.update(&check).await?.ok_or(CheckError::Changed)
    }
}

#[cfg(test)]
mod tests {
    use req_health_domain::{
        assertion::AssertionSet,
        definition::Definition,
        target::{HttpMethod, Target, TargetUrl},
    };

    use super::*;
    use crate::{
        features::{
            checks::fake::FakeChecks,
            projects::{ProjectService, fake::FakeProjects},
        },
        validation::Name,
    };

    struct Setup {
        service: CheckService<FakeChecks, FakeProjects>,
        checks: FakeChecks,
        projects: ProjectService<FakeProjects>,
    }

    fn setup() -> Setup {
        let (checks, projects) = (FakeChecks::default(), FakeProjects::default());
        Setup {
            service: CheckService::new(checks.clone(), projects.clone()),
            checks,
            projects: ProjectService::new(projects),
        }
    }

    async fn project(setup: &Setup, archived: bool) -> ProjectId {
        crate::features::projects::fake::project(&setup.projects, archived).await
    }

    fn new_check() -> NewCheck {
        NewCheck {
            name: Name::parse("name", "Products").unwrap(),
            description: None,
            definition: Definition {
                target: Target {
                    method: HttpMethod::Get,
                    url: TargetUrl::parse("https://api.example.com/products").unwrap(),
                },
                assertions: AssertionSet::default(),
            },
        }
    }

    #[tokio::test]
    async fn creates_a_check_in_revision_1() {
        let setup = setup();
        let project_id = project(&setup, false).await;

        let check = setup.service.create(project_id, new_check()).await.unwrap();
        assert_eq!(check.revision, 1);
        assert!(check.enabled);
        assert_eq!(setup.service.list(project_id).await.unwrap(), vec![check]);
    }

    #[tokio::test]
    async fn an_archived_project_takes_no_new_checks() {
        let setup = setup();
        let project_id = project(&setup, true).await;

        let result = setup.service.create(project_id, new_check()).await;
        assert!(matches!(result, Err(CheckError::ProjectArchived)));
    }

    #[tokio::test]
    async fn a_missing_project_has_no_checks() {
        let setup = setup();
        let result = setup.service.list(ProjectId::generate()).await;
        assert!(matches!(result, Err(CheckError::ProjectNotFound)));
    }

    #[tokio::test]
    async fn changing_the_url_starts_a_new_revision_and_renaming_does_not() {
        let setup = setup();
        let project_id = project(&setup, false).await;
        let check = setup.service.create(project_id, new_check()).await.unwrap();

        let renamed = CheckChanges {
            name: Some(Name::parse("name", "Catalog").unwrap()),
            ..CheckChanges::default()
        };
        let check = setup.service.update(check.id, renamed).await.unwrap();
        assert_eq!(check.revision, 1);

        let moved = CheckChanges {
            url: Some(TargetUrl::parse("https://api.example.com/v2/products").unwrap()),
            ..CheckChanges::default()
        };
        let check = setup.service.update(check.id, moved).await.unwrap();
        assert_eq!(check.revision, 2);
    }

    #[tokio::test]
    async fn an_edit_based_on_a_stale_read_is_refused() {
        let setup = setup();
        let project_id = project(&setup, false).await;
        let stale = setup.service.create(project_id, new_check()).await.unwrap();
        let renamed = CheckChanges {
            name: Some(Name::parse("name", "Catalog").unwrap()),
            ..CheckChanges::default()
        };
        setup.service.update(stale.id, renamed).await.unwrap();

        let result = setup.checks.update(&stale).await.unwrap();
        assert_eq!(result, None);
    }

    #[tokio::test]
    async fn setting_the_same_url_keeps_the_revision() {
        let setup = setup();
        let project_id = project(&setup, false).await;
        let check = setup.service.create(project_id, new_check()).await.unwrap();

        let same = CheckChanges {
            url: Some(check.definition.target.url.clone()),
            ..CheckChanges::default()
        };
        let check = setup.service.update(check.id, same).await.unwrap();
        assert_eq!(check.revision, 1);
    }
}
