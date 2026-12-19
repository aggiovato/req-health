//! Compares an observation with a check's assertions: one verdict per assertion and an outcome
//! for the run. Each rule family is judged in its own module (`status`, `content`, `latency`);
//! this module only routes and aggregates.

mod content;
mod latency;
mod status;

use std::time::Duration;

use serde_json::Value;

use crate::{
    assertion::{Assertion, AssertionKind, JsonType, Severity},
    observation::{FailureKind, Observation, ObservedResponse},
};
use content::JsonBody;

/// The verdicts of every assertion and the outcome they add up to.
#[derive(Debug, Clone, PartialEq)]
pub struct Evaluation {
    pub results: Vec<AssertionResult>,
    pub outcome: Outcome,
}

/// One assertion and what became of it.
#[derive(Debug, Clone, PartialEq)]
pub struct AssertionResult {
    pub assertion: Assertion,
    pub verdict: Verdict,
}

/// What became of one assertion.
#[derive(Debug, Clone, PartialEq)]
pub enum Verdict {
    /// The response meets the rule.
    Passed,
    /// The response breaks the rule, and how.
    Failed(Mismatch),
    /// There was no response to judge (spec §6.1: never recorded as met).
    NotEvaluable(FailureKind),
}

/// How a response breaks a rule: what was observed, for the report.
#[derive(Debug, Clone, PartialEq)]
pub enum Mismatch {
    StatusNotAllowed { actual: u16 },
    BodyNotJson,
    FieldMissing,
    WrongType { actual: JsonType },
    ValueMismatch { actual: Value },
    TooSlow { actual: Duration },
}

/// The outcome of a completed run (spec §10.3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    /// Every required assertion passed; `warnings` counts the broken warning-level ones.
    Passed { warnings: usize },
    /// At least one required assertion failed.
    Failed,
    /// The check could not be evaluated: no usable response.
    Error(FailureKind),
}

impl Outcome {
    /// The outcome's name, without its details (`passed`, `failed`, `error`).
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Passed { .. } => "passed",
            Self::Failed => "failed",
            Self::Error(_) => "error",
        }
    }
}

/// Evaluates `assertions` against what was observed.
pub fn evaluate(assertions: &[Assertion], observation: &Observation) -> Evaluation {
    match observation {
        Observation::Failure(failure) => Evaluation {
            results: assertions
                .iter()
                .map(|assertion| AssertionResult {
                    assertion: assertion.clone(),
                    verdict: Verdict::NotEvaluable(failure.kind),
                })
                .collect(),
            outcome: Outcome::Error(failure.kind),
        },
        Observation::Response(response) => {
            let body = JsonBody::new(&response.body);
            let results: Vec<AssertionResult> = assertions
                .iter()
                .map(|assertion| AssertionResult {
                    assertion: assertion.clone(),
                    verdict: judge(&assertion.kind, response, &body),
                })
                .collect();
            let outcome = outcome_of(&results);
            Evaluation { results, outcome }
        }
    }
}

/// Routes one rule to the module that judges its family.
fn judge(kind: &AssertionKind, response: &ObservedResponse, body: &JsonBody<'_>) -> Verdict {
    match kind {
        AssertionKind::StatusIn(allowed) => status::judge(allowed, response.status),
        AssertionKind::BodyIsJson => content::judge_is_json(body),
        AssertionKind::FieldExists(pointer) => content::judge_exists(body, pointer),
        AssertionKind::FieldType { pointer, expected } => {
            content::judge_type(body, pointer, *expected)
        }
        AssertionKind::FieldEquals { pointer, expected } => {
            content::judge_equals(body, pointer, expected)
        }
        AssertionKind::MaxDuration(threshold) => latency::judge(*threshold, response.duration),
    }
}

/// A broken required rule fails the run; broken warnings only count.
fn outcome_of(results: &[AssertionResult]) -> Outcome {
    let broken = |severity: Severity| {
        results
            .iter()
            .filter(move |result| result.assertion.severity == severity)
            .filter(|result| result.verdict != Verdict::Passed)
    };
    if broken(Severity::Error).next().is_some() {
        Outcome::Failed
    } else {
        Outcome::Passed {
            warnings: broken(Severity::Warning).count(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        assertion::{JsonPointer, LatencyThreshold, StatusSet},
        observation::TransportFailure,
    };

    fn response(status: u16, millis: u64, body: &str) -> Observation {
        Observation::Response(ObservedResponse {
            status,
            duration: Duration::from_millis(millis),
            body: body.as_bytes().to_vec(),
        })
    }

    fn status_200() -> Assertion {
        Assertion::required(AssertionKind::StatusIn(StatusSet::new([200]).unwrap()))
    }

    fn data_exists() -> Assertion {
        Assertion::required(AssertionKind::FieldExists(
            JsonPointer::try_from("/data").unwrap(),
        ))
    }

    fn slow_warning(millis: u64) -> Assertion {
        Assertion::warning(AssertionKind::MaxDuration(
            LatencyThreshold::new(Duration::from_millis(millis)).unwrap(),
        ))
    }

    #[test]
    fn passes_when_every_rule_holds() {
        let evaluation = evaluate(
            &[status_200(), data_exists()],
            &response(200, 120, r#"{"data":[]}"#),
        );
        assert_eq!(evaluation.outcome, Outcome::Passed { warnings: 0 });
    }

    #[test]
    fn a_200_with_a_missing_field_fails() {
        let evaluation = evaluate(
            &[status_200(), data_exists()],
            &response(200, 120, r#"{"items":[]}"#),
        );
        assert_eq!(evaluation.outcome, Outcome::Failed);
        assert_eq!(
            evaluation.results[1].verdict,
            Verdict::Failed(Mismatch::FieldMissing)
        );
    }

    #[test]
    fn a_broken_warning_keeps_the_run_passed() {
        let evaluation = evaluate(
            &[status_200(), slow_warning(500)],
            &response(200, 842, "{}"),
        );
        assert_eq!(evaluation.outcome, Outcome::Passed { warnings: 1 });
    }

    #[test]
    fn a_transport_failure_is_an_error_and_nothing_is_evaluable() {
        let observation = Observation::Failure(TransportFailure {
            kind: FailureKind::Timeout,
            duration: Duration::from_secs(10),
            detail: "operation timed out".to_owned(),
        });
        let evaluation = evaluate(&[status_200(), data_exists()], &observation);

        assert_eq!(evaluation.outcome, Outcome::Error(FailureKind::Timeout));
        assert!(
            evaluation
                .results
                .iter()
                .all(|result| result.verdict == Verdict::NotEvaluable(FailureKind::Timeout))
        );
    }

    #[test]
    fn an_expected_error_status_can_pass() {
        let expect_503 =
            Assertion::required(AssertionKind::StatusIn(StatusSet::new([503]).unwrap()));
        let evaluation = evaluate(&[expect_503], &response(503, 64, ""));
        assert_eq!(evaluation.outcome, Outcome::Passed { warnings: 0 });
    }
}
