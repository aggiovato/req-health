//! Run records: where a run is in its life, what it executed and, once completed, what it found.

use std::time::Duration;

use req_health_contracts::runs::AssertionResultSpec;
use req_health_domain::{
    definition::Definition,
    evaluation::{Evaluation, Outcome},
    observation::Observation,
    run::{RunStatus, RunTrigger},
};
use time::OffsetDateTime;
use uuid::Uuid;

use crate::features::checks::CheckId;

/// A run's id. Time-ordered, so it also orders a check's history.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct RunId(pub Uuid);

impl RunId {
    pub fn generate() -> Self {
        Self(Uuid::now_v7())
    }
}

/// A stored run.
#[derive(Debug, Clone, PartialEq)]
pub struct Run {
    pub id: RunId,
    pub check_id: CheckId,
    pub check_revision: u32,
    pub trigger: RunTrigger,
    /// What the run executes, copied from the check when the run was requested.
    pub definition: Definition,
    pub requested_at: OffsetDateTime,
    pub state: RunState,
}

/// Where a run is in its life, with what each step carries. Only a completed run has a report:
/// an outcome before completion cannot be built.
#[derive(Debug, Clone, PartialEq)]
pub enum RunState {
    Queued,
    Running {
        started_at: OffsetDateTime,
    },
    Completed {
        started_at: OffsetDateTime,
        finished_at: OffsetDateTime,
        report: RunReport,
    },
    /// Left running by a process that stopped; its outcome is unknown and never invented.
    Interrupted {
        started_at: OffsetDateTime,
        finished_at: OffsetDateTime,
    },
}

impl RunState {
    pub fn status(&self) -> RunStatus {
        match self {
            Self::Queued => RunStatus::Queued,
            Self::Running { .. } => RunStatus::Running,
            Self::Completed { .. } => RunStatus::Completed,
            Self::Interrupted { .. } => RunStatus::Interrupted,
        }
    }

    pub fn started_at(&self) -> Option<OffsetDateTime> {
        match self {
            Self::Queued => None,
            Self::Running { started_at }
            | Self::Completed { started_at, .. }
            | Self::Interrupted { started_at, .. } => Some(*started_at),
        }
    }

    pub fn finished_at(&self) -> Option<OffsetDateTime> {
        match self {
            Self::Queued | Self::Running { .. } => None,
            Self::Completed { finished_at, .. } | Self::Interrupted { finished_at, .. } => {
                Some(*finished_at)
            }
        }
    }

    /// The report of a completed run.
    pub fn into_report(self) -> Option<RunReport> {
        match self {
            Self::Completed { report, .. } => Some(report),
            Self::Queued | Self::Running { .. } | Self::Interrupted { .. } => None,
        }
    }
}

/// A run to store as `queued`.
#[derive(Debug, Clone, PartialEq)]
pub struct NewRun {
    pub id: RunId,
    pub check_id: CheckId,
    pub check_revision: u32,
    pub trigger: RunTrigger,
    pub definition: Definition,
}

/// What a completed run found.
#[derive(Debug, Clone, PartialEq)]
pub struct RunReport {
    pub outcome: Outcome,
    /// The status code received; `None` when no response arrived.
    pub http_status: Option<u16>,
    /// The HTTP operation, without the time spent queued.
    pub duration: Duration,
    /// Sanitized detail of a transport failure (only with an `Error` outcome).
    pub failure_detail: Option<String>,
    /// Kept in the contract's format: results are only ever shown, never evaluated again.
    pub results: Vec<AssertionResultSpec>,
}

/// One page of a check's history, newest first.
#[derive(Debug, Clone, PartialEq)]
pub struct HistoryPage {
    pub runs: Vec<Run>,
    /// Where the next page starts; `None` on the last page.
    pub next_before: Option<RunId>,
}

/// What a startup recovery did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Recovery {
    /// Runs left `running` by the previous process, now `interrupted`.
    pub interrupted: u64,
    /// `queued` runs handed to the executor again.
    pub resumed: usize,
}

impl RunReport {
    /// The report of an observation and its evaluation.
    pub fn of(observation: &Observation, evaluation: &Evaluation) -> Self {
        let (http_status, failure_detail) = match observation {
            Observation::Response(response) => (Some(response.status), None),
            Observation::Failure(failure) => (None, Some(failure.detail.clone())),
        };
        Self {
            outcome: evaluation.outcome,
            http_status,
            duration: observation.duration(),
            failure_detail,
            results: evaluation
                .results
                .iter()
                .map(AssertionResultSpec::from)
                .collect(),
        }
    }
}
