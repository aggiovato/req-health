//! `RunRepository` on PostgreSQL. The outcome is spread over columns (`outcome`, `warnings`,
//! `failure_kind`) so it can be queried; the rule results and the definition are JSONB in the
//! contract's format. The table's constraints refuse an outcome before completion.

use std::time::Duration;

use req_health_contracts::{checks::CheckDefinition, runs::AssertionResultSpec};
use req_health_domain::{
    definition::Definition,
    evaluation::Outcome,
    run::{RunStatus, RunTrigger},
};
use sqlx::{PgPool, types::Json};
use time::OffsetDateTime;
use uuid::Uuid;

use super::{
    models::{NewRun, Run, RunId, RunReport, RunState},
    repository::RunRepository,
};
use crate::{db::StorageError, features::checks::CheckId};

/// The unique index that allows one active run per check (see the migration).
const ONE_ACTIVE_PER_CHECK: &str = "check_runs_one_active_per_check";

#[derive(Debug, Clone)]
pub struct PgRunRepository {
    pool: PgPool,
}

impl PgRunRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

/// A `check_runs` row as SQLx reads it.
struct RunRow {
    id: Uuid,
    check_id: Uuid,
    check_revision: i32,
    definition: Json<CheckDefinition>,
    trigger: String,
    status: String,
    requested_at: OffsetDateTime,
    started_at: Option<OffsetDateTime>,
    finished_at: Option<OffsetDateTime>,
    outcome: Option<String>,
    warnings: Option<i32>,
    http_status: Option<i32>,
    duration_us: Option<i64>,
    failure_kind: Option<String>,
    failure_detail: Option<String>,
    results: Option<Json<Vec<AssertionResultSpec>>>,
}

impl TryFrom<RunRow> for Run {
    type Error = StorageError;

    fn try_from(row: RunRow) -> Result<Self, Self::Error> {
        let id = row.id;
        let corrupt = |what: &str| StorageError::Corrupt(format!("run {id}: {what}"));

        let trigger: RunTrigger = row.trigger.parse().map_err(|_| corrupt("trigger"))?;
        let definition = Definition::try_from(&row.definition.0)
            .map_err(|error| corrupt(&format!("definition: {error}")))?;
        let check_revision =
            u32::try_from(row.check_revision).map_err(|_| corrupt("check_revision"))?;

        let status: RunStatus = row.status.parse().map_err(|_| corrupt("status"))?;
        let started_at = || row.started_at.ok_or_else(|| corrupt("started_at"));
        let finished_at = || row.finished_at.ok_or_else(|| corrupt("finished_at"));
        let state = match status {
            RunStatus::Queued => RunState::Queued,
            RunStatus::Running => RunState::Running {
                started_at: started_at()?,
            },
            RunStatus::Interrupted => RunState::Interrupted {
                started_at: started_at()?,
                finished_at: finished_at()?,
            },
            RunStatus::Completed => RunState::Completed {
                started_at: started_at()?,
                finished_at: finished_at()?,
                report: RunReport {
                    outcome: row
                        .outcome
                        .as_deref()
                        .and_then(|name| {
                            outcome_from(name, row.warnings, row.failure_kind.as_deref())
                        })
                        .ok_or_else(|| corrupt("outcome"))?,
                    http_status: row
                        .http_status
                        .map(u16::try_from)
                        .transpose()
                        .map_err(|_| corrupt("http_status"))?,
                    duration: row
                        .duration_us
                        .and_then(|micros| u64::try_from(micros).ok())
                        .map(Duration::from_micros)
                        .ok_or_else(|| corrupt("duration"))?,
                    failure_detail: row.failure_detail,
                    results: row.results.map_or_else(Vec::new, |results| results.0),
                },
            },
        };

        Ok(Self {
            id: RunId(row.id),
            check_id: CheckId(row.check_id),
            check_revision,
            trigger,
            definition,
            requested_at: row.requested_at,
            state,
        })
    }
}

/// The outcome stored over three columns: its name, its warnings and its failure kind.
fn outcome_from(name: &str, warnings: Option<i32>, failure: Option<&str>) -> Option<Outcome> {
    match name {
        "passed" => Some(Outcome::Passed {
            warnings: usize::try_from(warnings?).ok()?,
        }),
        "failed" => Some(Outcome::Failed),
        "error" => failure?.parse().ok().map(Outcome::Error),
        _ => None,
    }
}

fn is_one_active_violation(error: &sqlx::Error) -> bool {
    matches!(error, sqlx::Error::Database(database) if database.constraint() == Some(ONE_ACTIVE_PER_CHECK))
}

impl RunRepository for PgRunRepository {
    async fn insert(&self, run: &NewRun) -> Result<Option<Run>, StorageError> {
        let revision = i32::try_from(run.check_revision)
            .map_err(|_| StorageError::Corrupt("check revision out of range".to_owned()))?;
        let inserted = sqlx::query_as!(
            RunRow,
            r#"INSERT INTO check_runs (id, check_id, check_revision, definition, trigger, status)
               VALUES ($1, $2, $3, $4, $5, 'queued')
               RETURNING id, check_id, check_revision,
                         definition AS "definition: Json<CheckDefinition>",
                         trigger, status, requested_at, started_at, finished_at, outcome,
                         warnings, http_status, duration_us, failure_kind, failure_detail,
                         results AS "results: Json<Vec<AssertionResultSpec>>""#,
            run.id.0,
            run.check_id.0,
            revision,
            Json(CheckDefinition::from(&run.definition)) as _,
            run.trigger.as_str(),
        )
        .fetch_one(&self.pool)
        .await;

        match inserted {
            Ok(row) => Run::try_from(row).map(Some),
            Err(error) if is_one_active_violation(&error) => Ok(None),
            Err(error) => Err(error.into()),
        }
    }

    async fn find(&self, id: RunId) -> Result<Option<Run>, StorageError> {
        let row = sqlx::query_as!(
            RunRow,
            r#"SELECT id, check_id, check_revision,
                      definition AS "definition: Json<CheckDefinition>",
                      trigger, status, requested_at, started_at, finished_at, outcome,
                      warnings, http_status, duration_us, failure_kind, failure_detail,
                      results AS "results: Json<Vec<AssertionResultSpec>>"
               FROM check_runs WHERE id = $1"#,
            id.0,
        )
        .fetch_optional(&self.pool)
        .await?;
        row.map(Run::try_from).transpose()
    }

    async fn list_for_check(
        &self,
        check_id: CheckId,
        limit: u32,
        before: Option<RunId>,
    ) -> Result<Vec<Run>, StorageError> {
        let rows = sqlx::query_as!(
            RunRow,
            r#"SELECT id, check_id, check_revision,
                      definition AS "definition: Json<CheckDefinition>",
                      trigger, status, requested_at, started_at, finished_at, outcome,
                      warnings, http_status, duration_us, failure_kind, failure_detail,
                      results AS "results: Json<Vec<AssertionResultSpec>>"
               FROM check_runs
               WHERE check_id = $1 AND ($2::uuid IS NULL OR id < $2)
               ORDER BY id DESC
               LIMIT $3"#,
            check_id.0,
            before.map(|run| run.0),
            i64::from(limit),
        )
        .fetch_all(&self.pool)
        .await?;
        rows.into_iter().map(Run::try_from).collect()
    }

    async fn start(&self, id: RunId) -> Result<Option<Run>, StorageError> {
        let row = sqlx::query_as!(
            RunRow,
            r#"UPDATE check_runs SET status = 'running', started_at = now()
               WHERE id = $1 AND status = 'queued'
               RETURNING id, check_id, check_revision,
                         definition AS "definition: Json<CheckDefinition>",
                         trigger, status, requested_at, started_at, finished_at, outcome,
                         warnings, http_status, duration_us, failure_kind, failure_detail,
                         results AS "results: Json<Vec<AssertionResultSpec>>""#,
            id.0,
        )
        .fetch_optional(&self.pool)
        .await?;
        row.map(Run::try_from).transpose()
    }

    async fn complete(&self, id: RunId, report: &RunReport) -> Result<(), StorageError> {
        let out_of_range =
            |what: &str| StorageError::Corrupt(format!("run {}: {what} out of range", id.0));
        let warnings = match report.outcome {
            Outcome::Passed { warnings } => {
                i32::try_from(warnings).map_err(|_| out_of_range("warnings"))?
            }
            Outcome::Failed | Outcome::Error(_) => 0,
        };
        let failure_kind = match report.outcome {
            Outcome::Error(kind) => Some(kind.as_str()),
            Outcome::Passed { .. } | Outcome::Failed => None,
        };
        let duration_us =
            i64::try_from(report.duration.as_micros()).map_err(|_| out_of_range("duration"))?;

        sqlx::query!(
            r#"UPDATE check_runs
               SET status = 'completed', finished_at = now(), outcome = $2, warnings = $3,
                   http_status = $4, duration_us = $5, failure_kind = $6, failure_detail = $7,
                   results = $8
               WHERE id = $1 AND status = 'running'"#,
            id.0,
            report.outcome.as_str(),
            warnings,
            report.http_status.map(i32::from),
            duration_us,
            failure_kind,
            report.failure_detail.as_deref(),
            Json(&report.results) as _,
        )
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    async fn interrupt(&self, id: RunId) -> Result<(), StorageError> {
        sqlx::query!(
            "UPDATE check_runs SET status = 'interrupted', finished_at = now()
             WHERE id = $1 AND status = 'running'",
            id.0,
        )
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    async fn interrupt_running(&self) -> Result<u64, StorageError> {
        let result = sqlx::query!(
            "UPDATE check_runs SET status = 'interrupted', finished_at = now()
             WHERE status = 'running'"
        )
        .execute(&self.pool)
        .await?;
        Ok(result.rows_affected())
    }

    async fn queued(&self) -> Result<Vec<RunId>, StorageError> {
        let ids =
            sqlx::query_scalar!("SELECT id FROM check_runs WHERE status = 'queued' ORDER BY id")
                .fetch_all(&self.pool)
                .await?;
        Ok(ids.into_iter().map(RunId).collect())
    }
}
