//! `AppState`: the composition root. The one place that picks implementations (PostgreSQL
//! repositories, the shared executor) and builds every feature's service.

use sqlx::PgPool;

use crate::{
    execution::Executor,
    features::{
        checks::{CheckService, PgCheckRepository},
        projects::{PgProjectRepository, ProjectService},
        runs::{PgRunRepository, RunService},
    },
};

pub type Projects = ProjectService<PgProjectRepository>;
pub type Checks = CheckService<PgCheckRepository, PgProjectRepository>;
pub type Runs = RunService<PgRunRepository, PgCheckRepository, PgProjectRepository>;

/// Shared by every handler. Cheap to clone: services hold pools and `Arc`s.
#[derive(Debug, Clone)]
pub struct AppState {
    pub pool: PgPool,
    pub projects: Projects,
    pub checks: Checks,
    pub runs: Runs,
}

impl AppState {
    pub fn new(pool: PgPool, executor: Executor) -> Self {
        let projects = PgProjectRepository::new(pool.clone());
        let checks = PgCheckRepository::new(pool.clone());
        let runs = PgRunRepository::new(pool.clone());
        Self {
            projects: ProjectService::new(projects.clone()),
            checks: CheckService::new(checks.clone(), projects.clone()),
            runs: RunService::new(runs, checks, projects, executor),
            pool,
        }
    }
}
