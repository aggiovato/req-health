//! Contract requests → validated values, and records → contract responses.

use req_health_contracts::projects::{CreateProjectRequest, ProjectResponse, UpdateProjectRequest};

use super::models::{NewProject, Project, ProjectChanges};
use crate::validation::{Name, ValidationError, description};

impl TryFrom<CreateProjectRequest> for NewProject {
    type Error = ValidationError;

    fn try_from(request: CreateProjectRequest) -> Result<Self, Self::Error> {
        Ok(Self {
            name: Name::parse("name", &request.name)?,
            description: description(request.description.as_deref())?,
        })
    }
}

impl TryFrom<UpdateProjectRequest> for ProjectChanges {
    type Error = ValidationError;

    fn try_from(request: UpdateProjectRequest) -> Result<Self, Self::Error> {
        Ok(Self {
            name: request
                .name
                .map(|name| Name::parse("name", &name))
                .transpose()?,
            description: request
                .description
                .map(|text| description(Some(&text)))
                .transpose()?,
            archived: request.archived,
        })
    }
}

impl From<Project> for ProjectResponse {
    fn from(project: Project) -> Self {
        Self {
            id: project.id.0,
            name: project.name,
            description: project.description,
            archived: project.archived,
            created_at: project.created_at,
            updated_at: project.updated_at,
        }
    }
}
