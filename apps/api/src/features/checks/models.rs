//! Check records and the validated values that create or change one.

use req_health_domain::{
    assertion::AssertionSet,
    definition::Definition,
    target::{HttpMethod, TargetUrl},
};
use time::OffsetDateTime;
use uuid::Uuid;

use crate::{features::projects::ProjectId, validation::Name};

/// A check's id.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct CheckId(pub Uuid);

impl CheckId {
    /// A new, time-ordered id.
    pub fn generate() -> Self {
        Self(Uuid::now_v7())
    }
}

/// A stored check, its rules already validated by the domain.
#[derive(Debug, Clone, PartialEq)]
pub struct Check {
    pub id: CheckId,
    pub project_id: ProjectId,
    pub name: String,
    pub description: Option<String>,
    /// What a run of this check executes.
    pub definition: Definition,
    /// A disabled check accepts no new runs; its history stays.
    pub enabled: bool,
    pub revision: u32,
    pub created_at: OffsetDateTime,
    pub updated_at: OffsetDateTime,
}

/// A validated request to create a check.
#[derive(Debug, Clone, PartialEq)]
pub struct NewCheck {
    pub name: Name,
    pub description: Option<String>,
    pub definition: Definition,
}

/// A validated set of changes: `None` leaves a field as it is.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CheckChanges {
    pub name: Option<Name>,
    /// `Some(None)` clears the description.
    pub description: Option<Option<String>>,
    pub method: Option<HttpMethod>,
    pub url: Option<TargetUrl>,
    pub assertions: Option<AssertionSet>,
    pub enabled: Option<bool>,
}

impl Check {
    /// The check after `changes`. The revision grows only when what a run executes (method, URL
    /// or rules) actually changes; a new name or `enabled` keeps it.
    #[must_use]
    pub fn with(mut self, changes: CheckChanges) -> Self {
        let before = self.definition.clone();

        if let Some(name) = changes.name {
            self.name = name.into_string();
        }
        if let Some(description) = changes.description {
            self.description = description;
        }
        if let Some(method) = changes.method {
            self.definition.target.method = method;
        }
        if let Some(url) = changes.url {
            self.definition.target.url = url;
        }
        if let Some(assertions) = changes.assertions {
            self.definition.assertions = assertions;
        }
        if let Some(enabled) = changes.enabled {
            self.enabled = enabled;
        }

        if self.definition != before {
            self.revision += 1;
        }
        self
    }
}
