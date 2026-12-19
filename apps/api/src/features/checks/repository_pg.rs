//! `CheckRepository` on PostgreSQL. Rules are stored as JSONB in the contract's format and read
//! back through the domain's validation; a stored value that fails it is reported as corrupt.

use req_health_contracts::{assertions::AssertionSpec, checks::assertion_set};
use req_health_domain::{
    assertion::AssertionSet,
    definition::Definition,
    target::{HttpMethod, Target, TargetUrl},
};
use sqlx::{PgPool, types::Json};
use time::OffsetDateTime;
use uuid::Uuid;

use super::{
    models::{Check, CheckId, NewCheck},
    repository::CheckRepository,
};
use crate::{db::StorageError, features::projects::ProjectId};

#[derive(Debug, Clone)]
pub struct PgCheckRepository {
    pool: PgPool,
}

impl PgCheckRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

/// A `checks` row as SQLx reads it.
struct CheckRow {
    id: Uuid,
    project_id: Uuid,
    name: String,
    description: Option<String>,
    method: String,
    url: String,
    assertions: Json<Vec<AssertionSpec>>,
    enabled: bool,
    revision: i32,
    created_at: OffsetDateTime,
    updated_at: OffsetDateTime,
}

impl TryFrom<CheckRow> for Check {
    type Error = StorageError;

    fn try_from(row: CheckRow) -> Result<Self, Self::Error> {
        let corrupt = |what: &str, detail: &dyn std::fmt::Display| {
            StorageError::Corrupt(format!("check {}: {what}: {detail}", row.id))
        };
        let method = match row.method.as_str() {
            "GET" => HttpMethod::Get,
            "HEAD" => HttpMethod::Head,
            other => return Err(corrupt("method", &other)),
        };
        let url = TargetUrl::parse(&row.url).map_err(|error| corrupt("url", &error))?;
        let assertions =
            assertion_set(&row.assertions.0).map_err(|error| corrupt("assertions", &error))?;
        let revision = u32::try_from(row.revision).map_err(|error| corrupt("revision", &error))?;

        Ok(Self {
            id: CheckId(row.id),
            project_id: ProjectId(row.project_id),
            name: row.name,
            description: row.description,
            definition: Definition {
                target: Target { method, url },
                assertions,
            },
            enabled: row.enabled,
            revision,
            created_at: row.created_at,
            updated_at: row.updated_at,
        })
    }
}

/// The JSONB value stored for a list of rules.
fn stored_assertions(assertions: &AssertionSet) -> Json<Vec<AssertionSpec>> {
    Json(
        assertions
            .as_slice()
            .iter()
            .map(AssertionSpec::from)
            .collect(),
    )
}

impl CheckRepository for PgCheckRepository {
    async fn insert(
        &self,
        id: CheckId,
        project_id: ProjectId,
        check: &NewCheck,
    ) -> Result<Check, StorageError> {
        let row = sqlx::query_as!(
            CheckRow,
            r#"INSERT INTO checks (id, project_id, name, description, method, url, assertions)
               VALUES ($1, $2, $3, $4, $5, $6, $7)
               RETURNING id, project_id, name, description, method, url,
                         assertions AS "assertions: Json<Vec<AssertionSpec>>",
                         enabled, revision, created_at, updated_at"#,
            id.0,
            project_id.0,
            check.name.as_str(),
            check.description.as_deref(),
            check.definition.target.method.as_str(),
            check.definition.target.url.as_str(),
            stored_assertions(&check.definition.assertions) as _,
        )
        .fetch_one(&self.pool)
        .await?;
        Check::try_from(row)
    }

    async fn find(&self, id: CheckId) -> Result<Option<Check>, StorageError> {
        let row = sqlx::query_as!(
            CheckRow,
            r#"SELECT id, project_id, name, description, method, url,
                      assertions AS "assertions: Json<Vec<AssertionSpec>>",
                      enabled, revision, created_at, updated_at
               FROM checks WHERE id = $1"#,
            id.0,
        )
        .fetch_optional(&self.pool)
        .await?;
        row.map(Check::try_from).transpose()
    }

    async fn list_for_project(&self, project_id: ProjectId) -> Result<Vec<Check>, StorageError> {
        let rows = sqlx::query_as!(
            CheckRow,
            r#"SELECT id, project_id, name, description, method, url,
                      assertions AS "assertions: Json<Vec<AssertionSpec>>",
                      enabled, revision, created_at, updated_at
               FROM checks WHERE project_id = $1 ORDER BY id"#,
            project_id.0,
        )
        .fetch_all(&self.pool)
        .await?;
        rows.into_iter().map(Check::try_from).collect()
    }

    async fn update(&self, check: &Check) -> Result<Option<Check>, StorageError> {
        let revision = i32::try_from(check.revision)
            .map_err(|error| StorageError::Corrupt(format!("revision: {error}")))?;
        let row = sqlx::query_as!(
            CheckRow,
            r#"UPDATE checks
               SET name = $2, description = $3, method = $4, url = $5, assertions = $6,
                   enabled = $7, revision = $8, updated_at = now()
               WHERE id = $1 AND updated_at = $9
               RETURNING id, project_id, name, description, method, url,
                         assertions AS "assertions: Json<Vec<AssertionSpec>>",
                         enabled, revision, created_at, updated_at"#,
            check.id.0,
            check.name,
            check.description.as_deref(),
            check.definition.target.method.as_str(),
            check.definition.target.url.as_str(),
            stored_assertions(&check.definition.assertions) as _,
            check.enabled,
            revision,
            check.updated_at,
        )
        .fetch_optional(&self.pool)
        .await?;
        row.map(Check::try_from).transpose()
    }
}
