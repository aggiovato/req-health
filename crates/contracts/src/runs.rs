//! `/api/v1/checks/{id}/runs` and `/api/v1/runs/{id}`: one execution of a check, its lifecycle
//! and, once completed, its result.

use std::time::Duration;

use req_health_domain::{
    evaluation::{AssertionResult, Mismatch, Outcome, Verdict},
    observation::FailureKind,
    run::{RunStatus, RunTrigger},
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use time::OffsetDateTime;
use uuid::Uuid;

use crate::{
    assertions::{AssertionSpec, JsonTypeSpec},
    checks::CheckDefinition,
};

/// A run as the API returns it. `result` is present only when `status` is `completed`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RunResponse {
    pub id: Uuid,
    pub check_id: Uuid,
    pub check_revision: u32,
    pub trigger: RunTriggerSpec,
    pub status: RunStatusSpec,
    /// The definition the run executed, unaffected by later edits of the check.
    pub definition: CheckDefinition,
    #[serde(with = "time::serde::rfc3339")]
    pub requested_at: OffsetDateTime,
    #[serde(with = "time::serde::rfc3339::option")]
    pub started_at: Option<OffsetDateTime>,
    #[serde(with = "time::serde::rfc3339::option")]
    pub finished_at: Option<OffsetDateTime>,
    pub result: Option<RunResult>,
}

/// `GET /checks/{id}/runs?limit=&before=`: newest first. Pass `next_before` as `before` for the
/// next page; it is absent on the last one.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RunPage {
    pub items: Vec<RunResponse>,
    pub next_before: Option<Uuid>,
}

/// What a completed run found.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RunResult {
    pub outcome: OutcomeSpec,
    /// Broken warning-level rules (only meaningful when `outcome` is `passed`).
    pub warnings: u32,
    /// The status code received; absent when no response arrived.
    pub http_status: Option<u16>,
    /// Duration of the HTTP operation, without the time spent queued.
    pub duration_ms: f64,
    /// Why no usable response was observed (only when `outcome` is `error`).
    pub failure: Option<FailureSpec>,
    pub assertions: Vec<AssertionResultSpec>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RunStatusSpec {
    Queued,
    Running,
    Completed,
    Interrupted,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RunTriggerSpec {
    Manual,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OutcomeSpec {
    Passed,
    Failed,
    Error,
}

/// A transport failure: its category and a sanitized technical detail.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FailureSpec {
    pub kind: FailureKindSpec,
    pub detail: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FailureKindSpec {
    Timeout,
    Dns,
    Connection,
    Tls,
    BodyTooLarge,
    Other,
}

/// One rule and what became of it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AssertionResultSpec {
    pub assertion: AssertionSpec,
    pub verdict: VerdictSpec,
}

/// `{ "status": "passed" }`, `{ "status": "failed", "mismatch": … }` or
/// `{ "status": "not_evaluable", "failure": "timeout" }`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum VerdictSpec {
    Passed,
    Failed { mismatch: MismatchSpec },
    NotEvaluable { failure: FailureKindSpec },
}

/// How the response broke the rule, with what was observed.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum MismatchSpec {
    StatusNotAllowed { actual: u16 },
    BodyNotJson,
    FieldMissing,
    WrongType { actual: JsonTypeSpec },
    ValueMismatch { actual: Value },
    TooSlow { actual_ms: f64 },
}

/// Milliseconds with a fraction, as every duration of the contract is written. Rounded to whole
/// microseconds, so 131.73 ms is not written as 131.73000000000002.
pub fn millis(duration: Duration) -> f64 {
    (duration.as_secs_f64() * 1_000_000.0).round() / 1000.0
}

impl From<RunStatus> for RunStatusSpec {
    fn from(status: RunStatus) -> Self {
        match status {
            RunStatus::Queued => Self::Queued,
            RunStatus::Running => Self::Running,
            RunStatus::Completed => Self::Completed,
            RunStatus::Interrupted => Self::Interrupted,
        }
    }
}

impl From<RunTrigger> for RunTriggerSpec {
    fn from(trigger: RunTrigger) -> Self {
        match trigger {
            RunTrigger::Manual => Self::Manual,
        }
    }
}

impl From<Outcome> for OutcomeSpec {
    fn from(outcome: Outcome) -> Self {
        match outcome {
            Outcome::Passed { .. } => Self::Passed,
            Outcome::Failed => Self::Failed,
            Outcome::Error(_) => Self::Error,
        }
    }
}

impl From<FailureKind> for FailureKindSpec {
    fn from(kind: FailureKind) -> Self {
        match kind {
            FailureKind::Timeout => Self::Timeout,
            FailureKind::Dns => Self::Dns,
            FailureKind::Connection => Self::Connection,
            FailureKind::Tls => Self::Tls,
            FailureKind::BodyTooLarge => Self::BodyTooLarge,
            FailureKind::Other => Self::Other,
        }
    }
}

impl From<&AssertionResult> for AssertionResultSpec {
    fn from(result: &AssertionResult) -> Self {
        Self {
            assertion: AssertionSpec::from(&result.assertion),
            verdict: VerdictSpec::from(&result.verdict),
        }
    }
}

impl From<&Verdict> for VerdictSpec {
    fn from(verdict: &Verdict) -> Self {
        match verdict {
            Verdict::Passed => Self::Passed,
            Verdict::Failed(mismatch) => Self::Failed {
                mismatch: MismatchSpec::from(mismatch),
            },
            Verdict::NotEvaluable(kind) => Self::NotEvaluable {
                failure: (*kind).into(),
            },
        }
    }
}

impl From<&Mismatch> for MismatchSpec {
    fn from(mismatch: &Mismatch) -> Self {
        match mismatch {
            Mismatch::StatusNotAllowed { actual } => Self::StatusNotAllowed { actual: *actual },
            Mismatch::BodyNotJson => Self::BodyNotJson,
            Mismatch::FieldMissing => Self::FieldMissing,
            Mismatch::WrongType { actual } => Self::WrongType {
                actual: (*actual).into(),
            },
            Mismatch::ValueMismatch { actual } => Self::ValueMismatch {
                actual: actual.clone(),
            },
            Mismatch::TooSlow { actual } => Self::TooSlow {
                actual_ms: millis(*actual),
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn durations_are_written_in_whole_microseconds() {
        assert!((millis(Duration::from_micros(131_730)) - 131.73).abs() < f64::EPSILON);
        assert_eq!(
            serde_json::to_string(&millis(Duration::from_micros(131_730))).unwrap(),
            "131.73"
        );
    }

    #[test]
    fn verdicts_are_tagged_by_status() {
        let failed = VerdictSpec::from(&Verdict::Failed(Mismatch::WrongType {
            actual: req_health_domain::assertion::JsonType::Object,
        }));
        assert_eq!(
            serde_json::to_value(failed).unwrap(),
            json!({ "status": "failed", "mismatch": { "kind": "wrong_type", "actual": "object" } })
        );

        let not_evaluable = VerdictSpec::from(&Verdict::NotEvaluable(FailureKind::Timeout));
        assert_eq!(
            serde_json::to_value(not_evaluable).unwrap(),
            json!({ "status": "not_evaluable", "failure": "timeout" })
        );
    }
}
