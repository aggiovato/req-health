//! `/api/v1/projects/{id}/checks` and `/api/v1/checks/{id}`: what to call and what «working»
//! means for it.

use req_health_domain::{
    assertion::{Assertion, AssertionError, AssertionSet},
    definition::Definition,
    target::{HttpMethod, Target, TargetError, TargetUrl},
};
use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use uuid::Uuid;

use crate::assertions::AssertionSpec;

/// The HTTP method of a check, as JSON writes it (`"GET"`, `"HEAD"`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum MethodSpec {
    #[default]
    Get,
    Head,
}

impl From<MethodSpec> for HttpMethod {
    fn from(method: MethodSpec) -> Self {
        match method {
            MethodSpec::Get => Self::Get,
            MethodSpec::Head => Self::Head,
        }
    }
}

impl From<HttpMethod> for MethodSpec {
    fn from(method: HttpMethod) -> Self {
        match method {
            HttpMethod::Get => Self::Get,
            HttpMethod::Head => Self::Head,
        }
    }
}

/// `POST /projects/{id}/checks`. Without `assertions` the check expects a `200`; an explicit empty
/// list is rejected.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CreateCheckRequest {
    pub name: String,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub method: MethodSpec,
    pub url: String,
    #[serde(default)]
    pub assertions: Option<Vec<AssertionSpec>>,
}

/// `PATCH /checks/{id}`: only the fields present change. Changing the method, the URL or the
/// rules starts a new revision; past runs keep the definition they ran with.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct UpdateCheckRequest {
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub method: Option<MethodSpec>,
    #[serde(default)]
    pub url: Option<String>,
    #[serde(default)]
    pub assertions: Option<Vec<AssertionSpec>>,
    #[serde(default)]
    pub enabled: Option<bool>,
}

/// What a run executes: the request and its rules. Each run stores the definition it ran with.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CheckDefinition {
    pub method: MethodSpec,
    pub url: String,
    pub assertions: Vec<AssertionSpec>,
}

/// Why a definition from JSON is not a valid [`Definition`]. Names the field and, for a rule, its
/// position, so a client can point at it.
#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum DefinitionError {
    #[error("url: {0}")]
    Url(#[from] TargetError),
    #[error("assertions[{index}]: {error}")]
    Assertion { index: usize, error: AssertionError },
    #[error("assertions: {0}")]
    Assertions(AssertionError),
}

/// Validates a list of rules through the domain: every rule, then the set (1 to 20 rules).
pub fn assertion_set(specs: &[AssertionSpec]) -> Result<AssertionSet, DefinitionError> {
    let assertions = specs
        .iter()
        .enumerate()
        .map(|(index, spec)| {
            Assertion::try_from(spec).map_err(|error| DefinitionError::Assertion { index, error })
        })
        .collect::<Result<Vec<_>, _>>()?;
    AssertionSet::new(assertions).map_err(DefinitionError::Assertions)
}

impl TryFrom<&CheckDefinition> for Definition {
    type Error = DefinitionError;

    fn try_from(definition: &CheckDefinition) -> Result<Self, Self::Error> {
        Ok(Self {
            target: Target {
                method: definition.method.into(),
                url: TargetUrl::parse(&definition.url)?,
            },
            assertions: assertion_set(&definition.assertions)?,
        })
    }
}

impl From<&Definition> for CheckDefinition {
    fn from(definition: &Definition) -> Self {
        Self {
            method: definition.target.method.into(),
            url: definition.target.url.as_str().to_owned(),
            assertions: definition
                .assertions
                .as_slice()
                .iter()
                .map(AssertionSpec::from)
                .collect(),
        }
    }
}

/// A check as the API returns it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CheckResponse {
    pub id: Uuid,
    pub project_id: Uuid,
    pub name: String,
    pub description: Option<String>,
    #[serde(flatten)]
    pub definition: CheckDefinition,
    pub enabled: bool,
    pub revision: u32,
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
    #[serde(with = "time::serde::rfc3339")]
    pub updated_at: OffsetDateTime,
}

#[cfg(test)]
mod tests {
    use crate::assertions::{RuleSpec, SeveritySpec};

    use super::*;

    fn rule(rule: RuleSpec) -> AssertionSpec {
        AssertionSpec {
            rule,
            severity: SeveritySpec::Error,
        }
    }

    #[test]
    fn a_definition_round_trips_through_the_domain() {
        let json = CheckDefinition {
            method: MethodSpec::Head,
            url: "https://api.example.com/products".to_owned(),
            assertions: vec![rule(RuleSpec::StatusIn {
                codes: vec![200, 204],
            })],
        };
        let definition = Definition::try_from(&json).unwrap();
        assert_eq!(CheckDefinition::from(&definition), json);
    }

    #[test]
    fn errors_name_the_broken_rule() {
        let specs = [
            rule(RuleSpec::BodyIsJson),
            rule(RuleSpec::FieldExists {
                pointer: "data".to_owned(),
            }),
        ];
        let error = assertion_set(&specs).unwrap_err();
        assert!(error.to_string().starts_with("assertions[1]:"), "{error}");
        assert_eq!(
            assertion_set(&[]),
            Err(DefinitionError::Assertions(AssertionError::NoAssertions))
        );
    }
}
