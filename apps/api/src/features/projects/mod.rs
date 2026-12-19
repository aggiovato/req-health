//! Projects: groups of checks. Archiving one stops new runs of its checks and keeps their history.

mod errors;
mod handlers;
mod mappers;
mod models;
mod repository;
mod repository_pg;
mod routes;
mod service;

#[cfg(test)]
pub(crate) mod fake;

pub use errors::ProjectError;
pub use models::{Project, ProjectId};
pub use repository::ProjectRepository;
pub use repository_pg::PgProjectRepository;
pub use routes::routes;
pub use service::ProjectService;
