//! Runs: executions of a check. A request stores a `queued` run and answers at once; the run is
//! executed in the background within the executor's capacity and completed with its result. A
//! restart marks runs left `running` as `interrupted` and resumes the `queued` ones.

mod errors;
mod handlers;
mod mappers;
mod models;
mod repository;
mod repository_pg;
mod routes;
mod service;

#[cfg(test)]
mod fake;

pub use errors::RunError;
pub use models::{Recovery, Run, RunId};
pub use repository::RunRepository;
pub use repository_pg::PgRunRepository;
pub use routes::routes;
pub use service::RunService;
