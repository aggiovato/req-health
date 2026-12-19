//! Contract requests → validated values (through the domain), and records → contract responses.

use req_health_contracts::{
    assertions::AssertionSpec,
    checks::{
        CheckDefinition, CheckResponse, CreateCheckRequest, DefinitionError, UpdateCheckRequest,
        assertion_set,
    },
};
use req_health_domain::{
    assertion::AssertionSet,
    definition::Definition,
    target::{Target, TargetUrl},
};

use super::models::{Check, CheckChanges, NewCheck};
use crate::validation::{Name, ValidationError, description};

impl TryFrom<CreateCheckRequest> for NewCheck {
    type Error = ValidationError;

    fn try_from(request: CreateCheckRequest) -> Result<Self, Self::Error> {
        // No rules given: the domain's default, a successful status.
        let assertions = match request.assertions {
            Some(specs) => assertions_of(&specs)?,
            None => AssertionSet::default(),
        };
        Ok(Self {
            name: Name::parse("name", &request.name)?,
            description: description(request.description.as_deref())?,
            definition: Definition {
                target: Target {
                    method: request.method.into(),
                    url: url_of(&request.url)?,
                },
                assertions,
            },
        })
    }
}

impl TryFrom<UpdateCheckRequest> for CheckChanges {
    type Error = ValidationError;

    fn try_from(request: UpdateCheckRequest) -> Result<Self, Self::Error> {
        Ok(Self {
            name: request
                .name
                .map(|name| Name::parse("name", &name))
                .transpose()?,
            description: request
                .description
                .map(|text| description(Some(&text)))
                .transpose()?,
            method: request.method.map(Into::into),
            url: request.url.as_deref().map(url_of).transpose()?,
            assertions: request
                .assertions
                .as_deref()
                .map(assertions_of)
                .transpose()?,
            enabled: request.enabled,
        })
    }
}

impl From<Check> for CheckResponse {
    fn from(check: Check) -> Self {
        Self {
            definition: CheckDefinition::from(&check.definition),
            id: check.id.0,
            project_id: check.project_id.0,
            name: check.name,
            description: check.description,
            enabled: check.enabled,
            revision: check.revision,
            created_at: check.created_at,
            updated_at: check.updated_at,
        }
    }
}

impl From<DefinitionError> for ValidationError {
    fn from(error: DefinitionError) -> Self {
        Self(error.to_string())
    }
}

fn url_of(input: &str) -> Result<TargetUrl, ValidationError> {
    Ok(TargetUrl::parse(input).map_err(DefinitionError::Url)?)
}

/// Validates every rule and the set through the domain; the error names the rule that failed.
fn assertions_of(specs: &[AssertionSpec]) -> Result<AssertionSet, ValidationError> {
    Ok(assertion_set(specs)?)
}

#[cfg(test)]
mod tests {
    use req_health_contracts::{
        assertions::{RuleSpec, SeveritySpec},
        checks::MethodSpec,
    };

    use super::*;

    fn request(assertions: Option<Vec<AssertionSpec>>) -> CreateCheckRequest {
        CreateCheckRequest {
            name: "Products".to_owned(),
            description: None,
            method: MethodSpec::Get,
            url: "https://api.example.com/products".to_owned(),
            assertions,
        }
    }

    #[test]
    fn a_check_without_rules_expects_200() {
        let check = NewCheck::try_from(request(None)).unwrap();
        assert_eq!(check.definition.assertions, AssertionSet::default());
    }

    #[test]
    fn an_explicit_empty_rule_list_is_rejected() {
        assert!(NewCheck::try_from(request(Some(vec![]))).is_err());
    }

    #[test]
    fn the_error_names_the_broken_rule() {
        let broken = AssertionSpec {
            rule: RuleSpec::FieldExists {
                pointer: "data".to_owned(),
            },
            severity: SeveritySpec::Error,
        };
        let error = NewCheck::try_from(request(Some(vec![broken]))).unwrap_err();
        assert!(error.0.starts_with("assertions[0]:"), "{}", error.0);
    }
}
