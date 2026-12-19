//! The JSON form of a rule, shared by checks (what to verify) and runs (what was verified), and
//! its conversion to and from the domain's [`Assertion`].
//!
//! ```json
//! { "type": "status_in", "codes": [200, 204] }
//! { "type": "field_type", "pointer": "/data", "expected": "array" }
//! { "type": "max_duration", "max_ms": 500, "severity": "warning" }
//! ```
//!
//! `severity` defaults to `error`. The API stores rules in this same form, so a stored rule is
//! read back through the same validation as a new one.

use std::time::Duration;

use req_health_domain::assertion::{
    Assertion, AssertionError, AssertionKind, JsonPointer, JsonType, LatencyThreshold, Severity,
    StatusSet,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// One rule and its severity.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AssertionSpec {
    #[serde(flatten)]
    pub rule: RuleSpec,
    #[serde(default)]
    pub severity: SeveritySpec,
}

/// What a rule checks, tagged by `type`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum RuleSpec {
    StatusIn {
        codes: Vec<u16>,
    },
    BodyIsJson,
    FieldExists {
        pointer: String,
    },
    FieldType {
        pointer: String,
        expected: JsonTypeSpec,
    },
    FieldEquals {
        pointer: String,
        expected: Value,
    },
    MaxDuration {
        max_ms: u64,
    },
}

/// `error` fails the run; `warning` only marks it degraded.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SeveritySpec {
    #[default]
    Error,
    Warning,
}

/// The six JSON types, as JSON writes their names.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum JsonTypeSpec {
    Null,
    Boolean,
    Number,
    String,
    Array,
    Object,
}

impl TryFrom<&AssertionSpec> for Assertion {
    type Error = AssertionError;

    fn try_from(spec: &AssertionSpec) -> Result<Self, Self::Error> {
        let kind = match &spec.rule {
            RuleSpec::StatusIn { codes } => {
                AssertionKind::StatusIn(StatusSet::new(codes.iter().copied())?)
            }
            RuleSpec::BodyIsJson => AssertionKind::BodyIsJson,
            RuleSpec::FieldExists { pointer } => {
                AssertionKind::FieldExists(JsonPointer::try_from(pointer.as_str())?)
            }
            RuleSpec::FieldType { pointer, expected } => AssertionKind::FieldType {
                pointer: JsonPointer::try_from(pointer.as_str())?,
                expected: (*expected).into(),
            },
            RuleSpec::FieldEquals { pointer, expected } => AssertionKind::FieldEquals {
                pointer: JsonPointer::try_from(pointer.as_str())?,
                expected: expected.clone(),
            },
            RuleSpec::MaxDuration { max_ms } => {
                AssertionKind::MaxDuration(LatencyThreshold::new(Duration::from_millis(*max_ms))?)
            }
        };
        Ok(Self {
            kind,
            severity: spec.severity.into(),
        })
    }
}

impl From<&Assertion> for AssertionSpec {
    fn from(assertion: &Assertion) -> Self {
        let rule = match &assertion.kind {
            AssertionKind::StatusIn(codes) => RuleSpec::StatusIn {
                codes: codes.codes().to_vec(),
            },
            AssertionKind::BodyIsJson => RuleSpec::BodyIsJson,
            AssertionKind::FieldExists(pointer) => RuleSpec::FieldExists {
                pointer: pointer.as_str().to_owned(),
            },
            AssertionKind::FieldType { pointer, expected } => RuleSpec::FieldType {
                pointer: pointer.as_str().to_owned(),
                expected: (*expected).into(),
            },
            AssertionKind::FieldEquals { pointer, expected } => RuleSpec::FieldEquals {
                pointer: pointer.as_str().to_owned(),
                expected: expected.clone(),
            },
            AssertionKind::MaxDuration(threshold) => RuleSpec::MaxDuration {
                max_ms: u64::try_from(threshold.limit().as_millis()).unwrap_or(u64::MAX),
            },
        };
        Self {
            rule,
            severity: assertion.severity.into(),
        }
    }
}

impl From<SeveritySpec> for Severity {
    fn from(severity: SeveritySpec) -> Self {
        match severity {
            SeveritySpec::Error => Self::Error,
            SeveritySpec::Warning => Self::Warning,
        }
    }
}

impl From<Severity> for SeveritySpec {
    fn from(severity: Severity) -> Self {
        match severity {
            Severity::Error => Self::Error,
            Severity::Warning => Self::Warning,
        }
    }
}

impl From<JsonTypeSpec> for JsonType {
    fn from(json_type: JsonTypeSpec) -> Self {
        match json_type {
            JsonTypeSpec::Null => Self::Null,
            JsonTypeSpec::Boolean => Self::Boolean,
            JsonTypeSpec::Number => Self::Number,
            JsonTypeSpec::String => Self::String,
            JsonTypeSpec::Array => Self::Array,
            JsonTypeSpec::Object => Self::Object,
        }
    }
}

impl From<JsonType> for JsonTypeSpec {
    fn from(json_type: JsonType) -> Self {
        match json_type {
            JsonType::Null => Self::Null,
            JsonType::Boolean => Self::Boolean,
            JsonType::Number => Self::Number,
            JsonType::String => Self::String,
            JsonType::Array => Self::Array,
            JsonType::Object => Self::Object,
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn reads_the_documented_json() {
        let spec: AssertionSpec = serde_json::from_value(
            json!({ "type": "max_duration", "max_ms": 500, "severity": "warning" }),
        )
        .unwrap();
        assert_eq!(spec.rule, RuleSpec::MaxDuration { max_ms: 500 });
        assert_eq!(spec.severity, SeveritySpec::Warning);

        let default_severity: AssertionSpec =
            serde_json::from_value(json!({ "type": "body_is_json" })).unwrap();
        assert_eq!(default_severity.severity, SeveritySpec::Error);
    }

    #[test]
    fn round_trips_through_the_domain() {
        let spec: AssertionSpec = serde_json::from_value(
            json!({ "type": "field_equals", "pointer": "/status", "expected": "ok" }),
        )
        .unwrap();
        let assertion = Assertion::try_from(&spec).unwrap();
        assert_eq!(AssertionSpec::from(&assertion), spec);
    }

    #[test]
    fn invalid_parameters_are_rejected_by_the_domain() {
        let spec: AssertionSpec =
            serde_json::from_value(json!({ "type": "field_exists", "pointer": "data" })).unwrap();
        assert_eq!(
            Assertion::try_from(&spec),
            Err(AssertionError::InvalidPointer("data".to_owned()))
        );
    }
}
