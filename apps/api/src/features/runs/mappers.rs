//! Run records → contract responses.

use req_health_contracts::{
    checks::CheckDefinition,
    runs::{FailureSpec, RunPage, RunResponse, RunResult, millis},
};
use req_health_domain::evaluation::Outcome;

use super::models::{HistoryPage, Run, RunReport};

impl From<Run> for RunResponse {
    fn from(run: Run) -> Self {
        Self {
            id: run.id.0,
            check_id: run.check_id.0,
            check_revision: run.check_revision,
            trigger: run.trigger.into(),
            status: run.state.status().into(),
            definition: CheckDefinition::from(&run.definition),
            requested_at: run.requested_at,
            started_at: run.state.started_at(),
            finished_at: run.state.finished_at(),
            result: run.state.into_report().map(RunResult::from),
        }
    }
}

impl From<RunReport> for RunResult {
    fn from(report: RunReport) -> Self {
        let (warnings, failure) = match report.outcome {
            Outcome::Passed { warnings } => (u32::try_from(warnings).unwrap_or(u32::MAX), None),
            Outcome::Failed => (0, None),
            Outcome::Error(kind) => (
                0,
                Some(FailureSpec {
                    kind: kind.into(),
                    detail: report.failure_detail.unwrap_or_default(),
                }),
            ),
        };
        Self {
            outcome: report.outcome.into(),
            warnings,
            http_status: report.http_status,
            duration_ms: millis(report.duration),
            failure,
            assertions: report.results,
        }
    }
}

impl From<HistoryPage> for RunPage {
    fn from(page: HistoryPage) -> Self {
        Self {
            items: page.runs.into_iter().map(RunResponse::from).collect(),
            next_before: page.next_before.map(|run| run.0),
        }
    }
}
