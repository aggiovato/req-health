//! Project records and the validated values that create or change one.

use time::OffsetDateTime;
use uuid::Uuid;

use crate::validation::Name;

/// A project's id. A newtype so it cannot be swapped with a check's or a run's.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ProjectId(pub Uuid);

impl ProjectId {
    /// A new, time-ordered id.
    pub fn generate() -> Self {
        Self(Uuid::now_v7())
    }
}

/// A stored project.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Project {
    pub id: ProjectId,
    pub name: String,
    pub description: Option<String>,
    pub archived: bool,
    pub created_at: OffsetDateTime,
    pub updated_at: OffsetDateTime,
}

/// A validated request to create a project.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewProject {
    pub name: Name,
    pub description: Option<String>,
}

/// A validated set of changes: `None` leaves a field as it is.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ProjectChanges {
    pub name: Option<Name>,
    /// `Some(None)` clears the description.
    #[expect(
        clippy::option_option,
        reason = "a PATCH field has three cases: absent (keep), empty (clear) and a value (set)"
    )]
    pub description: Option<Option<String>>,
    pub archived: Option<bool>,
}

impl Project {
    /// The project after `changes`.
    #[must_use]
    pub fn with(mut self, changes: ProjectChanges) -> Self {
        if let Some(name) = changes.name {
            self.name = name.into_string();
        }
        if let Some(description) = changes.description {
            self.description = description;
        }
        if let Some(archived) = changes.archived {
            self.archived = archived;
        }
        self
    }
}
