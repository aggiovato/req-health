//! Run use cases: request a run, execute it in the background, read one, page a check's history
//! and recover after a restart.

use req_health_domain::{evaluation::evaluate, run::RunTrigger};

use super::{
    errors::RunError,
    models::{HistoryPage, NewRun, Recovery, Run, RunId, RunReport},
    repository::RunRepository,
};
use crate::{
    db::StorageError,
    execution::Executor,
    features::{
        checks::{CheckError, CheckId, CheckRepository},
        projects::ProjectRepository,
    },
};

#[derive(Debug, Clone)]
pub struct RunService<R, C, P> {
    runs: R,
    checks: C,
    projects: P,
    executor: Executor,
}

impl<R, C, P> RunService<R, C, P>
where
    R: RunRepository,
    C: CheckRepository,
    P: ProjectRepository,
{
    pub fn new(runs: R, checks: C, projects: P, executor: Executor) -> Self {
        Self {
            runs,
            checks,
            projects,
            executor,
        }
    }

    /// Stores a `queued` run of an enabled check of an active project and hands it to the
    /// executor. Returns at once: the caller follows the run with [`Self::get`].
    pub async fn request(&self, check_id: CheckId) -> Result<Run, RunError> {
        let check = self
            .checks
            .find(check_id)
            .await?
            .ok_or(CheckError::NotFound)?;
        if !check.enabled {
            return Err(RunError::CheckDisabled);
        }
        let project =
            self.projects.find(check.project_id).await?.ok_or_else(|| {
                StorageError::Corrupt(format!("check {} has no project", check_id.0))
            })?;
        if project.archived {
            return Err(CheckError::ProjectArchived.into());
        }

        let new_run = NewRun {
            id: RunId::generate(),
            check_id,
            check_revision: check.revision,
            trigger: RunTrigger::Manual,
            definition: check.definition,
        };
        let run = self
            .runs
            .insert(&new_run)
            .await?
            .ok_or(RunError::RunInProgress)?;
        self.dispatch(run.id);
        Ok(run)
    }

    pub async fn get(&self, id: RunId) -> Result<Run, RunError> {
        self.runs.find(id).await?.ok_or(RunError::NotFound)
    }

    /// One page of a check's history, newest first.
    pub async fn history(
        &self,
        check_id: CheckId,
        limit: u32,
        before: Option<RunId>,
    ) -> Result<HistoryPage, RunError> {
        if self.checks.find(check_id).await?.is_none() {
            return Err(CheckError::NotFound.into());
        }
        // One more than asked says whether another page follows.
        let mut runs = self
            .runs
            .list_for_check(check_id, limit + 1, before)
            .await?;
        let has_more = runs.len() > limit as usize;
        runs.truncate(limit as usize);
        let next_before = has_more.then(|| runs.last().map(|run| run.id)).flatten();
        Ok(HistoryPage { runs, next_before })
    }

    /// After a restart: runs the previous process left `running` become `interrupted` (their
    /// outcome is unknown and never invented); `queued` runs are executed again.
    pub async fn recover(&self) -> Result<Recovery, StorageError> {
        let interrupted = self.runs.interrupt_running().await?;
        let queued = self.runs.queued().await?;
        for id in &queued {
            self.dispatch(*id);
        }
        Ok(Recovery {
            interrupted,
            resumed: queued.len(),
        })
    }

    /// Executes a run in its own task. A failure to store the result is logged; the run then stays
    /// `running` and the next start marks it `interrupted`.
    fn dispatch(&self, id: RunId) {
        let service = self.clone();
        tokio::spawn(async move {
            if let Err(error) = service.execute(id).await {
                tracing::error!(run = %id.0, %error, "run could not be completed");
            }
        });
    }

    /// Waits for capacity, claims the run, observes its target, evaluates the rules and stores
    /// the result. Does nothing when the run is no longer queued. A result that cannot be stored
    /// leaves the run `interrupted`, never `running`.
    pub async fn execute(&self, id: RunId) -> Result<(), StorageError> {
        let Some(slot) = self.executor.reserve().await else {
            tracing::warn!(run = %id.0, "executor closed: the run stays queued");
            return Ok(());
        };
        let Some(run) = self.runs.start(id).await? else {
            return Ok(());
        };

        let definition = &run.definition;
        let observation = self.executor.observe(&slot, &definition.target).await;
        let evaluation = evaluate(definition.assertions.as_slice(), &observation);
        let completed = self
            .runs
            .complete(id, &RunReport::of(&observation, &evaluation))
            .await;
        if completed.is_err() {
            // A run left `running` would lock its check (one active run) until a restart.
            self.runs.interrupt(id).await?;
        }
        completed
    }
}

#[cfg(test)]
mod tests {
    use req_health_domain::{
        assertion::AssertionSet,
        definition::Definition,
        evaluation::Outcome,
        observation::FailureKind,
        run::RunStatus,
        target::{HttpMethod, Target, TargetUrl},
    };
    use req_health_runner::{HttpRunner, Limits};

    use super::*;
    use crate::{
        features::{
            checks::{Check, CheckService, fake::FakeChecks},
            projects::{ProjectService, fake::FakeProjects},
            runs::{fake::FakeRuns, models::RunState},
        },
        validation::Name,
    };

    struct Setup {
        service: RunService<FakeRuns, FakeChecks, FakeProjects>,
        runs: FakeRuns,
        checks: CheckService<FakeChecks, FakeProjects>,
        projects: ProjectService<FakeProjects>,
    }

    fn setup() -> Setup {
        let (runs, checks, projects) = (
            FakeRuns::default(),
            FakeChecks::default(),
            FakeProjects::default(),
        );
        let executor = Executor::new(HttpRunner::new(Limits::default()).unwrap(), 2);
        Setup {
            service: RunService::new(runs.clone(), checks.clone(), projects.clone(), executor),
            runs,
            checks: CheckService::new(checks, projects.clone()),
            projects: ProjectService::new(projects),
        }
    }

    /// A check pointing at a port nothing listens on: the run completes quickly with an error.
    async fn unreachable_check(setup: &Setup) -> Check {
        let project_id = crate::features::projects::fake::project(&setup.projects, false).await;
        let new_check = crate::features::checks::NewCheck {
            name: Name::parse("name", "Unreachable").unwrap(),
            description: None,
            definition: Definition {
                target: Target {
                    method: HttpMethod::Get,
                    url: TargetUrl::parse("http://127.0.0.1:9/").unwrap(),
                },
                assertions: AssertionSet::default(),
            },
        };
        setup.checks.create(project_id, new_check).await.unwrap()
    }

    fn queued_run(check: &Check) -> NewRun {
        NewRun {
            id: RunId::generate(),
            check_id: check.id,
            check_revision: check.revision,
            trigger: RunTrigger::Manual,
            definition: check.definition.clone(),
        }
    }

    #[tokio::test]
    async fn a_requested_run_starts_queued_with_the_checks_revision() {
        let setup = setup();
        let check = unreachable_check(&setup).await;

        let run = setup.service.request(check.id).await.unwrap();
        assert_eq!(run.state, RunState::Queued);
        assert_eq!(run.check_revision, check.revision);
    }

    #[tokio::test]
    async fn a_disabled_check_cannot_run() {
        let setup = setup();
        let check = unreachable_check(&setup).await;
        let disable = crate::features::checks::CheckChanges {
            enabled: Some(false),
            ..Default::default()
        };
        setup.checks.update(check.id, disable).await.unwrap();

        let result = setup.service.request(check.id).await;
        assert!(matches!(result, Err(RunError::CheckDisabled)));
    }

    #[tokio::test]
    async fn a_check_with_an_active_run_refuses_another() {
        let setup = setup();
        let check = unreachable_check(&setup).await;
        setup.runs.insert(&queued_run(&check)).await.unwrap();

        let result = setup.service.request(check.id).await;
        assert!(matches!(result, Err(RunError::RunInProgress)));
    }

    #[tokio::test]
    async fn executing_completes_the_run_with_the_transport_failure() {
        let setup = setup();
        let check = unreachable_check(&setup).await;
        let run = setup
            .runs
            .insert(&queued_run(&check))
            .await
            .unwrap()
            .unwrap();

        setup.service.execute(run.id).await.unwrap();

        let run = setup.service.get(run.id).await.unwrap();
        assert_eq!(run.state.status(), RunStatus::Completed);
        let report = run.state.into_report().unwrap();
        assert_eq!(report.outcome, Outcome::Error(FailureKind::Connection));
        assert_eq!(report.http_status, None);
    }

    #[tokio::test]
    async fn a_result_that_cannot_be_stored_interrupts_the_run() {
        let setup = setup();
        let check = unreachable_check(&setup).await;
        let run = setup
            .runs
            .insert(&queued_run(&check))
            .await
            .unwrap()
            .unwrap();
        setup.runs.refuse_results();

        assert!(setup.service.execute(run.id).await.is_err());

        let run = setup.service.get(run.id).await.unwrap();
        assert!(matches!(run.state, RunState::Interrupted { .. }));
        assert!(setup.service.request(check.id).await.is_ok());
    }

    #[tokio::test]
    async fn recovery_interrupts_running_runs_without_an_outcome() {
        let setup = setup();
        let check = unreachable_check(&setup).await;
        let run = setup
            .runs
            .insert(&queued_run(&check))
            .await
            .unwrap()
            .unwrap();
        setup.runs.start(run.id).await.unwrap();

        let recovery = setup.service.recover().await.unwrap();
        assert_eq!(recovery.interrupted, 1);

        let run = setup.service.get(run.id).await.unwrap();
        assert!(matches!(run.state, RunState::Interrupted { .. }));
    }

    #[tokio::test]
    async fn history_of_a_missing_check_is_not_found() {
        let result = setup().service.history(CheckId::generate(), 20, None).await;
        assert!(matches!(result, Err(RunError::Check(CheckError::NotFound))));
    }
}
