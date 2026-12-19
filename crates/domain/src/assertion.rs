//! The rules a response must meet, each with a severity. Every rule type validates its parameters
//! when it is built, so an `Assertion` that exists can always be evaluated.

use std::{fmt, str::FromStr, time::Duration};

use serde_json::Value;

/// How much a broken rule matters (spec §6.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Severity {
    /// A broken rule fails the run.
    Error,
    /// A broken rule keeps the run passed but marks it degraded (for example «slow»).
    Warning,
}

/// One rule and its severity.
#[derive(Debug, Clone, PartialEq)]
pub struct Assertion {
    pub kind: AssertionKind,
    pub severity: Severity,
}

impl Assertion {
    /// A rule whose failure fails the run.
    pub fn required(kind: AssertionKind) -> Self {
        Self {
            kind,
            severity: Severity::Error,
        }
    }

    /// A rule whose failure is only a warning.
    pub fn warning(kind: AssertionKind) -> Self {
        Self {
            kind,
            severity: Severity::Warning,
        }
    }
}

/// What a rule checks.
#[derive(Debug, Clone, PartialEq)]
pub enum AssertionKind {
    /// The status code is one of these.
    StatusIn(StatusSet),
    /// The body parses as JSON.
    BodyIsJson,
    /// The JSON body has a value at this pointer.
    FieldExists(JsonPointer),
    /// The value at this pointer has this JSON type.
    FieldType {
        pointer: JsonPointer,
        expected: JsonType,
    },
    /// The value at this pointer equals this JSON value.
    FieldEquals {
        pointer: JsonPointer,
        expected: Value,
    },
    /// The HTTP operation took at most this long.
    MaxDuration(LatencyThreshold),
}

/// A parameter that cannot make a valid rule.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum AssertionError {
    #[error("at least one status code is required")]
    EmptyStatusSet,
    #[error("{0} is not an HTTP status code (100–599)")]
    InvalidStatus(u16),
    #[error(
        "{0:?} is not a JSON Pointer: it must be empty or start with «/» (for example /data/0/id)"
    )]
    InvalidPointer(String),
    #[error("a latency threshold must be greater than zero")]
    ZeroThreshold,
    #[error("{0:?} is not a JSON type (null, boolean, number, string, array, object)")]
    UnknownJsonType(String),
    #[error("a check needs at least one rule")]
    NoAssertions,
    #[error("a check may hold at most {max} rules")]
    TooManyAssertions { max: usize },
}

/// The rules of one check, in order: at least one, at most [`AssertionSet::MAX`]. Without rules
/// given, a check expects a successful status (`Default`, the 200 of [`StatusSet::default`]).
#[derive(Debug, Clone, PartialEq)]
pub struct AssertionSet(Vec<Assertion>);

impl AssertionSet {
    /// The most rules one check may hold, so a run's report stays readable.
    pub const MAX: usize = 20;

    pub fn new(assertions: Vec<Assertion>) -> Result<Self, AssertionError> {
        if assertions.is_empty() {
            return Err(AssertionError::NoAssertions);
        }
        if assertions.len() > Self::MAX {
            return Err(AssertionError::TooManyAssertions { max: Self::MAX });
        }
        Ok(Self(assertions))
    }

    pub fn as_slice(&self) -> &[Assertion] {
        &self.0
    }
}

impl Default for AssertionSet {
    /// One required rule: the status is 200.
    fn default() -> Self {
        Self(vec![Assertion::required(AssertionKind::StatusIn(
            StatusSet::default(),
        ))])
    }
}

/// A non-empty set of HTTP status codes, sorted and without duplicates.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StatusSet(Vec<u16>);

impl StatusSet {
    pub fn new(codes: impl IntoIterator<Item = u16>) -> Result<Self, AssertionError> {
        let mut codes: Vec<u16> = codes.into_iter().collect();
        if let Some(&invalid) = codes.iter().find(|code| !(100..=599).contains(*code)) {
            return Err(AssertionError::InvalidStatus(invalid));
        }
        codes.sort_unstable();
        codes.dedup();
        if codes.is_empty() {
            return Err(AssertionError::EmptyStatusSet);
        }
        Ok(Self(codes))
    }

    pub fn contains(&self, status: u16) -> bool {
        self.0.binary_search(&status).is_ok()
    }

    pub fn codes(&self) -> &[u16] {
        &self.0
    }
}

impl Default for StatusSet {
    /// `200`: what a check expects when no status is given (the CLI and the API alike).
    fn default() -> Self {
        Self(vec![200])
    }
}

/// A JSON Pointer (RFC 6901) into the response body, such as `/data/0/id`. The empty pointer is
/// the whole document.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JsonPointer(String);

impl JsonPointer {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<&str> for JsonPointer {
    type Error = AssertionError;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        if value.is_empty() || value.starts_with('/') {
            Ok(Self(value.to_owned()))
        } else {
            Err(AssertionError::InvalidPointer(value.to_owned()))
        }
    }
}

impl fmt::Display for JsonPointer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(if self.0.is_empty() { "/" } else { &self.0 })
    }
}

/// The six JSON types.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JsonType {
    Null,
    Boolean,
    Number,
    String,
    Array,
    Object,
}

impl JsonType {
    /// The type of a JSON value.
    pub fn of(value: &Value) -> Self {
        match value {
            Value::Null => Self::Null,
            Value::Bool(_) => Self::Boolean,
            Value::Number(_) => Self::Number,
            Value::String(_) => Self::String,
            Value::Array(_) => Self::Array,
            Value::Object(_) => Self::Object,
        }
    }

    /// The type's name as JSON documents use it.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Null => "null",
            Self::Boolean => "boolean",
            Self::Number => "number",
            Self::String => "string",
            Self::Array => "array",
            Self::Object => "object",
        }
    }
}

impl FromStr for JsonType {
    type Err = AssertionError;

    fn from_str(name: &str) -> Result<Self, Self::Err> {
        match name.trim().to_ascii_lowercase().as_str() {
            "null" => Ok(Self::Null),
            "boolean" | "bool" => Ok(Self::Boolean),
            "number" => Ok(Self::Number),
            "string" => Ok(Self::String),
            "array" => Ok(Self::Array),
            "object" => Ok(Self::Object),
            _ => Err(AssertionError::UnknownJsonType(name.to_owned())),
        }
    }
}

impl fmt::Display for JsonType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// The longest acceptable duration of the HTTP operation; never zero.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LatencyThreshold(Duration);

impl LatencyThreshold {
    pub fn new(limit: Duration) -> Result<Self, AssertionError> {
        if limit.is_zero() {
            Err(AssertionError::ZeroThreshold)
        } else {
            Ok(Self(limit))
        }
    }

    pub fn limit(self) -> Duration {
        self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn status_set_is_sorted_and_deduplicated() {
        let set = StatusSet::new([204, 200, 204]).unwrap();
        assert_eq!(set.codes(), &[200, 204]);
        assert!(set.contains(204));
        assert!(!set.contains(201));
    }

    #[test]
    fn status_set_rejects_empty_and_out_of_range() {
        assert_eq!(StatusSet::new([]), Err(AssertionError::EmptyStatusSet));
        assert_eq!(
            StatusSet::new([200, 700]),
            Err(AssertionError::InvalidStatus(700))
        );
    }

    #[test]
    fn pointer_must_start_with_a_slash() {
        assert!(JsonPointer::try_from("/data/0/id").is_ok());
        assert!(JsonPointer::try_from("").is_ok());
        assert_eq!(
            JsonPointer::try_from("data"),
            Err(AssertionError::InvalidPointer("data".to_owned()))
        );
    }

    #[test]
    fn json_type_parses_its_names() {
        assert_eq!("Array".parse::<JsonType>(), Ok(JsonType::Array));
        assert_eq!("bool".parse::<JsonType>(), Ok(JsonType::Boolean));
        assert!("list".parse::<JsonType>().is_err());
    }

    #[test]
    fn an_assertion_set_holds_one_to_twenty_rules() {
        let json = || Assertion::required(AssertionKind::BodyIsJson);
        assert_eq!(AssertionSet::new(vec![]), Err(AssertionError::NoAssertions));
        assert!(AssertionSet::new(vec![json(); AssertionSet::MAX]).is_ok());
        assert_eq!(
            AssertionSet::new(vec![json(); AssertionSet::MAX + 1]),
            Err(AssertionError::TooManyAssertions {
                max: AssertionSet::MAX
            })
        );
    }

    #[test]
    fn the_default_set_expects_200() {
        let set = AssertionSet::default();
        assert_eq!(
            set.as_slice(),
            [Assertion::required(AssertionKind::StatusIn(
                StatusSet::new([200]).unwrap()
            ))]
        );
    }

    #[test]
    fn threshold_cannot_be_zero() {
        assert_eq!(
            LatencyThreshold::new(Duration::ZERO),
            Err(AssertionError::ZeroThreshold)
        );
    }
}
